//! The app as an iOS application: KaraokeMachine's `km-machine-ios`, for PianoMachine.
//!
//! An entry point and a folders handoff over `pianomachine`'s own library. `main.m`, in
//! `ports/machine/ios/PianoMachine/`, does four things in order:
//!
//! 1. Creates `Library/Application Support/PianoMachine` and `Documents/packages`.
//! 2. Sets the `AVAudioSession` to playback, which cpal's CoreAudio backend does not do; without it
//!    the ringer switch silences the app.
//! 3. Calls `pm_machine_configure` with the two folders ([`pm_machine_core::ioscfg`]).
//! 4. Hands `SDL_main` to `SDL_RunApp`, which does not return.
//!
//! **Objective-C, not Swift**: SDL owns `UIApplicationMain` here, through `SDL_RunApp`, so a Swift
//! `@main` beside it would be a second application in one process.

#[cfg(target_os = "ios")]
mod ffi;

/// Whether this build has MIDI in and out.
///
/// Outside the `cfg(target_os = "ios")` gate, so a desktop build still compiles something in this
/// crate, as `km-machine-ios` keeps `has_video`.
#[must_use]
pub const fn has_midi() -> bool {
    cfg!(feature = "midi")
}
