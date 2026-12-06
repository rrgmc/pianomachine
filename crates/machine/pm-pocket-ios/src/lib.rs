//! PianoMachine Pocket as an iPhone application: `pm-machine-ios`, for Pocket.
//!
//! An entry point and a folders handoff over `pm-pocket`'s own library, with `pm-machine-ios`'s C
//! surface symbol for symbol, so the one `main.m` in `ports/machine/ios/PianoMachine/` starts
//! either app: it creates the container's folders, sets the audio session to playback, calls
//! `pm_machine_configure`, hands down the Bluetooth MIDI pairing and the package picker, and hands
//! `SDL_main` to `SDL_RunApp`. Which app runs is which archive the Xcode target links.

#[cfg(target_os = "ios")]
mod ffi;

/// Whether this build has MIDI in and out.
///
/// Outside the `cfg(target_os = "ios")` gate, so a desktop build still compiles something in this
/// crate, as `pm-machine-ios` keeps it.
#[must_use]
pub const fn has_midi() -> bool {
    cfg!(feature = "midi")
}
