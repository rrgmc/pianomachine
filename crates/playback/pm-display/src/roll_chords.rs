//! Chords on the piano rolls, an experimental setting: at each change of chord, a faint line
//! across the roll at the moment the chord starts, falling with the notes so it reaches the
//! keyboard as the chord sounds, and the chord's name just above it, in the main text size, whose
//! capitals stand as tall as the note names in the falling boxes. Both are drawn after the notes,
//! over them, so a long note never hides a chord; the name goes at the roll's left, or slides right
//! to the first place no note box crosses, so it never covers a note's name either.
//!
//! The chords come from one of two sources ([`RollChords`]): the song's own chart
//! ([`Song::chord_marks`], as written, the same on every roll), or chords detected from each part's
//! own notes ([`pm_song::detect_parts`]), a roll showing those of the part on it that names chords
//! longest. [`placed`] decides, with no SDL, which lines are in view and which of them have room
//! for their name.

use pm_song::{Parts, Song, detect_parts};
use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FRect, WindowCanvas};

use crate::text::Text;
use crate::view::Frame;

/// Which chords the piano rolls show.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RollChords {
    /// None.
    #[default]
    Off,
    /// The song's own chart, its chord marks as written, on every roll.
    Chart,
    /// Chords detected from each part's own notes.
    Detected,
}

impl RollChords {
    /// Every choice, in the order the Settings list cycles through them.
    pub const ALL: [RollChords; 3] = [RollChords::Off, RollChords::Chart, RollChords::Detected];

    /// The choice's name in `settings.json` and for `--roll-chords`.
    pub fn name(self) -> &'static str {
        match self {
            RollChords::Off => "off",
            RollChords::Chart => "chart",
            RollChords::Detected => "detected",
        }
    }

    /// The choice named `name`, as [`RollChords::name`] gives it.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.name() == name)
    }

    /// The next choice, `forward` or back, round from the last to the first.
    pub fn step(self, forward: bool) -> Self {
        let n = Self::ALL.len();
        let i = Self::ALL.iter().position(|&c| c == self).unwrap_or(0);
        Self::ALL[if forward {
            (i + 1) % n
        } else {
            (i + n - 1) % n
        }]
    }
}

/// The lines' color: the lyrics chords' blue, faint.
const LINE: Color = Color::RGBA(110, 200, 255, 70);
/// The names' color: dimmer than the lyrics chords, so they do not compete with the notes.
const LABEL: Color = Color::RGB(100, 160, 205);
/// Room between a name and the line under it, and the roll's left edge, in pixels.
const PAD: f32 = 3.0;

/// The chords detected for each part of `parts`, transposed by `transpose`, as the rolls label
/// them: each change's start and the chord's name, by part number; and how long each part names
/// a chord, in microseconds, to choose between the parts on one roll.
pub(crate) fn part_marks(
    song: &Song,
    parts: &Parts,
    transpose: i8,
) -> (Vec<Vec<(u64, String)>>, Vec<u64>) {
    let detected = detect_parts(song, parts);
    let named = detected
        .iter()
        .map(|spans| spans.iter().map(|s| s.end_us - s.start_us).sum())
        .collect();
    let marks = detected
        .iter()
        .map(|spans| {
            spans
                .iter()
                .map(|s| (s.start_us, s.chord.transposed(transpose).to_string()))
                .collect()
        })
        .collect();
    (marks, named)
}

/// The marks of `marks` (by time, as `(start, name)`) in view between `from_us` and `until_us`.
pub(crate) fn in_view<S: AsRef<str>>(
    marks: &[(u64, S)],
    from_us: u64,
    until_us: u64,
) -> impl Iterator<Item = (u64, &str)> {
    let first = marks.partition_point(|m| m.0 < from_us);
    marks[first..]
        .iter()
        .take_while(move |m| m.0 <= until_us)
        .map(|(t, s)| (*t, s.as_ref()))
}

/// Where a name `w` wide goes between `left` and `right` across the band from `top` to `bottom`:
/// the leftmost place, [`PAD`] in from the edge and clear of every one of `boxes` that crosses the
/// band by [`PAD`]; `None` when the boxes leave no such place.
fn clear_x(left: f32, right: f32, top: f32, bottom: f32, w: f32, boxes: &[FRect]) -> Option<f32> {
    let mut across: Vec<(f32, f32)> = boxes
        .iter()
        .filter(|b| b.y < bottom && b.y + b.h > top)
        .map(|b| (b.x, b.x + b.w))
        .collect();
    across.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut x = left + PAD;
    for (from, to) in across {
        if from >= x + w + PAD {
            break;
        }
        x = x.max(to + PAD);
    }
    (x + w + PAD <= right).then_some(x)
}

/// Where each of `marks` (by time) is drawn: the line's height, from `y_of`, and the name over
/// it, with its left edge, when it has room: it stays below `top` and clear of the name drawn
/// before it (the chord before, lower down), `label_h` high, and clear of `boxes` between `left`
/// and `right` (see [`clear_x`]), `width` wide. A name with no room is left out; its line is drawn.
pub(crate) fn placed<'a>(
    marks: impl Iterator<Item = (u64, &'a str)>,
    y_of: impl Fn(u64) -> f32,
    top: f32,
    label_h: f32,
    (left, right): (f32, f32),
    width: impl Fn(&str) -> f32,
    boxes: &[FRect],
) -> Vec<(f32, Option<(f32, &'a str)>)> {
    let mut lowest_free = f32::INFINITY;
    marks
        .map(|(t, name)| {
            let y = y_of(t);
            let label_top = y - PAD - label_h;
            let x = (label_top >= top && y - PAD <= lowest_free)
                .then(|| clear_x(left, right, label_top, y - PAD, width(name), boxes))
                .flatten();
            if x.is_some() {
                lowest_free = label_top;
            }
            (y, x.map(|x| (x, name)))
        })
        .collect()
}

/// Draws `marks` (by time, as `(start, name)`) over `frame`'s roll, the names in `text`, clear of
/// the note `boxes` drawn on it.
pub(crate) fn draw<S: AsRef<str>>(
    canvas: &mut WindowCanvas,
    text: &Text,
    frame: &Frame,
    boxes: &[FRect],
    marks: &[(u64, S)],
) -> Result<(), sdl3::Error> {
    let (left, right) = frame.keyboard.edges();
    let until = frame.now_us + frame.lookahead_us;
    let placed = placed(
        in_view(marks, frame.now_us, until),
        |t| frame.y_of(t),
        frame.top,
        text.line_height(),
        (left, right),
        |name| text.width(name),
        boxes,
    );
    canvas.set_blend_mode(BlendMode::Blend);
    canvas.set_draw_color(LINE);
    for (y, _) in &placed {
        canvas.fill_rect(FRect::new(left, y - 1.0, right - left, 1.0))?;
    }
    canvas.set_blend_mode(BlendMode::None);
    for (y, name) in placed {
        if let Some((x, name)) = name {
            let h = text.line_height();
            text.draw(canvas, name, x, y - PAD - h, LABEL)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_choices_cycle_both_ways_and_keep_their_names() {
        assert_eq!(RollChords::Off.step(true), RollChords::Chart);
        assert_eq!(RollChords::Detected.step(true), RollChords::Off);
        assert_eq!(RollChords::Off.step(false), RollChords::Detected);
        for c in RollChords::ALL {
            assert_eq!(RollChords::from_name(c.name()), Some(c));
        }
        assert_eq!(RollChords::from_name("on"), None);
    }

    #[test]
    fn only_the_marks_in_view_are_placed() {
        let marks = [(0u64, "C"), (1_000, "G"), (2_000, "Am"), (5_000, "F")];
        let seen: Vec<_> = in_view(&marks, 500, 2_000).collect();
        assert_eq!(seen, [(1_000, "G"), (2_000, "Am")]);
    }

    #[test]
    fn a_name_with_no_room_leaves_its_line() {
        // One pixel a microsecond, falling to 1000 at 0: the hit line.
        let y_of = |t: u64| 1_000.0 - t as f32;
        let marks = [(0u64, "C"), (5, "Cm"), (100, "G"), (990, "F")];
        let placed = placed(
            marks.into_iter(),
            y_of,
            0.0,
            12.0,
            (0.0, 500.0),
            |_| 20.0,
            &[],
        );
        assert_eq!(
            placed,
            [
                (1_000.0, Some((PAD, "C"))),
                (995.0, None),
                (900.0, Some((PAD, "G"))),
                (10.0, None)
            ],
            "too close to the name below, then above the top"
        );
    }

    #[test]
    fn a_name_slides_right_past_the_boxes_across_it() {
        // A name 20 wide, its band 80 to 97, on a roll from 0 to 200.
        let band = |boxes: &[FRect]| clear_x(0.0, 200.0, 80.0, 97.0, 20.0, boxes);
        assert_eq!(band(&[]), Some(PAD), "nothing in the way: the left edge");
        // A box above the band and one below it are not in the way.
        let clear = [
            FRect::new(0.0, 0.0, 50.0, 80.0),
            FRect::new(0.0, 97.0, 50.0, 40.0),
        ];
        assert_eq!(band(&clear), Some(PAD));
        // Two boxes in the way, a gap too narrow between them, then room.
        let crossing = [
            FRect::new(30.0, 50.0, 10.0, 60.0),
            FRect::new(2.0, 90.0, 10.0, 40.0),
            FRect::new(55.0, 85.0, 10.0, 5.0),
        ];
        assert_eq!(band(&crossing), Some(65.0 + PAD));
        // A roll full across the band has no room.
        assert_eq!(band(&[FRect::new(0.0, 0.0, 200.0, 200.0)]), None);
    }
}
