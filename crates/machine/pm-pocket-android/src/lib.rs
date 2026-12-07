//! PianoMachine Pocket as an Android application: `pm-machine-android`, for Pocket.
//!
//! A `cdylib` over `pm-pocket`'s own library, with `pm-machine-android`'s exports symbol for
//! symbol, so one shell starts either app: the `pocket` flavor's `MainActivity` loads
//! `libSDL3.so`, `libSDL3_ttf.so` and this library, the loader calls `JNI_OnLoad`, and SDL calls
//! `SDL_main`. Which app runs is which library the flavor stages.

#[cfg(target_os = "android")]
mod ffi;

/// Whether this build has MIDI in and out.
///
/// Outside the `cfg(target_os = "android")` gate, so a desktop build still compiles something in
/// this crate, as `pm-machine-android` keeps it.
#[must_use]
pub const fn has_midi() -> bool {
    cfg!(feature = "midi")
}
