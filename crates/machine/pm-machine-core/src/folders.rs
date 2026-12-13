//! The folders the apps read and write: the data folder, its `packages` and `soundfonts`, and the
//! folder of loose songs remembered.
//!
//! Every folder answers to an environment variable first, so a trial run or a screenshot reads
//! none of the person's own: `PM_DATA` names another data folder ([`named_data_dir`]), which the
//! app's views folder follows too, and `PM_PACKAGES` adds package folders. On a device its own two folders ([`device_dirs`]) win over both: on iOS the container's,
//! which the shell hands down ([`crate::ioscfg`]); on Android the app's internal and external
//! storage, which are asked of SDL.

use std::path::PathBuf;

use crate::ioscfg::Dirs;
use crate::settings::Settings;
use crate::words::{say, say_with};

/// A device's two folders: where settings, song lists and the bank are kept, out of the person's
/// sight ([`Dirs::support`]), and the one they can reach, with `packages` and `Views` in it
/// ([`Dirs::documents`]). `None` on a desktop, where the folders below apply.
///
/// - **iOS** is told: the container's Application Support and Documents, handed down by `main.m`
///   before SDL starts ([`crate::ioscfg`]).
/// - **Android** asks SDL, as KaraokeMachine's `Paths` does: `SDL_GetAndroidInternalStoragePath`
///   (the app's private `files`) and `SDL_GetAndroidExternalStoragePath` (its external files folder,
///   which needs no permission and takes an `adb push`). With no external storage both are the
///   internal folder; with no internal one, `None`, and the desktop's rule answers.
pub fn device_dirs() -> Option<&'static Dirs> {
    platform::device_dirs()
}

/// The data folder: `%APPDATA%\PianoMachine` on Windows,
/// `~/Library/Application Support/PianoMachine` on macOS, `~/.local/share/pianomachine` on Linux,
/// and a device's own ([`device_dirs`]): the container's Application Support folder on iOS, the
/// internal storage on Android. `PM_DATA` names another for the run, so a trial run or a screenshot
/// reads none of the person's packages.
pub fn data_dir() -> Option<PathBuf> {
    if let Some(dirs) = device_dirs() {
        return Some(dirs.support.clone());
    }
    if let Some(named) = named_data_dir() {
        return Some(named);
    }
    let name = if cfg!(any(windows, target_os = "macos")) {
        "PianoMachine"
    } else {
        "pianomachine"
    };
    directories::BaseDirs::new().map(|dirs| dirs.data_dir().join(name))
}

/// The data folder `PM_DATA` names for this run, when it is set and not empty: a trial run's or
/// a screenshot's. Every folder the app writes on its own goes in it then, the views folder
/// included, which is otherwise in the person's documents, so a trial touches nothing of theirs.
pub fn named_data_dir() -> Option<PathBuf> {
    std::env::var_os("PM_DATA")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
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

/// The data folder's `packages` folder; on a device the one in the folder the person can reach
/// ([`device_dirs`]), so a package can be copied in by hand: `Documents`, which the Files app shows,
/// on iOS, and the external files folder, which takes an `adb push`, on Android.
pub fn default_packages_dir() -> Option<PathBuf> {
    if let Some(dirs) = device_dirs() {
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

// Android's answer is `folders/android.rs`, and every other platform's `folders/other.rs`.
#[cfg(target_os = "android")]
#[path = "folders/android.rs"]
mod platform;
#[cfg(not(target_os = "android"))]
#[path = "folders/other.rs"]
mod platform;
