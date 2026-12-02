//! Chords on the piano rolls, an experimental setting: at each change of chord, a faint line
//! across the roll at the moment the chord starts, falling with the notes so it reaches the
//! keyboard as the chord sounds, and the chord's name small just above it at the roll's left.
//! Both are drawn before the notes, so the notes cover them.
//!
//! The chords come from one of two sources ([`RollChords`]): the song's own chart
//! ([`Song::chord_marks`], as written, the same on every roll), or chords detected from each part's
//! own notes ([`pm_song::detect_parts`]), a roll showing those of the part on it that names chords
//! longest; a detected chord's line at the beat it is named from, or where its notes are struck
//! ([`pm_song::struck_parts`]). [`placed`] decides, with no SDL, which lines are in view and which of them have room
//! for their name.
//!
//! Beat lines ([`draw_beats`]), another experimental setting, are drawn the same way, before the
//! chords: a fainter line at every beat of the tempo map, the bar's first in a color of its own.

use pm_song::{Beat, Parts, Song, TempoMap, detect_parts, struck_parts};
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
/// Room between a name and the line under it, and the roll's left edge, in pixels.
const PAD: f32 = 3.0;

/// The marks of each part, by part number: each change of chord's time and the chord's name.
pub(crate) type PartMarks = Vec<Vec<(u64, String)>>;

/// The chords detected for each part of `parts`, transposed by `transpose`, as the rolls label
/// them, by part number: at each change's start, and where each change is struck; and how long
/// each part names a chord, in microseconds, to choose between the parts on one roll.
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
                .map(|s| (s.start_us, s.chord.transposed(transpose).to_string()))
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
                .map(|((_, name), &t)| (t, name.clone()))
                .collect()
        })
        .collect();
    (marks, struck_marks, named)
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

/// Where each of `marks` (by time) is drawn: the line's height, from `y_of`, and the name over
/// it, when it has room: it stays below `top` and clear of the name drawn before it (the chord
/// before, lower down), `label_h` high. A name with no room is left out; its line is drawn.
pub(crate) fn placed<'a>(
    marks: impl Iterator<Item = (u64, &'a str)>,
    y_of: impl Fn(u64) -> f32,
    top: f32,
    label_h: f32,
) -> Vec<(f32, Option<&'a str>)> {
    let mut lowest_free = f32::INFINITY;
    marks
        .map(|(t, name)| {
            let y = y_of(t);
            let label_top = y - PAD - label_h;
            let fits = label_top >= top && y - PAD <= lowest_free;
            if fits {
                lowest_free = label_top;
            }
            (y, fits.then_some(name))
        })
        .collect()
}

/// The beats of `beats` in view between `from_us` and `until_us`.
pub(crate) fn beats_in_view(beats: &[Beat], from_us: u64, until_us: u64) -> &[Beat] {
    let first = beats.partition_point(|b| b.time_us < from_us);
    let last = beats.partition_point(|b| b.time_us <= until_us);
    &beats[first..last.max(first)]
}

/// Draws a line across `frame`'s roll at each beat of `map` in view that a player counts
/// ([`TempoMap::is_counted`]: a dotted beat in 6/8, 9/8 or 12/8), the bar's first in [`DOWNBEAT`],
/// the others in [`BEAT`].
pub(crate) fn draw_beats(
    canvas: &mut WindowCanvas,
    frame: &Frame,
    map: &TempoMap,
) -> Result<(), sdl3::Error> {
    let (left, right) = frame.keyboard.edges();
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

/// Draws `marks` (by time, as `(start, name)`) over `frame`'s roll, the names in `small`.
pub(crate) fn draw<S: AsRef<str>>(
    canvas: &mut WindowCanvas,
    small: &Text,
    frame: &Frame,
    marks: &[(u64, S)],
) -> Result<(), sdl3::Error> {
    let (left, right) = frame.keyboard.edges();
    let until = frame.now_us + frame.lookahead_us;
    let placed = placed(
        in_view(marks, frame.now_us, until),
        |t| frame.y_of(t),
        frame.top,
        small.line_height(),
    );
    canvas.set_blend_mode(BlendMode::Blend);
    canvas.set_draw_color(LINE);
    for (y, _) in &placed {
        canvas.fill_rect(FRect::new(left, y - 1.0, right - left, 1.0))?;
    }
    canvas.set_blend_mode(BlendMode::None);
    for (y, name) in placed {
        if let Some(name) = name {
            let h = small.line_height();
            small.draw(canvas, name, left + PAD, y - PAD - h, LABEL)?;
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
        let marks = [(0u64, "C"), (1_000, "G"), (2_000, "Am"), (5_000, "F")];
        let seen: Vec<_> = in_view(&marks, 500, 2_000).collect();
        assert_eq!(seen, [(1_000, "G"), (2_000, "Am")]);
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
        let placed = placed(marks.into_iter(), y_of, 0.0, 12.0);
        assert_eq!(
            placed,
            [
                (1_000.0, Some("C")),
                (995.0, None),
                (900.0, Some("G")),
                (10.0, None)
            ],
            "too close to the name below, then above the top"
        );
    }
}
