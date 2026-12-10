//! A song's lyrics: thin wrapper over `sm-lyrics`.

use midly::Smf;

pub use sm_lyrics::{
    ChordMark, LyricLine, SYLLABLE_DIVIDER, Syllable, is_known_label as is_known_encoding,
};

/// What a package knows about a song's lyrics, to read them by.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LyricsHints<'a> {
    /// The encoding they are written in, a WHATWG label such as `windows-1251` or `Shift_JIS`
    /// (see [`is_known_encoding`]); it wins over detection. A label that names nothing is ignored.
    pub encoding: Option<&'a str>,
    /// Their language, a BCP 47 tag such as `pl`, which hints detection.
    pub language: Option<&'a str>,
}

impl<'a> LyricsHints<'a> {
    fn into_sm(self) -> sm_lyrics::LyricsHints<'a> {
        sm_lyrics::LyricsHints {
            encoding: self.encoding,
            language: self.language,
            domain: None,
        }
    }
}

/// A song's lyrics as read: its lines, chord marks, and what the file said about its word ends.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Read {
    pub lines: Vec<LyricLine>,
    pub chord_marks: Vec<ChordMark>,
    pub divided: bool,
    pub marked: bool,
    pub track_names: Vec<Option<String>>,
}

const LYRIC_TRACK_NAMES: [&str; 5] = ["words", "lyrics", "lyric", "letra", "letras"];

/// The lyrics of `smf`, timed by `micros`, read as `hints` say; empty when it has none.
pub(crate) fn read(smf: &Smf<'_>, micros: impl Fn(u64) -> u64, hints: LyricsHints<'_>) -> Read {
    let options = sm_lyrics::MidiLyricsOptions {
        build: sm_lyrics::BuildOptions::default(),
        named_track_substring: false,
        lyric_track_names: &LYRIC_TRACK_NAMES,
    };
    let extracted = sm_lyrics::extract_midi_lyrics(smf, micros, hints.into_sm(), &options);
    Read {
        lines: extracted.timeline.lines,
        chord_marks: extracted.chord_marks,
        divided: extracted.timeline.word_ends.divided(),
        marked: extracted.timeline.lines_are_marked,
        track_names: extracted.track_names,
    }
}

/// The name of the encoding a file's lyrics are decoded in, decided as [`read`] decides it.
pub(crate) fn encoding_of(smf: &Smf<'_>, hints: LyricsHints<'_>) -> &'static str {
    sm_lyrics::detect_midi_encoding(smf, hints.into_sm()).name()
}

impl crate::Song {
    /// The line to draw as the current one at `now_us`: the first that has not ended. `None`
    /// when every line has been sung, or the song has no lyrics.
    pub fn lyric_line_at(&self, now_us: u64) -> Option<usize> {
        let i = self.lyrics.partition_point(|l| l.end_us <= now_us);
        (i < self.lyrics.len()).then_some(i)
    }
}
