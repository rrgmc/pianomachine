//! Chords on the lanes, a setting: at each change of chord, a faint line
//! across the lane at the moment the chord starts, falling with the notes so it reaches the
//! keyboard as the chord sounds, and the chord's name just above it, in the main text size scaled
//! to [`NAME_SCALE`], a step below the note names in the falling boxes. The line is drawn before
//! the notes, under them ([`Layer::Lines`]), so it never crosses a note's box; the name after
//! them, over them ([`Layer::Names`]), so a long note never hides it.
//!
//! **Every name is drawn at the far left of its lane**, always in the same place and always at
//! the same size, on a [`NAME_PLATE`]: a faint, half-clear plate that lifts the name off whatever
//! falls under it. Nothing is taken from the keys for it, so where a note box reaches the name the
//! two would meet; the note gives way, not the name. [`name_boxes`] says where the names and their
//! plates go, before the notes are drawn, and `PianoRoll` leaves the name off a note whose own
//! letter would fall under one of them. **Except at the play line**: a name falls only down to
//! just over the letters of the notes there and waits, so the notes to play always show, as when
//! wait mode stops with a chord on the line ([`placed`]).
//!
//! The chords come from one of three sources ([`RollChords`]): the song's own chart
//! ([`Song::chord_marks`], as written, the same on every lane), the chords detected from the one
//! part chosen as the song's chord part (the same on every lane), or chords detected from each
//! part's own notes ([`pm_song::detect_parts`]), a lane showing those of the part on it that
//! names chords longest; a detected chord's line at the beat it is named from, or where its notes
//! are struck ([`pm_song::struck_parts`]). [`placed`] decides, with no SDL, which lines are in view
//! and which of them have room for their name.
//!
//! A chord held long is named again ([`with_repeats`]): at the first bar line at least half the
//! lane's height after its name, and so on while it lasts, the name alone with no line, since the
//! chord does not change there. The repeats count from the chord's start, so they keep their bars
//! as the lane falls, and the chord sounding at the keyboard is named on the lane above it too.
//!
//! The last chord to reach the keyboard can be named in the lane's top-right corner too
//! ([`last_passed`], [`draw_last`]), another setting: in the main text size, on a dark
//! plate so it reads over the notes falling under it, and kept until the next chord reaches the
//! keyboard, so it says what is sounding, or what sounded last, without looking down the lane;
//! but gone [`LINGER_US`] after its chord ends with none after it, as in a break with no notes.
//!
//! Beat lines ([`draw_beats`]), another setting, are drawn the same way, before the
//! chords: a fainter line at every beat of the tempo map, the bar's first in a color of its own.

use pm_song::{Beat, Parts, Song, TempoMap, detect_parts, struck_parts};
use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FRect, WindowCanvas};

use crate::text::Text;
use crate::view::{Frame, note_letter_reach};

/// Which chords the lanes show.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RollChords {
    /// None.
    #[default]
    Off,
    /// The song's own chart, its chord marks as written, on every lane.
    Chart,
    /// The chords detected from [the chord part](crate::Shown::chord_part)'s notes, the same on
    /// every lane, each line at the beat it is named from.
    Part,
    /// Chords detected from each part's own notes, each line at the beat the chord is named from.
    Detected,
    /// As [`RollChords::Detected`], each line where the chord's notes are struck.
    Struck,
}

impl RollChords {
    /// Every choice, in the order the Settings list cycles through them.
    pub const ALL: [RollChords; 5] = [
        RollChords::Off,
        RollChords::Chart,
        RollChords::Part,
        RollChords::Detected,
        RollChords::Struck,
    ];

    /// The choice's name in `settings.json` and for `--roll-chords`.
    pub fn name(self) -> &'static str {
        match self {
            RollChords::Off => "off",
            RollChords::Chart => "chart",
            RollChords::Part => "part",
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
pub(crate) const LINGER_US: u64 = 2_000_000;
/// Room between a name and the line under it, and either edge of its plate, in pixels.
const PAD: f32 = 3.0;
/// A chord name's size against the main text size: two steps below the note names in the boxes,
/// so it reads without standing out over them. Every name is drawn at this size, however long it
/// is: a name shrunk to fit a width cannot be read at a glance, which is all a name is for.
const NAME_SCALE: f32 = 0.7;
/// The plate under a name on a lane: the stage's dark, half-clear, so the notes under it still
/// read and the name over it stands away from them.
const NAME_PLATE: Color = Color::RGBA(12, 14, 22, 170);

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

/// The chords detected for each part of `parts`, transposed by `transpose`, as the lanes label
/// them, by part number: at each change's start, and where each change is struck; and how long
/// each part names a chord, in microseconds, to choose between the parts on one lane.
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

/// Draws `name` in the top-right corner of `frame`'s lane, in `text`'s size, on a [`PLATE`],
/// ending short of [`Frame::corner_clear`] (the lane's "⋯" button); not on a lane too narrow for
/// it.
pub(crate) fn draw_last(
    canvas: &mut WindowCanvas,
    text: &Text,
    frame: &Frame,
    name: &str,
) -> Result<(), sdl3::Error> {
    let Some(plate) = last_plate(frame, (text.width(name), text.line_height())) else {
        return Ok(());
    };
    canvas.set_blend_mode(BlendMode::Blend);
    canvas.set_draw_color(PLATE);
    canvas.fill_rect(plate)?;
    canvas.set_blend_mode(BlendMode::None);
    text.draw_scaled(canvas, name, plate.x + PAD, plate.y, LAST, 1.0)
}

/// Where [`draw_last`] puts the plate of a name `(w, h)` in size: at the top right of `frame`'s
/// lane, ending [`PAD`] short of [`Frame::corner_clear`]. `None` where the lane is too narrow.
fn last_plate(frame: &Frame, (w, h): (f32, f32)) -> Option<FRect> {
    let (left, right) = frame.keyboard.edges();
    let right = right - frame.corner_clear;
    let plate = FRect::new(right - w - 3.0 * PAD, frame.top + PAD, w + 2.0 * PAD, h);
    (plate.x >= left + PAD).then_some(plate)
}

/// Where the names of `marks` (by time, as `(start, end, name)`) go along the top of a staff
/// lane running from `left` to `right`, time across it as `x_of` says: as `(x, index)` into
/// `marks`, each at its start, as a chord over lyrics goes over the syllable sung when it starts.
/// The chord still sounding at the left edge is pinned there, so the lane always says what is
/// played; a chord over before it is left out. **None overlaps the one before**: a quick change
/// is pushed right, `gap` after it. None runs past `right`, nor any after it. `width` measures a
/// name; an empty name is left out.
pub(crate) fn along_staff<S: AsRef<str>>(
    marks: &[(u64, u64, S)],
    x_of: impl Fn(u64) -> f32,
    width: impl Fn(&str) -> f32,
    (left, right): (f32, f32),
    gap: f32,
) -> Vec<(f32, usize)> {
    let mut placed = Vec::new();
    let mut free = left;
    for (i, (start, end, name)) in marks.iter().enumerate() {
        let name = name.as_ref();
        if name.is_empty() || x_of(*end) <= left {
            continue;
        }
        let x = x_of(*start).max(free);
        let w = width(name);
        if x + w > right {
            break;
        }
        placed.push((x, i));
        free = x + w + gap;
    }
    placed
}

/// Where the name of each of `marks` (by time) is drawn: the height it stands on, from `y_of`,
/// and whether it is drawn there, `label_h` high. A name is left out when it would go above `top`,
/// or over the name drawn before it (the chord before, lower down).
///
/// **No name goes below `floor`**, the height just over the letters of the notes at the play
/// line: a name falls with its line down to it and waits there, so it never covers the notes to
/// play, as when wait mode stops with them on the line. Only the last to reach the floor waits
/// there, and only until the next name falling onto it would cover it.
pub(crate) fn placed<'a>(
    marks: impl Iterator<Item = (u64, &'a str)>,
    y_of: impl Fn(u64) -> f32,
    (top, floor): (f32, f32),
    label_h: f32,
) -> Vec<(f32, Option<&'a str>)> {
    let at: Vec<(f32, &str)> = marks.map(|(t, name)| (y_of(t).min(floor), name)).collect();
    let waiting = at.iter().rposition(|m| m.0 >= floor);
    let mut lowest_free = f32::INFINITY;
    at.iter()
        .enumerate()
        .map(|(i, &(y, name))| {
            let label_top = y - PAD - label_h;
            let named = label_top >= top
                && match waiting {
                    Some(w) if i < w => false,
                    // Gone once the next name reaches it.
                    Some(w) if i == w => at.get(i + 1).is_none_or(|n| n.0 - PAD <= label_top),
                    _ => y - PAD <= lowest_free,
                };
            if named {
                lowest_free = label_top;
            }
            (y, named.then_some(name))
        })
        .collect()
}

/// Where the names of `marks` (by time, as `(start, end, name)`) go on `frame`'s lane: each
/// one's plate, at the lane's left, with the name it holds. Drawn over the notes, so
/// `Screen::draw_notes` asks for them first and leaves off the letter of a note they cover.
pub(crate) fn name_boxes<'a, S: AsRef<str>>(
    text: &Text,
    frame: &Frame,
    marks: &'a [(u64, u64, S)],
    map: &TempoMap,
) -> Vec<(FRect, &'a str)> {
    let (left, _) = frame.keyboard.edges();
    let h = text.line_height() * NAME_SCALE;
    let floor = frame.line_y - note_letter_reach(frame.keyboard.white_width());
    placed(
        shown_marks(frame, marks, map)
            .into_iter()
            .map(|(t, name, _)| (t, name)),
        |t| frame.y_of(t),
        (frame.top, floor),
        h,
    )
    .into_iter()
    .filter_map(|(y, name)| {
        let name = name?;
        let w = text.width(name) * NAME_SCALE + 2.0 * PAD;
        Some((FRect::new(left, y - PAD - h, w, h), name))
    })
    .collect()
}

/// The marks of `marks` `frame` shows, with their repeats ([`with_repeats`]): those below the hit
/// line too, still falling to the keys as the notes do ([`Frame::past_us`]).
fn shown_marks<'a, S: AsRef<str>>(
    frame: &Frame,
    marks: &'a [(u64, u64, S)],
    map: &TempoMap,
) -> Vec<(u64, &'a str, bool)> {
    let from = frame.now_us.saturating_sub(frame.past_us());
    let until = frame.now_us + frame.lookahead_us;
    with_repeats(
        in_view(marks, from, until),
        &map.beats,
        frame.lookahead_us / 2,
        (from, until),
    )
}

/// The beats of `beats` in view between `from_us` and `until_us`.
pub(crate) fn beats_in_view(beats: &[Beat], from_us: u64, until_us: u64) -> &[Beat] {
    let first = beats.partition_point(|b| b.time_us < from_us);
    let last = beats.partition_point(|b| b.time_us <= until_us);
    &beats[first..last.max(first)]
}

/// Draws a line across `frame`'s lane at each beat of `map` in view that a player counts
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
/// does over a lane: the drum strip has them too.
pub(crate) fn draw_beats_across(
    canvas: &mut WindowCanvas,
    frame: &Frame,
    map: &TempoMap,
    (left, right): (f32, f32),
) -> Result<(), sdl3::Error> {
    canvas.set_blend_mode(BlendMode::Blend);
    let from = frame.now_us.saturating_sub(frame.past_us());
    let in_view = beats_in_view(&map.beats, from, frame.now_us + frame.lookahead_us);
    for beat in in_view.iter().filter(|b| map.is_counted(b)) {
        canvas.set_draw_color(if beat.is_downbeat() { DOWNBEAT } else { BEAT });
        let y = frame.y_of(beat.time_us);
        canvas.fill_rect(FRect::new(left, y - 1.0, right - left, 1.0))?;
    }
    canvas.set_blend_mode(BlendMode::None);
    Ok(())
}

/// Draws `layer` of `marks` (by time, as `(start, end, name)`) on `frame`'s lane: the lines, or
/// the names in `text` at [`NAME_SCALE`], each on its [`NAME_PLATE`] at the lane's left, where
/// [`name_boxes`] puts them; a chord held for more than half the lane named again at the bars of
/// `map` ([`with_repeats`]); with `last`, the chord that last reached the keyboard named in the
/// lane's top-right corner too ([`draw_last`]).
pub(crate) fn draw<S: AsRef<str>>(
    canvas: &mut WindowCanvas,
    (text, layer): (&Text, Layer),
    frame: &Frame,
    marks: &[(u64, u64, S)],
    (map, last): (&TempoMap, bool),
) -> Result<(), sdl3::Error> {
    if layer == Layer::Lines {
        let (left, right) = frame.keyboard.edges();
        canvas.set_blend_mode(BlendMode::Blend);
        canvas.set_draw_color(LINE);
        for (t, _, _) in shown_marks(frame, marks, map).iter().filter(|m| m.2) {
            let y = frame.y_of(*t);
            canvas.fill_rect(FRect::new(left, y - 1.0, right - left, 1.0))?;
        }
        canvas.set_blend_mode(BlendMode::None);
        return Ok(());
    }
    for (plate, name) in name_boxes(text, frame, marks, map) {
        canvas.set_blend_mode(BlendMode::Blend);
        canvas.set_draw_color(NAME_PLATE);
        canvas.fill_rect(plate)?;
        canvas.set_blend_mode(BlendMode::None);
        text.draw_scaled(canvas, name, plate.x + PAD, plate.y, LABEL, NAME_SCALE)?;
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
    fn a_staffs_chord_names_go_at_their_start_the_sounding_one_pinned_none_overlapping() {
        // A second is 100 pixels; the lane runs from 0 to 500; a name is 10 pixels a letter.
        let x_of = |t: u64| (t as f32 / 10_000.0) - 100.0;
        let width = |name: &str| name.len() as f32 * 10.0;
        let s = 1_000_000;
        let marks = [
            (0, s / 2, "Am"),                 // over before the left edge
            (s / 2, 3 * s, "C"),              // sounding at the left edge: pinned there
            (3 * s, 3 * s + s / 10, "G7"),    // a quick change...
            (3 * s + s / 10, 5 * s, "F"),     // ...pushes the next right
            (5 * s, 6 * s, ""),               // no name
            (5 * s + s / 2, 7 * s, "Bbmaj7"), // would run past the right edge
            (6 * s, 7 * s, "E"),              // and so is every one after it
        ];
        let placed = along_staff(&marks, x_of, width, (0.0, 500.0), 5.0);
        assert_eq!(placed, vec![(0.0, 1), (200.0, 2), (225.0, 3)]);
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
    fn with_the_hit_line_a_chord_falls_on_past_it_to_the_keys() {
        use crate::keyboard::{KeyRange, Keyboard};
        use crate::view::DrumTrack;
        let keyboard = Keyboard::within(
            KeyRange {
                first: 48,
                last: 72,
            },
            0.0,
            300.0,
        );
        // The line at 400, the keys at 500: a lookahead of 1 s above, 250 ms below.
        let frame = Frame {
            keyboard: &keyboard,
            top: 0.0,
            hit_y: 500.0,
            line_y: 400.0,
            now_us: 1_000_000,
            lookahead_us: 1_000_000,
            drums: None,
            muted_tracks: [false; DrumTrack::ALL.len()],
            names: true,
            repeated_names: true,
            chord_labels: &[],
            corner_clear: 0.0,
        };
        let marks = [
            (600_000u64, 700_000, "C"),
            (900_000, 1_000_000, "Am/E"),
            (1_500_000, 1_600_000, "G"),
        ];
        let map = TempoMap::default();
        let shown: Vec<_> = shown_marks(&frame, &marks, &map)
            .into_iter()
            .map(|(t, name, _)| (t, name))
            .collect();
        assert_eq!(
            shown,
            [(900_000, "Am/E"), (1_500_000, "G")],
            "100 ms past the line, still falling; 400 ms past it, gone"
        );
        // Without the line, it is gone as soon as it reaches the keys.
        let plain = Frame {
            line_y: 500.0,
            ..frame
        };
        let shown: Vec<_> = shown_marks(&plain, &marks, &map);
        assert_eq!(shown, [(1_500_000, "G", true)]);
    }

    #[test]
    fn the_last_chord_ends_short_of_the_lanes_more_button() {
        use crate::keyboard::{KeyRange, Keyboard};
        use crate::view::DrumTrack;
        let keyboard = Keyboard::within(
            KeyRange {
                first: 48,
                last: 72,
            },
            0.0,
            300.0,
        );
        let frame = Frame {
            keyboard: &keyboard,
            top: 0.0,
            hit_y: 500.0,
            line_y: 500.0,
            now_us: 0,
            lookahead_us: 1_000_000,
            drums: None,
            muted_tracks: [false; DrumTrack::ALL.len()],
            names: false,
            repeated_names: false,
            chord_labels: &[],
            corner_clear: 0.0,
        };
        let right = keyboard.edges().1;
        let plate = last_plate(&frame, (40.0, 20.0)).expect("room for it");
        assert_eq!(
            plate.x + plate.w,
            right - PAD,
            "in the corner, with no button"
        );
        let cleared = Frame {
            corner_clear: 30.0,
            ..frame
        };
        let plate = last_plate(&cleared, (40.0, 20.0)).expect("room for it");
        assert_eq!(
            plate.x + plate.w,
            right - 30.0 - PAD,
            "short of the button, as far from it as from the edge"
        );
        let narrow = Frame {
            corner_clear: right - 50.0,
            ..frame
        };
        assert!(
            last_plate(&narrow, (40.0, 20.0)).is_none(),
            "a lane with no room beside the button has none"
        );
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
        // No floor in reach: the names as they fall.
        let placed = placed(marks.into_iter(), y_of, (0.0, f32::INFINITY), 12.0);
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

    #[test]
    fn a_name_waits_above_the_notes_at_the_play_line_until_the_next_reaches_it() {
        // One pixel a microsecond, falling to 1000 at 0: the play line; the notes' letters
        // reach 40 above it.
        let y_of = |t: u64| 1_000.0 - t as f32;
        let floor = 960.0;
        // As wait mode stops with C on the line: it waits over the notes' letters, not on them.
        let placed_at =
            |marks: &[(u64, &'static str)]| placed(marks.iter().copied(), y_of, (0.0, floor), 12.0);
        assert_eq!(
            placed_at(&[(0, "C"), (500, "G")]),
            [(960.0, Some("C")), (500.0, Some("G"))]
        );
        // Of two past the floor, the later waits there; the earlier is gone.
        assert_eq!(
            placed_at(&[(0, "C"), (20, "Am"), (500, "G")]),
            [(960.0, None), (960.0, Some("Am")), (500.0, Some("G"))]
        );
        // The next name falling onto it takes its place.
        assert_eq!(
            placed_at(&[(0, "C"), (50, "G")]),
            [(960.0, None), (950.0, Some("G"))]
        );
    }
}
