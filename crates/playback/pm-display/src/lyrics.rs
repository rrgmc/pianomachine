//! Lyrics in a row of their own above the falling notes, so no word hides a note: one line of
//! text, the line being sung on one side and the next already waiting on the other, alternating
//! left and right as KaraokeMachine alternates its two rows, and a wipe crossing each syllable as
//! it is sung. A line too long for half the row is drawn alone, centered.
//!
//! With chords on, the chord symbols the song marks, or the chords found in its chord part, are
//! drawn in a smaller line above the words, each over the letter sung when it starts, as a lead
//! sheet writes them.
//!
//! On a lane of their own (the Lyrics line alone on a lane) they are drawn as KaraokeMachine
//! draws them: two rows, one above the other, each line centered and shrunk to fit the lane's
//! width, the even lines on the first row and the odd on the second
//! ([`draw_lyrics_lane`]).
//!
//! [`visible`] decides which lines are due and how far the wipe has gone, [`arrange`] where
//! each goes in the row, [`fit`] where and how large in a lane, and [`chords_over`] where a
//! line's chords go over it, with no SDL, so each is tested on its own; [`draw_lyrics`] and
//! [`draw_lyrics_lane`] turn that into pixels, measuring each syllable so the wipe stays on the
//! words.

use pm_song::{ChordMark, LyricLine, Song};
use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FRect, WindowCanvas};

use crate::fretted::LaneCapo;
use crate::sheet::SheetView;
use crate::text::Text;

/// Which chords are drawn over the lyrics: none, the song's own chart, or the chords found in its
/// chord part.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LyricChords {
    /// None.
    #[default]
    Off,
    /// The chord symbols the song marks, as written.
    Chart,
    /// The chords detected from [the song's chord part](crate::Shown::chord_part), in English
    /// and transposed with the song.
    Part,
}

impl LyricChords {
    /// Every choice, in the order the View panel offers them.
    pub const ALL: [LyricChords; 3] = [LyricChords::Off, LyricChords::Chart, LyricChords::Part];

    /// The choice's name in `settings.json` and for `--chords`.
    pub fn name(self) -> &'static str {
        match self {
            LyricChords::Off => "off",
            LyricChords::Chart => "chart",
            LyricChords::Part => "part",
        }
    }

    /// The choice named `name`, as [`LyricChords::name`] gives it.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.name() == name)
    }
}

/// The lyrics as a frame shows them.
#[derive(Debug, Clone, Copy)]
pub struct LyricsView<'a> {
    /// The font, larger than the rest of the text.
    pub font: &'a Text,
    /// The chords drawn over the words, by time: the song's own chart, or the chords found in
    /// its chord part; `None` draws none.
    pub chords: Option<&'a [ChordMark]>,
    /// Whether the lyrics above the notes take two lines, one above the other, instead of one
    /// line side by side.
    pub two_lines: bool,
    /// The lyrics' lane drawn as [a chord sheet](crate::sheet), and how; `None` draws the two
    /// rows there.
    pub sheet: Option<SheetView<'a>>,
    /// The capo of the lyrics' lane, whose two rows name the chords as the shapes held behind it.
    /// The lyrics above the notes are for everyone and keep the chords as they are.
    pub capo: LaneCapo,
    /// Whether `chords` are the song's chart, which names them as the file writes them whatever
    /// the transpose.
    pub written: bool,
}

/// Room above and below the line in the lyrics row, in pixels.
const ROW_PAD: f32 = 6.0;

/// Room kept at each end of a half of the row, in pixels.
const MARGIN: f32 = 16.0;

/// The row's background, a shade darker than the falling area's.
pub(crate) const ROW_BACKGROUND: Color = Color::RGB(10, 10, 14);

/// A line further ahead than this is not shown yet: an instrumental shows no words.
const LEAD_US: u64 = 6_000_000;

/// Text not yet sung.
pub(crate) const PENDING: Color = Color::RGB(240, 240, 245);
/// Text sung: the wipe's color, KaraokeMachine's amber.
pub(crate) const SUNG: Color = Color::RGB(255, 193, 7);
/// The line waiting on the other side, dimmer so the eye knows which is being sung.
pub(crate) const WAITING: Color = Color::RGB(150, 150, 160);
/// Chord symbols over the line being sung: apart from the words' white and amber.
pub(crate) const CHORD: Color = Color::RGB(110, 200, 255);
/// Chord symbols over the line waiting.
pub(crate) const CHORD_WAITING: Color = Color::RGB(70, 125, 160);

/// A half of the lyrics row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The left half: even lines.
    Left,
    /// The right half: odd lines.
    Right,
}

impl Side {
    /// The side line `index` of a song takes: even lines left, odd lines right.
    fn of(index: usize) -> Self {
        if index.is_multiple_of(2) {
            Self::Left
        } else {
            Self::Right
        }
    }
}

/// A line due on the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VisibleLine {
    /// Index in [`Song::lyrics`].
    pub index: usize,
    /// The side it takes: lines alternate between the two.
    pub side: Side,
    /// Whether it is the line being sung, or about to be.
    pub current: bool,
    /// Syllables fully sung.
    pub sung: usize,
    /// How far through the next syllable the wipe is, 0 to 1.
    pub progress: f32,
}

/// The lines due at `now_us`: the current one and the next, each on its side.
pub fn visible(song: &Song, now_us: u64) -> Vec<VisibleLine> {
    let Some(current) = song.lyric_line_at(now_us) else {
        return Vec::new();
    };
    let line = &song.lyrics[current];
    if line.start_us > now_us + LEAD_US {
        return Vec::new();
    }
    let (sung, progress) = wipe(line, now_us);
    let mut lines = vec![VisibleLine {
        index: current,
        side: Side::of(current),
        current: true,
        sung,
        progress,
    }];
    if let Some(next) = song.lyrics.get(current + 1)
        && next.start_us <= now_us + LEAD_US * 2
    {
        lines.push(VisibleLine {
            index: current + 1,
            side: Side::of(current + 1),
            current: false,
            sung: 0,
            progress: 0.0,
        });
    }
    lines
}

/// How far the wipe has crossed `line` at `now_us`: syllables done, and the fraction of the next.
pub(crate) fn wipe(line: &LyricLine, now_us: u64) -> (usize, f32) {
    let sung = line
        .syllables
        .iter()
        .take_while(|s| s.end_us <= now_us)
        .count();
    let progress = line.syllables.get(sung).map_or(0.0, |s| {
        if now_us <= s.start_us || s.end_us <= s.start_us {
            0.0
        } else {
            (now_us - s.start_us) as f32 / (s.end_us - s.start_us) as f32
        }
    });
    (sung, progress.clamp(0.0, 1.0))
}

/// Where each of `lines` starts in a row `row_w` wide, measured `widths`; `None` leaves it out.
///
/// A line that fits half the row goes in the middle of its side; one that does not is centered
/// alone, and the line waiting is then left out, so the row is only ever one line of text. A line
/// keeps its place while it waits and while it is sung.
pub fn arrange(lines: &[VisibleLine], widths: &[f32], row_w: f32) -> Vec<Option<f32>> {
    let half = row_w / 2.0;
    let fits = |w: f32| w + 2.0 * MARGIN <= half;
    let all_fit = widths.iter().all(|&w| fits(w));
    lines
        .iter()
        .zip(widths)
        .map(|(line, &w)| {
            if fits(w) {
                if !(line.current || all_fit) {
                    return None;
                }
                let left = match line.side {
                    Side::Left => 0.0,
                    Side::Right => half,
                };
                Some(left + (half - w) / 2.0)
            } else if line.current {
                Some(((row_w - w) / 2.0).max(MARGIN))
            } else {
                None
            }
        })
        .collect()
}

/// Where the chords of `marks` (by time) go over line `index` of `song`: each symbol, and how far
/// into the line's text it starts, as `width` measures text.
///
/// **A chord goes over the letter sung when it starts**, a lead sheet's way: over the syllable
/// sung then, as far into it as the chord is into the syllable's time, so a chord changing on a
/// long held vowel sits over that vowel; one that starts in a pause after a syllable goes over the
/// next. One that starts before the line, and still sounds when it does, goes at its start, unless
/// another starts on the first syllable, so the line always says what to play. **None overlaps
/// the one before**: a quick change is pushed right, a space after it.
pub fn chords_over<'a>(
    song: &Song,
    marks: &'a [ChordMark],
    index: usize,
    width: impl Fn(&str) -> f32,
) -> Vec<(f32, &'a str)> {
    let Some(line) = song.lyrics.get(index) else {
        return Vec::new();
    };
    // The syllable a chord at `time_us` goes over, and how many of its letters come before it.
    let letter_at = |time_us: u64| -> (usize, usize) {
        let syllable = line
            .syllables
            .iter()
            .take_while(|s| s.start_us <= time_us)
            .count()
            .saturating_sub(1);
        let Some(sung) = line.syllables.get(syllable) else {
            return (0, 0);
        };
        if time_us >= sung.end_us && syllable + 1 < line.syllables.len() {
            return (syllable + 1, 0);
        }
        let lead = sung.text.chars().take_while(|c| c.is_whitespace()).count();
        let letters = sung.text.chars().count() - lead;
        let span = sung.end_us.saturating_sub(sung.start_us);
        if letters == 0 || span == 0 || time_us <= sung.start_us {
            return (syllable, 0);
        }
        let into = (time_us - sung.start_us) as f64 / span as f64;
        let letter = ((into * letters as f64) as usize).min(letters - 1);
        (syllable, if letter == 0 { 0 } else { lead + letter })
    };
    let inside: Vec<&ChordMark> = marks
        .iter()
        .filter(|m| m.time_us >= line.start_us && m.time_us < line.end_us)
        .collect();
    let mut placed: Vec<((usize, usize), &str)> = Vec::new();
    let first_on_start = inside
        .first()
        .is_some_and(|m| letter_at(m.time_us) == (0, 0));
    if !first_on_start
        && let Some(sounding) = marks.iter().rev().find(|m| m.time_us < line.start_us)
    {
        placed.push(((0, 0), sounding.symbol.as_str()));
    }
    placed.extend(
        inside
            .iter()
            .map(|m| (letter_at(m.time_us), m.symbol.as_str())),
    );

    let gap = width(" ");
    let mut end = f32::NEG_INFINITY;
    placed
        .into_iter()
        .map(|((syllable, letter), symbol)| {
            let mut before: String = line.syllables[..syllable]
                .iter()
                .map(|s| s.text.as_str())
                .collect();
            if let Some(sung) = line.syllables.get(syllable) {
                before.extend(sung.text.chars().take(letter));
            }
            let x = width(&before).max(end);
            end = x + width(symbol) + gap;
            (x, symbol)
        })
        .collect()
}

/// How a line `width` pixels wide is drawn across `room` pixels: where it starts and at what
/// scale, centered, and shrunk to fit with [`MARGIN`] either side when it is wider; never
/// enlarged.
#[must_use]
pub fn fit(width: f32, room: f32) -> (f32, f32) {
    let inside = (room - 2.0 * MARGIN).max(1.0);
    let scale = if width > inside { inside / width } else { 1.0 };
    ((room - width * scale) / 2.0, scale)
}

/// The height of one line of lyrics in `font`, with a line for chords over it when `chords` is
/// on.
fn one_row_height(font: &Text, chords: bool) -> f32 {
    font.line_height() + 2.0 * ROW_PAD + if chords { chord_height(font) } else { 0.0 }
}

/// The height of the lyrics row above the notes for lyrics drawn in `font`, with a line for
/// chords over them when `chords` is on, and two stacked lines when `two_lines` is on.
pub fn row_height(font: &Text, chords: bool, two_lines: bool) -> f32 {
    let one = one_row_height(font, chords);
    if two_lines { 2.0 * one } else { one }
}

/// The height of the line of chords over lyrics drawn in `font`.
fn chord_height(font: &Text) -> f32 {
    font.small().line_height()
}

/// Draws the lyrics of `song` at `now_us` as two stacked lines across `rect.w`, starting at `first`
/// vertically: even lines on the top row and odd on the bottom, each centered and shrunk on its own
/// to fit `rect.w`.
fn draw_two_rows(
    canvas: &mut WindowCanvas,
    view: LyricsView,
    song: &Song,
    now_us: u64,
    rect: FRect,
    first: f32,
) -> Result<(), sdl3::Error> {
    let font = view.font;
    let chords = view.chords.filter(|c| !c.is_empty());
    let chord_h = if chords.is_some() {
        chord_height(font)
    } else {
        0.0
    };
    let row_h = one_row_height(font, chords.is_some());
    for visible in visible(song, now_us) {
        let line = &song.lyrics[visible.index];
        let text = line.text();
        let row = match visible.side {
            Side::Left => 0.0,
            Side::Right => 1.0,
        };
        let (at, scale) = fit(font.width(&text), rect.w);
        let x = rect.x + at;
        let chord_y = first + row * row_h + ROW_PAD;
        let y = chord_y + chord_h * scale;
        if let Some(marks) = chords {
            let ink = if visible.current {
                CHORD
            } else {
                CHORD_WAITING
            };
            for (from, symbol) in chords_over(song, marks, visible.index, |t| font.width(t)) {
                font.small()
                    .draw_scaled(canvas, symbol, x + from * scale, chord_y, ink, scale)?;
            }
        }
        if !visible.current {
            font.draw_scaled(canvas, &text, x, y, WAITING, scale)?;
            continue;
        }
        font.draw_scaled(canvas, &text, x, y, PENDING, scale)?;
        let done: String = line.syllables[..visible.sung]
            .iter()
            .map(|s| s.text.as_str())
            .collect();
        let mut sung_w = font.width(&done);
        if let Some(next) = line.syllables.get(visible.sung) {
            sung_w += font.width(&next.text) * visible.progress;
        }
        let sung_w = sung_w * scale;
        if sung_w > 0.0 {
            let previous = canvas.clip_rect();
            canvas.set_clip_rect(sdl3::rect::Rect::new(
                x as i32,
                y as i32,
                sung_w.ceil() as u32,
                (font.line_height() * scale).ceil() as u32 + 4,
            ));
            let drawn = font.draw_scaled(canvas, &text, x, y, SUNG, scale);
            canvas.set_clip_rect(previous);
            drawn?;
        }
    }
    Ok(())
}

/// Draws the lyrics of `song` at `now_us` in `rect`, a lane they have to themselves:
/// KaraokeMachine's two rows, a little above the middle, the even lines on the first and the odd
/// on the second, so a line keeps its row from waiting to sung. Each line is centered and shrunk
/// on its own to the lane's width, so a long line never shrinks the other.
pub fn draw_lyrics_lane(
    canvas: &mut WindowCanvas,
    view: LyricsView,
    song: &Song,
    now_us: u64,
    rect: FRect,
) -> Result<(), sdl3::Error> {
    canvas.set_blend_mode(BlendMode::None);
    canvas.set_draw_color(ROW_BACKGROUND);
    canvas.fill_rect(rect)?;
    let chords = view.chords.is_some_and(|c| !c.is_empty());
    let row_h = one_row_height(view.font, chords);
    // Both rows together, their middle at two fifths of the lane, where the eye rests.
    let block = 2.0 * row_h;
    let first = (rect.y + rect.h * 0.4 - block / 2.0).max(rect.y);
    draw_two_rows(canvas, view, song, now_us, rect, first)
}

/// Draws the lyrics of `song` at `now_us` in `row`, the row kept for them above the notes.
pub fn draw_lyrics(
    canvas: &mut WindowCanvas,
    view: LyricsView,
    song: &Song,
    now_us: u64,
    row: FRect,
) -> Result<(), sdl3::Error> {
    canvas.set_blend_mode(BlendMode::None);
    canvas.set_draw_color(ROW_BACKGROUND);
    canvas.fill_rect(row)?;
    if view.two_lines {
        return draw_two_rows(canvas, view, song, now_us, row, row.y);
    }

    let lines = visible(song, now_us);
    if lines.is_empty() {
        return Ok(());
    }
    let font = view.font;
    let line_h = font.line_height();
    let texts: Vec<String> = lines.iter().map(|l| song.lyrics[l.index].text()).collect();
    let widths: Vec<f32> = texts.iter().map(|t| font.width(t)).collect();
    let chords = view.chords.filter(|c| !c.is_empty());
    let chord_h = if chords.is_some() {
        chord_height(font)
    } else {
        0.0
    };
    let chord_y = row.y + ROW_PAD;
    let y = chord_y + chord_h;

    for ((visible, text), x) in lines
        .iter()
        .zip(&texts)
        .zip(arrange(&lines, &widths, row.w))
    {
        let Some(x) = x.map(|x| row.x + x) else {
            continue;
        };
        if let Some(marks) = chords {
            let small = font.small();
            let ink = if visible.current {
                CHORD
            } else {
                CHORD_WAITING
            };
            for (at, symbol) in chords_over(song, marks, visible.index, |t| font.width(t)) {
                small.draw(canvas, symbol, x + at, chord_y, ink)?;
            }
        }
        if !visible.current {
            font.draw(canvas, text, x, y, WAITING)?;
            continue;
        }
        font.draw(canvas, text, x, y, PENDING)?;
        // The wipe: the syllables sung, and the part of the next, measured in the font.
        let line = &song.lyrics[visible.index];
        let done: String = line.syllables[..visible.sung]
            .iter()
            .map(|s| s.text.as_str())
            .collect();
        let mut sung_w = font.width(&done);
        if let Some(next) = line.syllables.get(visible.sung) {
            sung_w += font.width(&next.text) * visible.progress;
        }
        if sung_w > 0.0 {
            let previous = canvas.clip_rect();
            canvas.set_clip_rect(sdl3::rect::Rect::new(
                x as i32,
                y as i32,
                sung_w.ceil() as u32,
                line_h.ceil() as u32 + 4,
            ));
            let drawn = font.draw(canvas, text, x, y, SUNG);
            canvas.set_clip_rect(previous);
            drawn?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pm_song::Syllable;

    fn line(syllables: &[(&str, u64, u64)]) -> LyricLine {
        let syllables: Vec<Syllable> = syllables
            .iter()
            .map(|&(text, start_us, end_us)| Syllable {
                text: text.to_owned(),
                start_us,
                end_us,
            })
            .collect();
        LyricLine {
            start_us: syllables[0].start_us,
            end_us: syllables[syllables.len() - 1].end_us,
            page: 0,
            syllables,
            contact_redacted: false,
        }
    }

    fn song() -> Song {
        Song {
            lyrics: vec![
                line(&[("Hel", 1_000, 2_000), ("lo", 2_000, 3_000)]),
                line(&[("world", 4_000, 5_000)]),
                line(&[("far", 30_000_000, 31_000_000)]),
            ],
            ..Song::default()
        }
    }

    fn due(index: usize, current: bool) -> VisibleLine {
        VisibleLine {
            index,
            side: Side::of(index),
            current,
            sung: 0,
            progress: 0.0,
        }
    }

    #[test]
    fn the_current_line_and_the_next_alternate_sides() {
        let song = song();
        let lines = visible(&song, 2_500);
        assert_eq!(lines.len(), 2);
        assert_eq!(
            (lines[0].index, lines[0].side, lines[0].current),
            (0, Side::Left, true)
        );
        assert_eq!((lines[0].sung, lines[0].progress), (1, 0.5));
        assert_eq!(
            (lines[1].index, lines[1].side, lines[1].current),
            (1, Side::Right, false)
        );
        let lines = visible(&song, 3_500);
        assert_eq!(
            (lines[0].index, lines[0].side),
            (1, Side::Right),
            "line 1 keeps its side"
        );
        assert_eq!((lines[0].sung, lines[0].progress), (0, 0.0), "not started");
        assert_eq!(lines.len(), 1, "the line after is too far ahead");
    }

    #[test]
    fn nothing_is_shown_long_before_a_line_or_after_the_last() {
        let song = song();
        assert!(visible(&song, 10_000).is_empty(), "an instrumental");
        assert_eq!(visible(&song, 25_000_000).len(), 1);
        assert!(visible(&song, 32_000_000).is_empty());
        assert!(visible(&Song::default(), 0).is_empty());
    }

    #[test]
    fn short_lines_share_the_row_each_on_its_side() {
        let lines = [due(2, true), due(3, false)];
        assert_eq!(
            arrange(&lines, &[100.0, 200.0], 1000.0),
            vec![Some(200.0), Some(650.0)],
            "each centered in its half"
        );
        let lines = [due(3, true), due(4, false)];
        assert_eq!(
            arrange(&lines, &[200.0, 100.0], 1000.0),
            vec![Some(650.0), Some(200.0)],
            "the line sung keeps the side it waited on"
        );
    }

    /// One unit of width per character.
    fn chars(text: &str) -> f32 {
        text.chars().count() as f32
    }

    fn mark(time_us: u64, symbol: &str) -> ChordMark {
        ChordMark {
            time_us,
            symbol: symbol.to_owned(),
        }
    }

    #[test]
    fn a_chord_goes_over_the_syllable_sung_when_it_starts() {
        let song = Song {
            lyrics: vec![line(&[
                ("Hel", 1_000, 2_000),
                ("lo ", 2_000, 3_000),
                ("world", 3_000, 5_000),
            ])],
            chord_marks: vec![mark(500, "C"), mark(3_200, "G7")],
            ..Song::default()
        };
        assert_eq!(
            chords_over(&song, &song.chord_marks, 0, chars),
            vec![(0.0, "C"), (6.0, "G7")],
            "C still sounds at the start; G7 over \"world\", six characters in"
        );

        let on_the_first = Song {
            chord_marks: vec![mark(500, "C"), mark(1_000, "Am"), mark(3_200, "G7")],
            ..song.clone()
        };
        assert_eq!(
            chords_over(&on_the_first, &on_the_first.chord_marks, 0, chars),
            vec![(0.0, "Am"), (6.0, "G7")],
            "a chord on the first syllable replaces the one sounding before"
        );

        let quick = Song {
            chord_marks: vec![mark(1_000, "Cmaj7"), mark(2_000, "G")],
            ..song.clone()
        };
        assert_eq!(
            chords_over(&quick, &quick.chord_marks, 0, chars),
            vec![(0.0, "Cmaj7"), (6.0, "G")],
            "pushed past the one before it, a space after"
        );

        assert!(chords_over(&Song::default(), &[], 0, chars).is_empty());
        let after = Song {
            chord_marks: vec![mark(9_000, "F")],
            ..song
        };
        assert!(
            chords_over(&after, &after.chord_marks, 0, chars).is_empty(),
            "nothing sounds yet"
        );
    }

    #[test]
    fn a_chord_goes_over_the_letter_sung_when_it_starts() {
        let song = Song {
            lyrics: vec![line(&[("Hel", 1_000, 2_000), (" world", 2_000, 7_000)])],
            ..Song::default()
        };
        // Three fifths into "world", held from 2 000 to 7 000: over its fourth letter, "l".
        let marks = [mark(1_000, "C"), mark(5_000, "G")];
        assert_eq!(
            chords_over(&song, &marks, 0, chars),
            vec![(0.0, "C"), (7.0, "G")],
            "\"Hel wor\" before it, its leading space counted"
        );
        // In a pause after a syllable: over the next.
        let paused = Song {
            lyrics: vec![line(&[("Hel", 1_000, 1_500), ("lo", 2_000, 3_000)])],
            ..Song::default()
        };
        assert_eq!(
            chords_over(&paused, &[mark(1_000, "C"), mark(1_800, "F")], 0, chars),
            vec![(0.0, "C"), (3.0, "F")]
        );
    }

    #[test]
    fn a_line_on_a_lane_is_centered_and_shrunk_only_to_fit() {
        // Narrower than the lane: centered, its own size.
        assert_eq!(fit(100.0, 300.0), (100.0, 1.0));
        // Wider than the lane less its margins: shrunk to them.
        let (at, scale) = fit(536.0, 300.0);
        assert!((scale - 0.5).abs() < 1e-6);
        assert!((at - MARGIN).abs() < 1e-4);
    }

    #[test]
    fn two_line_row_is_twice_as_tall() {
        let font = Text::debug();
        assert_eq!(
            row_height(&font, false, true),
            2.0 * row_height(&font, false, false)
        );
        assert_eq!(
            row_height(&font, true, true),
            2.0 * row_height(&font, true, false)
        );
    }

    #[test]
    fn a_line_too_long_for_its_half_is_shown_alone() {
        let lines = [due(0, true), due(1, false)];
        assert_eq!(
            arrange(&lines, &[600.0, 100.0], 1000.0),
            vec![Some(200.0), None],
            "the long line centered, the next left out"
        );
        assert_eq!(
            arrange(&lines, &[100.0, 600.0], 1000.0),
            vec![Some(200.0), None],
            "the short line on its side, the long one waits its turn"
        );
        assert_eq!(
            arrange(&lines[..1], &[1500.0], 1000.0),
            vec![Some(MARGIN)],
            "wider than the row: from its left end"
        );
    }
}
