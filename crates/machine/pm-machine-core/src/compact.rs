//! Whether the app lays itself out compact or whole: chosen by the window's
//! size, never by a switch ([the
//! decision](../../../docs/decisions/foundations.md#one-app-laid-out-for-the-screen-it-is-on-pocket-becomes-the-full-apps-compact-mode)).
//!
//! **The threshold is measured, not guessed**: a window is compact where the whole app's title
//! row and three lanes stop fitting it.
//!
//! - **The title row** needs [`pm_display::SongFrame::least_width`]: ‹ Songs, the star, the
//!   title's least room, the view switch and the five panel buttons, all as pictures, at the
//!   run's sizes and in its font. A narrower window would squeeze them.
//! - **Three lanes** must each keep [`LEAST_LANE_PT`] on the stage left between the title row
//!   and the bar, standing as the app's own shape code stands three new lanes
//!   ([`pm_display::Layout::add`], halving the largest box along its longer side). A lane's
//!   least is three octaves of white keys at the narrowest playable key, and the
//!   shortest lookahead above its keys, both measured on PianoMachine Pocket.
//!
//! The room measured is the window less its safe area. With a finger's sizes this makes a phone
//! compact both ways (an iPhone 15 is 393 × 852 points, less its insets), and a tablet whole both
//! ways from a 7-inch one (600 × 960) up; with a mouse's, a desktop window narrower than about
//! 640 or shorter than about 480 points.

use pm_display::ui::Scale;
use pm_display::{Layout, Letter, SongFrame, Text};
use sdl3::render::FRect;

/// The least a lane keeps, in points, across and down. Across, three octaves of white keys
/// (21) at about 11 points each, the narrowest Pocket's All parts was [measured to play
/// at](../../../docs/decisions/display.md#pockets-all-keeps-its-notes-tall-and-its-keys-narrow-in-portrait);
/// down, a second and a half of notes falling at 130 points a second (the shortest
/// lookahead Pocket used) over keys taking a ninth of the lane.
pub const LEAST_LANE_PT: (f32, f32) = (231.0, 220.0);

/// The least a note falls each second on a compact screen, in points, before the lanes show less
/// ahead: a sixteenth at 120 beats a minute, 125 ms, is then at least 16 points tall.
pub const FALL_PT_PER_S: f32 = 130.0;

/// The shortest a compact screen shows ahead, in microseconds.
pub const LOOKAHEAD_LEAST_US: u64 = 1_500_000;

/// How far ahead a compact screen's lane `lane_pt` points tall shows: what falls at
/// [`FALL_PT_PER_S`], between [`LOOKAHEAD_LEAST_US`] and the whole layout's
/// [`pm_display::Screen::LOOKAHEAD_US`], to a tenth of a second. A phone's short stage keeps its
/// notes tall this way ([the
/// decision](../../../docs/decisions/display.md#pockets-all-keeps-its-notes-tall-and-its-keys-narrow-in-portrait)).
#[must_use]
pub fn lookahead_for(lane_pt: f32) -> u64 {
    let seconds = (lane_pt / FALL_PT_PER_S).max(0.0);
    let us = (f64::from(seconds) * 10.0).round() as u64 * 100_000;
    us.clamp(LOOKAHEAD_LEAST_US, pm_display::Screen::LOOKAHEAD_US)
}

/// How the app is laid out in a window.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Fit {
    /// The whole app: the title row of panels, the panels at the side, up to six lanes.
    #[default]
    Whole,
    /// A folding menu, every panel a sheet over the notes, up to three lanes in
    /// a shape.
    Compact,
}

impl Fit {
    /// How a window lays out at `scale`, its text in `text`, with `room` pixels wide and tall
    /// to lay out in: the window less its safe area's insets, as a phone keeps its camera's band
    /// and its home indicator clear.
    #[must_use]
    pub fn of(text: &Text, room: (f32, f32), scale: Scale) -> Self {
        let (w, h) = room;
        if w < SongFrame::least_width(text, scale) {
            return Self::Compact;
        }
        let stage_h = h - SongFrame::title_h(scale) - SongFrame::bar_h(scale);
        if stage_h <= 0.0 || !three_lanes_fit((w, stage_h), scale) {
            return Self::Compact;
        }
        Self::Whole
    }

    /// Whether it is compact.
    #[must_use]
    pub fn is_compact(self) -> bool {
        self == Self::Compact
    }
}

/// Whether three lanes, standing as three new lanes stand on a stage `size` pixels, each keep
/// [`LEAST_LANE_PT`] at `scale`.
fn three_lanes_fit(size: (f32, f32), scale: Scale) -> bool {
    let mut layout = Layout::default();
    for letter in Letter::ALL.into_iter().take(3) {
        layout.add(letter, size);
    }
    let (least_w, least_h) = (scale.pt(LEAST_LANE_PT.0), scale.pt(LEAST_LANE_PT.1));
    layout
        .rects(FRect::new(0.0, 0.0, size.0, size.1), |_| true, 0.0)
        .iter()
        .all(|(_, r)| r.w >= least_w && r.h >= least_h)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_short_lane_shows_less_ahead_between_a_second_and_a_half_and_three() {
        // A phone's landscape stage, about 200 points: the shortest.
        assert_eq!(lookahead_for(150.0), LOOKAHEAD_LEAST_US);
        // 260 points fall in two seconds at 130 a second.
        assert_eq!(lookahead_for(260.0), 2_000_000);
        // A tall portrait stage shows no more than the whole layout does.
        assert_eq!(lookahead_for(700.0), pm_display::Screen::LOOKAHEAD_US);
    }

    use super::*;

    fn fit(points: (f32, f32), touch: bool) -> Fit {
        let scale = if touch {
            Scale::touch(1.0)
        } else {
            Scale::mouse(1.0)
        };
        Fit::of(&pm_display::text::debug(), points, scale)
    }

    #[test]
    fn a_phone_is_compact_both_ways_and_a_tablet_whole_both_ways() {
        // An iPhone 15, a large Android phone, an iPhone Pro Max, less the iPhone's insets:
        // 59 at the top and 34 at the bottom in portrait, 59 at either side and 21 at the bottom
        // in landscape.
        for (w, h) in [(393.0, 852.0), (412.0, 915.0), (430.0, 932.0)] {
            assert_eq!(fit((w, h - 93.0), true), Fit::Compact, "{w}x{h}");
            assert_eq!(
                fit((h - 118.0, w - 21.0), true),
                Fit::Compact,
                "{w}x{h} turned"
            );
        }
        // A 7-inch Android tablet, an iPad mini, an 11-inch iPad.
        for tablet in [(600.0, 960.0), (744.0, 1133.0), (834.0, 1194.0)] {
            assert_eq!(fit(tablet, true), Fit::Whole, "{tablet:?}");
            assert_eq!(
                fit((tablet.1, tablet.0), true),
                Fit::Whole,
                "{tablet:?} turned"
            );
        }
    }

    #[test]
    fn a_desktop_window_is_whole_until_it_is_about_as_small_as_a_phone() {
        assert_eq!(fit((1280.0, 720.0), false), Fit::Whole);
        assert_eq!(fit((800.0, 600.0), false), Fit::Whole);
        assert_eq!(fit((393.0, 852.0), false), Fit::Compact);
        assert_eq!(fit((852.0, 393.0), false), Fit::Compact);
        assert_eq!(fit((1280.0, 300.0), false), Fit::Compact, "too short");
    }

    #[test]
    fn a_window_narrower_than_the_title_row_is_compact_however_tall() {
        let text = pm_display::text::debug();
        let scale = Scale::mouse(1.0);
        let least = SongFrame::least_width(&text, scale);
        assert_eq!(Fit::of(&text, (least - 1.0, 4000.0), scale), Fit::Compact);
    }
}
