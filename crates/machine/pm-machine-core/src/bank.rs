//! The sound bank: reading one, choosing the one to start with, and the recommended bank's place.
//!
//! A bank is read on a thread of its own ([`Loading`]), as Colombo's 262 MB take seconds to load,
//! and the app changes to it once it is read; a bank that does not read leaves the one playing
//! alone. What the Settings panel offers, and what the app does with the answer, is each app's.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};

use anyhow::Result;
use rustysynth::SoundFont;

use crate::fetch;
use crate::folders::soundfonts_dir;
use crate::words::{say, say_with};

/// What the settings keep once a bank read plays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Remember {
    /// This file, chosen by the person.
    File(String),
    /// No file: the default bank.
    Default,
}

impl Remember {
    /// The value for `settings.json`'s `soundfont`: the file, or none for the default bank.
    #[must_use]
    pub fn into_setting(self) -> Option<String> {
        match self {
            Self::File(path) => Some(path),
            Self::Default => None,
        }
    }
}

/// A bank being read on a thread of its own: its name for the screen, what to remember once it
/// plays, and the answer to come.
pub struct Loading {
    /// The bank's name, for the screen.
    pub name: String,
    /// What the settings keep once it plays.
    pub remember: Remember,
    answer: Receiver<Result<Arc<SoundFont>, String>>,
}

impl Loading {
    /// Starts reading the bank at `path`, or the bundled one for `None`; `remember` says what the
    /// settings keep once it plays. With no file of the person's, a path is Colombo.
    #[must_use]
    pub fn start(path: Option<PathBuf>, remember: Remember) -> Self {
        let name = match (&path, &remember) {
            (Some(_), Remember::Default) => fetch::COLOMBO.title.to_owned(),
            (Some(path), Remember::File(_)) => path
                .file_stem()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            (None, _) => pm_bank::NAME.to_owned(),
        };
        Self {
            name,
            remember,
            answer: read_on_thread(path),
        }
    }

    /// The bank, or why it did not read, once the thread has answered; `None` while it reads.
    pub fn poll(&self) -> Option<Result<Arc<SoundFont>, String>> {
        match self.answer.try_recv() {
            Ok(read) => Some(read),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(say("bank-none"))),
        }
    }
}

/// Where the downloaded Colombo bank is, or would be.
#[must_use]
pub fn colombo_path() -> Option<PathBuf> {
    soundfonts_dir().map(|dir| dir.join(fetch::COLOMBO.name))
}

/// The recommended bank's download size, in megabytes.
#[must_use]
pub fn colombo_mb() -> u64 {
    fetch::COLOMBO.archive_bytes / 1_000_000
}

/// Reads the bank at `path`, or the bundled one for `None`, on a thread of its own.
fn read_on_thread(path: Option<PathBuf>) -> Receiver<Result<Arc<SoundFont>, String>> {
    let (answer, answered) = std::sync::mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("bank".into())
        .spawn(move || {
            let read = match &path {
                Some(path) => load_soundfont(path).map_err(|e| format!("{e:#}")),
                None => pm_bank::load().map_err(|e| e.to_string()),
            };
            let _ = answer.send(read);
        });
    if let Err(e) = spawned {
        tracing::error!("cannot start reading the bank: {e}");
    }
    answered
}

/// The bank to read: `given` for the run (`--soundfont`, `PM_SOUNDFONT`), else the file chosen in
/// Settings (`setting`), else Colombo once it is in the data folder; `None` plays the bundled one.
#[must_use]
pub fn chosen_path(given: Option<PathBuf>, setting: Option<&str>) -> Option<PathBuf> {
    given
        .or_else(|| setting.map(PathBuf::from))
        .or_else(|| colombo_path().filter(|path| path.is_file()))
}

/// Reads the SoundFont at `path`.
pub fn load_soundfont(path: &Path) -> Result<Arc<SoundFont>> {
    let mut file = std::fs::File::open(path)?;
    let soundfont = SoundFont::new(&mut file).map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(Arc::new(soundfont))
}

/// The bank to play with: the one set, else the bundled one, with a notice saying why when it is
/// the bundled one (or why there is none at all), a line each for the reason and the advice. The
/// notice is a problem (`true`) when a bank was set and did not load, or none loaded at all.
pub fn choose_soundfont(path: Option<&Path>) -> (Option<Arc<SoundFont>>, Vec<String>, bool) {
    let reason = match path {
        None => say("bank-none"),
        Some(path) => match load_soundfont(path) {
            Ok(soundfont) => {
                tracing::info!(path = %path.display(), "SoundFont loaded");
                return (Some(soundfont), Vec::new(), false);
            }
            Err(e) => {
                tracing::error!(path = %path.display(), "SoundFont: {e}");
                say_with(
                    "bank-cannot-load",
                    &[
                        ("path", path.display().to_string().into()),
                        ("error", e.to_string().into()),
                    ],
                )
            }
        },
    };
    match pm_bank::load() {
        Ok(soundfont) => {
            let advice = say_with("bank-bundled-advice", &[("bank", pm_bank::NAME.into())]);
            tracing::warn!("{reason}. {advice}");
            (Some(soundfont), vec![reason, advice], path.is_some())
        }
        Err(e) => {
            tracing::error!("bundled SoundFont: {e}");
            let problem = say_with(
                "bank-bundled-failed",
                &[
                    ("bank", pm_bank::NAME.into()),
                    ("error", e.to_string().into()),
                ],
            );
            (None, vec![reason, problem], true)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_bank_the_bundled_one_plays_and_says_why() {
        let (soundfont, notice, problem) = choose_soundfont(None);
        assert!(soundfont.is_some());
        assert!(!problem);
        assert_eq!(notice.len(), 2);
        assert_eq!(notice[0], "No sound bank chosen");
        assert!(notice[1].starts_with("Playing the bundled GeneralUser GS"));
        assert!(notice[1].contains("Colombo") && !notice[1].contains("PM_SOUNDFONT"));
    }

    #[test]
    fn a_bank_that_does_not_load_falls_back_to_the_bundled_one() {
        let (soundfont, notice, problem) = choose_soundfont(Some(Path::new("no-such-bank.sf2")));
        assert!(soundfont.is_some());
        assert!(problem);
        assert_eq!(notice.len(), 2);
        assert!(notice[0].starts_with("Cannot load the sound bank no-such-bank.sf2: "));
        assert!(notice[1].starts_with("Playing the bundled"));
    }
}
