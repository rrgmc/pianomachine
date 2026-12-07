//! The app's two storage folders on Android, as SDL reports them; copied from KaraokeMachine's
//! `android_internal_storage` and `android_external_storage`.
//!
//! Both are called before `SDL_Init`, which they do not need: SDL answers them through the
//! Activity's Java side, which is up by `SDL_main`.

use std::ffi::{CStr, c_char};
use std::path::PathBuf;

use crate::ioscfg::Dirs;

/// The two folders, asked of SDL once.
pub(super) fn device_dirs() -> Option<&'static Dirs> {
    static DIRS: std::sync::OnceLock<Option<Dirs>> = std::sync::OnceLock::new();
    DIRS.get_or_init(|| {
        let support = internal_storage()?;
        let documents = external_storage().unwrap_or_else(|| support.clone());
        tracing::info!(
            internal = %support.display(),
            external = %documents.display(),
            "the app's folders"
        );
        Some(Dirs { support, documents })
    })
    .as_ref()
}

/// The app's private folder (`Context.getFilesDir()`): settings, song lists and the bank.
#[expect(
    unsafe_code,
    reason = "calling SDL's C function and reading the string it owns; null is checked first"
)]
fn internal_storage() -> Option<PathBuf> {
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
fn external_storage() -> Option<PathBuf> {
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
