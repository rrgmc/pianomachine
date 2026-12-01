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
//! The text is UTF-8 when every payload is, and Windows-1252 (Latin-1 with the printable
//! characters Windows adds) otherwise, which is what nearly every older file is written in.

use midly::{MetaMessage, Smf, TrackEventKind};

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

/// The lyrics of `smf`, timed by `micros`; empty when it has none.
pub(crate) fn read(smf: &Smf, micros: impl Fn(u64) -> u64) -> Vec<LyricLine> {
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
    let utf8 = events
        .iter()
        .all(|(_, _, _, bytes)| std::str::from_utf8(bytes).is_ok());
    let decoded: Vec<(usize, u64, Kind, String)> = events
        .iter()
        .map(|&(track, tick, kind, bytes)| (track, tick, kind, decode(bytes, utf8)))
        .collect();

    let raws = pick(&decoded);
    build(raws, &micros)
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

    // Lyric events.
    let raws = collect(decoded, |_, kind, _| kind == Kind::Lyric);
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

/// The syllables of the events `accept` takes, with their line marks read.
fn collect(
    decoded: &[(usize, u64, Kind, String)],
    accept: impl Fn(usize, Kind, &str) -> bool,
) -> Vec<Raw> {
    let mut raws: Vec<Raw> = Vec::new();
    let mut pending = Break::None;
    for (track, tick, kind, text) in decoded {
        if !accept(*track, *kind, text) {
            continue;
        }
        // An event with nothing in it ends the syllable before it.
        if text.is_empty() {
            if let Some(last) = raws.last_mut()
                && last.end_tick.is_none()
                && *tick > last.tick
            {
                last.end_tick = Some(*tick);
            }
            continue;
        }
        let (leading, body, trailing) = split_marks(text);
        let break_before = leading.max(pending);
        pending = trailing;
        let body: String = body.chars().filter(|c| !c.is_control()).collect();
        if body.is_empty() {
            pending = pending.max(break_before);
            continue;
        }
        raws.push(Raw {
            tick: *tick,
            text: body,
            break_before,
            end_tick: None,
        });
    }
    raws.sort_by_key(|r| r.tick);
    raws
}

/// A payload as the break it asks for before itself, its text, and the break it asks for after.
fn split_marks(text: &str) -> (Break, &str, Break) {
    let mark = |c: char| match c {
        '\\' => Some(Break::Page),
        '/' | '\r' | '\n' => Some(Break::Line),
        // Padding from a fixed-length field: stepped over.
        c if c.is_control() => Some(Break::None),
        _ => None,
    };
    let mut leading = Break::None;
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let Some(b) = mark(c) else { break };
        leading = leading.max(b);
        rest = &rest[c.len_utf8()..];
    }
    let mut trailing = Break::None;
    while let Some(c) = rest.chars().next_back() {
        let Some(b) = mark(c) else { break };
        trailing = trailing.max(b);
        rest = &rest[..rest.len() - c.len_utf8()];
    }
    (leading, rest, trailing)
}

/// Whether a syllable starts a word: the one before ends in a space, or it starts with one.
fn starts_word(before: Option<&Raw>, raw: &Raw) -> bool {
    raw.text.starts_with(char::is_whitespace)
        || before.is_none_or(|b| b.text.ends_with(char::is_whitespace))
}

/// Groups syllables into lines and times them.
fn build(raws: Vec<Raw>, micros: &impl Fn(u64) -> u64) -> Vec<LyricLine> {
    let marked = raws.iter().any(|r| r.break_before != Break::None);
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
    let mut lines = Vec::with_capacity(groups.len());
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
        syllables.retain(|s| !s.text.is_empty());
        if let (Some(first), Some(last)) = (syllables.first(), syllables.last()) {
            lines.push(LyricLine {
                start_us: first.start_us,
                end_us: last.end_us,
                syllables,
            });
        }
    }
    lines
}

/// The text of a payload: UTF-8 when the whole file's text is, else Windows-1252.
fn decode(bytes: &[u8], utf8: bool) -> String {
    if utf8 && let Ok(text) = std::str::from_utf8(bytes) {
        return text.to_owned();
    }
    bytes.iter().map(|&b| windows_1252(b)).collect()
}

/// A Windows-1252 byte as a character: Latin-1, with Windows' printable characters at
/// `0x80`–`0x9F` (the five it leaves undefined stay as the C1 controls Latin-1 has there).
fn windows_1252(byte: u8) -> char {
    const HIGH: [char; 32] = [
        '\u{20AC}', '\u{81}', '\u{201A}', '\u{192}', '\u{201E}', '\u{2026}', '\u{2020}',
        '\u{2021}', '\u{2C6}', '\u{2030}', '\u{160}', '\u{2039}', '\u{152}', '\u{8D}', '\u{17D}',
        '\u{8F}', '\u{90}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}',
        '\u{2014}', '\u{2DC}', '\u{2122}', '\u{161}', '\u{203A}', '\u{153}', '\u{9D}', '\u{17E}',
        '\u{178}',
    ];
    match byte {
        0x80..=0x9F => HIGH[usize::from(byte - 0x80)],
        _ => char::from(byte),
    }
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
        read(&smf, micros)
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
            meta(96 * 20, MetaMessage::Lyric(b"c")),
        ]]);
        assert_eq!(texts(&lines), vec!["a b", "c"]);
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
}
