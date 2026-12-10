//! Fetching the recommended bank, Colombo GM GS2, on a thread of its own.
//!
//! With no SoundFont set, the app plays the bundled bank and fetches Colombo into the data folder's
//! `soundfonts` folder; once it is there and plays, the app changes to it, and later starts load it
//! from there. The catalog entry, download, verification, extraction and `.part` sweep come from
//! `sm-bank`.
//!
//! The worker runs on a named thread, keeps its status behind a mutex, and lets the caller poll it
//! every frame without blocking. A failure is a sentence on the browser, never an app that will
//! not run; the bundled bank keeps playing.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use rustysynth::SoundFont;
use sm_bank::CatalogBank;

/// What to call Colombo GM GS2 on a screen.
pub const COLOMBO_TITLE: &str = "Colombo GM GS2";

/// What the downloader is doing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Fetching {
    /// Nothing asked for.
    #[default]
    Idle,
    /// Downloading: bytes read so far, of how many.
    Working {
        /// Bytes read so far.
        done: u64,
        /// Bytes in all, as the server said, else the archive's expected size.
        total: u64,
    },
    /// Downloaded, taken out of the archive and checked; the bank is being loaded.
    Loading,
    /// On disk and loaded; [`Downloader::take`] hands it over once.
    Done,
    /// Did not finish, and why.
    Failed(String),
}

impl Fetching {
    /// The line to show on the browser while it is not done.
    pub fn line(&self, title: &str) -> Option<String> {
        match self {
            Self::Idle | Self::Done => None,
            Self::Working { done, total } => {
                let percent = (done * 100).checked_div(*total).unwrap_or(0).min(100);
                Some(crate::words::say_with(
                    "fetch-downloading",
                    &[
                        ("bank", title.into()),
                        ("percent", percent.into()),
                        ("total", (total / 1_000_000).into()),
                    ],
                ))
            }
            Self::Loading => Some(crate::words::say_with(
                "fetch-loading",
                &[("bank", title.into())],
            )),
            Self::Failed(why) => Some(crate::words::say_with(
                "fetch-failed",
                &[("bank", title.into()), ("reason", why.as_str().into())],
            )),
        }
    }
}

/// Runs the download and says how it is going.
#[derive(Default)]
pub struct Downloader {
    state: Arc<Mutex<Fetching>>,
    loaded: Arc<Mutex<Option<Arc<SoundFont>>>>,
}

impl Downloader {
    /// What the download is doing.
    pub fn status(&self) -> Fetching {
        lock(&self.state).clone()
    }

    /// The bank, once, when the download has loaded it.
    pub fn take(&self) -> Option<Arc<SoundFont>> {
        lock(&self.loaded).take()
    }

    /// Starts fetching `bank` into `dir` on a thread; returns at once.
    pub fn start(&self, bank: &'static CatalogBank, dir: PathBuf) -> std::io::Result<()> {
        *lock(&self.state) = Fetching::Working {
            done: 0,
            total: bank.archive_bytes.unwrap_or(bank.bytes),
        };
        let state = Arc::clone(&self.state);
        let loaded = Arc::clone(&self.loaded);
        std::thread::Builder::new()
            .name("pm-soundfont-fetch".to_owned())
            .spawn(move || {
                let outcome = run(&state, &dir, bank);
                match outcome {
                    Ok(soundfont) => {
                        tracing::info!(bank = bank.name, "fetched a SoundFont");
                        *lock(&loaded) = Some(soundfont);
                        *lock(&state) = Fetching::Done;
                    }
                    Err(why) => {
                        tracing::warn!(bank = bank.name, %why, "could not fetch a SoundFont");
                        *lock(&state) = Fetching::Failed(why);
                    }
                }
            })?;
        Ok(())
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The download, on the worker thread: the archive, the bank out of it, checked, loaded, then
/// moved into place. Nothing but the finished bank is left in `dir`.
fn run(state: &Mutex<Fetching>, dir: &Path, bank: &CatalogBank) -> Result<Arc<SoundFont>, String> {
    sm_bank::fetch_catalog_bank(
        dir,
        bank,
        None,
        "PianoMachine",
        |done, total| {
            *lock(state) = Fetching::Working { done, total };
        },
        None,
        |part, path| {
            *lock(state) = Fetching::Loading;
            finish(part, path)
        },
    )
}

/// Loads the bank, so one the synthesizer refuses never takes the real name, then moves it there.
fn finish(part: &Path, path: &Path) -> Result<Arc<SoundFont>, String> {
    let soundfont = crate::bank::load_soundfont(part)
        .map_err(|e| format!("it downloaded correctly but will not load: {e}"))?;
    std::fs::rename(part, path).map_err(|e| format!("could not put it in place: {e}"))?;
    Ok(soundfont)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pm-fetch-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        dir
    }

    #[test]
    fn progress_is_a_percentage_of_the_size() {
        let line = Fetching::Working {
            done: 50_000_000,
            total: 200_000_000,
        }
        .line(COLOMBO_TITLE)
        .expect("a line");
        assert_eq!(
            line,
            "Downloading Colombo GM GS2, the recommended bank: 25% of 200 MB"
        );
        assert_eq!(Fetching::Done.line(COLOMBO_TITLE), None);
        assert!(
            Fetching::Failed("no network".into())
                .line(COLOMBO_TITLE)
                .is_some_and(|line| line.ends_with("no network"))
        );
    }

    #[test]
    fn an_unfinished_download_is_swept_and_the_banks_beside_it_are_not() {
        let dir = scratch("sweep");
        let leftover = dir.join(".download.zip.part");
        let bank = dir.join("GeneralUser-GS.sf2");
        for file in [&leftover, &bank] {
            std::fs::write(file, b"x").expect("a file");
        }
        sm_bank::digest::sweep_parts(&dir);
        assert!(!leftover.exists());
        assert!(bank.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Downloads the real bank: a few hundred megabytes, so only by hand, with
    /// `cargo test -p pianomachine -- --ignored colombo`.
    #[test]
    #[ignore = "downloads Colombo, about 238 MB"]
    fn colombo_is_fetched_and_matches_its_digests() {
        let dir = scratch("colombo");
        let downloader = Downloader::default();
        let state = Arc::clone(&downloader.state);
        let bank = sm_bank::colombo();
        let outcome = run(&state, &dir, bank);
        let length = std::fs::metadata(dir.join(bank.name)).map(|file| file.len());
        let _ = std::fs::remove_dir_all(&dir);
        outcome.expect("Colombo downloads, checks and loads");
        assert_eq!(length.expect("the bank is in the folder"), bank.bytes);
    }
}
