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
//! window turns as a tablet's, its keys are logged as they arrive, so a remote's are known, and it
//! is drawn at its own scale ([`scale`]): the tablet's layout, larger. The remote's keys on the
//! song screen and the song list are the app's (`pianomachine`'s `remote` module), and the API
//! listens on the home network ([the
//! decision](../../../docs/decisions/interface.md#on-a-television-the-remote-plays-the-song-and-reaches-practice-and-the-views)).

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

/// The window a television is drawn as, in points: the desktop's default window, so text and
/// targets read from across a room ([the
/// decision](../../../docs/decisions/interface.md#a-television-shows-the-tablets-layout-larger-and-asks-for-its-game-mode)).
pub const POINTS: (f32, f32) = (1280.0, 720.0);

/// The pixels a point on a television whose window is `pixels` wide and tall: as many as make the
/// window [`POINTS`], whatever the system's density says (a Google TV Streamer's 320 dpi would
/// make it 960 × 540), and never under one. A 4K window is drawn at the same size as a 1080p one.
#[must_use]
pub fn scale(pixels: (u32, u32)) -> f32 {
    let (w, h) = (pixels.0 as f32, pixels.1 as f32);
    // The shorter way across decides, so a window of another shape still fits the whole layout.
    (w / POINTS.0).min(h / POINTS.1).max(1.0)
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
    use super::{esc_quits, scale};

    #[test]
    fn esc_ends_the_app_only_on_a_computer_that_is_not_a_television() {
        assert!(esc_quits(false, false));
        assert!(!esc_quits(false, true));
        assert!(!esc_quits(true, false));
        assert!(!esc_quits(true, true));
    }

    #[test]
    fn a_television_is_drawn_as_a_window_of_1280_by_720_points() {
        // A Google TV Streamer's 1080p window, and a 4K one, drawn at the same size.
        assert!((scale((1920, 1080)) - 1.5).abs() < 1e-6);
        assert!((scale((3840, 2160)) - 3.0).abs() < 1e-6);
        // A desktop run as a television (`--tv`) in a window of the desktop's default size.
        assert!((scale((1280, 720)) - 1.0).abs() < 1e-6);
        // A window of another shape: the shorter way decides; never under one.
        assert!((scale((2560, 1080)) - 1.5).abs() < 1e-6);
        assert!((scale((640, 360)) - 1.0).abs() < 1e-6);
    }
}
