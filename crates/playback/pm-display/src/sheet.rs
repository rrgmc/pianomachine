//! The lyrics as a chord sheet, the page a band rehearses from: every line of the words in its
//! place, the chords over the letters they are played on, and the line being sung highlighted
//! where it stands.
//!
//! Unlike the lyrics' other forms ([`crate::lyrics`]), which bring each line to the reader, a
//! sheet is one long page: the whole song in one column, laid out once, in letters as large as
//! the lane takes, a blank line between one line and the next. The page rolls up steadily as the
//! song plays, so the eye follows it as it follows paper.
//!
//! **Chords between the words have places too**: those played after a line's last word follow it
//! on the line, as chord sheets write a turnaround, and an intro, a solo or an ending is rows of
//! chords alone.
//!
//! [`arrange`] lays the song out and [`Sheet::offset`] says what is in sight, with no SDL, so each
//! is tested on its own; [`draw`] turns that into pixels.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use pm_song::{Chord, ChordMark, ChordRating, ChordSpan, KeySignature, Song};
use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FRect, WindowCanvas};
use sm_locale::Catalog;

use crate::lane::ChordsFrom;
use crate::lyrics::{
    CHORD, CHORD_WAITING, PENDING, ROW_BACKGROUND, SUNG, WAITING, chords_over, wipe,
};
use crate::text::Text;

/// What a sheet writes over the words.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct SheetLook {
    /// Where its chords come from. A song with no chart has them detected in place of
    /// [`ChordsFrom::Chart`].
    pub from: ChordsFrom,
    /// Whether they are written in short, as triads ([`Chord::plain`]).
    pub plain: bool,
}

/// A sheet to draw: its look, and the font of its words.
#[derive(Debug, Clone, Copy)]
pub struct SheetView<'a> {
    /// What it writes over the words.
    pub look: SheetLook,
    /// The font of the words, loaded at the largest size a sheet is drawn at: it is drawn smaller
    /// to fit.
    pub font: &'a Text,
}

/// The chords a sheet writes, named, and what its head says of them.
#[derive(Debug, Clone, Default)]
pub(crate) struct SheetChords {
    /// The chords by time, as written.
    pub marks: Vec<ChordMark>,
    /// Whether each of them is a guess, drawn dimmer.
    pub guesses: Vec<bool>,
    /// The song's key as it starts, transposed.
    pub key: Option<KeySignature>,
    /// Whether that key is estimated from the notes, the file writing none.
    pub key_guessed: bool,
    /// Where they came from, when there are any.
    pub from: ChordsFrom,
    /// How far they can be believed, when they were detected over the whole song.
    pub rating: Option<ChordRating>,
}

/// A song's chords as made for one look and one chord part, kept until either changes.
#[derive(Debug)]
pub(crate) struct KeptChords {
    pub look: SheetLook,
    pub part: Option<usize>,
    pub chords: Rc<SheetChords>,
}

/// The marks for `chords`, each of them given with whether it is a guess, and whether each mark is
/// one: spelled in the `key` at its time, in short when `plain`. One after another of the same
/// name are written once, a guess only when all of them are.
pub(crate) fn marks(
    chords: impl IntoIterator<Item = (ChordSpan, bool)>,
    key: impl Fn(u64) -> KeySignature,
    plain: bool,
) -> (Vec<ChordMark>, Vec<bool>) {
    let (mut out, mut guesses) = (Vec::new(), Vec::<bool>::new());
    let mut before: Option<(Chord, u64)> = None;
    for (span, guess) in chords {
        let chord = if plain {
            span.chord.plain()
        } else {
            span.chord
        };
        let held = before == Some((chord, span.start_us));
        before = Some((chord, span.end_us));
        if held {
            if let Some(all) = guesses.last_mut() {
                *all &= guess;
            }
            continue;
        }
        guesses.push(guess);
        out.push(ChordMark {
            time_us: span.start_us,
            symbol: chord.spelled(key(span.start_us)),
        });
    }
    (out, guesses)
}

/// The line over the sheet: its key, where its chords come from, and how far detected ones can be
/// believed.
pub(crate) fn head(words: &Catalog, chords: &SheetChords) -> String {
    let mut said: Vec<String> = Vec::new();
    if let Some(key) = chords.key {
        let tonic = Chord {
            root: ((i32::from(key.fifths) * 7 + if key.minor { 9 } else { 0 }).rem_euclid(12))
                as u8,
            kind: if key.minor {
                pm_song::ChordKind::Min
            } else {
                pm_song::ChordKind::Maj
            },
            bass: 0,
        };
        let name = Chord {
            bass: tonic.root,
            ..tonic
        }
        .spelled(key);
        let said_as = if chords.key_guessed {
            "sheet-key-estimated"
        } else {
            "sheet-key"
        };
        said.push(
            words
                .msg_with(said_as, &[("key", name.into())])
                .into_owned(),
        );
    }
    said.push(
        words
            .msg(match (chords.from, chords.rating) {
                _ if chords.marks.is_empty() => "sheet-no-chords",
                (ChordsFrom::Chart, _) => "sheet-from-chart",
                (ChordsFrom::ChordPart, _) => "sheet-from-chord-part",
                (ChordsFrom::Detected, Some(ChordRating::Good)) => "sheet-detected-good",
                (ChordsFrom::Detected, Some(ChordRating::Fair)) => "sheet-detected-fair",
                (ChordsFrom::Detected, _) => "sheet-detected-poor",
            })
            .into_owned(),
    );
    if chords.guesses.contains(&true) {
        said.push(words.msg("sheet-guesses").into_owned());
    }
    said.join("   ")
}

/// How the fonts measure, at full size.
pub(crate) struct Measure<'a> {
    /// A text's width in the words' font.
    pub words: &'a dyn Fn(&str) -> f32,
    /// A text's width in the chords' font.
    pub chord: &'a dyn Fn(&str) -> f32,
    /// A line's height in the words' font.
    pub word_h: f32,
    /// A line's height in the chords' font.
    pub chord_h: f32,
}

/// A chord in its place on a row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Placed {
    /// Where it starts, from the row's left, at full size.
    pub x: f32,
    /// Its place in the marks.
    pub mark: usize,
}

/// A row of the sheet.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Row {
    /// The line of words it holds, by its place in [`Song::lyrics`]; `None` for chords alone.
    pub line: Option<usize>,
    /// Its chords.
    pub chords: Vec<Placed>,
    /// When it starts: a click on it goes there.
    pub start_us: u64,
    /// How wide it is, at full size.
    pub width: f32,
    /// Its top, scaled.
    pub y: f32,
    /// Its height, scaled.
    pub h: f32,
}

/// A song laid out as a sheet.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Sheet {
    /// Its rows, by time.
    pub rows: Vec<Row>,
    /// How much smaller than full size it is drawn.
    pub scale: f32,
    /// Room under each row, scaled.
    pub gap: f32,
}

/// Room at each side of the sheet, as a share of its width.
const MARGIN: f32 = 0.07;
/// The least of it, in pixels.
const MARGIN_LEAST: f32 = 16.0;
/// How far past the words the highlight of a row reaches, in pixels.
const PAD: f32 = 8.0;
/// The blank line between two rows of words, in the words' line heights.
const LINE_GAP: f32 = 1.0;
/// Room under a row of chords alone, in the words' line heights.
const CHORDS_GAP: f32 = 0.5;
/// Room above a verse, over the blank line, in the words' line heights.
const VERSE_GAP: f32 = 1.0;
/// How many rows of words a sheet keeps in sight: a taller one has larger letters, up to the
/// font's own size.
const ROWS_IN_SIGHT: f32 = 5.5;
/// The smallest the letters are for the song's lines to fit across; a line still too long is
/// shrunk alone.
const SCALE_LEAST: f32 = 0.35;
/// The rows in a hundred that must fit across whole; the longest few are shrunk instead.
const ROWS_WHOLE: usize = 95;
/// The most chords written after a line's last word; more are rows of their own.
const TAIL_MOST: usize = 4;
/// A chord this little before a line starts is the line's own, played with its first word.
const LEADS_US: u64 = 400_000;
/// The longest a line's last syllable is sung, for its chords: one held through a turnaround has
/// the chords after this written after the word, where they can be read.
const HELD_US: u64 = 1_500_000;
/// A rest in the words this long starts a verse, where the file marks none.
const VERSE_REST_US: u64 = 5_000_000;
/// Lines a page of the file's own must hold on average to be a verse: some files turn the page at
/// every line.
const PAGE_LINES_LEAST: usize = 3;
/// How long the last row takes to come to the middle.
const LAST_US: u64 = 4_000_000;
/// The page moves at the mean pace of this long either side of now, so that a short line after a
/// long one does not jerk it.
const EVEN_US: u64 = 2_000_000;
/// How many places that mean takes on each side.
const EVEN_STEPS: u64 = 8;
/// How long the page takes to come back to the song from where a hand put it.
const RETURN_US: u64 = 1_000_000;
/// How long after a hand scrolled it the sheet follows the song again, by the song's own time: a
/// song paused stays where it was put.
const HAND_US: u64 = 6_000_000;

/// The room at each side of a sheet `w` wide.
fn margin(w: f32) -> f32 {
    (w * MARGIN).max(MARGIN_LEAST)
}

/// A row before it has a place, and whether a verse starts at it.
struct Loose {
    row: Row,
    verse: bool,
}

/// A chord played with no words.
struct Alone {
    /// Its place in the marks.
    mark: usize,
    /// When it starts.
    at_us: u64,
    /// How wide its name is, at full size.
    width: f32,
}

/// A stretch of chords with no words: an intro, a solo, an ending.
struct Interlude {
    /// The line of words it comes before; as many as there are for an ending.
    before: usize,
    /// Its chords, by time.
    chords: Vec<Alone>,
}

/// Lays `song` out on a sheet `size` pixels wide and high, with the chords of `marks`.
pub(crate) fn arrange(
    song: &Song,
    marks: &[ChordMark],
    measure: &Measure,
    (w, h): (f32, f32),
) -> Sheet {
    let (words, interludes) = rows(song, marks, measure);
    let mut widths: Vec<f32> = words.iter().map(|l| l.row.width).collect();
    widths.sort_by(f32::total_cmp);
    let widest = widths
        .get((widths.len() * ROWS_WHOLE / 100).min(widths.len().saturating_sub(1)))
        .copied()
        .unwrap_or(0.0)
        .max(measure.word_h * 8.0);
    let inside = (w - 2.0 * margin(w)).max(1.0);
    let row_h = measure.chord_h + measure.word_h * (1.0 + LINE_GAP);
    let scale = (h / (ROWS_IN_SIGHT * row_h))
        .min(inside / widest)
        .clamp(SCALE_LEAST, 1.0);
    flow(
        weave(&words, &interludes, measure, inside / scale),
        measure,
        scale,
    )
}

/// The rows of words of `song`, and the stretches of chords alone between them, each with the
/// line it comes before.
fn rows(song: &Song, marks: &[ChordMark], measure: &Measure) -> (Vec<Loose>, Vec<Interlude>) {
    let lines = &song.lyrics;
    let pages = lines.last().map_or(0, |l| usize::from(l.page)) + 1;
    let paged = pages > 1 && lines.len() >= pages * PAGE_LINES_LEAST;
    let within = |from: u64, until: u64| -> Vec<usize> {
        let first = marks.partition_point(|m| m.time_us < from);
        let last = marks.partition_point(|m| m.time_us < until);
        (first..last.max(first)).collect()
    };
    let interlude = |before: usize, chords: Vec<usize>| Interlude {
        before,
        chords: chords
            .into_iter()
            .map(|mark| Alone {
                mark,
                at_us: marks[mark].time_us,
                width: (measure.chord)(&marks[mark].symbol),
            })
            .collect(),
    };
    let mut interludes: Vec<Interlude> = Vec::new();
    if let Some(first) = lines.first() {
        let intro = within(0, first.start_us.saturating_sub(LEADS_US));
        interludes.push(interlude(0, intro));
    }
    let mut words = Vec::with_capacity(lines.len());
    for (i, line) in lines.iter().enumerate() {
        let next = lines.get(i + 1);
        let sung_us =
            (line.syllables.last()).map_or(line.end_us, |s| line.end_us.min(s.start_us + HELD_US));
        let sung = marks.partition_point(|m| m.time_us < sung_us);
        let over = chords_over(song, &marks[..sung], i, measure.words);
        // `over` is the chord sounding as the line starts, if it was struck before, then each
        // chord struck on the line.
        let inside = within(line.start_us, sung_us);
        let first = inside
            .first()
            .copied()
            .unwrap_or_else(|| marks.partition_point(|m| m.time_us < line.start_us));
        let first = first.saturating_sub(over.len() - inside.len().min(over.len()));
        let mut chords: Vec<Placed> = over
            .iter()
            .enumerate()
            .map(|(n, &(x, _))| Placed { x, mark: first + n })
            .collect();
        let mut width = (measure.words)(line.text().trim_end());
        let right = |c: &Placed| c.x + (measure.chord)(&marks[c.mark].symbol);
        width = chords.iter().map(right).fold(width, f32::max);
        let until = next.map_or(u64::MAX, |n| n.start_us.saturating_sub(LEADS_US));
        let after = within(sung_us, until);
        if after.len() <= TAIL_MOST {
            for mark in after {
                width += (measure.chord)("  ");
                let placed = Placed { x: width, mark };
                width = right(&placed);
                chords.push(placed);
            }
        } else {
            interludes.push(interlude(i + 1, after));
        }
        let verse = i > 0 && {
            let before = &lines[i - 1];
            if paged {
                line.page != before.page
            } else {
                line.start_us.saturating_sub(before.end_us) >= VERSE_REST_US
            }
        };
        words.push(Loose {
            row: Row {
                line: Some(i),
                chords,
                start_us: line.start_us,
                width,
                y: 0.0,
                h: 0.0,
            },
            verse,
        });
    }
    interludes.retain(|i| !i.chords.is_empty());
    (words, interludes)
}

/// The rows of words with the `interludes` between them, each broken into rows `room` wide. An
/// interlude stands apart from the words, as a verse does.
fn weave(
    words: &[Loose],
    interludes: &[Interlude],
    measure: &Measure,
    room: f32,
) -> Vec<(Row, bool)> {
    let mut out = Vec::with_capacity(words.len() + interludes.len());
    let mut interludes = interludes.iter().peekable();
    for at in 0..=words.len() {
        let mut apart = false;
        while let Some(interlude) = interludes.next_if(|i| i.before == at) {
            out.extend(chord_rows(interlude, measure, room));
            apart = true;
        }
        if let Some(loose) = words.get(at) {
            out.push((loose.row.clone(), loose.verse || apart));
        }
    }
    out
}

/// The chords of `interlude` as rows `room` wide.
fn chord_rows(interlude: &Interlude, measure: &Measure, room: f32) -> Vec<(Row, bool)> {
    let gap = (measure.chord)("    ");
    let mut rows: Vec<(Row, bool)> = Vec::new();
    for &Alone { mark, at_us, width } in &interlude.chords {
        let x = rows.last().map_or(0.0, |(r, _)| r.width + gap);
        match rows.last_mut() {
            Some((row, _)) if x + width <= room => {
                row.chords.push(Placed { x, mark });
                row.width = x + width;
            }
            last => {
                let verse = last.is_none();
                rows.push((
                    Row {
                        line: None,
                        chords: vec![Placed { x: 0.0, mark }],
                        start_us: at_us,
                        width,
                        y: 0.0,
                        h: 0.0,
                    },
                    verse,
                ));
            }
        }
    }
    rows
}

/// Lays `loose` out one under the other.
fn flow(loose: Vec<(Row, bool)>, measure: &Measure, scale: f32) -> Sheet {
    // A song with no chord keeps no room for them.
    let over = if loose.iter().any(|(row, _)| !row.chords.is_empty()) {
        measure.chord_h
    } else {
        0.0
    };
    let gap = measure.word_h * LINE_GAP * scale;
    let mut y = 0.0f32;
    let rows = loose
        .into_iter()
        .map(|(row, verse)| {
            if verse && y > 0.0 {
                y += measure.word_h * VERSE_GAP * scale;
            }
            let (h, under) = if row.line.is_some() {
                ((over + measure.word_h) * scale, gap)
            } else {
                (measure.chord_h * scale, measure.word_h * CHORDS_GAP * scale)
            };
            let placed = Row { y, h, ..row };
            y += h + under;
            placed
        })
        .collect();
    Sheet { rows, scale, gap }
}

impl Sheet {
    /// The row being sung or played at `now_us`: the last to have started, or the first before
    /// any has.
    pub fn row_at(&self, now_us: u64) -> usize {
        self.rows
            .partition_point(|r| r.start_us <= now_us)
            .saturating_sub(1)
    }

    /// The middle of row `row`, its blank line left out.
    fn middle(&self, row: usize) -> f32 {
        self.rows.get(row).map_or(0.0, |r| r.y + r.h / 2.0)
    }

    /// The first and the last place the sheet, `height` tall, stands: with its first row in the
    /// middle, blank over it, and with its last, blank under it.
    pub fn ends(&self, height: f32) -> (f32, f32) {
        let last = self.rows.len().saturating_sub(1);
        (
            self.middle(0) - height / 2.0,
            self.middle(last) - height / 2.0,
        )
    }

    /// The place on the page the song is at, at `now_us`: halfway between two rows as the second
    /// starts, and even from there to the next, so each row goes through its own middle halfway
    /// through its time.
    fn place(&self, now_us: u64) -> f32 {
        let row = self.row_at(now_us);
        let here = self.middle(row);
        let Some(start) = self.rows.get(row).map(|r| r.start_us) else {
            return 0.0;
        };
        let from = row
            .checked_sub(1)
            .map_or(here, |before| (self.middle(before) + here) / 2.0);
        let (to, until) = match self.rows.get(row + 1) {
            Some(next) => ((here + self.middle(row + 1)) / 2.0, next.start_us),
            None => (here, start + LAST_US),
        };
        let long = until.saturating_sub(start).max(1);
        let gone = now_us.saturating_sub(start).min(long);
        from + (to - from) * (gone as f64 / long as f64) as f32
    }

    /// Where the sheet, `height` tall, stands at `now_us`, following the song: with the row sung
    /// in the middle, give or take half a row. It depends on the song's time alone, so a seek
    /// needs nothing kept.
    pub fn offset(&self, now_us: u64, height: f32) -> f32 {
        let step = EVEN_US / EVEN_STEPS;
        let (mut sum, mut weights) = (0.0, 0.0);
        for i in 0..EVEN_STEPS {
            // The nearer to now, the more it counts.
            let weight = (EVEN_STEPS - i) as f32;
            let away = i * step;
            sum += weight * (self.place(now_us + away) + self.place(now_us.saturating_sub(away)));
            weights += 2.0 * weight;
        }
        sum / weights - height / 2.0
    }
}

/// Where a hand scrolled the sheet to.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Hand {
    offset: f32,
    /// The song's time when it did.
    at_us: u64,
}

impl Hand {
    /// How much of the hand's place the sheet keeps at `now_us`, from 1 to 0 as it goes back to
    /// the song; `None` once it is back, the song having gone on a while, or been sent back.
    fn holds(&self, now_us: u64) -> Option<f32> {
        let gone = now_us.checked_sub(self.at_us)?;
        let back = gone.saturating_sub(HAND_US);
        (back < RETURN_US).then(|| {
            let t = back as f32 / RETURN_US as f32;
            1.0 - t * t * (3.0 - 2.0 * t)
        })
    }
}

/// A sheet as the screen keeps it from frame to frame: laid out once for a size and its chords.
#[derive(Debug, Default)]
pub(crate) struct SheetState {
    /// What it was laid out for.
    laid_for: u64,
    sheet: Sheet,
    hand: Option<Hand>,
    /// Where the last frame drew it, and the song's time and its place then.
    drawn: Option<(FRect, u64, f32)>,
    /// Where each row in sight was drawn, and when it starts.
    spots: Vec<(FRect, u64)>,
}

fn inside(rect: &FRect, x: f32, y: f32) -> bool {
    x >= rect.x && x < rect.x + rect.w && y >= rect.y && y < rect.y + rect.h
}

impl SheetState {
    /// Forgets where the sheet was drawn, before a frame that may not draw it.
    pub fn forget(&mut self) {
        self.drawn = None;
        self.spots.clear();
    }

    /// When the row drawn at `(x, y)` starts: a click there goes to it.
    pub fn row_hit(&self, x: f32, y: f32) -> Option<u64> {
        self.spots
            .iter()
            .find(|(rect, _)| inside(rect, x, y))
            .map(|&(_, at)| at)
    }

    /// Whether the last frame drew the sheet at `(x, y)`.
    pub fn covers(&self, x: f32, y: f32) -> bool {
        self.drawn.is_some_and(|(rect, ..)| inside(&rect, x, y))
    }

    /// Scrolls the sheet by `pixels`, down when positive.
    pub fn scroll_by(&mut self, pixels: f32) {
        let Some((rect, now_us, offset)) = self.drawn else {
            return;
        };
        let (first, last) = self.sheet.ends(rect.h);
        let offset = (offset + pixels).clamp(first, last.max(first));
        self.hand = Some(Hand {
            offset,
            at_us: now_us,
        });
        // A wheel turned twice between two frames goes twice as far.
        self.drawn = Some((rect, now_us, offset));
    }
}

/// Draws `song` at `now_us` as a sheet in `rect`, in `font`, with `chords` over the words and
/// `head` above them in `head_font`, keeping in `state` what the next frame and a click need.
pub(crate) fn draw(
    canvas: &mut WindowCanvas,
    (font, head_font): (&Text, &Text),
    (song, chords, head): (&Song, &SheetChords, &str),
    now_us: u64,
    rect: FRect,
    state: &mut SheetState,
) -> Result<(), sdl3::Error> {
    canvas.set_blend_mode(BlendMode::None);
    canvas.set_draw_color(ROW_BACKGROUND);
    canvas.fill_rect(rect)?;
    let small = font.small();
    let head_h = head_font.line_height() * 1.6;
    let margin = margin(rect.w);
    let head_scale = ((rect.w - 2.0 * margin) / head_font.width(head).max(1.0)).clamp(0.3, 1.0);
    head_font.draw_scaled(canvas, head, rect.x + margin, rect.y, WAITING, head_scale)?;
    let body = FRect::new(rect.x, rect.y + head_h, rect.w, (rect.h - head_h).max(1.0));

    let marks = &chords.marks;
    let laid_for = {
        let mut hasher = DefaultHasher::new();
        (
            body.w.to_bits(),
            body.h.to_bits(),
            font.line_height().to_bits(),
        )
            .hash(&mut hasher);
        song.lyrics.len().hash(&mut hasher);
        for mark in marks {
            (mark.time_us, &mark.symbol).hash(&mut hasher);
        }
        hasher.finish()
    };
    if state.laid_for != laid_for || state.sheet.rows.is_empty() {
        let measure = Measure {
            words: &|t| font.width(t),
            chord: &|t| small.width(t),
            word_h: font.line_height(),
            chord_h: small.line_height(),
        };
        state.sheet = arrange(song, marks, &measure, (body.w, body.h));
        state.laid_for = laid_for;
        state.hand = None;
    }
    let follows = state.sheet.offset(now_us, body.h);
    let held = state.hand.and_then(|h| Some((h.offset, h.holds(now_us)?)));
    if held.is_none() {
        state.hand = None;
    }
    let offset = held.map_or(follows, |(at, share)| follows + (at - follows) * share);
    state.drawn = Some((body, now_us, offset));
    state.spots.clear();

    let SheetState { sheet, spots, .. } = state;
    let inside_w = (body.w - 2.0 * margin).max(1.0);
    let sung = sheet.row_at(now_us);
    let sounding = marks
        .partition_point(|m| m.time_us <= now_us)
        .checked_sub(1);
    let previous = canvas.clip_rect();
    canvas.set_clip_rect(sdl3::rect::Rect::new(
        body.x as i32,
        body.y as i32,
        body.w as u32,
        body.h as u32,
    ));
    let mut draw_row = |canvas: &mut WindowCanvas, i: usize, row: &Row| {
        let (x, y) = (body.x + margin, body.y + row.y - offset);
        // The blank line under a row is the row's too, for a click.
        let spot = FRect::new(x, y, inside_w, row.h + sheet.gap);
        if y + row.h <= body.y || y >= body.y + body.h {
            return Ok(());
        }
        spots.push((spot, row.start_us));
        let started = row.start_us <= now_us;
        let current = i == sung && started;
        if current {
            canvas.set_draw_color(SUNG_ROW);
            canvas.fill_rect(FRect::new(x - PAD, y, spot.w + 2.0 * PAD, row.h))?;
        }
        let gone = started && !current;
        // A row longer than the sheet is wide is shrunk to it.
        let scale = sheet.scale * (inside_w / (row.width * sheet.scale).max(1.0)).min(1.0);
        for placed in &row.chords {
            let Some(mark) = marks.get(placed.mark) else {
                continue;
            };
            let at = x + placed.x * scale;
            let guess = chords.guesses.get(placed.mark) == Some(&true);
            let ink = if current && sounding == Some(placed.mark) {
                canvas.set_draw_color(if guess { GUESS } else { CHORD });
                let w = small.width(&mark.symbol) * scale;
                let h = small.line_height() * scale;
                canvas.fill_rect(FRect::new(at - 3.0, y, w + 6.0, h))?;
                ROW_BACKGROUND
            } else if gone {
                if guess { GUESS_GONE } else { CHORD_WAITING }
            } else if guess {
                GUESS
            } else {
                CHORD
            };
            small.draw_scaled(canvas, &mark.symbol, at, y, ink, scale)?;
        }
        let Some(line) = row.line.and_then(|l| song.lyrics.get(l)) else {
            return Ok(());
        };
        let text = line.text();
        let y = y + row.h - font.line_height() * sheet.scale;
        let ink = if gone { WAITING } else { PENDING };
        font.draw_scaled(canvas, &text, x, y, ink, scale)?;
        if !current {
            return Ok(());
        }
        let (done, progress) = wipe(line, now_us);
        let before: String = line.syllables[..done]
            .iter()
            .map(|s| s.text.as_str())
            .collect();
        let mut sung_w = font.width(&before);
        if let Some(next) = line.syllables.get(done) {
            sung_w += font.width(&next.text) * progress;
        }
        let edge = (x + sung_w * scale).min(body.x + body.w);
        if edge > x.max(body.x) {
            let clip = canvas.clip_rect();
            let (top, bottom) = (y.max(body.y), (y + row.h).min(body.y + body.h));
            let left = x.max(body.x);
            canvas.set_clip_rect(sdl3::rect::Rect::new(
                left as i32,
                top as i32,
                (edge - left).ceil() as u32,
                (bottom - top).max(0.0).ceil() as u32,
            ));
            let drawn = font.draw_scaled(canvas, &text, x, y, SUNG, scale);
            canvas.set_clip_rect(clip);
            drawn?;
        }
        Ok(())
    };
    let drawn = sheet
        .rows
        .iter()
        .enumerate()
        .try_for_each(|(i, row)| draw_row(canvas, i, row));
    canvas.set_clip_rect(previous);
    drawn
}

/// A chord that is as likely wrong as right.
const GUESS: Color = Color::RGB(78, 128, 158);
/// That chord on a row already sung.
const GUESS_GONE: Color = Color::RGB(50, 82, 102);
/// Behind the row being sung.
const SUNG_ROW: Color = Color::RGB(34, 34, 46);

#[cfg(test)]
mod tests {
    use super::*;
    use pm_song::{ChordKind, LyricLine, Syllable};

    const SECOND: u64 = 1_000_000;

    /// A line of one syllable a word, each a second long, from `start` seconds.
    fn line(start: u64, page: u16, words: &str) -> LyricLine {
        let syllables: Vec<Syllable> = words
            .split_inclusive(' ')
            .enumerate()
            .map(|(i, word)| Syllable {
                start_us: (start + i as u64) * SECOND,
                end_us: (start + i as u64 + 1) * SECOND,
                text: word.to_owned(),
            })
            .collect();
        LyricLine {
            start_us: start * SECOND,
            end_us: syllables.last().map_or(0, |s| s.end_us),
            page,
            syllables,
            contact_redacted: false,
        }
    }

    fn mark(at: u64, symbol: &str) -> ChordMark {
        ChordMark {
            time_us: at * SECOND,
            symbol: symbol.to_owned(),
        }
    }

    /// Every letter ten pixels wide, words 20 high and chords 10.
    const MEASURE: Measure = Measure {
        words: &|t| t.chars().count() as f32 * 10.0,
        chord: &|t| t.chars().count() as f32 * 10.0,
        word_h: 20.0,
        chord_h: 10.0,
    };

    fn song(lyrics: Vec<LyricLine>) -> Song {
        Song {
            duration_us: 600 * SECOND,
            lyrics,
            ..Song::default()
        }
    }

    /// `n` lines of three words, one every four seconds.
    fn long(n: u64) -> Song {
        song((0..n).map(|i| line(i * 4, 0, "one two three")).collect())
    }

    /// Each row's chords, as `(x, symbol)`.
    fn written<'a>(sheet: &Sheet, marks: &'a [ChordMark]) -> Vec<Vec<(f32, &'a str)>> {
        sheet
            .rows
            .iter()
            .map(|r| {
                r.chords
                    .iter()
                    .map(|c| (c.x, marks[c.mark].symbol.as_str()))
                    .collect()
            })
            .collect()
    }

    #[test]
    fn chords_stand_over_their_words_and_after_them() {
        let song = song(vec![line(10, 0, "one two three"), line(17, 0, "four five")]);
        let marks = [
            mark(10, "C"),
            mark(12, "G"),
            mark(14, "F"),
            mark(15, "Ab"),
            mark(18, "Bb"),
        ];
        let sheet = arrange(&song, &marks, &MEASURE, (800.0, 600.0));
        assert_eq!(
            written(&sheet, &marks),
            [
                // Over "one" and "three", then two after the last word.
                vec![(0.0, "C"), (80.0, "G"), (150.0, "F"), (180.0, "Ab")],
                // The chord still sounding, then the one over "five".
                vec![(0.0, "Ab"), (50.0, "Bb")],
            ]
        );
    }

    #[test]
    fn an_intro_a_solo_and_an_ending_are_rows_of_chords() {
        let song = song(vec![line(10, 0, "one"), line(30, 0, "two")]);
        let mut marks = vec![mark(0, "C"), mark(4, "F")];
        marks.extend((12..18).map(|at| mark(at, if at % 2 == 0 { "G" } else { "Am" })));
        marks.extend((40..46).map(|at| mark(at, if at % 2 == 0 { "D" } else { "Em" })));
        let sheet = arrange(&song, &marks, &MEASURE, (800.0, 600.0));
        let lines: Vec<Option<usize>> = sheet.rows.iter().map(|r| r.line).collect();
        assert_eq!(lines[0], None);
        assert!(lines.contains(&Some(0)) && lines.contains(&Some(1)));
        assert_eq!(*lines.last().unwrap(), None);
        // Every chord is on the sheet, and the rows go by time.
        let on: Vec<usize> = (0..marks.len())
            .filter(|m| {
                sheet
                    .rows
                    .iter()
                    .any(|r| r.chords.iter().any(|c| c.mark == *m))
            })
            .collect();
        assert_eq!(on.len(), marks.len());
        assert!(sheet.rows.is_sorted_by_key(|r| r.start_us));
    }

    #[test]
    fn a_held_syllable_leaves_its_turnaround_after_the_words() {
        let mut held = line(0, 0, "one");
        held.end_us = 20 * SECOND;
        held.syllables[0].end_us = held.end_us;
        let song = song(vec![held, line(20, 0, "two")]);
        let few = [mark(0, "C"), mark(4, "F"), mark(8, "G")];
        let sheet = arrange(&song, &few, &MEASURE, (800.0, 600.0));
        assert_eq!(
            written(&sheet, &few),
            [vec![(0.0, "C"), (50.0, "F"), (80.0, "G")], vec![(0.0, "G")],]
        );
        let many: Vec<ChordMark> = (0..8).map(|i| mark(i * 2, "C")).collect();
        let sheet = arrange(&song, &many, &MEASURE, (800.0, 600.0));
        let lines: Vec<Option<usize>> = sheet.rows.iter().map(|r| r.line).collect();
        assert_eq!(lines, [Some(0), None, Some(1)]);
    }

    #[test]
    fn a_chord_just_before_a_line_is_the_lines() {
        let song = song(vec![line(0, 0, "one"), line(10, 0, "two")]);
        let marks = [
            mark(0, "C"),
            ChordMark {
                time_us: 10 * SECOND - LEADS_US / 2,
                symbol: "G".to_owned(),
            },
        ];
        let sheet = arrange(&song, &marks, &MEASURE, (800.0, 600.0));
        assert_eq!(
            written(&sheet, &marks),
            [vec![(0.0, "C")], vec![(0.0, "G")]]
        );
    }

    #[test]
    fn a_blank_line_stands_between_lines() {
        let sheet = arrange(&long(3), &[mark(0, "C")], &MEASURE, (2000.0, 2000.0));
        assert_eq!(sheet.scale, 1.0);
        let tops: Vec<f32> = sheet.rows.iter().map(|r| r.y).collect();
        // Chords 10, words 20, and 20 more between.
        assert_eq!(tops, [0.0, 50.0, 100.0]);
    }

    #[test]
    fn a_larger_sheet_has_larger_letters_and_a_narrow_one_fits_its_lines() {
        let scale = |w, h| arrange(&long(30), &[], &MEASURE, (w, h)).scale;
        assert!(scale(800.0, 150.0) < scale(800.0, 250.0));
        // Lines of 130 pixels (at least eight line heights) in 118.
        let narrow = scale(112.0 + 2.0 * MARGIN_LEAST, 2000.0);
        assert!((narrow - 112.0 / 160.0).abs() < 1e-3, "{narrow}");
        assert_eq!(scale(20.0, 2000.0), SCALE_LEAST);
    }

    #[test]
    fn the_page_rolls_steadily_with_the_line_sung_in_the_middle() {
        // Lines of uneven lengths, one every two to six seconds.
        let starts = (0..60u64).scan(0, |at, i| {
            *at += 2 + (i * 7) % 5;
            Some(*at)
        });
        let song = song(starts.map(|at| line(at, 0, "one two")).collect());
        let height = 300.0;
        let sheet = arrange(&song, &[], &MEASURE, (400.0, height));
        let (first, last) = sheet.ends(height);
        assert!(first < 0.0, "blank over the first line");
        let row_h = sheet.rows[1].y - sheet.rows[0].y;
        let middle = |now: u64, offset: f32| sheet.middle(sheet.row_at(now)) - offset;
        let frame = SECOND / 60;
        let mut before = sheet.offset(0, height);
        assert!((middle(0, before) - height / 2.0).abs() < 1.0);
        for n in 1..(260 * 60) {
            let now = n * frame;
            let offset = sheet.offset(now, height);
            // Never up, and never by more than a fraction of a line at once.
            assert!(offset >= before - 1e-2, "{before} to {offset}");
            assert!(offset - before < row_h / 60.0, "{before} to {offset}");
            before = offset;
            let off = (middle(now, offset) - height / 2.0).abs();
            assert!(off < row_h * 0.8, "{off} from the middle at {n}");
        }
        assert!((before - last).abs() < 1.0, "the last line in the middle");
    }

    #[test]
    fn verses_are_the_files_pages_or_its_rests() {
        let gaps = |lyrics: Vec<LyricLine>| -> Vec<bool> {
            let sheet = arrange(&song(lyrics), &[], &MEASURE, (800.0, 2000.0));
            sheet
                .rows
                .windows(2)
                .map(|r| r[1].y > r[0].y + r[0].h + sheet.gap + 1.0)
                .collect()
        };
        let paged = (0..6u64)
            .map(|i| line(i * 2, (i / 3) as u16, "one"))
            .collect();
        assert_eq!(gaps(paged), [false, false, true, false, false]);
        // A page a line says nothing; a long rest does.
        let single = [0, 2, 20, 22]
            .iter()
            .enumerate()
            .map(|(i, &at)| line(at, i as u16, "one"))
            .collect();
        assert_eq!(gaps(single), [false, true, false]);
    }

    #[test]
    fn a_hand_holds_the_sheet_until_the_song_goes_on() {
        let hand = Hand {
            offset: 1.0,
            at_us: 10 * SECOND,
        };
        assert_eq!(hand.holds(10 * SECOND), Some(1.0), "paused, it stays");
        assert_eq!(hand.holds(10 * SECOND + HAND_US), Some(1.0));
        let back = hand.holds(10 * SECOND + HAND_US + RETURN_US / 2);
        assert_eq!(back, Some(0.5), "on its way back");
        assert_eq!(hand.holds(10 * SECOND + HAND_US + RETURN_US), None);
        assert_eq!(hand.holds(9 * SECOND), None, "sent back");
    }

    #[test]
    fn the_head_says_what_is_estimated_and_what_is_dimmer() {
        let words = crate::words::messages(sm_locale::Locale::English);
        let mut chords = SheetChords {
            marks: vec![mark(0, "D")],
            key: Some(KeySignature {
                time_us: 0,
                fifths: 2,
                minor: false,
            }),
            ..SheetChords::default()
        };
        assert_eq!(head(words, &chords), "Key: D   Chords: the song's chart");
        chords.key_guessed = true;
        assert_eq!(
            head(words, &chords),
            "Key: D (estimated)   Chords: the song's chart"
        );
        chords.guesses = vec![true];
        assert!(head(words, &chords).ends_with("dimmer = a guess"));
        chords.marks.clear();
        assert!(head(words, &chords).contains("No chords found"));
    }

    #[test]
    fn a_drawn_sheet_takes_clicks_and_scrolls_within_its_ends() {
        let mut state = SheetState {
            sheet: arrange(&long(60), &[], &MEASURE, (180.0, 300.0)),
            ..SheetState::default()
        };
        state.scroll_by(50.0);
        assert_eq!(state.hand, None, "nothing drawn yet to scroll");
        let body = FRect::new(10.0, 20.0, 180.0, 300.0);
        state.drawn = Some((body, SECOND, 0.0));
        state.spots = vec![
            (FRect::new(10.0, 20.0, 180.0, 30.0), 0),
            (FRect::new(10.0, 50.0, 180.0, 30.0), 4 * SECOND),
        ];
        assert_eq!(state.row_hit(50.0, 60.0), Some(4 * SECOND));
        assert_eq!(state.row_hit(50.0, 200.0), None, "under the last row");
        assert!(state.covers(50.0, 200.0) && !state.covers(5.0, 200.0));
        // Two turns of a wheel between two frames go twice as far, and never past an end.
        state.scroll_by(40.0);
        state.scroll_by(40.0);
        assert_eq!(state.hand.map(|h| h.offset), Some(80.0));
        state.scroll_by(-500.0);
        let (first, last) = state.sheet.ends(300.0);
        assert_eq!(state.hand.map(|h| h.offset), Some(first));
        state.scroll_by(1e6);
        assert_eq!(state.hand.map(|h| h.offset), Some(last));
        state.forget();
        assert_eq!(state.row_hit(50.0, 60.0), None);
        assert!(!state.covers(50.0, 60.0));
    }

    #[test]
    fn chords_in_short_are_written_once() {
        let span = |from: u64, until: u64, kind, bass| ChordSpan {
            start_us: from * SECOND,
            end_us: until * SECOND,
            chord: Chord {
                root: 7,
                kind,
                bass,
            },
        };
        let chords = [
            (span(0, 2, ChordKind::Maj, 7), false),
            (span(2, 4, ChordKind::Dom7, 11), true),
            (span(6, 8, ChordKind::Dom7, 7), true),
        ];
        let key = KeySignature {
            time_us: 0,
            fifths: 1,
            minor: false,
        };
        let names = |plain| -> (Vec<String>, Vec<bool>) {
            let (marks, guesses) = marks(chords, |_| key, plain);
            (marks.into_iter().map(|m| m.symbol).collect(), guesses)
        };
        let (whole, guesses) = names(false);
        assert_eq!(whole, ["G", "G7/B", "G7"]);
        assert_eq!(guesses, [false, true, true]);
        // The first two are one chord, sure of its start.
        let (plain, guesses) = names(true);
        assert_eq!(plain, ["G", "G"]);
        assert_eq!(guesses, [false, true]);
    }

    #[test]
    fn a_song_with_no_words_has_no_rows() {
        let sheet = arrange(&song(Vec::new()), &[], &MEASURE, (800.0, 600.0));
        assert!(sheet.rows.is_empty());
        assert!(sheet.offset(SECOND, 600.0).is_finite());
    }
}
