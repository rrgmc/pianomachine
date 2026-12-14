//! The window's place and size remembered between runs: read off the window while it is an
//! ordinary one, and put back only where a display still shows its title bar.

use std::path::Path;

use anyhow::{Context, Result};
use pm_display::icon::Program;
use sdl3::render::WindowCanvas;

use crate::form::{Form, Insets};
use crate::settings::WindowRect;

/// Whether the window fills a device's screen, with no place or size of its own to remember.
pub const WINDOW_IS_FIXED: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// The orientations a phone turns to (SDL's `SDL_ORIENTATIONS`): all but upside down, which a
/// phone with Face ID does not turn to. The compact layout is laid out for either way up.
pub const PHONE_ORIENTATIONS: &str = "Portrait LandscapeLeft LandscapeRight";

/// The orientations a tablet turns to: landscape only, as the full layout is laid out for a wide
/// window.
pub const TABLET_ORIENTATIONS: &str = "LandscapeLeft LandscapeRight";

/// The shorter side of a screen, in points, from which it is a tablet's: Android's own line
/// (`sw600dp`), where a 7-inch tablet falls, and under every iPad's 744.
pub const TABLET_LEAST_PT: f32 = 600.0;

/// The orientations a device whose screen is `width` × `height` pixels at `scale` pixels a point
/// turns to: a phone's, or a tablet's from [`TABLET_LEAST_PT`] up.
#[must_use]
pub fn orientations_for(width: u32, height: u32, scale: f32) -> &'static str {
    let least = width.min(height) as f32 / scale.max(1.0);
    if least < TABLET_LEAST_PT {
        PHONE_ORIENTATIONS
    } else {
        TABLET_ORIENTATIONS
    }
}

/// The orientations this device turns to, from its main screen: SDL gives Android's in pixels with
/// the density as the content scale, and iOS's in points with a scale of 1. A tablet's when the
/// screen cannot be read, as the full layout needs the room.
fn device_orientations(video: &sdl3::VideoSubsystem) -> &'static str {
    let Ok(display) = video.get_primary_display() else {
        return TABLET_ORIENTATIONS;
    };
    match display.get_bounds() {
        Ok(bounds) => {
            let scale = display.get_content_scale().unwrap_or(1.0);
            let chosen = orientations_for(bounds.width(), bounds.height(), scale);
            tracing::info!(?bounds, scale, chosen, "the device's orientations");
            chosen
        }
        Err(_) => TABLET_ORIENTATIONS,
    }
}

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

/// SDL started and the window open: what [`start`] gives an app.
pub struct Started {
    /// SDL itself, kept for as long as the window.
    pub sdl: sdl3::Sdl,
    /// Its video, for the screen saver and text input.
    pub video: sdl3::VideoSubsystem,
    /// The window, to draw in.
    pub canvas: WindowCanvas,
    /// Its events.
    pub events: sdl3::EventPump,
    /// The display's pixels per point, at least 1.
    pub scale: f32,
    /// The rect the window opened at: kept up to date by the app as it is moved and resized, and
    /// remembered at close.
    pub windowed: WindowRect,
}

/// Starts SDL and opens the app's window, titled `title` with `program`'s icon: at the rect
/// `saved` (its position kept only where a display still shows its title bar), or at the size
/// `form` chose, resizable, at the display's pixel density. On a device it fills the screen,
/// turning as a phone or as a tablet does ([`orientations_for`]).
pub fn start(title: &str, program: Program, saved: WindowRect, form: &Form) -> Result<Started> {
    // The click that brings the window to the front also acts. SDL drops it by default on every
    // desktop (Windows, macOS, X11 and Wayland), so a button clicked while another window was in
    // front did nothing the first time.
    sdl3::hint::set("SDL_MOUSE_FOCUS_CLICKTHROUGH", "1");
    // The app makes a finger's mouse itself (`touch::Fingers`): SDL's makes the first finger down
    // the mouse, a noisy screen's phantom finger included.
    sdl3::hint::set("SDL_TOUCH_MOUSE_EVENTS", "0");
    let sdl = sdl3::init().context("starting SDL")?;
    let video = sdl.video().context("starting SDL video")?;
    sdl3::hint::set("SDL_RENDER_VSYNC", "1");
    // Once, before anything asks: whether this is a television, or `--tv` made it one.
    let tv = crate::tv::settle(form.tv);
    // SDL chooses the orientations itself when it makes the window, over the `Info.plist`'s list
    // (and on Android over the manifest's). A television never turns, so it is a tablet's.
    if WINDOW_IS_FIXED {
        let orientations = if tv {
            TABLET_ORIENTATIONS
        } else {
            device_orientations(&video)
        };
        sdl3::hint::set("SDL_ORIENTATIONS", orientations);
    }
    // OpenGL ES on iOS, not Metal. SDL's Metal renderer makes a new buffer each time a frame goes
    // from shapes to text or back, and the screen does that hundreds of times a frame (a note and
    // its name, a key and its name). On an iPad's A10 that dropped about two frames a second, and
    // the notes jumped; with OpenGL ES it holds sixty (2026-12-02). An environment variable of
    // the same name still overrides it.
    if cfg!(target_os = "ios") {
        sdl3::hint::set("SDL_RENDER_DRIVER", "opengles2");
        // Auto-hide the home indicator rather than deferring system edge gestures: SDL defaults
        // borderless windows to `UIRectEdgeAll` (requiring two swipes for the app switcher or
        // Control Center, with the first swipe scrolling the app). `"1"` sets
        // `prefersHomeIndicatorAutoHidden = YES` and `preferredScreenEdgesDeferringSystemGestures
        // = UIRectEdgeNone`, while keeping the status bar hidden.
        sdl3::hint::set("SDL_IOS_HIDE_HOME_INDICATOR", "1");
    }
    // The size chosen for the run, where it was left otherwise.
    let saved = match form.size {
        Some((width, height)) => WindowRect {
            width,
            height,
            ..saved
        },
        None => saved,
    };
    // The rect the window opens at: the saved one, its position tested against the displays
    // connected now.
    let windowed = {
        let displays: Vec<sdl3::rect::Rect> = video
            .displays()
            .map(|all| all.iter().filter_map(|d| d.get_bounds().ok()).collect())
            .unwrap_or_default();
        let position = reachable_position(saved, &displays);
        if saved.position.is_some() && position.is_none() {
            tracing::info!(
                rect = ?saved,
                "the saved window position is on no connected display; centering it"
            );
        }
        WindowRect { position, ..saved }
    };
    let mut builder = video.window(title, windowed.width.max(320), windowed.height.max(240));
    builder.resizable().high_pixel_density();
    match windowed.position {
        Some((x, y)) if !WINDOW_IS_FIXED => builder.position(x, y),
        _ => builder.position_centered(),
    };
    // On a device the window fills the screen anyway; borderless also hides the status bar, which
    // SDL's UIKit view controller shows over a window with a border, on top of the title.
    if WINDOW_IS_FIXED {
        builder.borderless();
    }
    let mut window = builder.build().context("opening the window")?;
    pm_display::set_program_window_icon(&mut window, program);
    let scale = window.display_scale().max(1.0);
    let canvas = window.into_canvas();
    // Which renderer SDL chose, for comparing them on a device (`SDL_RENDER_DRIVER` overrides).
    tracing::info!(renderer = %canvas.renderer_name, "the window's renderer");
    let events = sdl.event_pump().context("SDL events")?;
    Ok(Started {
        sdl,
        video,
        canvas,
        events,
        scale,
        windowed,
    })
}

/// The room `window` keeps clear at each edge, in points: `faked` when a run gave one (`--phone`,
/// `--safe-area`), else what the system says, a phone's notch or Dynamic Island and its home
/// indicator (`SDL_GetWindowSafeArea`); nothing on a computer.
#[must_use]
pub fn safe_area(window: &sdl3::video::Window, faked: Option<Insets>) -> Insets {
    if let Some(faked) = faked {
        return faked;
    }
    let Some(rect) = system_safe_area(window) else {
        return Insets::default();
    };
    let (w, h) = window.size();
    let (x, y) = (rect.x.max(0) as f32, rect.y.max(0) as f32);
    Insets {
        left: x,
        top: y,
        right: (w as f32 - x - rect.w.max(0) as f32).max(0.0),
        bottom: (h as f32 - y - rect.h.max(0) as f32).max(0.0),
    }
}

/// [`safe_area`] in the pixels `canvas` draws in, which the screens lay out in. Scaled by the
/// canvas's pixels a window point rather than by the display's scale: the two agree on a Mac and an
/// iPhone, but on Android a window point is a pixel while the display's scale is the screen's
/// density, and the system's safe area is in window points.
#[must_use]
pub fn safe_area_pixels(canvas: &WindowCanvas, faked: Option<Insets>) -> Insets {
    let window = canvas.window();
    let points_w = window.size().0.max(1);
    let px = canvas
        .output_size()
        .map_or(1.0, |(w, _)| w as f32 / points_w as f32);
    safe_area(window, faked).scaled(px)
}

/// Draws with `draw` in `room` of `canvas`, in whole pixels ([`Insets::room`]): SDL's viewport
/// moves what is drawn there and clips it, so a screen drawn from its own top left needs no other
/// change. A clear still fills the whole window, so the edges outside the room are the
/// background's.
pub fn draw_in<R>(
    canvas: &mut WindowCanvas,
    room: sdl3::render::FRect,
    draw: impl FnOnce(&mut WindowCanvas) -> R,
) -> R {
    canvas.set_viewport(sdl3::rect::Rect::new(
        room.x as i32,
        room.y as i32,
        room.w.max(1.0) as u32,
        room.h.max(1.0) as u32,
    ));
    let drawn = draw(canvas);
    canvas.set_viewport(None);
    drawn
}

/// The part of `window` the system leaves clear of its notch and its bars, in points.
#[expect(
    unsafe_code,
    reason = "SDL_GetWindowSafeArea has no safe wrapper in sdl3 0.18.4; it only writes the rect \
              it is given"
)]
fn system_safe_area(window: &sdl3::video::Window) -> Option<sdl3::sys::rect::SDL_Rect> {
    let mut rect = sdl3::sys::rect::SDL_Rect {
        x: 0,
        y: 0,
        w: 0,
        h: 0,
    };
    // SAFETY: the window is alive for the call, and SDL writes only into `rect`.
    let read = unsafe { sdl3::sys::video::SDL_GetWindowSafeArea(window.raw(), &raw mut rect) };
    (read && rect.w > 0 && rect.h > 0).then_some(rect)
}

/// Writes the frame drawn in `canvas` to `out`: a PNG for a name ending in `.png`, else a BMP.
/// The PNG comes out the same bytes for the same picture, so a screenshot drawn again with no
/// change leaves git clean.
pub fn save_frame(canvas: &mut WindowCanvas, out: &Path) -> Result<()> {
    let surface = canvas.read_pixels(None).context("reading the frame")?;
    let png = out
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("png"));
    if png {
        // `RGBA32` is R, G, B, A in memory whatever the machine's endianness, as the PNG wants.
        let rgba = sdl3::pixels::PixelFormat::try_from(sdl3::sys::pixels::SDL_PIXELFORMAT_RGBA32)
            .context("no RGBA pixel format")?;
        let frame = surface
            .convert_format(rgba)
            .context("converting the frame to RGBA")?;
        let (width, height) = frame.size();
        let row = width as usize * 4;
        let pitch = frame.pitch() as usize;
        let pixels = frame.with_lock(|bytes| {
            bytes
                .chunks(pitch)
                .take(height as usize)
                .flat_map(|line| &line[..row])
                .copied()
                .collect::<Vec<u8>>()
        });
        std::fs::write(out, pm_display::png::encode(width, height, &pixels))
    } else {
        surface.save_bmp(out).map_err(std::io::Error::other)
    }
    .with_context(|| format!("writing {}", out.display()))?;
    tracing::info!(file = %out.display(), "screenshot written");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_phone_turns_every_way_but_upside_down_and_a_tablet_stays_landscape() {
        // An Android phone at 480 dpi (a scale of 3), either way up: 360 × 780 points.
        assert_eq!(orientations_for(1080, 2340, 3.0), PHONE_ORIENTATIONS);
        assert_eq!(orientations_for(2340, 1080, 3.0), PHONE_ORIENTATIONS);
        // An iPhone, in points at a scale of 1.
        assert_eq!(orientations_for(393, 852, 1.0), PHONE_ORIENTATIONS);
        // A 7-inch Android tablet (600 × 960 points at 2) and the smallest iPad mini (744 points).
        assert_eq!(orientations_for(1200, 1920, 2.0), TABLET_ORIENTATIONS);
        assert_eq!(orientations_for(1133, 744, 1.0), TABLET_ORIENTATIONS);
        // A scale under 1, which SDL never gives, reads as 1.
        assert_eq!(orientations_for(400, 800, 0.0), PHONE_ORIENTATIONS);
    }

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
