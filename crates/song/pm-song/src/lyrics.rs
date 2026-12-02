//! A song's lyrics: the words a KAR or MIDI file carries, as timed syllables in lines.
//!
//! Copied, much reduced, from KaraokeMachine's `km-song` (`karaoke.rs`, `timeline.rs`,
//! `encoding.rs`). Three conventions cover the files in circulation, tried in order:
//!
//! 1. **Soft Karaoke** (`.kar`): announced by a `@KMIDI KARAOKE FILE` text event; `@` lines are a
//!    header, and the lyrics are the other text events of one track (the one named `Words`, else
//!    the one with the most).
//! 2. **Lyric meta events** (`0x05`).
//! 3. **Text events on a track named for the words** (`Words`, `Lyrics`...).
//!
//! In the text, `\` starts a new page and `/`, a carriage return or a newline a new line, at the
//! start of a syllable or at the end of the one before. A file with no marks is cut into lines at
//! pauses and when a line grows too long. An empty event ends the syllable before it.
//!
//! The text is decoded in one encoding for the whole file ([`encoding`]): the one a package
//! declares for the song, else UTF-8 when the file's text is, else the 8-bit encoding `chardetng`
//! reads in the bytes, which for nearly every older file is Windows-1252 (Latin-1 with the
//! printable characters Windows adds), and for others Windows-1251, Shift-JIS and the like. A
//! package song's language hints the guess, as KaraokeMachine's does, so a Polish, Czech, Turkish
//! or Baltic song is read in its own legacy encoding; a loose file is, where Windows-1252 reads
//! its letters as no Western language writes them and that encoding reads them right.
//!
//! KaraokeMachine's clean-ups of the words are applied as they are read, so the screen draws what
//! is sung and not the file's markup or its maker's advertisement:
//!
//! - **Notation** ([`annotations`]): a key signature before the first word (`B=#####`), chord
//!   marks in a file that writes them as `%` events beside `<`-opened lines, and harmonica tabs
//!   stacked over the syllables or on a track of their own.
//! - **Space marks** ([`spacing`]): `_` between two letters is a space, and before the end a
//!   canceled one. A file that spaces every syllable, or none, has its syllables drawn apart on a
//!   narrow [`SYLLABLE_DIVIDER`] instead, since where its words end cannot be known.
//! - **Contact details** ([`redact`]): an email or web address, and a telephone number beside one,
//!   are masked with a dash; the rest of the line stays.
//! - **Notices and banners** ([`notices`]): a line that is a publisher's notice and nothing else
//!   is dropped wherever it is; credits, labels and ornaments are dropped from either end of the
//!   words, at most [`MAX_BANNER_LINES`] at each.
//! - **Capitals** ([`recase`]): words written nearly all in capitals are drawn in sentence case.

mod annotations;
mod encoding;
mod notices;
mod recase;
mod redact;
mod spacing;

pub use encoding::is_known_encoding;
pub use spacing::SYLLABLE_DIVIDER;

use midly::{MetaMessage, Smf, TrackEventKind};

use annotations::{ANNOTATION_MARK, Dialect, LINE_MARK};
use encoding::TextDecoder;

/// What a package knows about a song's lyrics, to read them by.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LyricsHints<'a> {
    /// The encoding they are written in, a WHATWG label such as `windows-1251` or `Shift_JIS`
    /// (see [`is_known_encoding`]); it wins over detection. A label that names nothing is ignored.
    pub encoding: Option<&'a str>,
    /// Their language, a BCP 47 tag such as `pl`, which hints detection.
    pub language: Option<&'a str>,
}

/// A sung fragment: often a syllable, sometimes a word or a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Syllable {
    /// The text to draw, spaces included as the file writes them.
    pub text: String,
    /// When it is sung, in microseconds from the start of the song.
    pub start_us: u64,
    /// When the highlight has crossed it.
    pub end_us: u64,
}

/// A line of lyrics as it is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LyricLine {
    /// When its first syllable is sung.
    pub start_us: u64,
    /// When its last syllable ends.
    pub end_us: u64,
    /// Its syllables, in order.
    pub syllables: Vec<Syllable>,
    /// Whether contact details were masked in it: the line was, at least in part, its maker's
    /// business card. Carried rather than read back from the text, since the mask has already
    /// rewritten what would have said so; the lyrics suitability counts such a line as a credit.
    pub contact_redacted: bool,
}

/// A chord symbol the file marks with `%` in its lyric or text events (`%Bm7`, `%SOL7+`), for
/// whoever plays along.
///
/// Kept as written, without the mark: the files spell their chords in English note names
/// (`Bb7/Ab`), solfège (`LA-`, `FA7+`) or their own ways (`no_chord`), and reading a symbol is
/// left to whoever shows it. That reader skips what is no chord: a chart now and then carries a
/// note under the same mark (`%Copyright MIDISONG`). A chord holds from its time to the next
/// one's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChordMark {
    /// When the chord starts, in microseconds from the start.
    pub time_us: u64,
    /// The symbol as written: `Bm7`, `LA-`, `A7+/D`.
    pub symbol: String,
}

/// A song's lyrics as read: its lines, and what the file said about its word ends.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Read {
    /// The lines, in order.
    pub lines: Vec<LyricLine>,
    /// The chord symbols marked among the words, by time; empty for a file that marks none.
    pub chord_marks: Vec<ChordMark>,
    /// Whether the file spaces every syllable or none, so its syllables are drawn apart on a
    /// [`SYLLABLE_DIVIDER`] rather than as written.
    pub divided: bool,
    /// Whether the file marks where its lines break, rather than leaving them to be inferred.
    pub marked: bool,
    /// Each track's name, decoded as the words are; `None` for a track without one.
    pub track_names: Vec<Option<String>>,
}

impl LyricLine {
    /// The line's text, its syllables joined as written.
    pub fn text(&self) -> String {
        self.syllables.iter().map(|s| s.text.as_str()).collect()
    }
}

/// The text event that announces a Soft Karaoke file.
const SOFT_KARAOKE_MAGIC: &str = "@KMIDI KARAOKE FILE";

/// Track names that say a track of text events holds the words.
const LYRIC_TRACK_NAMES: [&str; 5] = ["words", "lyrics", "lyric", "letra", "letras"];

/// A pause this long between two syllables of a file with no line marks starts a new line.
const MAX_GAP_US: u64 = 1_200_000;

/// A line of a file with no line marks is cut once it reaches this many characters.
const MAX_LINE_CHARS: usize = 40;

/// A line the file marked is cut, at a word, once it passes this many characters.
const RUNAWAY_LINE_CHARS: usize = 64;

/// The longest the last syllable of a line is held when nothing ends it sooner.
const MAX_HOLD_US: u64 = 1_000_000;

/// The most banner lines dropped from each end of the words.
///
/// KaraokeMachine's bound for its preview, `PREVIEW_MAX_SKIP`: past it the rules are more likely
/// to be wrong than the file is to be all banner, so what is left is shown.
const MAX_BANNER_LINES: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Text,
    Lyric,
    TrackName,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Break {
    None,
    Line,
    Page,
}

/// A syllable as read, before lines are formed.
#[derive(Debug)]
struct Raw {
    tick: u64,
    text: String,
    break_before: Break,
    end_tick: Option<u64>,
}

/// The lyrics of `smf`, timed by `micros`, read as `hints` say; empty when it has none.
pub(crate) fn read(smf: &Smf, micros: impl Fn(u64) -> u64, hints: LyricsHints) -> Read {
    let events = text_events(smf);
    // One encoding for the whole file, decided from every text payload it has.
    let samples: Vec<&[u8]> = events.iter().map(|(_, _, _, bytes)| *bytes).collect();
    let decoder = TextDecoder::resolve(&samples, hints.encoding, hints.language);
    let decoded: Vec<(usize, u64, Kind, String)> = events
        .iter()
        .map(|&(track, tick, kind, bytes)| (track, tick, kind, decoder.decode(bytes)))
        .collect();

    let raws = pick(&decoded);
    let mut read = build(raws, &micros);
    read.chord_marks = chord_marks(&decoded)
        .into_iter()
        .map(|(tick, symbol)| ChordMark {
            time_us: micros(tick),
            symbol,
        })
        .collect();
    read.track_names = vec![None; smf.tracks.len()];
    for (track, _, kind, name) in &decoded {
        if *kind == Kind::TrackName
            && let Some(slot) = read.track_names.get_mut(*track)
            && slot.is_none()
        {
            let name = name.trim_matches(|c: char| c.is_whitespace() || c == '\0');
            if !name.is_empty() {
                *slot = Some(name.to_owned());
            }
        }
    }
    read
}

/// The name of the encoding a file's lyrics are decoded in, decided as [`read`] decides it.
pub(crate) fn encoding_of(smf: &Smf, hints: LyricsHints) -> &'static str {
    let events = text_events(smf);
    let samples: Vec<&[u8]> = events.iter().map(|(_, _, _, bytes)| *bytes).collect();
    TextDecoder::resolve(&samples, hints.encoding, hints.language).name()
}

/// Every text, lyric and track-name event of the file: its track, tick, kind and bytes.
fn text_events<'a>(smf: &Smf<'a>) -> Vec<(usize, u64, Kind, &'a [u8])> {
    let mut events: Vec<(usize, u64, Kind, &[u8])> = Vec::new();
    for (track, events_of_track) in smf.tracks.iter().enumerate() {
        let mut tick = 0u64;
        for event in events_of_track {
            tick += u64::from(event.delta.as_int());
            let (kind, bytes) = match event.kind {
                TrackEventKind::Meta(MetaMessage::Text(b)) => (Kind::Text, b),
                TrackEventKind::Meta(MetaMessage::Lyric(b)) => (Kind::Lyric, b),
                TrackEventKind::Meta(MetaMessage::TrackName(b)) => (Kind::TrackName, b),
                _ => continue,
            };
            events.push((track, tick, kind, bytes));
        }
    }
    events
}

/// The syllables of whichever convention the file follows.
fn pick(decoded: &[(usize, u64, Kind, String)]) -> Vec<Raw> {
    let named = |track: usize, names: &[&str]| {
        decoded.iter().any(|(t, _, kind, name)| {
            *t == track
                && *kind == Kind::TrackName
                && names.iter().any(|n| {
                    name.trim_matches(|c: char| c.is_whitespace() || c == '\0')
                        .eq_ignore_ascii_case(n)
                })
        })
    };

    // Soft Karaoke.
    let magic = decoded
        .iter()
        .find(|(_, _, kind, text)| *kind == Kind::Text && text.trim() == SOFT_KARAOKE_MAGIC)
        .map(|(track, ..)| *track);
    if let Some(info_track) = magic {
        let mut counts: Vec<(usize, usize)> = Vec::new();
        for (track, _, kind, text) in decoded {
            if *kind != Kind::Text || text.starts_with('@') || text.trim().is_empty() {
                continue;
            }
            match counts.iter_mut().find(|(t, _)| t == track) {
                Some((_, n)) => *n += 1,
                None => counts.push((*track, 1)),
            }
        }
        let rank = |&(track, n): &(usize, usize)| (named(track, &["words"]), n);
        let lyric_track = counts
            .iter()
            .filter(|(track, _)| *track != info_track)
            .max_by_key(|e| rank(e))
            .or_else(|| counts.iter().max_by_key(|e| rank(e)))
            .map(|(track, _)| *track);
        if let Some(lyric_track) = lyric_track {
            let raws = collect(decoded, |track, kind, text| {
                kind == Kind::Text && track == lyric_track && !text.starts_with('@')
            });
            if !raws.is_empty() {
                return raws;
            }
        }
    }

    // Lyric events, without a track of harmonica tabs beside the words.
    let tab_tracks = annotations::harmonica_tab_tracks(decoded);
    let raws = collect(decoded, |track, kind, _| {
        kind == Kind::Lyric && !tab_tracks.contains(&track)
    });
    if !raws.is_empty() {
        return raws;
    }

    // A track of text events named for the words.
    let track = decoded
        .iter()
        .map(|(track, ..)| *track)
        .find(|track| named(*track, &LYRIC_TRACK_NAMES));
    match track {
        Some(lyric_track) => collect(decoded, |track, kind, text| {
            kind == Kind::Text && track == lyric_track && !text.starts_with('@')
        }),
        None => Vec::new(),
    }
}

/// The syllables of the events `accept` takes, with their line marks read and their notation and
/// space marks taken off.
fn collect(
    decoded: &[(usize, u64, Kind, String)],
    accept: impl Fn(usize, Kind, &str) -> bool,
) -> Vec<Raw> {
    // **Accepted once, into a list**, so the dialect is measured over the events this convention
    // reads rather than over every text event in the file: a Soft Karaoke header is not evidence
    // about how the words are written.
    let taken: Vec<(usize, u64, &str)> = decoded
        .iter()
        .filter(|(track, _, kind, text)| accept(*track, *kind, text))
        .map(|(track, tick, _, text)| (*track, *tick, text.as_str()))
        .collect();
    let dialect = Dialect::of(taken.iter().map(|(_, _, text)| *text));
    if let Some(raws) = once_per_singer(&taken, dialect) {
        return raws;
    }
    raws_of(taken.iter().map(|(_, tick, text)| (*tick, *text)), dialect)
}

/// The fewest `%` events, at as many moments, a stream needs for its chord marks to be kept: one
/// is a percent sign somebody wrote, a habit is a chart.
const MIN_CHORD_MARKS: usize = 8;

/// The longest a chord symbol is taken to be, in characters. Half a stream's marks must be no
/// longer, or they are notes, not a chart.
const MAX_CHORD_SYMBOL_CHARS: usize = 12;

/// Chord symbols as read, `(tick, symbol)`.
type Marks = Vec<(u64, String)>;

/// The chord symbols a file marks with `%`, by tick.
///
/// **Read from every stream of lyric and text events, not only the one the words come from.**
/// Over the corpus most charts are not in it: a Soft Karaoke file's words come from its text
/// track while a converter wrote the chords into lyric events beside it, or a track of its own
/// holds only the chords. Of 73 marked charts in one folder, the words' stream carried 3.
///
/// **One stream, the one with the most marks, at least [`MIN_CHORD_MARKS`]**: a file that writes
/// its chords once per singer, or in two conventions, would otherwise show each chord twice. A
/// stream whose marks are mostly longer than [`MAX_CHORD_SYMBOL_CHARS`] is notes, not chords.
///
/// **As written, but for the marks around it**: the line breaks either side, a leading `<`, the
/// `%`, and padding. No space mark is read, because `E4_7` is one symbol, not two words.
fn chord_marks(decoded: &[(usize, u64, Kind, String)]) -> Marks {
    let reading = Dialect {
        angle_starts_lines: true,
        ..Dialect::default()
    };
    let mut streams: Vec<((usize, Kind), Marks)> = Vec::new();
    for (track, tick, kind, text) in decoded {
        if *kind == Kind::TrackName {
            continue;
        }
        let (_, body, _) = split_marks(text, reading);
        let body: String = body.chars().filter(|c| !c.is_control()).collect();
        let Some(symbol) = body.strip_prefix(ANNOTATION_MARK).map(str::trim) else {
            continue;
        };
        if symbol.is_empty() {
            continue;
        }
        let key = (*track, *kind);
        let mark = (*tick, symbol.to_owned());
        match streams.iter_mut().find(|(k, _)| *k == key) {
            Some((_, marks)) => marks.push(mark),
            None => streams.push((key, vec![mark])),
        }
    }
    // The fullest; the first of equals, so a tie goes to the earlier track.
    let mut best: Option<Marks> = None;
    for (_, marks) in streams {
        // A few files open notes with `%` too, a list of them at one moment: a chart changes.
        let mut ticks: Vec<u64> = marks.iter().map(|(tick, _)| *tick).collect();
        ticks.dedup();
        // And notes are sentences, where a chord symbol is short: `Dm7(add11)` is ten.
        let short = marks
            .iter()
            .filter(|(_, symbol)| symbol.chars().count() <= MAX_CHORD_SYMBOL_CHARS)
            .count();
        if ticks.len() >= MIN_CHORD_MARKS
            && short * 2 >= marks.len()
            && best.as_ref().is_none_or(|b| marks.len() > b.len())
        {
            best = Some(marks);
        }
    }
    let mut marks = best.unwrap_or_default();
    marks.sort_by_key(|(tick, _)| *tick);
    marks
}

/// How much of what the later tracks sing must repeat an earlier track, tick for tick and letter
/// for letter, before a file is read as written once for each singer.
const DOUBLED_SHARE_PERCENT: usize = 25;

/// The syllables of a file that writes its words once for each singer, a track apiece, with what
/// they sing together drawn once; `None` for any other file, which is read as one stream.
/// KaraokeMachine's `once_per_singer`, taken whole.
///
/// **Which files: a quarter of what the later tracks sing repeats an earlier track exactly**, the
/// same letters starting on the same tick. A part copied from one singer to the next does that
/// wherever they sing together. A duet answering itself, an echo sung between the lead's words, or
/// a second verse on a track of its own does not, and is read as before.
///
/// **One singer's words, and the others' only where that singer is silent.** The track with the
/// most letters is kept whole. Each other track, fullest first, adds the lines it sings while every
/// line kept so far is silent, and nothing else. The copies do not split their words alike (one
/// writes `why ` where three write `wh`, a bare break and `y `) and drift apart by up to a beat in
/// places, so matching syllables or choosing line by line leaves fragments (`whwhy`, a line ending
/// in another singer's `te`); whole tracks leave none. A backing line sung under the lead's is the
/// price.
fn once_per_singer(taken: &[(usize, u64, &str)], dialect: Dialect) -> Option<Vec<Raw>> {
    let mut tracks: Vec<usize> = taken.iter().map(|(track, ..)| *track).collect();
    tracks.sort_unstable();
    tracks.dedup();
    if tracks.len() < 2 {
        return None;
    }
    let mut parts: Vec<Vec<Raw>> = tracks
        .iter()
        .map(|&track| {
            raws_of(
                taken
                    .iter()
                    .filter(|(t, ..)| *t == track)
                    .map(|(_, tick, text)| (*tick, *text)),
                dialect,
            )
        })
        .filter(|part| part.iter().any(|raw| !letters_of(&raw.text).is_empty()))
        .collect();
    if parts.len() < 2 || !sung_twice(&parts) {
        return None;
    }

    // Fullest first; the sort is stable, so the earlier track wins a tie.
    parts.sort_by_key(|part| {
        std::cmp::Reverse(
            part.iter()
                .map(|raw| letters_of(&raw.text).len())
                .sum::<usize>(),
        )
    });
    // A track's first line opens with no break, and in a file that marks its lines it needs one,
    // or it runs on from whatever line was kept before it. A file that marks none is left to the
    // pauses.
    let marked = parts
        .iter()
        .flatten()
        .any(|raw| raw.break_before != Break::None);
    let mut spans: Vec<(u64, u64)> = Vec::new();
    let mut kept: Vec<Raw> = Vec::new();
    for part in parts {
        let mut added = Vec::new();
        for mut line in lines_of(part) {
            if marked {
                line[0].break_before = line[0].break_before.max(Break::Line);
            }
            let start = line[0].tick;
            let end = line
                .iter()
                .map(|raw| raw.end_tick.unwrap_or(raw.tick).max(raw.tick))
                .max()
                .unwrap_or(start);
            if spans.iter().any(|&(from, to)| start <= to && from <= end) {
                continue;
            }
            added.push((start, end));
            kept.extend(line);
        }
        spans.extend(added);
    }
    kept.sort_by_key(|raw| raw.tick);
    Some(kept)
}

/// One track's syllables cut into its lines, at the breaks it wrote.
fn lines_of(part: Vec<Raw>) -> Vec<Vec<Raw>> {
    let mut lines: Vec<Vec<Raw>> = Vec::new();
    for raw in part {
        match lines.last_mut() {
            Some(line) if raw.break_before == Break::None => line.push(raw),
            _ => lines.push(vec![raw]),
        }
    }
    lines
}

/// Whether [`DOUBLED_SHARE_PERCENT`] of the syllables after the first track repeat an earlier
/// track exactly: the same letters, from the same tick.
fn sung_twice(parts: &[Vec<Raw>]) -> bool {
    let mut later = 0usize;
    let mut repeated = 0usize;
    for (n, part) in parts.iter().enumerate().skip(1) {
        for raw in part {
            let letters = letters_of(&raw.text);
            if letters.is_empty() {
                continue;
            }
            later += 1;
            if parts[..n].iter().any(|earlier| {
                earlier
                    .iter()
                    .any(|other| other.tick == raw.tick && letters_of(&other.text) == letters)
            }) {
                repeated += 1;
            }
        }
    }
    later > 0 && repeated * 100 >= later * DOUBLED_SHARE_PERCENT
}

/// Lower case, letters and digits only, so `re.` and `re,` are one word.
fn letters_of(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// One stream of accepted events read into syllables, under the habits measured for the file.
fn raws_of<'a>(taken: impl IntoIterator<Item = (u64, &'a str)>, dialect: Dialect) -> Vec<Raw> {
    let mut raws: Vec<Raw> = Vec::new();
    let mut pending = Break::None;
    let mut after_key_annotation = false;
    for (tick, text) in taken {
        // An event with nothing in it ends the syllable before it. Judged on the bytes, before
        // anything is cleaned: padding and a harmonica tab also come to nothing, and neither is a
        // statement about where a word stops.
        if text.is_empty() {
            if let Some(last) = raws.last_mut()
                && last.end_tick.is_none()
                && tick > last.tick
            {
                last.end_tick = Some(tick);
            }
            continue;
        }
        // The tabs come off before anything reads a newline as a break, because here none is one.
        let untabbed;
        let text = if dialect.harmonica_tabs {
            untabbed = annotations::without_tabs(text);
            untabbed.as_str()
        } else {
            text
        };
        let (leading, mut body, trailing) = split_marks(text, dialect);
        let break_before = leading.max(pending);
        pending = trailing;

        // **A key annotation before the first word goes, and so does its carried-over tail.** It
        // is notation for whoever plays along, and drawn it reads as `B=#####C=` in front of the
        // first line. Only before any word: past that point the evidence is a syllable of the
        // song. What follows it in the same event is kept, and so is the break it carried.
        if raws.is_empty() {
            let tail = after_key_annotation
                && annotations::annotation_tokens(body).next().is_some()
                && annotations::annotation_tokens(body)
                    .all(|(_, token)| annotations::is_accidental_run(token));
            let end = if tail {
                Some(body.len())
            } else {
                annotations::key_annotation_end(body)
            };
            if let Some(end) = end {
                after_key_annotation = true;
                body = &body[end..];
            }
        }

        // Break marks first, so a payload closing with `MEL_ \r` still ends in the space its mark
        // cancels. Control characters last, once every character that was markup has been read.
        let body: String = spacing::resolve(body)
            .chars()
            .filter(|c| !c.is_control())
            .collect();

        // **The annotation goes; the break it was carrying does not**, or dropping it would
        // swallow a line break that belonged to whatever comes next.
        let annotation =
            dialect.annotations_are_marked && annotations::opens_with(&body, ANNOTATION_MARK);
        if body.is_empty() || annotation {
            pending = pending.max(break_before);
            continue;
        }
        raws.push(Raw {
            tick,
            text: body,
            break_before,
            end_tick: None,
        });
    }
    raws.sort_by_key(|r| r.tick);
    raws
}

/// A payload as the break it asks for before itself, its text, and the break it asks for after.
///
/// `<` opens a line only in a file whose [`Dialect`] says so, and only at the start: at the end it
/// is a character somebody wrote.
fn split_marks(text: &str, dialect: Dialect) -> (Break, &str, Break) {
    let mark = |c: char, leading: bool| match c {
        '\\' => Some(Break::Page),
        '/' | '\r' | '\n' => Some(Break::Line),
        LINE_MARK if leading && dialect.angle_starts_lines => Some(Break::Line),
        // Padding from a fixed-length field: stepped over.
        c if c.is_control() => Some(Break::None),
        _ => None,
    };
    let mut leading = Break::None;
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let Some(b) = mark(c, true) else { break };
        leading = leading.max(b);
        rest = &rest[c.len_utf8()..];
    }
    let mut trailing = Break::None;
    while let Some(c) = rest.chars().next_back() {
        let Some(b) = mark(c, false) else { break };
        trailing = trailing.max(b);
        rest = &rest[..rest.len() - c.len_utf8()];
    }
    (leading, rest, trailing)
}

/// Whether a syllable starts a word: the one before ends in a space, or it starts with one.
///
/// [`SYLLABLE_DIVIDER`] is whitespace too, so a line is never cut inside a word of a file whose
/// word ends are unknown more than anywhere else.
fn starts_word(before: Option<&Raw>, raw: &Raw) -> bool {
    raw.text.starts_with(char::is_whitespace)
        || before.is_none_or(|b| b.text.ends_with(char::is_whitespace))
}

/// Draws the syllables of a file that says nothing true about its word ends apart, on a
/// [`SYLLABLE_DIVIDER`].
///
/// Two shapes reach the same divider from opposite sides: a file that spaces every fragment, and
/// one that spaces none. A file of the first kind is left as it stands wherever a fragment lacks
/// its space, because the file wrote one there and that is what a run of them looks like; a file
/// of the second kind has nothing to leave. A break mark says where a line ends and nothing about
/// words, so a marked file is judged for the first shape too; the second is judged only in an
/// unmarked stream.
/// Whether it did.
fn divide_syllables(raws: &mut [Raw], marked: bool) -> bool {
    let texts: Vec<&str> = raws.iter().map(|r| r.text.as_str()).collect();
    if spacing::spaces_every_syllable(&texts) {
        for raw in raws {
            if raw.text.ends_with(' ') {
                raw.text.pop();
                raw.text.push(SYLLABLE_DIVIDER);
            }
        }
        true
    } else if !marked && spacing::spaces_no_syllable(&texts) {
        // The handful of fragments that do carry a space keep it, and take no divider on top: the
        // gap is already there, and a second one beside it is wider than either.
        for raw in raws {
            if !raw.text.ends_with(char::is_whitespace) {
                raw.text.push(SYLLABLE_DIVIDER);
            }
        }
        true
    } else {
        false
    }
}

/// Groups syllables into lines, times them, and takes off what nobody sings.
fn build(mut raws: Vec<Raw>, micros: &impl Fn(u64) -> u64) -> Read {
    let marked = raws.iter().any(|r| r.break_before != Break::None);
    let divided = divide_syllables(&mut raws, marked);
    let mut groups: Vec<Vec<Raw>> = Vec::new();
    let mut current: Vec<Raw> = Vec::new();
    let mut chars = 0usize;
    for raw in raws {
        let len = raw.text.chars().count();
        let new_line = match current.last() {
            None => false,
            Some(last) if marked => {
                raw.break_before != Break::None
                    || (chars + len > RUNAWAY_LINE_CHARS && starts_word(Some(last), &raw))
            }
            Some(last) => {
                let gap = micros(raw.tick).saturating_sub(micros(last.tick));
                gap >= MAX_GAP_US || (chars + len > MAX_LINE_CHARS && starts_word(Some(last), &raw))
            }
        };
        if new_line {
            groups.push(std::mem::take(&mut current));
            chars = 0;
        }
        chars += len;
        current.push(raw);
    }
    if !current.is_empty() {
        groups.push(current);
    }

    // Each syllable runs to the next one; the last of a line is held at most `MAX_HOLD_US`, and
    // never past the next line's start.
    let starts: Vec<u64> = groups
        .iter()
        .map(|g| micros(g.first().map_or(0, |r| r.tick)))
        .collect();
    // Each line, and whether contact details were masked in it.
    let mut lines: Vec<(LyricLine, bool)> = Vec::with_capacity(groups.len());
    for (i, group) in groups.into_iter().enumerate() {
        let next_line = starts.get(i + 1).copied();
        let count = group.len();
        let mut syllables: Vec<Syllable> = Vec::with_capacity(count);
        let times: Vec<u64> = group.iter().map(|r| micros(r.tick)).collect();
        for (j, raw) in group.into_iter().enumerate() {
            let start_us = times[j];
            let natural = match times.get(j + 1) {
                Some(&next) => next,
                None => {
                    let held = start_us + MAX_HOLD_US;
                    next_line.map_or(held, |n| held.min(n))
                }
            };
            let end_us = raw
                .end_tick
                .map(micros)
                .map_or(natural, |e| e.min(natural))
                .max(start_us);
            let mut text = raw.text;
            if j == 0 {
                text = text.trim_start().to_owned();
            }
            if j + 1 == count {
                text.truncate(text.trim_end().len());
            }
            syllables.push(Syllable {
                text,
                start_us,
                end_us,
            });
        }
        let mut line = LyricLine {
            start_us: 0,
            end_us: 0,
            syllables,
            contact_redacted: false,
        };
        let redacted = redact_contact_details(&mut line);
        line.contact_redacted = redacted;
        line.syllables.retain(|s| !s.text.is_empty());
        // **A publisher's notice is not sung, so it is not drawn.** Dropped rather than masked,
        // which is where it parts company with the contact details above: an address can sit
        // inside something singable and a line that is *only* the notice cannot. The next line
        // keeps its own times; nothing here moves a syllable.
        //
        // A line that was nothing but contact details is dropped the same way: once masked it is
        // a row of dashes, which nobody sings either. KaraokeMachine keeps it, and only its
        // preview skips it; drawn over the notes mid-song it is a gap with a dash in it.
        let text = line.text();
        if notices::is_only_a_legal_notice(&text)
            || (redacted && !text.chars().any(char::is_alphanumeric))
        {
            continue;
        }
        if let (Some(first), Some(last)) = (line.syllables.first(), line.syllables.last()) {
            line.start_us = first.start_us;
            line.end_us = last.end_us;
            lines.push((line, redacted));
        }
    }
    let mut lines = trim_banners(lines);
    // After the banners go, so a credit in both cases at either end does not keep the words in
    // capitals.
    recase::recase_shouted(&mut lines);
    Read {
        lines,
        chord_marks: Vec::new(),
        divided,
        marked,
        track_names: Vec::new(),
    }
}

/// The lines without the banners at either end of the words, at most [`MAX_BANNER_LINES`] at
/// each.
///
/// KaraokeMachine skips them at the front of a song's preview; here they are dropped from what is
/// drawn, and from the end too, where a file as often signs off with its sequencer's credit. Only
/// the ends: a banner in the middle of a song is rarer than a false positive, and stopping at the
/// first sung line bounds the cost of one to a line at an end. A line whose contact details were
/// masked counts as a banner here, for the reason KaraokeMachine gives: the mask has already run,
/// so a telephone line arriving as `0**17 —` no longer trips the digit rule.
fn trim_banners(mut lines: Vec<(LyricLine, bool)>) -> Vec<LyricLine> {
    let banner = |(line, redacted): &(LyricLine, bool)| {
        *redacted || notices::looks_like_a_banner(&line.text())
    };
    let leading = lines
        .iter()
        .take(MAX_BANNER_LINES)
        .take_while(|l| banner(l))
        .count();
    lines.drain(..leading);
    let trailing = lines
        .iter()
        .rev()
        .take(MAX_BANNER_LINES)
        .take_while(|l| banner(l))
        .count();
    lines.truncate(lines.len() - trailing);
    lines.into_iter().map(|(line, _)| line).collect()
}

/// Replaces any contact details in `line`'s syllables with [`redact::MASK`]; whether any were.
///
/// Per syllable rather than on the joined line, because the screen draws the syllables one at a
/// time for the wipe. The spans are found on the joined line and mapped back onto the syllables
/// that produced it, so a syllable split across an address — `some` + `one@example.com` — is
/// handled: the first syllable the span touches carries the mask and the rest lose only the part
/// inside it. **Timing is never touched.**
fn redact_contact_details(line: &mut LyricLine) -> bool {
    let text = line.text();
    let spans = redact::contact_spans(&text);
    if spans.is_empty() {
        return false;
    }
    let mut offset = 0usize;
    for syllable in &mut line.syllables {
        let start = offset;
        let end = start + syllable.text.len();
        offset = end;

        let mut rebuilt = String::new();
        let mut cursor = start;
        for span in &spans {
            if span.end <= start || span.start >= end {
                continue;
            }
            rebuilt.push_str(&text[cursor..span.start.max(start)]);
            // The mask goes on the syllable the span *begins* in and nowhere else, so one address
            // leaves one dash however many syllables the file happened to split it into.
            if span.start >= start {
                rebuilt.push_str(redact::MASK);
            }
            cursor = span.end.min(end);
        }
        rebuilt.push_str(&text[cursor..end]);
        syllable.text = rebuilt;
    }
    true
}

impl crate::Song {
    /// The line to draw as the current one at `now_us`: the first that has not ended. `None`
    /// when every line has been sung, or the song has no lyrics.
    pub fn lyric_line_at(&self, now_us: u64) -> Option<usize> {
        let i = self.lyrics.partition_point(|l| l.end_us <= now_us);
        (i < self.lyrics.len()).then_some(i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use midly::num::{u15, u28};
    use midly::{Format, Header, Timing, TrackEvent};

    fn meta(delta: u32, message: MetaMessage<'static>) -> TrackEvent<'static> {
        TrackEvent {
            delta: u28::new(delta),
            kind: TrackEventKind::Meta(message),
        }
    }

    /// 480 ticks per quarter at the default 120 bpm: one tick is 1_000_000 / 960 µs, so 96 ticks
    /// are 100 ms.
    fn lyrics(tracks: Vec<Vec<TrackEvent<'static>>>) -> Vec<LyricLine> {
        let smf = Smf {
            header: Header::new(Format::Parallel, Timing::Metrical(u15::new(480))),
            tracks,
        };
        let micros = |tick: u64| tick * 1_000_000 / 960;
        read(&smf, micros, LyricsHints::default()).lines
    }

    fn texts(lines: &[LyricLine]) -> Vec<String> {
        lines.iter().map(LyricLine::text).collect()
    }

    #[test]
    fn soft_karaoke_reads_the_words_track_and_its_marks() {
        let lines = lyrics(vec![
            vec![
                meta(0, MetaMessage::Text(b"@KMIDI KARAOKE FILE")),
                meta(0, MetaMessage::Text(b"@TA Song")),
            ],
            vec![
                meta(0, MetaMessage::TrackName(b"Words")),
                meta(0, MetaMessage::Text(b"@LENGL")),
                meta(96, MetaMessage::Text(b"\\Hel")),
                meta(96, MetaMessage::Text(b"lo ")),
                meta(96, MetaMessage::Text(b"world")),
                meta(960, MetaMessage::Text(b"/Se")),
                meta(96, MetaMessage::Text(b"cond")),
            ],
        ]);
        assert_eq!(texts(&lines), vec!["Hello world", "Second"]);
        let first = &lines[0];
        assert_eq!(first.syllables[0].start_us, 100_000);
        assert_eq!(first.syllables[0].end_us, 200_000, "runs to the next");
        assert_eq!(
            first.syllables[2].end_us, 1_300_000,
            "the last is held at most a second"
        );
        assert_eq!(lines[1].start_us, 1_300_000);
    }

    #[test]
    fn lyric_events_with_trailing_marks_and_an_empty_end() {
        let lines = lyrics(vec![vec![
            meta(0, MetaMessage::Lyric(b"One ")),
            meta(96, MetaMessage::Lyric(b"two\r")),
            meta(96, MetaMessage::Lyric(b"")),
            meta(96, MetaMessage::Lyric(b"three")),
        ]]);
        assert_eq!(texts(&lines), vec!["One two", "three"]);
        assert_eq!(lines[0].end_us, 200_000, "the empty event ends 'two'");
    }

    #[test]
    fn a_file_without_marks_breaks_at_pauses() {
        let lines = lyrics(vec![vec![
            meta(0, MetaMessage::Lyric(b"a ")),
            meta(96, MetaMessage::Lyric(b"b ")),
            meta(96 * 20, MetaMessage::Lyric(b"see")),
        ]]);
        assert_eq!(texts(&lines), vec!["a b", "see"]);
    }

    #[test]
    fn a_text_track_named_lyrics_is_read_when_nothing_else_is() {
        let lines = lyrics(vec![vec![
            meta(0, MetaMessage::TrackName(b"Lyrics")),
            meta(0, MetaMessage::Text(b"la la")),
        ]]);
        assert_eq!(texts(&lines), vec!["la la"]);
        assert!(lyrics(vec![vec![meta(0, MetaMessage::Text(b"just a comment"))]]).is_empty());
    }

    #[test]
    fn latin_1_and_utf_8_are_decoded() {
        let latin = lyrics(vec![vec![meta(
            0,
            MetaMessage::Lyric(b"cora\xE7\xE3o \x93hi\x94"),
        )]]);
        assert_eq!(texts(&latin), vec!["coração \u{201C}hi\u{201D}"]);
        let utf8 = lyrics(vec![vec![meta(
            0,
            MetaMessage::Lyric("coração".as_bytes()),
        )]]);
        assert_eq!(texts(&utf8), vec!["coração"]);
    }

    #[test]
    fn the_current_line_is_the_first_not_yet_over() {
        let line = |start_us, end_us| LyricLine {
            start_us,
            end_us,
            syllables: Vec::new(),
            contact_redacted: false,
        };
        let song = crate::Song {
            lyrics: vec![line(1_000, 2_000), line(3_000, 4_000)],
            ..crate::Song::default()
        };
        assert_eq!(song.lyric_line_at(0), Some(0));
        assert_eq!(song.lyric_line_at(1_999), Some(0));
        assert_eq!(song.lyric_line_at(2_500), Some(1));
        assert_eq!(song.lyric_line_at(4_000), None);
        assert_eq!(crate::Song::default().lyric_line_at(0), None);
    }

    /// Lyric events on one track, 96 ticks (100 ms) apart.
    fn lyric_events(payloads: &[&'static [u8]]) -> Vec<LyricLine> {
        let events = payloads
            .iter()
            .enumerate()
            .map(|(i, p)| meta(if i == 0 { 0 } else { 96 }, MetaMessage::Lyric(p)))
            .collect();
        lyrics(vec![events])
    }

    fn joined(lines: &[LyricLine]) -> String {
        texts(lines).join("\n")
    }

    #[test]
    fn space_marks_are_read_as_the_spaces_they_stand_for() {
        let lines = lyric_events(&[b"Se_a", b"pron", b"ta ", b"pra"]);
        assert_eq!(joined(&lines), "Se apronta pra");
        let lines = lyric_events(&[b"THE ", b"MEL_ ", b"O_ ", b"DY ", b"one ", b"_", b"two"]);
        assert_eq!(joined(&lines), "THE MELODY one two");
    }

    #[test]
    fn a_key_annotation_before_the_first_word_is_dropped() {
        let lines = lyric_events(&[b"B=#####__C= ", b"It's_un", b"de", b"niable"]);
        assert_eq!(joined(&lines), "It's undeniable");
        // The annotation's field ran straight into the first word.
        let lines = lyric_events(&[b"E=####__Db=$$$$$__O", b"pen ", b"up"]);
        assert_eq!(joined(&lines), "Open up");
        // Its carried-over tail goes with it.
        let lines = lyric_events(&[b"G=#___Ab=$$$$ ", b"$$$$ ", b"one ", b"two"]);
        assert_eq!(joined(&lines), "one two");
    }

    /// Past the first word a key-shaped syllable is a syllable, and a bare run of `#` is never
    /// dropped without an annotation before it.
    #[test]
    fn a_key_shape_is_kept_where_it_is_not_an_annotation() {
        assert_eq!(
            joined(&lyric_events(&[b"one ", b"G=# ", b"two"])),
            "one G=# two"
        );
        assert_eq!(joined(&lyric_events(&[b"## ", b"one"])), "## one");
    }

    /// One chord event per change, one whole line per lyric event, a terminator on every payload
    /// because the fields are fixed length: the shape KaraokeMachine measured, invented words.
    const CHORD_FILE: [&[u8]; 16] = [
        b"%SOL\0",
        b"<WELL MY FRIENDS THE TIME HAS COME\0",
        b"%LA-\0",
        b"<RAISE THE ROOF AND HAVE SOME FUN\0",
        b"%FA7+\0",
        b"<THROW AWAY THE WORK TO BE DONE\0",
        b"%MI-7\0",
        b"<LET THE MUSIC PLAY ON\0",
        b"%DO\0",
        b"<EV'RYBODY SING\0",
        b"%SIb-\0",
        b"<EV'RYBODY DANCE\0",
        b"%SOL11\0",
        b"<LOSE YOURSELF IN WILD ROMANCE\0",
        b"%MIb7\0",
        b"<COME ON AND SING ALONG\0",
    ];

    #[test]
    fn a_chord_is_not_a_word_and_a_bracket_opens_a_line() {
        let lines = lyric_events(&CHORD_FILE);
        let text = joined(&lines);
        assert!(!text.contains('%'), "a chord reached the words: {text}");
        assert!(!text.contains('<'), "a line mark reached the words: {text}");
        assert_eq!(lines.len(), 8, "{text}");
        // Written in capitals, so drawn in sentence case.
        assert_eq!(lines[0].text(), "Well my friends the time has come");

        // A writer that closes its lines on the chord: the chord hands its break on.
        let mut file = CHORD_FILE;
        file[2] = b"/%LA-\0";
        assert_eq!(lyric_events(&file).len(), 8);

        // Without the bracketed lines the percent signs are percent signs.
        let mut file = CHORD_FILE;
        for (i, payload) in file.iter_mut().enumerate() {
            if i % 2 == 1 {
                *payload = b"a line of words /";
            }
        }
        assert!(joined(&lyric_events(&file)).contains('%'));
    }

    /// The chord marks of lyric events on each track, 96 ticks (100 ms) apart.
    fn chord_marks(tracks: &[&[&'static [u8]]]) -> Vec<(u64, String)> {
        let tracks = tracks
            .iter()
            .map(|payloads| {
                payloads
                    .iter()
                    .enumerate()
                    .map(|(i, p)| meta(if i == 0 { 0 } else { 96 }, MetaMessage::Lyric(p)))
                    .collect()
            })
            .collect();
        let smf = Smf {
            header: Header::new(Format::Parallel, Timing::Metrical(u15::new(480))),
            tracks,
        };
        read(&smf, |tick| tick * 1_000_000 / 960, LyricsHints::default())
            .chord_marks
            .into_iter()
            .map(|m| (m.time_us, m.symbol))
            .collect()
    }

    #[test]
    fn the_chords_marked_among_the_words_are_kept_as_written() {
        let marks = chord_marks(&[&CHORD_FILE]);
        let symbols: Vec<&str> = marks.iter().map(|(_, s)| s.as_str()).collect();
        assert_eq!(
            symbols,
            ["SOL", "LA-", "FA7+", "MI-7", "DO", "SIb-", "SOL11", "MIb7"]
        );
        // Every other event, 200 ms apart, from the start.
        let times: Vec<u64> = marks.iter().map(|(t, _)| *t).collect();
        assert_eq!(times, (0..8).map(|i| i * 200_000).collect::<Vec<_>>());

        // A chord that closes the line before it is still the chord; a space mark is not read.
        let mut file = CHORD_FILE;
        file[2] = b"/%LA-\0";
        file[4] = b"%E4_7\0";
        let marks = chord_marks(&[&file]);
        assert_eq!(marks[1].1, "LA-");
        assert_eq!(marks[2].1, "E4_7");

        // Written once for each singer, kept once.
        assert_eq!(chord_marks(&[&CHORD_FILE, &CHORD_FILE]).len(), 8);
    }

    #[test]
    fn chords_on_a_track_of_their_own_are_kept_beside_the_words() {
        let words: &[&'static [u8]] = &[b"<ONE LINE", b"<AND ANOTHER"];
        let chords: &[&'static [u8]] = &[
            b"%Cm", b"%Bb7", b"%Ab7", b"%G7", b"%Cm", b"%Fm", b"%G7", b"%Cm",
        ];
        let marks = chord_marks(&[words, chords]);
        assert_eq!(marks.len(), 8);
        assert_eq!(marks[1], (100_000, "Bb7".to_owned()));
    }

    #[test]
    fn a_few_percent_signs_are_not_a_chart() {
        let words: &[&'static [u8]] = &[
            b"%100 ", b"pure ", b"love ", b"%50 ", b"off ", b"%Cm", b"%G7", b"%F", b"%Bb", b"%Eb",
        ];
        assert!(chord_marks(&[words]).is_empty(), "seven is not a habit");

        // Notes listed under the mark at one moment, as a sequencer writes its channels down.
        let notes: Vec<TrackEvent<'static>> = (0..10)
            .map(|_| meta(0, MetaMessage::Text(b"%CH1: piano")))
            .collect();
        let smf = Smf {
            header: Header::new(Format::Parallel, Timing::Metrical(u15::new(480))),
            tracks: vec![notes],
        };
        let read = read(&smf, |tick| tick, LyricsHints::default());
        assert!(read.chord_marks.is_empty(), "{:?}", read.chord_marks);

        // And spread over the song: notes are sentences, not symbols.
        let note: &'static [u8] = b"%CH1: Gs/Word Box Messages";
        let notes: &[&'static [u8]] = &[note; 10];
        assert!(chord_marks(&[notes]).is_empty());
    }

    /// A tab over every syllable, a second under some, bare tabs for a solo and an event of two
    /// empty rows in the middle of a word.
    const HARP_FILE: [&[u8]; 20] = [
        b"6\nWalk ",
        b"-6\nin ",
        b"5b\nthe ",
        b"--7\nsun ",
        b"6\nshi",
        b"\n",
        b"-5\nning, ",
        b"4\nwalk\n7",
        b"-4\n in\n-8",
        b"5\n the",
        b"6'\n rain.",
        b"-8",
        b"7\n",
        b"-6",
        b"6",
        b"6\nSing ",
        b"-6\nit ",
        b"5\nout ",
        b"4\nloud ",
        b"-4\nnow.",
    ];

    #[test]
    fn a_harmonica_tab_is_not_a_word() {
        let text = joined(&lyric_events(&HARP_FILE));
        assert!(
            !text.chars().any(|c| c.is_ascii_digit()),
            "a tab reached the words: {text}"
        );
        assert!(text.contains("shining"), "{text}");
        assert!(
            text.contains("walk in the") && text.contains("rain."),
            "{text}"
        );
    }

    #[test]
    fn a_track_of_tabs_beside_the_words_is_dropped() {
        const WORDS: [&[u8]; 4] = [b"walk ", b"in ", b"the ", b"rain "];
        const TABS: [&[u8]; 4] = [b"6", b"-6", b"5b", b"-4"];
        let words = (0..20).map(|i| meta(240, MetaMessage::Lyric(WORDS[i % 4])));
        let tabs = (0..20).map(|i| meta(240, MetaMessage::Lyric(TABS[i % 4])));
        let text = joined(&lyrics(vec![words.collect(), tabs.collect()]));
        assert!(!text.chars().any(|c| c.is_ascii_digit()), "{text}");
        assert!(text.contains("walk in the rain"), "{text}");
        // With nothing beside it, the track of tabs is all the file has, and it stays.
        let alone: Vec<(usize, u64, Kind, String)> = (0..20)
            .map(|i| (1, i * 240, Kind::Lyric, "-6".to_owned()))
            .collect();
        assert!(annotations::harmonica_tab_tracks(&alone).is_empty());
        let mut beside = alone.clone();
        beside.extend((0..20).map(|i| (0, i * 240, Kind::Lyric, "la ".to_owned())));
        assert_eq!(annotations::harmonica_tab_tracks(&beside), vec![1]);
    }

    #[test]
    fn a_line_that_is_only_a_legal_notice_is_dropped_anywhere() {
        let lines = lyric_events(&[
            b"/First line",
            b"/ALL rights reserved. Not for broadcast or",
            b"/transmission of any kind.",
            b"/Second line",
            b"/All the rights and wrongs",
        ]);
        assert_eq!(
            texts(&lines),
            vec!["First line", "Second line", "All the rights and wrongs"]
        );
    }

    #[test]
    fn banners_at_either_end_of_the_words_are_dropped() {
        let lines = lyric_events(&[
            b"/Sequenced by Somebody",
            b"/****************",
            b"/(Intro)",
            b"/Hello darkness my old friend",
            b"/Copyright 1994 Some Publisher",
            b"/Stand by me",
            b"/Karaoke do Brasil",
            b"/7444",
        ]);
        assert_eq!(
            texts(&lines),
            vec![
                "Hello darkness my old friend",
                "Copyright 1994 Some Publisher",
                "Stand by me"
            ],
            "a banner in the middle stays"
        );
    }

    #[test]
    fn no_more_than_the_bound_is_dropped_from_an_end() {
        let mut payloads: Vec<&'static [u8]> = vec![b"/Vocals"; MAX_BANNER_LINES + 2];
        payloads.push(b"/a line of words");
        let lines = lyric_events(&payloads);
        assert_eq!(lines.len(), 3, "{:?}", texts(&lines));
    }

    #[test]
    fn contact_details_are_masked_across_syllables_and_keep_their_times() {
        let lines = lyric_events(&[
            b"/la la la",
            b"/Sung by some",
            b"one@example.com ",
            b"to",
            b"night",
            b"/la la la",
        ]);
        let line = &lines[1];
        assert_eq!(line.text(), "Sung by \u{2014} tonight");
        assert_eq!(line.syllables[1].text, " ");
        assert_eq!(line.syllables[2].start_us, 300_000, "no time moves");
        // A business card on its own at the start is a banner once masked.
        let lines = lyric_events(&[b"/someone@example.com (0**19) 5550123", b"/la la la"]);
        assert_eq!(texts(&lines), vec!["la la la"]);
        // Mid-song, a line of nothing but an address is dropped rather than drawn as a dash.
        let lines = lyric_events(&[b"/la la", b"/someone@example.com", b"/la la la"]);
        assert_eq!(texts(&lines), vec!["la la", "la la la"]);
    }

    #[test]
    fn a_file_that_spaces_every_syllable_is_drawn_on_a_divider() {
        let payloads: Vec<&'static [u8]> = [&b"/won "[..], b"der ", b"ful "]
            .into_iter()
            .cycle()
            .take(36)
            .collect();
        let lines = lyric_events(&payloads);
        assert_eq!(
            lines[0].text(),
            format!("won{SYLLABLE_DIVIDER}der{SYLLABLE_DIVIDER}ful")
        );
    }

    #[test]
    fn a_file_that_spaces_nothing_is_drawn_on_a_divider() {
        let payloads = vec![&b"la"[..]; 40];
        let lines = lyric_events(&payloads);
        assert!(
            lines[0]
                .text()
                .starts_with(&format!("la{SYLLABLE_DIVIDER}la"))
        );
        assert!(
            !lines[0].text().ends_with(SYLLABLE_DIVIDER),
            "a line does not end on one"
        );
    }

    /// `(delta, payload)` pairs as one track of lyric events.
    fn singer(events: &[(u32, &'static [u8])]) -> Vec<TrackEvent<'static>> {
        events
            .iter()
            .map(|&(delta, p)| meta(delta, MetaMessage::Lyric(p)))
            .collect()
    }

    #[test]
    fn a_line_several_singers_sing_together_is_drawn_once() {
        let lines = lyrics(vec![
            // A solo, then the chorus cut as `wh` `y`.
            singer(&[
                (0, b"/Hel"),
                (96, b"lo "),
                (96, b"there"),
                (768, b"/Tell "),
                (96, b"me "),
                (96, b"wh"),
                (96, b"y"),
            ]),
            // The chorus cut as `why`, then a line only this singer sings.
            singer(&[(960, b"/Tell "), (96, b"me "), (96, b"why"), (768, b"/Ooh")]),
            // The chorus again.
            singer(&[(960, b"/Tell "), (96, b"me "), (96, b"wh"), (96, b"y")]),
        ]);
        assert_eq!(texts(&lines), vec!["Hello there", "Tell me why", "Ooh"]);
    }

    #[test]
    fn the_track_with_more_words_is_the_one_kept() {
        let lines = lyrics(vec![
            singer(&[(0, b"Am "), (240, b"I "), (240, b"your "), (240, b"fire.")]),
            singer(&[
                (0, b"Am "),
                (240, b"I "),
                (120, b"(am I) "),
                (120, b"your "),
                (240, b"fire,"),
            ]),
        ]);
        assert_eq!(texts(&lines), vec!["Am I (am I) your fire,"]);
    }

    #[test]
    fn a_line_one_singer_splits_in_two_is_still_a_repeat() {
        let lines = lyrics(vec![
            singer(&[
                (0, b"Ain't "),
                (480, b"nothing "),
                (480, b"but "),
                (480, b"a "),
                (480, b"heartache/"),
            ]),
            singer(&[
                (0, b"Ain't "),
                (480, b"nothing/"),
                (480, b"but "),
                (480, b"a "),
                (480, b"heartache/"),
            ]),
        ]);
        assert_eq!(texts(&lines), vec!["Ain't nothing but a heartache"]);
    }

    #[test]
    fn a_duet_answering_itself_keeps_both_singers() {
        // Two singers overlap, sharing `I` and `you`, the second answering between the first's
        // words: not a part copied to each singer, so read as one stream, as before.
        let lines = lyrics(vec![
            singer(&[(0, b"I "), (240, b"love "), (240, b"you/")]),
            singer(&[
                (120, b"and "),
                (240, b"I "),
                (240, b"need "),
                (240, b"you/"),
            ]),
        ]);
        let all = joined(&lines);
        assert!(all.contains("love") && all.contains("need"), "{all:?}");
        assert_eq!(all.matches("you").count(), 2, "{all:?}");
    }

    #[test]
    fn words_split_over_tracks_by_verse_are_all_kept() {
        let lines = lyrics(vec![
            singer(&[(0, b"/First "), (96, b"verse")]),
            singer(&[(960, b"/Se"), (96, b"cond "), (96, b"verse")]),
        ]);
        assert_eq!(texts(&lines), vec!["First verse", "Second verse"]);
    }
}
