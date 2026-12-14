//! A finger on the screen: a tap, or a drag that scrolls.
//!
//! The app turns a finger into mouse events itself, as SDL would ([`Fingers`]), so a tap is a left
//! click already, and a phantom finger beside it is nothing. A drag is not a wheel,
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

/// How long a finger stays down before it counts. A noisy screen (a tablet charging, on a cable)
/// reports phantom fingers beside the real one for 8 to 25 ms; a real tap lasts 70 ms or more.
pub const FINGER_SETTLES: Duration = Duration::from_millis(40);

/// What the fingers on the screen do to the app's one touch press, in the order to apply them:
/// SDL's touch mouse, made by [`Fingers`] instead of by SDL.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Touch {
    /// The press's finger came down at this point.
    Down((f32, f32)),
    /// It moved to this point.
    Moved((f32, f32)),
    /// It lifted at this point.
    Up((f32, f32)),
    /// The system took it away: no tap, and no fling.
    Cancel,
}

/// A finger down, by its id.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Finger {
    id: u64,
    /// Where it came down.
    start: (f32, f32),
    /// Where it is now.
    at: (f32, f32),
    /// When it came down.
    since: Instant,
    /// Whether another finger was down at any time while it was.
    crowded: bool,
}

/// The fingers on the screen, turned into one touch press (what SDL's touch mouse does, which
/// the app turns off): the press follows one finger, the lead, and every other finger is ignored.
///
/// SDL's own makes the first finger down the mouse, even a phantom: a noisy screen reports short
/// fingers beside the real one, at the same height and sometimes the same instant, so a tap
/// landed where the phantom was, and a phantom's cancel dropped the real finger's press. Here a
/// finger leads the press only once it has stayed [`FINGER_SETTLES`]; one that lifts before that
/// while another finger is (or was) down is noise, and the next finger down takes its place. A
/// quick tap alone on the screen is still a tap.
#[derive(Debug, Default)]
pub struct Fingers {
    /// The finger the press follows, and whether the press has begun ([`Touch::Down`] sent).
    lead: Option<(Finger, bool)>,
    /// Every other finger down, oldest first.
    others: Vec<Finger>,
}

impl Fingers {
    /// Finger `id` came down at `at`, at `now`.
    pub fn down(&mut self, id: u64, at: (f32, f32), now: Instant) -> Vec<Touch> {
        let crowded = self.lead.is_some() || !self.others.is_empty();
        if crowded {
            if let Some((lead, _)) = &mut self.lead {
                lead.crowded = true;
            }
            for other in &mut self.others {
                other.crowded = true;
            }
        }
        let finger = Finger {
            id,
            start: at,
            at,
            since: now,
            crowded,
        };
        if self.lead.is_none() {
            self.lead = Some((finger, false));
        } else {
            self.others.push(finger);
        }
        self.settle(now)
    }

    /// Finger `id` moved to `at`, at `now`.
    pub fn moved(&mut self, id: u64, at: (f32, f32), now: Instant) -> Vec<Touch> {
        let mut out = self.settle(now);
        match &mut self.lead {
            Some((lead, begun)) if lead.id == id => {
                lead.at = at;
                if *begun {
                    out.push(Touch::Moved(at));
                }
            }
            _ => {
                if let Some(other) = self.others.iter_mut().find(|f| f.id == id) {
                    other.at = at;
                }
            }
        }
        out
    }

    /// Finger `id` lifted at `at`, at `now`.
    pub fn up(&mut self, id: u64, at: (f32, f32), now: Instant) -> Vec<Touch> {
        let mut out = self.settle(now);
        match self.lead {
            Some((lead, begun)) if lead.id == id => {
                if begun {
                    out.push(Touch::Up(at));
                    self.lead = None;
                    // A finger still down came while the press was on: it was a second finger,
                    // not the next tap, so it leads nothing.
                    self.others.clear();
                } else if !lead.crowded && self.others.is_empty() {
                    // A quick tap, alone on the screen.
                    out.extend([Touch::Down(lead.start), Touch::Up(at)]);
                    self.lead = None;
                } else {
                    self.promote();
                }
            }
            _ => self.others.retain(|f| f.id != id),
        }
        out
    }

    /// The system took finger `id` away.
    pub fn cancel(&mut self, id: u64) -> Vec<Touch> {
        match self.lead {
            Some((lead, begun)) if lead.id == id => {
                if begun {
                    self.lead = None;
                    self.others.clear();
                    vec![Touch::Cancel]
                } else {
                    self.promote();
                    Vec::new()
                }
            }
            _ => {
                self.others.retain(|f| f.id != id);
                Vec::new()
            }
        }
    }

    /// The time is `now`: the lead begins the press once it has stayed long enough. Called every
    /// frame, as a finger held still sends nothing.
    pub fn settle(&mut self, now: Instant) -> Vec<Touch> {
        match &mut self.lead {
            Some((lead, begun))
                if !*begun && now.saturating_duration_since(lead.since) >= FINGER_SETTLES =>
            {
                *begun = true;
                let mut out = vec![Touch::Down(lead.start)];
                if lead.at != lead.start {
                    out.push(Touch::Moved(lead.at));
                }
                out
            }
            _ => Vec::new(),
        }
    }

    /// Forgets every finger: the window lost the focus, and SDL may never say they lifted.
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// The lead was noise: the oldest other finger leads, from when it came down.
    fn promote(&mut self) {
        self.lead = (!self.others.is_empty()).then(|| (self.others.remove(0), false));
    }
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
    fn a_finger_begins_the_press_once_it_has_stayed_and_the_press_follows_it() {
        let mut fingers = Fingers::default();
        assert_eq!(fingers.down(7, (10.0, 20.0), t(0)), []);
        assert_eq!(fingers.moved(7, (10.0, 24.0), t(20)), []);
        assert_eq!(fingers.settle(t(30)), [], "not yet");
        assert_eq!(
            fingers.settle(t(40)),
            [Touch::Down((10.0, 20.0)), Touch::Moved((10.0, 24.0))],
            "it comes down where it landed, then where it is"
        );
        assert_eq!(fingers.settle(t(50)), [], "once");
        assert_eq!(
            fingers.moved(7, (10.0, 90.0), t(60)),
            [Touch::Moved((10.0, 90.0))]
        );
        assert_eq!(
            fingers.up(7, (10.0, 95.0), t(80)),
            [Touch::Up((10.0, 95.0))]
        );
    }

    #[test]
    fn a_quick_tap_alone_on_the_screen_is_a_tap() {
        let mut fingers = Fingers::default();
        assert_eq!(fingers.down(7, (10.0, 20.0), t(0)), []);
        assert_eq!(
            fingers.up(7, (11.0, 20.0), t(25)),
            [Touch::Down((10.0, 20.0)), Touch::Up((11.0, 20.0))]
        );
    }

    #[test]
    fn a_phantom_down_first_gives_the_press_to_the_real_finger() {
        // As an iPad on a cable reported it: the phantom first, at the same instant and height,
        // and lifted 8 ms later.
        let mut fingers = Fingers::default();
        assert_eq!(fingers.down(1, (211.0, 294.0), t(0)), []);
        assert_eq!(fingers.down(2, (1741.0, 292.0), t(0)), []);
        assert_eq!(
            fingers.up(1, (211.0, 294.0), t(8)),
            [],
            "the phantom taps nothing"
        );
        assert_eq!(fingers.settle(t(40)), [Touch::Down((1741.0, 292.0))]);
        assert_eq!(
            fingers.up(2, (1741.0, 292.0), t(75)),
            [Touch::Up((1741.0, 292.0))]
        );
    }

    #[test]
    fn a_phantom_during_a_press_neither_moves_nor_cancels_it() {
        let mut fingers = Fingers::default();
        fingers.down(2, (500.0, 300.0), t(0));
        assert_eq!(fingers.settle(t(40)), [Touch::Down((500.0, 300.0))]);
        assert_eq!(fingers.down(9, (80.0, 300.0), t(50)), []);
        assert_eq!(fingers.moved(9, (90.0, 300.0), t(55)), [], "not its finger");
        assert_eq!(fingers.cancel(9), [], "nor its cancel");
        assert_eq!(
            fingers.up(2, (500.0, 300.0), t(90)),
            [Touch::Up((500.0, 300.0))]
        );
    }

    #[test]
    fn a_phantom_after_a_short_tap_taps_nothing_in_its_place() {
        let mut fingers = Fingers::default();
        fingers.down(2, (500.0, 300.0), t(0));
        fingers.down(9, (80.0, 300.0), t(10));
        assert_eq!(fingers.up(2, (500.0, 300.0), t(30)), []);
        assert_eq!(
            fingers.up(9, (80.0, 300.0), t(35)),
            [],
            "the phantom is no tap"
        );
        assert_eq!(fingers.settle(t(100)), []);
        // And the next finger is a tap as ever.
        fingers.down(3, (40.0, 40.0), t(200));
        assert_eq!(
            fingers.up(3, (40.0, 40.0), t(220)),
            [Touch::Down((40.0, 40.0)), Touch::Up((40.0, 40.0))]
        );
    }

    #[test]
    fn the_press_fingers_cancel_cancels_it_and_a_second_finger_leads_nothing() {
        let mut fingers = Fingers::default();
        fingers.down(2, (500.0, 300.0), t(0));
        fingers.settle(t(40));
        fingers.down(3, (900.0, 300.0), t(60));
        assert_eq!(fingers.cancel(2), [Touch::Cancel]);
        assert_eq!(
            fingers.settle(t(200)),
            [],
            "the second finger was not a tap"
        );
        assert_eq!(fingers.up(3, (900.0, 300.0), t(220)), []);
        // A cancel before the press began just forgets the finger.
        fingers.down(4, (1.0, 1.0), t(300));
        assert_eq!(fingers.cancel(4), []);
        assert_eq!(fingers.settle(t(400)), []);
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
