//! The folders the apps read and write: the data folder, its `packages` and `soundfonts`, and the
//! folder of loose songs remembered.
//!
//! Every folder answers to an environment variable first, so a trial run or a screenshot reads
//! none of the person's own: `PM_DATA` names another data folder and `PM_PACKAGES` adds package
//! folders. On a device its own two folders ([`device_dirs`]) win over both: on iOS the container's,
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
    #[cfg(target_os = "android")]
    {
        static DIRS: std::sync::OnceLock<Option<Dirs>> = std::sync::OnceLock::new();
        DIRS.get_or_init(|| {
            let support = android::internal_storage()?;
            let documents = android::external_storage().unwrap_or_else(|| support.clone());
            tracing::info!(
                internal = %support.display(),
                external = %documents.display(),
                "the app's folders"
            );
            Some(Dirs { support, documents })
        })
        .as_ref()
    }
    #[cfg(not(target_os = "android"))]
    crate::ioscfg::dirs()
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

/// The app's two storage folders on Android, as SDL reports them; copied from KaraokeMachine's
/// `android_internal_storage` and `android_external_storage`.
///
/// Both are called before `SDL_Init`, which they do not need: SDL answers them through the
/// Activity's Java side, which is up by `SDL_main`.
#[cfg(target_os = "android")]
mod android {
    use std::ffi::{CStr, c_char};
    use std::path::PathBuf;

    /// The app's private folder (`Context.getFilesDir()`): settings, song lists and the bank.
    #[expect(
        unsafe_code,
        reason = "calling SDL's C function and reading the string it owns; null is checked first"
    )]
    pub(super) fn internal_storage() -> Option<PathBuf> {
        // SAFETY: no arguments; SDL owns the returned string for the process, and null means it
        // could not tell, which `path` checks.
        let raw = unsafe { sdl3::sys::system::SDL_GetAndroidInternalStoragePath() };
        let path = path(raw);
        if path.is_none() {
            tracing::error!("SDL could not report the app's private folder");
        }
        path
    }

    /// The app's external files folder (`Context.getExternalFilesDir(null)`,
    /// `/storage/emulated/0/Android/data/<package>/files`): `packages` and `Views`. **It needs no
    /// permission on any Android, is an ordinary path, and anything can write to it** (`adb push`
    /// with no `run-as`, a file manager on Android 10), and it goes with the app. `None` when it
    /// cannot be written, so packages and views go to the private folder rather than nowhere: shared
    /// storage can be unmounted, or mounted read-only.
    #[expect(
        unsafe_code,
        reason = "calling SDL's C functions and reading the string it owns; null is checked first"
    )]
    pub(super) fn external_storage() -> Option<PathBuf> {
        // SAFETY: no arguments and no pointers; a bitmask.
        let state = unsafe { sdl3::sys::system::SDL_GetAndroidExternalStorageState() };
        if state & sdl3::sys::system::SDL_ANDROID_EXTERNAL_STORAGE_WRITE == 0 {
            tracing::info!(
                state,
                "external storage cannot be written; using the private folder"
            );
            return None;
        }
        // SAFETY: as for the internal folder.
        let raw = unsafe { sdl3::sys::system::SDL_GetAndroidExternalStoragePath() };
        path(raw)
    }

    /// The path in a string SDL returned, or `None` when it returned none or one not UTF-8.
    #[expect(
        unsafe_code,
        reason = "reading a NUL-terminated string SDL owns; null is checked first"
    )]
    fn path(raw: *const c_char) -> Option<PathBuf> {
        if raw.is_null() {
            return None;
        }
        // SAFETY: non-null and NUL-terminated, by SDL's contract, and alive for the process.
        let text = unsafe { CStr::from_ptr(raw) };
        match text.to_str() {
            Ok(text) => Some(PathBuf::from(text)),
            Err(error) => {
                tracing::error!(%error, "an Android folder SDL named is not UTF-8");
                None
            }
        }
    }
}
