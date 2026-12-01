//! Native open and save dialogs, which the page asks the server for.
//!
//! **A page cannot open a native dialog**, and an `<input type="file">` in a webview hands back a
//! name with no path, which is no use for a spec that refers to files by path. So the page sends
//! `POST /api/dialog` and the server asks whoever showed it: the window, through [`Dialogs`], which
//! the binary installs with [`crate::State::set_dialogs`]. In a browser tab nobody does, the page
//! hides its Browse buttons, and paths are typed.
//!
//! Only the questions live here; the dialogs themselves are `rfd` in the binary's `desktop.rs`,
//! shown over the window so they open in front of it.

use std::path::PathBuf;

use serde::Deserialize;
use tokio::sync::oneshot;

/// What a dialog is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ask {
    /// An existing spec to open.
    OpenSpec,
    /// Where to save a new spec.
    SaveSpec,
    /// A folder of songs.
    Folder,
    /// One or more MIDI or KAR files.
    Songs,
    /// Where to write the package.
    SavePackage,
}

impl Ask {
    /// The dialog's title.
    pub fn title(self) -> &'static str {
        match self {
            Self::OpenSpec => "Open a spec",
            Self::SaveSpec => "Save the new spec as",
            Self::Folder => "Pick a folder of songs",
            Self::Songs => "Pick songs",
            Self::SavePackage => "Write the package to",
        }
    }

    /// The file filter's name and extensions, if it has one.
    pub fn filter(self) -> Option<(&'static str, &'static [&'static str])> {
        match self {
            Self::OpenSpec | Self::SaveSpec => Some(("Spec", &["json"])),
            Self::Songs => Some(("MIDI and KAR songs", &["mid", "midi", "kar"])),
            Self::SavePackage => Some(("PianoMachine package", &[pm_pkg::EXTENSION])),
            Self::Folder => None,
        }
    }
}

/// A dialog the page asked for.
#[derive(Debug, Clone, Deserialize)]
pub struct Request {
    /// What it is for.
    pub ask: Ask,
    /// Where it starts: a folder, or a file whose folder it opens in and whose name a save dialog
    /// fills in. What is in the matching text box, usually.
    #[serde(default)]
    pub start: Option<PathBuf>,
}

impl Request {
    /// The folder the dialog opens in and the file name it offers, from [`Self::start`], made
    /// absolute.
    pub fn start_at(&self) -> (Option<PathBuf>, Option<String>) {
        let Some(start) = self.start.as_ref().filter(|s| !s.as_os_str().is_empty()) else {
            return (None, None);
        };
        // Made absolute, which on Windows also turns `/` into `\`: the shell does not parse a
        // folder written with forward slashes, and the dialog then opens wherever it last was.
        let start = std::path::absolute(start).unwrap_or_else(|_| start.clone());
        if start.is_dir() {
            return (Some(start), None);
        }
        let folder = start
            .parent()
            .filter(|p| p.is_dir())
            .map(std::path::Path::to_path_buf);
        let name = start.file_name().map(|n| n.to_string_lossy().into_owned());
        (folder, name)
    }
}

/// Shows native dialogs for the server.
pub trait Dialogs: Send + Sync {
    /// Shows the dialog asked for and answers the paths picked, none if it was cancelled.
    ///
    /// Must not block: the server awaits the answer on its runtime.
    fn show(&self, request: Request) -> oneshot::Receiver<Vec<PathBuf>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dialog_starts_beside_the_file_named_or_in_the_folder() {
        let dir = std::env::temp_dir();
        let at = |start: Option<PathBuf>| {
            Request {
                ask: Ask::SaveSpec,
                start,
            }
            .start_at()
        };
        assert_eq!(at(None), (None, None));
        assert_eq!(at(Some(PathBuf::new())), (None, None));
        assert_eq!(at(Some(dir.clone())), (Some(dir.clone()), None));
        assert_eq!(
            at(Some(dir.join("book.json"))),
            (Some(dir.clone()), Some("book.json".into()))
        );
        // A folder that does not exist is not offered, but the name still is.
        assert_eq!(
            at(Some(dir.join("no-such-folder-pm").join("book.json"))),
            (None, Some("book.json".into()))
        );
    }
}
