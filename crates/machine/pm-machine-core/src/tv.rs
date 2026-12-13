//! Whether the app runs on a television: read once, when the window opens, and asked of
//! [`is_tv`] from then on.
//!
//! **SDL's `SDL_IsTV` is the test**, the only one that works there ([the
//! decision](../../../docs/decisions/foundations.md#google-tv-is-a-device-the-same-app-played-with-its-remote)):
//! on Android it asks the system for a leanback (television) device; nothing here counts touch
//! devices, since KaraokeMachine found a Google TV Streamer reports two it does not have. Off
//! Android SDL answers false. **`--tv` makes a desktop run a television** ([`crate::form`]), to try
//! what a television does with a keyboard's arrows, Enter and Esc standing in for the remote.
//!
//! What a television changes: Esc (the remote's BACK) never ends the app ([`esc_quits`]), its
//! window turns as a tablet's, and its keys are logged as they arrive, so a remote's are known.
//! The layout, the remote's keys on the song screen and the API's listening ask it later (the
//! plan, `docs/plans/tv.md`).

use std::sync::atomic::{AtomicBool, Ordering};

/// The answer, once settled; false until then.
static TV: AtomicBool = AtomicBool::new(false);

/// Whether the app runs on a television, or a run was made one with `--tv`. False before the
/// window opens ([`crate::window::start`], which settles it).
#[must_use]
pub fn is_tv() -> bool {
    TV.load(Ordering::Relaxed)
}

/// Settles [`is_tv`]: `forced` (a run's `--tv`), or SDL's answer. Called once, by
/// [`crate::window::start`], after SDL's video has started; returns the answer.
pub(crate) fn settle(forced: bool) -> bool {
    let sdl = sdl_is_tv();
    let tv = forced || sdl;
    TV.store(tv, Ordering::Relaxed);
    tracing::info!(tv, sdl, forced, "whether this is a television");
    tv
}

/// Whether Esc, with nothing left to close on the song list, ends the app: on a computer, but
/// never on a tablet, a phone or a television, where it is BACK and moves the app behind the
/// others instead ([`crate::phone::to_back`]; [the
/// decision](../../../docs/decisions/interface.md#esc-never-ends-the-app-on-a-tablet-or-a-phone)).
#[must_use]
pub fn esc_quits(on_device: bool, tv: bool) -> bool {
    !on_device && !tv
}

#[expect(
    unsafe_code,
    reason = "SDL_IsTV has no safe wrapper in sdl3 0.23; it takes nothing and returns a bool"
)]
fn sdl_is_tv() -> bool {
    // SAFETY: no arguments and no pointers; SDL answers it at any time after its video started.
    unsafe { sdl3::sys::system::SDL_IsTV() }
}

#[cfg(test)]
mod tests {
    use super::esc_quits;

    #[test]
    fn esc_ends_the_app_only_on_a_computer_that_is_not_a_television() {
        assert!(esc_quits(false, false));
        assert!(!esc_quits(false, true));
        assert!(!esc_quits(true, false));
        assert!(!esc_quits(true, true));
    }
}
