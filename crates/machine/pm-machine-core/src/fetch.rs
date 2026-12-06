//! Fetching the recommended bank, Colombo GM GS2, on a thread of its own.
//!
//! With no SoundFont set, the app plays the bundled bank and fetches Colombo into the data folder's
//! `soundfonts` folder; once it is there and plays, the app changes to it, and later starts load it
//! from there. The bank comes from this repository's release of an unchanged copy, as
//! KaraokeMachine's comes from its own, pinned by the digests KaraokeMachine's bank table gives, so
//! a publisher's new version never breaks this one.
//!
//! The shape is KaraokeMachine's `fetch.rs`: a named thread, a status behind a mutex, and a caller
//! that reads it every frame and never blocks on it. A failure is a sentence on the browser, never
//! an app that will not run; the bundled bank keeps playing.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use rustysynth::SoundFont;
use sha2::Digest as _;

/// A bank published inside a zip, and the digests that check it.
#[derive(Debug, Clone, Copy)]
pub struct Bank {
    /// What to call it on a screen.
    pub title: &'static str,
    /// The file's name in the `soundfonts` folder, and the member's in the archive.
    pub name: &'static str,
    /// Where the archive is.
    pub url: &'static str,
    /// The archive's sha256.
    pub archive_digest: &'static str,
    /// The bank's own sha256, checked as it comes out of the archive.
    pub digest: &'static str,
    /// The archive's size, for the progress before the server says one.
    pub archive_bytes: u64,
}

/// Colombo GM GS2 (Vanilla), version 17.11, from this repository's `bank-colombogmgs2-17.11`
/// release, the same archive as KaraokeMachine's release of that name; its row in KaraokeMachine's
/// `soundfont-banks.conf` gives these digests.
pub const COLOMBO: Bank = Bank {
    title: "Colombo GM GS2",
    name: "ColomboGMGS2_Vanilla.sf2",
    url: "https://github.com/rrgmc/pianomachine/releases/download/bank-colombogmgs2-17.11/\
          ColomboGMGS2_VANILLA.zip",
    archive_digest: "5ed5ba3516bcc139d4c9e3854338c892510e8d6f34a40fb2a9b423692eff411a",
    digest: "6a3197ad7d6d9528f204c683316aaed2b9b09db562833653bfe21a7ab1521dbb",
    // The archive's own size is not in KaraokeMachine's table; the bank's is, and the archive is
    // a little smaller. Used for the progress shown until the server gives a length.
    archive_bytes: 274_474_922,
};

/// How much to read at a time.
const CHUNK: usize = 64 * 1024;

/// How far past the expected size a server may claim before the download is refused unread: it
/// stops an error page being taken for the bank. The digest is the real check.
const SIZE_SLACK: u64 = 2;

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
    pub fn line(&self, bank: &Bank) -> Option<String> {
        match self {
            Self::Idle | Self::Done => None,
            Self::Working { done, total } => {
                let percent = (done * 100).checked_div(*total).unwrap_or(0).min(100);
                Some(crate::words::say_with(
                    "fetch-downloading",
                    &[
                        ("bank", bank.title.into()),
                        ("percent", percent.into()),
                        ("total", (total / 1_000_000).into()),
                    ],
                ))
            }
            Self::Loading => Some(crate::words::say_with(
                "fetch-loading",
                &[("bank", bank.title.into())],
            )),
            Self::Failed(why) => Some(crate::words::say_with(
                "fetch-failed",
                &[("bank", bank.title.into()), ("reason", why.as_str().into())],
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
    pub fn start(&self, bank: Bank, dir: PathBuf) -> std::io::Result<()> {
        *lock(&self.state) = Fetching::Working {
            done: 0,
            total: bank.archive_bytes,
        };
        let state = Arc::clone(&self.state);
        let loaded = Arc::clone(&self.loaded);
        std::thread::Builder::new()
            .name("pm-soundfont-fetch".to_owned())
            .spawn(move || {
                let outcome = run(&state, &dir, &bank);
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
fn run(state: &Mutex<Fetching>, dir: &Path, bank: &Bank) -> Result<Arc<SoundFont>, String> {
    std::fs::create_dir_all(dir)
        .map_err(|e| format!("{} cannot be written to: {e}", dir.display()))?;
    sweep_parts(dir);
    let archive = dir.join(".download.zip.part");
    let extracted = dir.join(format!(".{}.part", bank.name));
    let result = download(
        state,
        bank.url,
        &archive,
        bank.archive_digest,
        bank.archive_bytes,
    )
    .and_then(|()| extract_member(&archive, bank.name, &extracted, bank.digest))
    .and_then(|()| {
        *lock(state) = Fetching::Loading;
        finish(&extracted, &dir.join(bank.name))
    });
    let _ = std::fs::remove_file(&archive);
    if result.is_err() {
        let _ = std::fs::remove_file(&extracted);
    }
    result
}

/// Removes the `.part` files an earlier download left, when the app was closed during one.
fn sweep_parts(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for path in entries.flatten().map(|entry| entry.path()) {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name.starts_with('.') && name.ends_with(".part") && path.is_file() {
            let _ = std::fs::remove_file(&path);
        }
    }
}

/// Streams `url` to `part`, hashing as it goes and reporting progress.
fn download(
    state: &Mutex<Fetching>,
    url: &str,
    part: &Path,
    digest: &str,
    expected: u64,
) -> Result<(), String> {
    let response = ureq::get(url)
        .call()
        .map_err(|e| format!("could not reach {url}: {e}"))?;
    let claimed: Option<u64> = response
        .headers()
        .get("content-length")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok());
    if let Some(claimed) = claimed {
        if claimed > expected.saturating_mul(SIZE_SLACK) {
            return Err(format!(
                "the server offered {claimed} bytes where about {expected} were expected"
            ));
        }
        if let Fetching::Working { total, .. } = &mut *lock(state) {
            *total = claimed;
        }
    }

    let file = std::fs::File::create(part)
        .map_err(|e| format!("{} cannot be written: {e}", part.display()))?;
    let mut writer = std::io::BufWriter::new(file);
    let mut reader = response.into_body().into_reader();
    let mut hasher = sha2::Sha256::new();
    let mut buffer = vec![0u8; CHUNK];
    let mut done: u64 = 0;
    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|e| format!("the download stopped: {e}"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        writer
            .write_all(&buffer[..read])
            .map_err(|e| format!("could not write {}: {e}", part.display()))?;
        done += read as u64;
        if let Fetching::Working { done: at, .. } = &mut *lock(state) {
            *at = done;
        }
    }
    writer
        .flush()
        .map_err(|e| format!("could not write {}: {e}", part.display()))?;
    check(&hex(&hasher.finalize()), digest)
}

/// Takes `member` out of the zip at `archive` into `out`, and checks its digest.
fn extract_member(archive: &Path, member: &str, out: &Path, digest: &str) -> Result<(), String> {
    let file = std::fs::File::open(archive)
        .map_err(|e| format!("{} cannot be read: {e}", archive.display()))?;
    let mut zip = zip::ZipArchive::new(std::io::BufReader::new(file))
        .map_err(|e| format!("the download is not a zip: {e}"))?;
    let mut entry = zip
        .by_name(member)
        .map_err(|e| format!("{member} is not in the archive: {e}"))?;
    let written = std::fs::File::create(out)
        .map_err(|e| format!("{} cannot be written: {e}", out.display()))?;
    let mut writer = std::io::BufWriter::new(written);
    let mut hasher = sha2::Sha256::new();
    let mut buffer = vec![0u8; CHUNK];
    loop {
        let read = entry
            .read(&mut buffer)
            .map_err(|e| format!("could not read {member}: {e}"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        writer
            .write_all(&buffer[..read])
            .map_err(|e| format!("could not write {}: {e}", out.display()))?;
    }
    writer
        .flush()
        .map_err(|e| format!("could not write {}: {e}", out.display()))?;
    check(&hex(&hasher.finalize()), digest)
}

/// Loads the bank, so one the synthesizer refuses never takes the real name, then moves it there.
fn finish(part: &Path, path: &Path) -> Result<Arc<SoundFont>, String> {
    let soundfont = crate::bank::load_soundfont(part)
        .map_err(|e| format!("it downloaded correctly but will not load: {e}"))?;
    std::fs::rename(part, path).map_err(|e| format!("could not put it in place: {e}"))?;
    Ok(soundfont)
}

/// Whether `got` is the pinned digest; the sentence when it is not.
fn check(got: &str, pinned: &str) -> Result<(), String> {
    if got.eq_ignore_ascii_case(pinned) {
        Ok(())
    } else {
        Err(format!(
            "the download is not the file this version expects (it arrived damaged, or was \
             replaced); expected {pinned}, got {got}"
        ))
    }
}

/// Lowercase hex.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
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
        .line(&COLOMBO)
        .expect("a line");
        assert_eq!(
            line,
            "Downloading Colombo GM GS2, the recommended bank: 25% of 200 MB"
        );
        assert_eq!(Fetching::Done.line(&COLOMBO), None);
        assert!(
            Fetching::Failed("no network".into())
                .line(&COLOMBO)
                .is_some_and(|line| line.ends_with("no network"))
        );
    }

    #[test]
    fn a_member_is_extracted_and_checked() {
        let dir = scratch("extract");
        let archive = dir.join("a.zip");
        {
            let mut zip = zip::ZipWriter::new(std::fs::File::create(&archive).expect("a zip"));
            zip.start_file("bank.sf2", zip::write::SimpleFileOptions::default())
                .expect("a member");
            zip.write_all(b"").expect("its bytes");
            zip.finish().expect("written");
        }
        let out = dir.join("out");
        // The sha256 of nothing.
        let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        assert_eq!(extract_member(&archive, "bank.sf2", &out, empty), Ok(()));
        let wrong = extract_member(&archive, "bank.sf2", &out, &"0".repeat(64));
        assert!(wrong.is_err_and(|why| why.contains("not the file")));
        assert!(extract_member(&archive, "other.sf2", &out, empty).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_unfinished_download_is_swept_and_the_banks_beside_it_are_not() {
        let dir = scratch("sweep");
        let leftover = dir.join(".download.zip.part");
        let bank = dir.join("GeneralUser-GS.sf2");
        for file in [&leftover, &bank] {
            std::fs::write(file, b"x").expect("a file");
        }
        sweep_parts(&dir);
        assert!(!leftover.exists());
        assert!(bank.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Downloads the real bank: a few hundred megabytes, so only by hand, with
    /// `cargo test -p pianomachine -- --ignored colombo`.
    #[test]
    #[ignore = "downloads Colombo, about 260 MB"]
    fn colombo_is_fetched_and_matches_its_digests() {
        let dir = scratch("colombo");
        let downloader = Downloader::default();
        let state = Arc::clone(&downloader.state);
        let outcome = run(&state, &dir, &COLOMBO);
        let length = std::fs::metadata(dir.join(COLOMBO.name)).map(|file| file.len());
        let _ = std::fs::remove_dir_all(&dir);
        outcome.expect("Colombo downloads, checks and loads");
        assert_eq!(length.expect("the bank is in the folder"), 274_474_922);
    }
}
