//! The app as an Android application: `pm-machine-ios`, for Android, shaped like KaraokeMachine's
//! `km-remote-android`.
//!
//! A `cdylib` over `pianomachine`'s own library. The shell's `MainActivity` (SDL's `SDLActivity`)
//! loads `libSDL3.so`, `libSDL3_ttf.so` and this library in that order; the loader calls
//! `JNI_OnLoad` here, and SDL calls `SDL_main` on its own thread once the window can be made.
//!
//! **No folders are handed down**, unlike iOS's `pm_machine_configure`: Android's are asked of SDL
//! (`SDL_GetAndroidInternalStoragePath`, `SDL_GetAndroidExternalStoragePath`), so the shell passes
//! nothing and this library exports only the two functions Android and SDL look for.

#[cfg(target_os = "android")]
mod ffi;

/// Whether this build has MIDI in and out.
///
/// Outside the `cfg(target_os = "android")` gate, so a desktop build still compiles something in
/// this crate, as `pm-machine-ios` keeps it.
#[must_use]
pub const fn has_midi() -> bool {
    cfg!(feature = "midi")
}
