//! The folders the apps read and write: the data folder, its `packages` and `soundfonts`, and the
//! folder of loose songs remembered.
//!
//! Every folder answers to an environment variable first, so a trial run or a screenshot reads
//! none of the person's own: `PM_DATA` names another data folder and `PM_PACKAGES` adds package
//! folders. On iOS the container's folders the shell handed down ([`crate::ioscfg`]) win over both.

use std::path::PathBuf;

use crate::ioscfg;
use crate::settings::Settings;
use crate::words::{say, say_with};

/// The data folder: `%APPDATA%\PianoMachine` on Windows,
/// `~/Library/Application Support/PianoMachine` on macOS, `~/.local/share/pianomachine` on Linux,
/// and the container's Application Support folder on iOS ([`ioscfg`]). `PM_DATA` names another for
/// the run, so a trial run or a screenshot reads none of the person's packages.
pub fn data_dir() -> Option<PathBuf> {
    if let Some(dirs) = ioscfg::dirs() {
        return Some(dirs.support.clone());
    }
    if let Some(named) = std::env::var_os("PM_DATA").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(named));
    }
    let name = if cfg!(any(windows, target_os = "macos")) {
        "PianoMachine"
    } else {
        "pianomachine"
    };
    directories::BaseDirs::new().map(|dirs| dirs.data_dir().join(name))
}

/// The folder of loose MIDI and KAR files to read: the first of the folders remembered, when it
/// is still a folder. A folder that has gone is left in the list and simply not read.
pub fn open_song_folder(settings: &Settings) -> Option<PathBuf> {
    settings
        .song_folders
        .first()
        .map(PathBuf::from)
        .filter(|dir| dir.is_dir())
}

/// The data folder's `packages` folder; on iOS the one in `Documents`, which the Files app shows,
/// so a package can be copied in by hand.
pub fn default_packages_dir() -> Option<PathBuf> {
    if let Some(dirs) = ioscfg::dirs() {
        return Some(dirs.documents.join("packages"));
    }
    data_dir().map(|dir| dir.join("packages"))
}

/// The data folder's `soundfonts` folder, where Colombo is downloaded to.
pub fn soundfonts_dir() -> Option<PathBuf> {
    data_dir().map(|dir| dir.join("soundfonts"))
}

/// Every folder packages are read from, and problems finding them: the folders `given` (the
/// command line's `--packages`), those in `PM_PACKAGES` (a path list), and the data folder's,
/// which is also returned on its own. The data folder's is created when missing, so there is
/// somewhere to put packages.
pub fn package_dirs(given: &[PathBuf]) -> (Vec<PathBuf>, Option<PathBuf>, Vec<String>) {
    let mut dirs = given.to_vec();
    if let Some(list) = std::env::var_os("PM_PACKAGES").filter(|v| !v.is_empty()) {
        dirs.extend(std::env::split_paths(&list));
    }
    let mut problems = Vec::new();
    let default = default_packages_dir();
    match &default {
        Some(dir) => match std::fs::create_dir_all(dir) {
            Ok(()) => dirs.push(dir.clone()),
            Err(e) => problems.push(say_with(
                "folder-cannot-create",
                &[
                    ("folder", dir.display().to_string().into()),
                    ("error", e.to_string().into()),
                ],
            )),
        },
        None => problems.push(say("folder-none")),
    }
    (dirs, default, problems)
}
