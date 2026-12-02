//! A finger on the screen: a tap, or a drag that scrolls.
//!
//! SDL turns a touch into mouse events, so a tap is a left click already. A drag is not a wheel,
//! though, and a list under a finger would take the touch as a click on the row it started on. So
//! a touch press over something that scrolls waits ([`Press`]): moved past [`SLOP_POINTS`] it scrolls
//! that thing a line for every line the finger moves, and lifted before that it is the click it
//! would have been. A mouse press is a click at once, as before. For every mobile platform.

/// How far a finger moves, in points, before a press becomes a drag: Apple's and Android's own
/// thresholds are near ten.
pub const SLOP_POINTS: f32 = 10.0;

/// A touch press that may become a drag.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Press {
    /// Where the finger came down, in pixels: where the click goes if it is one.
    pub start: (f32, f32),
    /// Whether it moved far enough to be a drag; then lifting it clicks nothing.
    pub dragged: bool,
    /// Where the finger was last, in pixels from the top.
    last_y: f32,
    /// How far it moved past the last whole line scrolled, in pixels.
    carry: f32,
}

impl Press {
    /// A finger down at `start`, in pixels.
    pub fn new(start: (f32, f32)) -> Self {
        Self {
            start,
            dragged: false,
            last_y: start.1,
            carry: 0.0,
        }
    }

    /// The finger moved to `y`: how many whole lines of `line` pixels to scroll, positive when it
    /// moved down, as a wheel turned up is. `slop` is [`SLOP_POINTS`] in pixels.
    pub fn moved(&mut self, y: f32, line: f32, slop: f32) -> isize {
        if !self.dragged {
            if (y - self.start.1).abs() < slop {
                return 0;
            }
            self.dragged = true;
        }
        self.carry += y - self.last_y;
        self.last_y = y;
        let lines = (self.carry / line.max(1.0)).trunc();
        self.carry -= lines * line.max(1.0);
        lines as isize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_movement_is_still_a_tap() {
        let mut press = Press::new((100.0, 200.0));
        assert_eq!(press.moved(205.0, 40.0, 20.0), 0);
        assert_eq!(press.moved(195.0, 40.0, 20.0), 0);
        assert!(!press.dragged);
    }

    #[test]
    fn a_drag_scrolls_a_line_for_each_line_moved() {
        let mut press = Press::new((100.0, 200.0));
        // Past the slop, the movement counts from where the finger came down.
        assert_eq!(press.moved(230.0, 40.0, 20.0), 0);
        assert!(press.dragged);
        assert_eq!(press.moved(245.0, 40.0, 20.0), 1);
        assert_eq!(press.moved(330.0, 40.0, 20.0), 2);
        // Up is the other way, and what was left over carries.
        assert_eq!(press.moved(240.0, 40.0, 20.0), -2);
    }
}
