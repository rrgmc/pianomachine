//! A finger on the screen: a tap, or a drag that scrolls.
//!
//! SDL turns a touch into mouse events, so a tap is a left click already. A drag is not a wheel,
//! though, and a list under a finger would take the touch as a click on the row it started on. So
//! a touch press over something that scrolls waits ([`Press`]): moved past [`SLOP_POINTS`] it scrolls
//! that thing a line for every line the finger moves (a panel's line is a pixel, so it follows the
//! finger), and lifted before that it is the click it would have been. A mouse press is a click at once, as before. A drag let go while the finger
//! still moves flings ([`Fling`]): what it scrolled keeps scrolling, slowing to a stop. For every
//! mobile platform.
//!
//! A finger leaves no pointer behind ([`Hover`]): SDL keeps the mouse where the finger lifted, so
//! the button last tapped would stay lit as if a mouse rested on it, and a lit toggle would no
//! longer say whether it is on. A mouse, an iPad's included, still lights what it rests on.

use std::time::{Duration, Instant};

use crate::form::Insets;

/// How far a finger moves, in points, before a press becomes a drag: Apple's and Android's own
/// thresholds are near ten.
pub const SLOP_POINTS: f32 = 10.0;

/// How close to the top or bottom of a mobile screen, in points, a touch may be a system edge
/// gesture (the app switcher, Control Center, Android's hidden bars): it still taps, but a finger
/// that moves from there scrolls nothing and clicks nothing, leaving the swipe to the system.
/// Covers devices whose safe area is zero at that edge (an iPad's top, Android in immersive mode).
pub const SYSTEM_EDGE_POINTS: f32 = 16.0;

/// Whether a finger landing at `y` pixels on a screen `height` pixels tall sits in the top or
/// bottom system edge zone: outside `safe`'s top/bottom insets, or within [`SYSTEM_EDGE_POINTS`]
/// (at `point` pixels per point) of either edge.
#[must_use]
pub fn in_system_edge(y: f32, height: f32, safe: Insets, point: f32) -> bool {
    if height <= 0.0 {
        return false;
    }
    let edge = SYSTEM_EDGE_POINTS * point.max(1.0);
    let top = safe.top.max(edge);
    let bottom = safe.bottom.max(edge);
    y < top || y > height - bottom
}

/// The slowest a finger can be let go, in points a second, and still fling.
const FLING_FROM: f32 = 250.0;
/// Below this speed, in points a second, a fling stops.
const FLING_UNTIL: f32 = 20.0;
/// How much of its speed a fling keeps after a second.
const FLING_KEEPS: f32 = 0.135;
/// A finger held down this long without dragging is a long press: a touch screen's right-click.
pub const LONG_PRESS: Duration = Duration::from_millis(500);
/// A finger held still this long before it lifts does not fling.
const STILL: Duration = Duration::from_millis(80);

/// A touch press that may become a drag.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Press {
    /// Where the finger came down, in pixels: where the click goes if it is one.
    pub start: (f32, f32),
    /// Whether it moved far enough to be a drag; then lifting it clicks nothing.
    pub dragged: bool,
    /// Whether it was held long enough to be a long press that acted; then lifting it clicks
    /// nothing either.
    pub held: bool,
    /// When the finger came down.
    down_at: Instant,
    /// Where the finger was last, in pixels from the top.
    last_y: f32,
    /// How far it moved past the last whole line scrolled, in pixels.
    carry: f32,
    /// When it last moved.
    last_at: Instant,
    /// How fast it moves, in pixels a second, down when positive.
    velocity: f32,
}

impl Press {
    /// A finger down at `start`, in pixels, at `at`.
    pub fn new(start: (f32, f32), at: Instant) -> Self {
        Self {
            start,
            dragged: false,
            held: false,
            down_at: at,
            last_y: start.1,
            carry: 0.0,
            last_at: at,
            velocity: 0.0,
        }
    }

    /// Whether, at `at`, the finger has been down [`LONG_PRESS`] without dragging, and no long press
    /// has acted yet.
    pub fn long(&self, at: Instant) -> bool {
        !self.dragged && !self.held && at.saturating_duration_since(self.down_at) >= LONG_PRESS
    }

    /// Mouse `which` moved to `y` at `at`: how many whole lines of `line` pixels to scroll,
    /// positive when it moved down, as a wheel turned up is. `slop` is [`SLOP_POINTS`] in pixels.
    ///
    /// Only the finger's own mouse ([`TOUCH_MOUSE`]) moves the press. Another pointer moving
    /// while the finger is down (a mouse resting on the window, a trackpad's or a pencil's hover)
    /// is somewhere else, and taken for the finger it would make the tap a drag that clicks nothing.
    pub fn moved(&mut self, which: u32, y: f32, at: Instant, line: f32, slop: f32) -> isize {
        if which != TOUCH_MOUSE {
            return 0;
        }
        if !self.dragged {
            if (y - self.start.1).abs() < slop {
                return 0;
            }
            self.dragged = true;
        }
        let seconds = at.duration_since(self.last_at).as_secs_f32();
        if seconds > 0.0 {
            let now = (y - self.last_y) / seconds;
            // Smoothed, so one uneven event does not decide the fling.
            self.velocity = if at.duration_since(self.last_at) > STILL {
                now
            } else {
                0.6 * now + 0.4 * self.velocity
            };
            self.last_at = at;
        }
        self.carry += y - self.last_y;
        self.last_y = y;
        let lines = (self.carry / line.max(1.0)).trunc();
        self.carry -= lines * line.max(1.0);
        lines as isize
    }

    /// The finger lifted at `at`: the fling it leaves, if it was dragging and still moving fast
    /// enough. `line` is the pixels of a line, `point` the pixels of a point.
    pub fn fling(&self, at: Instant, line: f32, point: f32) -> Option<Fling> {
        let moving = at.duration_since(self.last_at) < STILL;
        (self.dragged && moving && self.velocity.abs() >= FLING_FROM * point).then_some(Fling {
            velocity: self.velocity,
            carry: self.carry,
            line: line.max(1.0),
            stop: FLING_UNTIL * point,
            last: at,
        })
    }
}

/// The `which` SDL gives a mouse event it made from a touch (`SDL_TOUCH_MOUSEID`).
pub const TOUCH_MOUSE: u32 = u32::MAX;

/// Whether a finger's cancel waits in SDL's queue. SDL reports a touch the system took away (an
/// edge swipe, a system gesture) as the finger's mouse let go, then the cancel: read at that let
/// go, a press is no tap when this says one follows.
#[must_use]
#[expect(
    unsafe_code,
    reason = "a look at SDL's event queue, which changes nothing"
)]
pub fn cancel_waiting() -> bool {
    use sdl3::sys::events::{SDL_EVENT_FINGER_CANCELED, SDL_HasEvent};
    // SAFETY: called from the thread reading SDL's events, with SDL running.
    unsafe { SDL_HasEvent(SDL_EVENT_FINGER_CANCELED.0) }
}

/// Where the pointer is, in pixels, to light the button under it: where the mouse last moved,
/// and where a finger is while it is down. A finger lifted takes it away, as a mouse leaving the
/// window does, so nothing stays lit after a tap but what is on.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Hover(Option<(f32, f32)>);

impl Hover {
    /// Where the pointer is, if anywhere.
    pub fn at(self) -> Option<(f32, f32)> {
        self.0
    }

    /// The mouse, or a finger down, moved to `at`.
    pub fn moved(&mut self, at: (f32, f32)) {
        self.0 = Some(at);
    }

    /// The button of mouse `which` was let go: a finger lifted ([`TOUCH_MOUSE`]) leaves nothing
    /// lit, while a mouse stays where it is.
    pub fn lifted(&mut self, which: u32) {
        if which == TOUCH_MOUSE {
            self.0 = None;
        }
    }

    /// The pointer left the window.
    pub fn left(&mut self) {
        self.0 = None;
    }
}

/// What keeps scrolling after a finger flung it, slowing down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fling {
    /// Pixels a second, down when positive.
    velocity: f32,
    /// Pixels moved past the last whole line.
    carry: f32,
    /// The pixels of a line.
    line: f32,
    /// The speed it stops below.
    stop: f32,
    /// When it last moved.
    last: Instant,
}

impl Fling {
    /// The fling at `at`: how many whole lines to scroll since it last moved, as [`Press::moved`]
    /// gives them, or `None` once it has stopped.
    pub fn step(&mut self, at: Instant) -> Option<isize> {
        let seconds = at.duration_since(self.last).as_secs_f32();
        self.last = at;
        let keeps = FLING_KEEPS.powf(seconds);
        // How far it goes while slowing from v to v·keeps: the integral of v·k^t.
        let distance = if keeps < 1.0 {
            self.velocity * (keeps - 1.0) / FLING_KEEPS.ln()
        } else {
            0.0
        };
        self.velocity *= keeps;
        if self.velocity.abs() < self.stop {
            return None;
        }
        self.carry += distance;
        let lines = (self.carry / self.line).trunc();
        self.carry -= lines * self.line;
        Some(lines as isize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(ms: u64) -> Instant {
        // A fixed start, so the tests do not depend on the clock.
        static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
        *START.get_or_init(Instant::now) + Duration::from_millis(ms)
    }

    #[test]
    fn a_finger_held_still_is_a_long_press_once() {
        let mut press = Press::new((10.0, 10.0), t(0));
        assert!(!press.long(t(400)), "not yet");
        assert!(press.long(t(500)));
        press.held = true;
        assert!(!press.long(t(900)), "it acts once");
        let mut dragged = Press::new((10.0, 10.0), t(0));
        dragged.moved(TOUCH_MOUSE, 60.0, t(100), 20.0, 10.0);
        assert!(!dragged.long(t(900)), "a drag is no long press");
    }

    #[test]
    fn a_small_movement_is_still_a_tap() {
        let mut press = Press::new((100.0, 200.0), t(0));
        assert_eq!(press.moved(TOUCH_MOUSE, 205.0, t(10), 40.0, 20.0), 0);
        assert_eq!(press.moved(TOUCH_MOUSE, 195.0, t(20), 40.0, 20.0), 0);
        assert!(!press.dragged);
    }

    #[test]
    fn a_drag_scrolls_a_line_for_each_line_moved() {
        let mut press = Press::new((100.0, 200.0), t(0));
        // Past the slop, the movement counts from where the finger came down.
        assert_eq!(press.moved(TOUCH_MOUSE, 230.0, t(30), 40.0, 20.0), 0);
        assert!(press.dragged);
        assert_eq!(press.moved(TOUCH_MOUSE, 245.0, t(40), 40.0, 20.0), 1);
        assert_eq!(press.moved(TOUCH_MOUSE, 330.0, t(50), 40.0, 20.0), 2);
        // Up is the other way, and what was left over carries.
        assert_eq!(press.moved(TOUCH_MOUSE, 240.0, t(60), 40.0, 20.0), -2);
    }

    #[test]
    fn a_quick_drag_let_go_flings_and_slows_to_a_stop() {
        let mut press = Press::new((100.0, 200.0), t(0));
        for i in 1..=10 {
            press.moved(TOUCH_MOUSE, 200.0 + 30.0 * i as f32, t(i * 16), 40.0, 20.0);
        }
        let mut fling = press.fling(t(170), 40.0, 1.0).expect("a fling");
        let mut lines = 0;
        let mut steps = 0;
        let mut ms = 170;
        while let Some(n) = fling.step(t(ms)) {
            assert!(n >= 0, "it keeps going down");
            lines += n;
            steps += 1;
            ms += 16;
            assert!(steps < 1000, "it stops");
        }
        assert!(lines > 10, "{lines} lines");
    }

    #[test]
    fn a_slow_drag_or_one_held_still_does_not_fling() {
        let mut press = Press::new((100.0, 200.0), t(0));
        for i in 1..=10 {
            press.moved(
                TOUCH_MOUSE,
                200.0 + 2.0 * i as f32 + 20.0,
                t(i * 100),
                40.0,
                20.0,
            );
        }
        assert_eq!(press.fling(t(1010), 40.0, 1.0), None, "too slow");
        let mut press = Press::new((100.0, 200.0), t(0));
        press.moved(TOUCH_MOUSE, 300.0, t(16), 40.0, 20.0);
        press.moved(TOUCH_MOUSE, 400.0, t(32), 40.0, 20.0);
        assert_eq!(press.fling(t(500), 40.0, 1.0), None, "held still first");
        assert_eq!(
            Press::new((0.0, 0.0), t(0)).fling(t(1), 40.0, 1.0),
            None,
            "a tap"
        );
    }

    #[test]
    fn a_finger_lifted_leaves_nothing_lit_and_a_mouse_stays() {
        let mut hover = Hover::default();
        assert_eq!(hover.at(), None);
        // A tap: the finger lights the button while it is down, and nothing once it lifts.
        hover.moved((10.0, 20.0));
        assert_eq!(hover.at(), Some((10.0, 20.0)), "lit while pressed");
        hover.lifted(TOUCH_MOUSE);
        assert_eq!(hover.at(), None, "nothing lit after the tap");
        // A mouse click leaves the button under the mouse lit.
        hover.moved((30.0, 40.0));
        hover.lifted(0);
        assert_eq!(hover.at(), Some((30.0, 40.0)));
        hover.lifted(1);
        assert_eq!(hover.at(), Some((30.0, 40.0)), "any real mouse");
        hover.left();
        assert_eq!(hover.at(), None);
    }

    #[test]
    fn another_pointer_moving_while_a_finger_is_down_leaves_the_tap_a_tap() {
        // A finger down on a button at the top, while a mouse rests lower on the window: SDL
        // reports the mouse's place too (the event order Windows gave, with `which` 0).
        let mut press = Press::new((954.0, 30.0), t(0));
        assert_eq!(press.moved(0, 225.0, t(1), 40.0, 10.0), 0);
        assert_eq!(press.moved(TOUCH_MOUSE, 30.0, t(30), 40.0, 10.0), 0);
        assert!(!press.dragged, "the tap still clicks when the finger lifts");
        // Nor does a pencil's hover (SDL_PEN_MOUSEID) move it.
        assert_eq!(press.moved(u32::MAX - 1, 600.0, t(40), 40.0, 10.0), 0);
        assert!(!press.dragged);
        // The finger itself still drags.
        press.moved(TOUCH_MOUSE, 80.0, t(50), 40.0, 10.0);
        assert!(press.dragged);
    }

    #[test]
    fn system_edge_covers_safe_area_insets_and_a_bezel_strip() {
        // Android immersive or older tablet: zero safe area, guarded by SYSTEM_EDGE_POINTS.
        let none = Insets::default();
        assert!(in_system_edge(0.0, 1000.0, none, 2.0));
        assert!(in_system_edge(31.0, 1000.0, none, 2.0));
        assert!(!in_system_edge(32.0, 1000.0, none, 2.0));
        assert!(!in_system_edge(968.0, 1000.0, none, 2.0));
        assert!(in_system_edge(969.0, 1000.0, none, 2.0));
        // iPhone portrait: notch and home indicator safe areas are larger than SYSTEM_EDGE_POINTS.
        let phone = Insets {
            left: 0.0,
            top: 177.0,
            right: 0.0,
            bottom: 102.0,
        };
        assert!(in_system_edge(176.0, 2556.0, phone, 3.0));
        assert!(!in_system_edge(177.0, 2556.0, phone, 3.0));
        assert!(!in_system_edge(2454.0, 2556.0, phone, 3.0));
        assert!(in_system_edge(2455.0, 2556.0, phone, 3.0));
        assert!(!in_system_edge(0.0, 0.0, none, 1.0));
    }
}
