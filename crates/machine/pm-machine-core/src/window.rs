//! The window's place and size remembered between runs: read off the window while it is an
//! ordinary one, and put back only where a display still shows its title bar.

use sdl3::render::WindowCanvas;

use crate::settings::WindowRect;

/// Whether the window fills a device's screen, with no place or size of its own to remember.
pub const WINDOW_IS_FIXED: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// The window's rect right now, or `None` where it is not an ordinary window.
///
/// **Fullscreen, maximized and minimized are all skipped**, because none of them is a rect somebody
/// chose: a maximized window closed and reopened at the size of the screen can no longer be
/// un-maximized to anything, and a minimized one reports a place off the desktop on Windows.
pub fn plain_window_rect(canvas: &WindowCanvas) -> Option<WindowRect> {
    let window = canvas.window();
    let fullscreen = window.fullscreen_state() != sdl3::video::FullscreenType::Off;
    if fullscreen || window.is_maximized() || window.is_minimized() {
        return None;
    }
    let (width, height) = window.size();
    Some(WindowRect {
        position: Some(window.position()),
        width,
        height,
    })
}

/// How much of a saved window's top edge must land on a display for the position to be used.
///
/// The title bar is what a window is dragged by, so a window whose title bar is off every screen
/// cannot be brought back without a keyboard trick most people do not know.
const REACHABLE_STRIP: (u32, u32) = (100, 32);

/// The saved position, if it would put the window's title bar on a display that is still there.
///
/// **A monitor unplugged since the last close is the case this exists for.** The position was
/// real when it was written; opened on a desk with one screen fewer, it is a window nobody can
/// see. Centered is the answer there, and so is a position with no displays to test it against.
pub fn reachable_position(rect: WindowRect, displays: &[sdl3::rect::Rect]) -> Option<(i32, i32)> {
    let (x, y) = rect.position?;
    let strip = sdl3::rect::Rect::new(
        x,
        y,
        rect.width.max(1),
        REACHABLE_STRIP.1.min(rect.height.max(1)),
    );
    let wanted = REACHABLE_STRIP.0.min(strip.width());
    displays
        .iter()
        .any(|display| {
            display
                .intersection(strip)
                .is_some_and(|shared| shared.width() >= wanted)
        })
        .then_some((x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_saved_on_a_missing_monitor_is_centered() {
        use sdl3::rect::Rect;
        let rect = |x, y| WindowRect {
            position: Some((x, y)),
            width: 1000,
            height: 600,
        };
        // Two screens, the left one at a negative x, which is how a desk with the primary on the
        // right reports itself.
        let primary = Rect::new(0, 0, 1920, 1080);
        let left = Rect::new(-1920, 0, 1920, 1080);

        assert_eq!(
            reachable_position(rect(200, 100), &[primary]),
            Some((200, 100))
        );
        assert_eq!(
            reachable_position(rect(-1500, 100), &[primary, left]),
            Some((-1500, 100))
        );
        // The left monitor has gone.
        assert_eq!(reachable_position(rect(-1500, 100), &[primary]), None);
        // A title bar with only a sliver on screen cannot be grabbed.
        assert_eq!(reachable_position(rect(1900, 100), &[primary]), None);
        // Above the top edge, where the bar is off screen and the body is not.
        assert_eq!(reachable_position(rect(200, -200), &[primary]), None);
        // Nothing to test against, and nothing saved.
        assert_eq!(reachable_position(rect(200, 100), &[]), None);
        let centered = WindowRect {
            position: None,
            ..rect(0, 0)
        };
        assert_eq!(reachable_position(centered, &[primary]), None);
    }
}
