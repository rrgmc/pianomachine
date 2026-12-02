//! Chords on the columns, an experimental setting: at each change of chord, a faint line
//! across the column at the moment the chord starts, falling with the notes so it reaches the
//! keyboard as the chord sounds, and the chord's name just above it, in the main text size scaled
//! to [`NAME_SCALE`], a step below the note names in the falling boxes. The line is drawn before
//! the notes, under them ([`Layer::Lines`]), so it never crosses a note's box; the name after them,
//! over them ([`Layer::Names`]), so a long note never hides it, at the column's left, or slid right
//! to the first place no note box crosses, so it never covers a note's name either.
//!
//! The chords come from one of two sources ([`RollChords`]): the song's own chart
//! ([`Song::chord_marks`], as written, the same on every column), or chords detected from each
//! part's own notes ([`pm_song::detect_parts`]), a column showing those of the part on it that
//! names chords longest; a detected chord's line at the beat it is named from, or where its notes
//! are struck ([`pm_song::struck_parts`]). [`placed`] decides, with no SDL, which lines are in view
//! and which of them have room for their name.
//!
//! A chord held long is named again ([`with_repeats`]): at the first bar line at least half the
//! column's height after its name, and so on while it lasts, the name alone with no line, since the
//! chord does not change there. The repeats count from the chord's start, so they keep their bars
//! as the column falls, and the chord sounding at the keyboard is named on the column above it too.
//!
//! The last chord to reach the keyboard can be named in the column's top-right corner too
//! ([`last_passed`], [`draw_last`]), another experimental setting: in the main text size, on a dark
//! plate so it reads over the notes falling under it, and kept until the next chord reaches the
//! keyboard, so it says what is sounding, or what sounded last, without looking down the column;
//! but gone [`LINGER_US`] after its chord ends with none after it, as in a break with no notes.
//!
//! Beat lines ([`draw_beats`]), another experimental setting, are drawn the same way, before the
//! chords: a fainter line at every beat of the tempo map, the bar's first in a color of its own.

use pm_song::{Beat, Parts, Song, TempoMap, detect_parts, struck_parts};
use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FRect, WindowCanvas};

use crate::text::Text;
use crate::view::Frame;

/// Which chords the columns show.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RollChords {
    /// None.
    #[default]
    Off,
    /// The song's own chart, its chord marks as written, on every column.
    Chart,
    /// Chords detected from each part's own notes, each line at the beat the chord is named from.
    Detected,
    /// As [`RollChords::Detected`], each line where the chord's notes are struck.
    Struck,
}

impl RollChords {
    /// Every choice, in the order the Settings list cycles through them.
    pub const ALL: [RollChords; 4] = [
        RollChords::Off,
        RollChords::Chart,
        RollChords::Detected,
        RollChords::Struck,
    ];

    /// The choice's name in `settings.json` and for `--roll-chords`.
    pub fn name(self) -> &'static str {
        match self {
            RollChords::Off => "off",
            RollChords::Chart => "chart",
            RollChords::Detected => "detected",
            RollChords::Struck => "struck",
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
/// A beat line's color: a faint gray, under the chords' lines.
const BEAT: Color = Color::RGBA(200, 200, 220, 22);
/// The bar's first beat's: warm, and less faint, so a bar reads at a glance.
const DOWNBEAT: Color = Color::RGBA(255, 190, 110, 60);
/// The last chord's name, in the top-right corner: the lyrics chords' blue, full strength.
const LAST: Color = Color::RGB(110, 200, 255);
/// The plate under it: dark, and nearly opaque, so the notes falling under it do not show through.
const PLATE: Color = Color::RGBA(12, 14, 22, 200);
/// How long the last chord stays named in the corner after it ends, with no chord after it: long
/// enough to bridge a chord played short, short enough that a break clears it.
const LINGER_US: u64 = 2_000_000;
/// Room between a name and the line under it, and the column's left edge, in pixels.
const PAD: f32 = 3.0;
/// A chord name's size against the main text size: a step below the note names in the boxes, so
/// it reads without standing out over them.
const NAME_SCALE: f32 = 0.8;

/// Which part of the chords [`draw`] draws: the lines go under the notes, the names over them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Layer {
    /// The line at each change of chord, drawn before the notes.
    Lines,
    /// The names, and the last chord in the corner, drawn after the notes, clear of their boxes.
    Names,
}

/// The marks of each part, by part number: each change of chord's time, when the chord ends, and
/// the chord's name.
pub(crate) type PartMarks = Vec<Vec<(u64, u64, String)>>;

/// The chords detected for each part of `parts`, transposed by `transpose`, as the columns label
/// them, by part number: at each change's start, and where each change is struck; and how long
/// each part names a chord, in microseconds, to choose between the parts on one column.
pub(crate) fn part_marks(
    song: &Song,
    parts: &Parts,
    transpose: i8,
) -> (PartMarks, PartMarks, Vec<u64>) {
    let detected = detect_parts(song, parts);
    let struck = struck_parts(song, parts, &detected);
    let named = detected
        .iter()
        .map(|spans| spans.iter().map(|s| s.end_us - s.start_us).sum())
        .collect();
    let marks = detected
        .iter()
        .map(|spans| {
            spans
                .iter()
                .map(|s| {
                    let name = s.chord.transposed(transpose).to_string();
                    (s.start_us, s.end_us, name)
                })
                .collect()
        })
        .collect::<PartMarks>();
    let struck_marks = marks
        .iter()
        .zip(&struck)
        .map(|(marks, at)| {
            marks
                .iter()
                .zip(at)
                .map(|((_, end, name), &t)| (t, *end, name.clone()))
                .collect()
        })
        .collect();
    (marks, struck_marks, named)
}

/// The marks of `marks` (by time, as `(start, end, name)`) in view between `from_us` and
/// `until_us`, with the one before them, as `(start, end, name)`: the chord sounding at `from_us`,
/// whose repeats may be in view though its start is not.
pub(crate) fn in_view<S: AsRef<str>>(
    marks: &[(u64, u64, S)],
    from_us: u64,
    until_us: u64,
) -> impl Iterator<Item = (u64, u64, &str)> {
    let first = marks.partition_point(|m| m.0 < from_us);
    marks[first.saturating_sub(1)..]
        .iter()
        .take_while(move |m| m.0 <= until_us)
        .map(|(t, end, s)| (*t, *end, s.as_ref()))
}

/// Each of `marks` (by time, as `(start, end, name)`, see [`in_view`]) as `(time, name, line)`,
/// with its repeats: the first bar line of `beats` at least `gap_us` after the chord's start, then
/// the first at least `gap_us` after that, and so on before its end. A change has its `line`; a
/// repeat has not. Only those between `from_us` and `until_us` are kept.
pub(crate) fn with_repeats<'a>(
    marks: impl Iterator<Item = (u64, u64, &'a str)>,
    beats: &[Beat],
    gap_us: u64,
    (from_us, until_us): (u64, u64),
) -> Vec<(u64, &'a str, bool)> {
    let mut out = Vec::new();
    for (start, end, name) in marks {
        if (from_us..=until_us).contains(&start) {
            out.push((start, name, true));
        }
        let mut last = start;
        loop {
            let after = last.saturating_add(gap_us.max(1));
            let next = beats.partition_point(|b| b.time_us < after);
            let Some(bar) = beats[next..].iter().find(|b| b.is_downbeat()) else {
                break;
            };
            if bar.time_us >= end || bar.time_us > until_us {
                break;
            }
            if bar.time_us >= from_us {
                out.push((bar.time_us, name, false));
            }
            last = bar.time_us;
        }
    }
    out
}

/// The name of the last of `marks` (by time, as `(start, end, name)`) to start at or before
/// `now_us`: the chord that last reached the keyboard, sounding or not; `None` before the first,
/// and once it ended more than `linger_us` ago.
pub(crate) fn last_passed<S: AsRef<str>>(
    marks: &[(u64, u64, S)],
    now_us: u64,
    linger_us: u64,
) -> Option<&str> {
    let passed = marks.partition_point(|m| m.0 <= now_us);
    passed
        .checked_sub(1)
        .map(|i| &marks[i])
        .filter(|m| now_us <= m.1.saturating_add(linger_us))
        .map(|m| m.2.as_ref())
        .filter(|name| !name.is_empty())
}

/// Draws `name` in the top-right corner of `frame`'s column, in `text`'s size, on a [`PLATE`]; not
/// on a column too narrow for it.
pub(crate) fn draw_last(
    canvas: &mut WindowCanvas,
    text: &Text,
    frame: &Frame,
    name: &str,
) -> Result<(), sdl3::Error> {
    let (left, right) = frame.keyboard.edges();
    let (w, h) = (text.width(name), text.line_height());
    let plate = FRect::new(right - w - 3.0 * PAD, frame.top + PAD, w + 2.0 * PAD, h);
    if plate.x < left + PAD {
        return Ok(());
    }
    canvas.set_blend_mode(BlendMode::Blend);
    canvas.set_draw_color(PLATE);
    canvas.fill_rect(plate)?;
    canvas.set_blend_mode(BlendMode::None);
    text.draw_scaled(canvas, name, plate.x + PAD, plate.y, LAST, 1.0)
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

/// The beats of `beats` in view between `from_us` and `until_us`.
pub(crate) fn beats_in_view(beats: &[Beat], from_us: u64, until_us: u64) -> &[Beat] {
    let first = beats.partition_point(|b| b.time_us < from_us);
    let last = beats.partition_point(|b| b.time_us <= until_us);
    &beats[first..last.max(first)]
}

/// Draws a line across `frame`'s column at each beat of `map` in view that a player counts
/// ([`TempoMap::is_counted`]: a dotted beat in 6/8, 9/8 or 12/8), the bar's first in [`DOWNBEAT`],
/// the others in [`BEAT`].
pub(crate) fn draw_beats(
    canvas: &mut WindowCanvas,
    frame: &Frame,
    map: &TempoMap,
) -> Result<(), sdl3::Error> {
    draw_beats_across(canvas, frame, map, frame.keyboard.edges())
}

/// Draws the beat lines of `map` falling in `frame` from `left` to `right`, as [`draw_beats`]
/// does over a column: the drum strip has them too.
pub(crate) fn draw_beats_across(
    canvas: &mut WindowCanvas,
    frame: &Frame,
    map: &TempoMap,
    (left, right): (f32, f32),
) -> Result<(), sdl3::Error> {
    canvas.set_blend_mode(BlendMode::Blend);
    let in_view = beats_in_view(&map.beats, frame.now_us, frame.now_us + frame.lookahead_us);
    for beat in in_view.iter().filter(|b| map.is_counted(b)) {
        canvas.set_draw_color(if beat.is_downbeat() { DOWNBEAT } else { BEAT });
        let y = frame.y_of(beat.time_us);
        canvas.fill_rect(FRect::new(left, y - 1.0, right - left, 1.0))?;
    }
    canvas.set_blend_mode(BlendMode::None);
    Ok(())
}

/// Draws `layer` of `marks` (by time, as `(start, end, name)`) on `frame`'s column: the lines, or
/// the names in `text` scaled to [`NAME_SCALE`], clear of the note `boxes` drawn on it; a chord
/// held for more than half the column named again at the bars of `map` ([`with_repeats`]); with
/// `last`, the chord that last reached the keyboard named in the column's top-right corner too
/// ([`draw_last`]).
pub(crate) fn draw<S: AsRef<str>>(
    canvas: &mut WindowCanvas,
    (text, layer): (&Text, Layer),
    frame: &Frame,
    boxes: &[FRect],
    marks: &[(u64, u64, S)],
    (map, last): (&TempoMap, bool),
) -> Result<(), sdl3::Error> {
    let (left, right) = frame.keyboard.edges();
    let until = frame.now_us + frame.lookahead_us;
    let shown = with_repeats(
        in_view(marks, frame.now_us, until),
        &map.beats,
        frame.lookahead_us / 2,
        (frame.now_us, until),
    );
    if layer == Layer::Lines {
        canvas.set_blend_mode(BlendMode::Blend);
        canvas.set_draw_color(LINE);
        for &(t, _, _) in shown.iter().filter(|m| m.2) {
            let y = frame.y_of(t);
            canvas.fill_rect(FRect::new(left, y - 1.0, right - left, 1.0))?;
        }
        canvas.set_blend_mode(BlendMode::None);
        return Ok(());
    }
    let placed = placed(
        shown.iter().map(|&(t, name, _)| (t, name)),
        |t| frame.y_of(t),
        frame.top,
        text.line_height() * NAME_SCALE,
        (left, right),
        |name| text.width(name) * NAME_SCALE,
        boxes,
    );
    for (y, name) in placed {
        if let Some((x, name)) = name {
            let h = text.line_height() * NAME_SCALE;
            text.draw_scaled(canvas, name, x, y - PAD - h, LABEL, NAME_SCALE)?;
        }
    }
    match last_passed(marks, frame.now_us, LINGER_US) {
        Some(name) if last => draw_last(canvas, text, frame, name),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_choices_cycle_both_ways_and_keep_their_names() {
        assert_eq!(RollChords::Off.step(true), RollChords::Chart);
        assert_eq!(RollChords::Detected.step(true), RollChords::Struck);
        assert_eq!(RollChords::Struck.step(true), RollChords::Off);
        assert_eq!(RollChords::Off.step(false), RollChords::Struck);
        for c in RollChords::ALL {
            assert_eq!(RollChords::from_name(c.name()), Some(c));
        }
        assert_eq!(RollChords::from_name("on"), None);
    }

    #[test]
    fn only_the_marks_in_view_are_placed() {
        let marks = [
            (0u64, 1_000, "C"),
            (1_000, 2_000, "G"),
            (2_000, 5_000, "Am"),
            (5_000, 6_000, "F"),
        ];
        let seen: Vec<_> = in_view(&marks, 500, 2_000).collect();
        assert_eq!(
            seen,
            [(0, 1_000, "C"), (1_000, 2_000, "G"), (2_000, 5_000, "Am")],
            "with the chord sounding at the start of the view"
        );
    }

    /// Bars of 4 beats 100 apart, from 0 to 3_000.
    fn bars() -> Vec<Beat> {
        (0..=30u64)
            .map(|i| Beat {
                time_us: i * 100,
                bar: (i / 4) as u32,
                beat: (i % 4) as u8,
                beats_in_bar: 4,
            })
            .collect()
    }

    #[test]
    fn a_held_chord_is_named_again_at_a_far_bar() {
        let beats = bars();
        // Bars at 0, 400, 800 ... ; a gap of 500 lands on 800, then 1_600, then 2_400.
        let marks = [(0u64, 2_000, "F"), (2_000, 2_100, "C")];
        let all = with_repeats(marks.into_iter(), &beats, 500, (0, 3_000));
        assert_eq!(
            all,
            [
                (0, "F", true),
                (800, "F", false),
                (1_600, "F", false),
                (2_000, "C", true)
            ],
            "none at or past the chord's end; a short chord has none"
        );
        // Further on, the chord's start is below the view: its repeats keep their bars.
        let later = with_repeats(marks.into_iter(), &beats, 500, (700, 1_700));
        assert_eq!(later, [(800, "F", false), (1_600, "F", false)]);
    }

    #[test]
    fn the_last_chord_is_the_last_to_reach_the_keyboard() {
        let marks = [
            (100u64, 200, "C"),
            (300, 400, "G"),
            (400, 500, ""),
            (900, 950, "F"),
        ];
        let last = |now| last_passed(&marks, now, 100);
        assert_eq!(last(50), None, "before the first");
        assert_eq!(last(100), Some("C"), "as it reaches the keyboard");
        assert_eq!(last(250), Some("C"), "kept a while past its end");
        assert_eq!(last(399), Some("G"));
        assert_eq!(last(450), None, "a nameless mark names nothing");
        assert_eq!(last(1_000), Some("F"));
        assert_eq!(
            last(1_051),
            None,
            "gone a while after its end, with none after it"
        );
    }

    #[test]
    fn only_the_beats_in_view_are_drawn() {
        let beats: Vec<Beat> = (0..8u64)
            .map(|i| Beat {
                time_us: i * 100,
                bar: (i / 4) as u32,
                beat: (i % 4) as u8,
                beats_in_bar: 4,
            })
            .collect();
        let seen: Vec<_> = beats_in_view(&beats, 150, 400)
            .iter()
            .map(|b| (b.time_us, b.is_downbeat()))
            .collect();
        assert_eq!(seen, [(200, false), (300, false), (400, true)]);
        assert!(beats_in_view(&beats, 900, 1_000).is_empty());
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
        // A name 20 wide, its band 80 to 97, on a column from 0 to 200.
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
        // A column full across the band has no room.
        assert_eq!(band(&[FRect::new(0.0, 0.0, 200.0, 200.0)]), None);
    }
}
