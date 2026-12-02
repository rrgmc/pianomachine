//! A prototype chord detector, scored against the chord symbols some files carry: the research
//! behind `docs/research/chord-detection.md`.
//!
//! Some karaoke files mark chord symbols among their lyrics (`%Bm7`, `%SOL7+`), and a few carry a
//! chord chart as lyric, text or marker events of their own. Those symbols are the ground truth:
//! each holds from its event to the next. The detector reads only the notes, and its labels are
//! compared with the symbols every [`SAMPLE_US`] where anything pitched sounds.
//!
//! The detector gathers each window's pitch classes, weighted by how long each note sounds in it,
//! and scores every chord of its vocabulary by cosine similarity with the chord's tones, a prior
//! against rarer chords, and a bonus when the lowest note is the root. Several [`VARIANTS`] are
//! scored side by side: beat or bar windows, with or without the bass, with or without smoothing
//! (Viterbi, a fixed cost per change of chord), and a vocabulary of every chord or only major and
//! minor.
//!
//! A chart is believed as it is written; the list reports the transposition and the offset in
//! beats that would suit it best, and the totals how many charts would read better so moved.
//!
//! Identical files are read once, and files whose path holds `CHORDS_EXCLUDE` not at all: the
//! change cost was tuned on one folder, and the rest of a corpus scores it unseen. `CHORDS_LIST` lists every file scored with its accuracy and the
//! transposition and offset that would suit its chart best; `CHORDS_SHOW=<text>` prints, for
//! every file whose path holds the text, the chart and the detection bar by bar.
//!
//! ```text
//! cargo run --release -p pm-song --example chords -- <folder> [limit]
//! ```

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use midly::{MetaMessage, Smf, Timing, TrackEventKind};
use pm_song::{Beat, Song};

/// How often the chart and the detection are compared, in microseconds.
const SAMPLE_US: u64 = 50_000;
/// Fewest chord symbols a chart needs to be scored.
const MIN_SYMBOLS: usize = 8;
/// The share of an unmarked event stream that must read as chord symbols for it to be a chart.
const UNMARKED_SHARE: f64 = 0.8;
/// The share of `%`-marked events that must read as chord symbols for them to be a chart.
const MARKED_SHARE: f64 = 0.5;
/// The offsets tried between the chart and the music, in beats (positive: the chart is written
/// that many beats ahead of the music it names).
const OFFSETS_BEATS: [i32; 9] = [-8, -4, -2, -1, 0, 1, 2, 4, 8];
/// The offset that is no offset, as an index into [`OFFSETS_BEATS`].
const NO_OFFSET: usize = 4;

// ---------------------------------------------------------------------------------------------
// Chords

/// A chord's quality, as far as the detector and the scoring tell them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Kind {
    Maj,
    Min,
    Dim,
    Aug,
    Sus2,
    Sus4,
    Power,
    Dom7,
    Maj7,
    Min7,
    HalfDim7,
    Dim7,
    Maj6,
    Min6,
    MinMaj7,
}

impl Kind {
    const DETECTED: [Kind; 14] = [
        Kind::Maj,
        Kind::Min,
        Kind::Dim,
        Kind::Aug,
        Kind::Sus2,
        Kind::Sus4,
        Kind::Dom7,
        Kind::Maj7,
        Kind::Min7,
        Kind::HalfDim7,
        Kind::Dim7,
        Kind::Maj6,
        Kind::Min6,
        Kind::MinMaj7,
    ];

    /// The chord's tones, as semitones above the root.
    fn tones(self) -> &'static [u8] {
        match self {
            Kind::Maj => &[0, 4, 7],
            Kind::Min => &[0, 3, 7],
            Kind::Dim => &[0, 3, 6],
            Kind::Aug => &[0, 4, 8],
            Kind::Sus2 => &[0, 2, 7],
            Kind::Sus4 => &[0, 5, 7],
            Kind::Power => &[0, 7],
            Kind::Dom7 => &[0, 4, 7, 10],
            Kind::Maj7 => &[0, 4, 7, 11],
            Kind::Min7 => &[0, 3, 7, 10],
            Kind::HalfDim7 => &[0, 3, 6, 10],
            Kind::Dim7 => &[0, 3, 6, 9],
            Kind::Maj6 => &[0, 4, 7, 9],
            Kind::Min6 => &[0, 3, 7, 9],
            Kind::MinMaj7 => &[0, 3, 7, 11],
        }
    }

    /// The triad under a four-note chord.
    fn triad(self) -> Kind {
        match self {
            Kind::Dom7 | Kind::Maj7 | Kind::Maj6 => Kind::Maj,
            Kind::Min7 | Kind::Min6 | Kind::MinMaj7 => Kind::Min,
            Kind::HalfDim7 | Kind::Dim7 => Kind::Dim,
            other => other,
        }
    }

    /// Major (`true`) or minor (`false`), for a chord whose triad is one of the two.
    fn major(self) -> Option<bool> {
        match self.triad() {
            Kind::Maj => Some(true),
            Kind::Min => Some(false),
            _ => None,
        }
    }

    fn suffix(self) -> &'static str {
        match self {
            Kind::Maj => "",
            Kind::Min => "m",
            Kind::Dim => "dim",
            Kind::Aug => "aug",
            Kind::Sus2 => "sus2",
            Kind::Sus4 => "sus4",
            Kind::Power => "5",
            Kind::Dom7 => "7",
            Kind::Maj7 => "maj7",
            Kind::Min7 => "m7",
            Kind::HalfDim7 => "m7b5",
            Kind::Dim7 => "dim7",
            Kind::Maj6 => "6",
            Kind::Min6 => "m6",
            Kind::MinMaj7 => "mMaj7",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Chord {
    root: u8,
    kind: Kind,
    /// The bass pitch class: the root unless the chord is inverted or a slash chord.
    bass: u8,
}

const NAMES: [&str; 12] = [
    "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
];

impl std::fmt::Display for Chord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", NAMES[usize::from(self.root)], self.kind.suffix())?;
        if self.bass != self.root {
            write!(f, "/{}", NAMES[usize::from(self.bass)])?;
        }
        Ok(())
    }
}

/// What one symbol of a chart says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Symbol {
    Chord(Chord),
    /// `N.C.`: nothing is scored until the next symbol.
    NoChord,
}

// ---------------------------------------------------------------------------------------------
// Reading chord symbols

/// A root at the start of `s`, English (`C`, `F#`, `Bb`) or, with `latin`, solfège (`DO`, `SOL#`,
/// `SIb`), and what follows it.
fn parse_root(s: &str, latin: bool) -> Option<(u8, &str)> {
    const LATIN: [(&str, u8); 7] = [
        ("SOL", 7),
        ("DO", 0),
        ("RE", 2),
        ("MI", 4),
        ("FA", 5),
        ("LA", 9),
        ("SI", 11),
    ];
    let latin_root = LATIN.iter().find(|(name, _)| {
        latin
            && s.get(..name.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(name))
    });
    let (mut pc, mut rest) = if let Some(&(name, pc)) = latin_root {
        (pc, &s[name.len()..])
    } else {
        let pc = match s.as_bytes().first()? {
            b'C' => 0,
            b'D' => 2,
            b'E' => 4,
            b'F' => 5,
            b'G' => 7,
            b'A' => 9,
            b'B' => 11,
            _ => return None,
        };
        (pc, &s[1..])
    };
    loop {
        if let Some(r) = rest.strip_prefix('#').or_else(|| rest.strip_prefix('♯')) {
            pc = (pc + 1) % 12;
            rest = r;
        } else if let Some(r) = rest.strip_prefix('♭').or_else(|| {
            // `b` flats the root, unless it starts `b5`.
            rest.strip_prefix('b').filter(|r| !r.starts_with('5'))
        }) {
            pc = (pc + 11) % 12;
            rest = r;
        } else {
            return Some((pc, rest));
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Third {
    Major,
    Minor,
    Sus2,
    Sus4,
    None,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fifth {
    Perfect,
    Flat,
    Sharp,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Seventh {
    None,
    Minor,
    Major,
    Diminished,
    Sixth,
}

#[derive(Clone, Copy)]
enum Tok {
    Minor,
    Dim,
    Dim7,
    HalfDim,
    Aug,
    FlatFive,
    Sus2,
    Sus4,
    Power,
    Seventh,
    Maj7,
    Sixth,
    /// 9, 11, 13: a seventh is implied.
    Extension,
    /// add9, M, parentheses: nothing the scoring tells apart.
    Nothing,
}

/// The suffixes read after a root, longest first where one starts another.
const TOKENS: &[(&str, Tok)] = &[
    ("maj13", Tok::Maj7),
    ("maj9", Tok::Maj7),
    ("maj7", Tok::Maj7),
    ("Maj7", Tok::Maj7),
    ("MAJ7", Tok::Maj7),
    ("7M", Tok::Maj7),
    ("M7", Tok::Maj7),
    ("M9", Tok::Maj7),
    // Brazilian and Latin charts write a major seventh `7+`: `FA7+`, `A7+/D`.
    ("7+", Tok::Maj7),
    // French charts: `E  min_7th`, `D  Maj_7th    /F#`, `A min_ad9`.
    ("Maj_7th", Tok::Maj7),
    ("maj_7th", Tok::Maj7),
    ("7th", Tok::Seventh),
    ("ad9", Tok::Nothing),
    ("maj", Tok::Nothing),
    ("MAJ", Tok::Nothing),
    ("Maj", Tok::Nothing),
    ("m7b5", Tok::HalfDim),
    ("ø7", Tok::HalfDim),
    ("ø", Tok::HalfDim),
    ("(b5)", Tok::FlatFive),
    ("/b5", Tok::FlatFive),
    ("-5", Tok::FlatFive),
    ("b5", Tok::FlatFive),
    ("dim7", Tok::Dim7),
    ("°7", Tok::Dim7),
    ("º7", Tok::Dim7),
    ("dim", Tok::Dim),
    ("DIM", Tok::Dim),
    ("°", Tok::Dim),
    ("º", Tok::Dim),
    ("o", Tok::Dim),
    ("aug", Tok::Aug),
    ("AUG", Tok::Aug),
    ("(#5)", Tok::Aug),
    ("#5", Tok::Aug),
    ("+5", Tok::Aug),
    ("+", Tok::Aug),
    ("sus4", Tok::Sus4),
    ("sus2", Tok::Sus2),
    ("sus", Tok::Sus4),
    ("SUS4", Tok::Sus4),
    ("SUS", Tok::Sus4),
    ("min", Tok::Minor),
    ("MIN", Tok::Minor),
    ("mi", Tok::Minor),
    ("m", Tok::Minor),
    ("-", Tok::Minor),
    ("(add11)", Tok::Nothing),
    ("(add9)", Tok::Nothing),
    ("(add2)", Tok::Nothing),
    ("(add4)", Tok::Nothing),
    ("add11", Tok::Nothing),
    ("add9", Tok::Nothing),
    ("add2", Tok::Nothing),
    ("add4", Tok::Nothing),
    ("(9)", Tok::Nothing),
    // French charts write a seventh over a suspension `7/4`.
    ("/4", Tok::Sus4),
    ("5+", Tok::Aug),
    ("5#", Tok::Aug),
    ("_5b", Tok::FlatFive),
    ("5b", Tok::FlatFive),
    ("#11", Tok::Extension),
    ("#9", Tok::Extension),
    ("b13", Tok::Extension),
    ("b9", Tok::Extension),
    ("/7", Tok::Seventh),
    ("/9", Tok::Extension),
    ("13", Tok::Extension),
    ("11", Tok::Extension),
    ("9", Tok::Extension),
    ("7", Tok::Seventh),
    ("6", Tok::Sixth),
    ("5", Tok::Power),
    ("4", Tok::Sus4),
    ("2", Tok::Sus2),
    ("M", Tok::Nothing),
    ("_", Tok::Nothing),
    (" ", Tok::Nothing),
    ("(", Tok::Nothing),
    (")", Tok::Nothing),
    (".", Tok::Nothing),
];

/// Reads a chord symbol, the whole of `s`; `None` if any of it is not understood.
fn parse_symbol(s: &str, latin: bool) -> Option<Symbol> {
    let s = s.trim();
    if matches!(
        s.to_ascii_lowercase().as_str(),
        "nc" | "n.c." | "n.c" | "no_chord" | "no chord" | "nochord" | "n/c"
    ) {
        return Some(Symbol::NoChord);
    }
    let (root, mut rest) = parse_root(s, latin)?;
    let (mut third, mut fifth, mut seventh) = (Third::Major, Fifth::Perfect, Seventh::None);
    let mut bass = root;
    while !rest.is_empty() {
        if let Some(&(text, tok)) = TOKENS.iter().find(|(t, _)| rest.starts_with(t)) {
            rest = &rest[text.len()..];
            match tok {
                Tok::Minor => third = Third::Minor,
                Tok::Dim => (third, fifth) = (Third::Minor, Fifth::Flat),
                Tok::Dim7 => {
                    (third, fifth, seventh) = (Third::Minor, Fifth::Flat, Seventh::Diminished);
                }
                Tok::HalfDim => {
                    (third, fifth, seventh) = (Third::Minor, Fifth::Flat, Seventh::Minor)
                }
                Tok::Aug => fifth = Fifth::Sharp,
                Tok::FlatFive => fifth = Fifth::Flat,
                Tok::Sus2 => third = Third::Sus2,
                Tok::Sus4 => third = Third::Sus4,
                Tok::Power => third = Third::None,
                Tok::Seventh if seventh != Seventh::Major => seventh = Seventh::Minor,
                Tok::Seventh => {}
                Tok::Maj7 => seventh = Seventh::Major,
                Tok::Sixth => seventh = Seventh::Sixth,
                Tok::Extension if seventh == Seventh::None => seventh = Seventh::Minor,
                Tok::Extension | Tok::Nothing => {}
            }
        } else {
            (bass, rest) = parse_root(rest.strip_prefix('/')?, latin)?;
        }
    }
    let kind = match (third, fifth, seventh) {
        (Third::Major, Fifth::Perfect, Seventh::None) => Kind::Maj,
        (Third::Minor, Fifth::Perfect, Seventh::None) => Kind::Min,
        (Third::Minor, Fifth::Flat, Seventh::None) => Kind::Dim,
        (Third::Major, Fifth::Sharp, Seventh::None | Seventh::Minor) => Kind::Aug,
        (Third::Sus2, Fifth::Perfect, _) => Kind::Sus2,
        // A seventh over a suspension is scored as the suspension.
        (Third::Sus4, Fifth::Perfect, _) => Kind::Sus4,
        (Third::None, Fifth::Perfect, Seventh::None) => Kind::Power,
        (Third::Major, Fifth::Perfect, Seventh::Minor) => Kind::Dom7,
        (Third::Major, Fifth::Perfect, Seventh::Major) => Kind::Maj7,
        (Third::Minor, Fifth::Perfect, Seventh::Minor) => Kind::Min7,
        (Third::Minor, Fifth::Flat, Seventh::Minor) => Kind::HalfDim7,
        (Third::Minor, Fifth::Flat, Seventh::Diminished) => Kind::Dim7,
        (Third::Major, Fifth::Perfect, Seventh::Sixth) => Kind::Maj6,
        (Third::Minor, Fifth::Perfect, Seventh::Sixth) => Kind::Min6,
        (Third::Minor, Fifth::Perfect, Seventh::Major) => Kind::MinMaj7,
        _ => return None,
    };
    Some(Symbol::Chord(Chord { root, kind, bass }))
}

// ---------------------------------------------------------------------------------------------
// Finding a chart in a file

/// Converts ticks to microseconds, as `pm-song`'s own `TickClock`.
struct Clock {
    segments: Vec<(u64, f64, f64)>,
}

impl Clock {
    fn new(smf: &Smf) -> Self {
        let ppq = match smf.header.timing {
            Timing::Metrical(ppq) => ppq,
            Timing::Timecode(fps, sub) => {
                let per_tick = 1_000_000.0 / (f64::from(fps.as_f32()) * f64::from(sub));
                return Self {
                    segments: vec![(0, 0.0, per_tick)],
                };
            }
        };
        let ppq = f64::from(ppq.as_int().max(1));
        let mut changes = Vec::new();
        for track in &smf.tracks {
            let mut tick = 0u64;
            for event in track {
                tick += u64::from(event.delta.as_int());
                if let TrackEventKind::Meta(MetaMessage::Tempo(t)) = event.kind {
                    changes.push((tick, t.as_int()));
                }
            }
        }
        changes.sort_by_key(|c| c.0);
        let mut segments = vec![(0u64, 0.0f64, 500_000.0 / ppq)];
        for (tick, us) in changes {
            let &(start, at, per_tick) = segments.last().expect("never empty");
            let here = at + (tick - start) as f64 * per_tick;
            let per_tick = f64::from(us) / ppq;
            if tick == start {
                *segments.last_mut().expect("never empty") = (tick, at, per_tick);
            } else {
                segments.push((tick, here, per_tick));
            }
        }
        Self { segments }
    }

    fn micros(&self, tick: u64) -> u64 {
        let i = self.segments.partition_point(|s| s.0 <= tick);
        let (start, at, per_tick) = self.segments[i.saturating_sub(1)];
        (at + (tick - start) as f64 * per_tick).round() as u64
    }
}

/// Where a chart was found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Source {
    /// `%`-marked events among the lyrics.
    Marked,
    /// A stream of lyric events that are chord symbols and nothing else.
    Lyrics,
    /// Text events.
    Text,
    /// Marker or cue events.
    Markers,
}

struct Chart {
    source: Source,
    /// Symbols by time.
    symbols: Vec<(u64, Symbol)>,
    /// The symbols as written, in event order.
    written: Vec<String>,
    /// Events that looked like chord symbols but were not understood.
    unread: Vec<String>,
}

/// The chart a file carries, if any: the longest stream of chord symbols in one kind of event on
/// one track.
fn find_chart(smf: &Smf) -> Option<Chart> {
    let clock = Clock::new(smf);
    let mut best: Option<Chart> = None;
    for track in &smf.tracks {
        // Per kind of event: (time, text, marked).
        let mut streams: BTreeMap<u8, Vec<(u64, String, bool)>> = BTreeMap::new();
        let mut tick = 0u64;
        for event in track {
            tick += u64::from(event.delta.as_int());
            let (kind, bytes) = match event.kind {
                TrackEventKind::Meta(MetaMessage::Text(b)) => (1, b),
                TrackEventKind::Meta(MetaMessage::Lyric(b)) => (5, b),
                TrackEventKind::Meta(MetaMessage::Marker(b)) => (6, b),
                TrackEventKind::Meta(MetaMessage::CuePoint(b)) => (7, b),
                _ => continue,
            };
            // Chord symbols are ASCII; Latin-1 keeps the rare degree sign.
            let text: String = bytes.iter().map(|&b| char::from(b)).collect();
            let text = text
                .trim_matches(|c: char| c.is_whitespace() || c.is_control())
                .trim_start_matches(['/', '\\', '<'])
                .trim_end_matches(['/', '\\']);
            if text.is_empty() {
                continue;
            }
            let (marked, body) = match text.strip_prefix('%') {
                Some(body) => (true, body),
                // In an unmarked lyric stream a trailing `-` joins syllables (`C-`, `G7-`): the
                // minor sign is read only in marked, solfège charts.
                None if kind == 5 => (false, text.trim_end_matches('-')),
                None => (false, text),
            };
            streams.entry(kind).or_default().push((
                clock.micros(tick),
                body.trim().to_string(),
                marked,
            ));
        }
        for (kind, events) in streams {
            let marked: Vec<_> = events.iter().filter(|e| e.2).collect();
            let (source, candidates, latin, share) = if marked.len() >= MIN_SYMBOLS {
                (Source::Marked, marked, true, MARKED_SHARE)
            } else {
                let source = match kind {
                    1 => Source::Text,
                    5 => Source::Lyrics,
                    _ => Source::Markers,
                };
                (source, events.iter().collect(), false, UNMARKED_SHARE)
            };
            let mut symbols = Vec::new();
            let mut written = Vec::new();
            let mut unread = Vec::new();
            for (time, text, _) in &candidates {
                match parse_symbol(text, latin) {
                    Some(symbol) => {
                        symbols.push((*time, symbol));
                        written.push(text.clone());
                    }
                    None => unread.push(text.clone()),
                }
            }
            let distinct_times = symbols.iter().map(|s| s.0).collect::<HashSet<_>>().len();
            // Markers `A`, `B`, `C` name a song's sections, not its chords: an unmarked chart of
            // single letters is not believed.
            let letters_only = source != Source::Marked && written.iter().all(|t| t.len() == 1);
            if symbols.len() < MIN_SYMBOLS
                || (symbols.len() as f64) < candidates.len() as f64 * share
                || distinct_times < MIN_SYMBOLS
                || letters_only
            {
                continue;
            }
            if best
                .as_ref()
                .is_none_or(|b| b.symbols.len() < symbols.len())
            {
                symbols.sort_by_key(|s| s.0);
                best = Some(Chart {
                    source,
                    symbols,
                    written,
                    unread,
                });
            }
        }
    }
    best
}

// ---------------------------------------------------------------------------------------------
// The detector

#[derive(Clone, Copy)]
enum Window {
    Beat,
    Bar,
}

#[derive(Clone, Copy)]
struct Variant {
    name: &'static str,
    window: Window,
    bass: bool,
    /// The cost of a change of chord between windows; `None` decides each window alone.
    change_cost: Option<f32>,
    /// Only major and minor triads.
    majmin: bool,
    /// Leaves out the channel [`melody_channel`] guesses carries the tune.
    melody_out: bool,
}

const VARIANTS: [Variant; 8] = [
    Variant {
        name: "beat",
        window: Window::Beat,
        bass: false,
        change_cost: None,
        majmin: false,
        melody_out: false,
    },
    Variant {
        name: "beat+bass",
        window: Window::Beat,
        bass: true,
        change_cost: None,
        majmin: false,
        melody_out: false,
    },
    Variant {
        name: "beat+bass+smooth",
        window: Window::Beat,
        bass: true,
        change_cost: Some(0.25),
        majmin: false,
        melody_out: false,
    },
    Variant {
        name: "beat+bass+smooth, melody out",
        window: Window::Beat,
        bass: true,
        change_cost: Some(0.25),
        majmin: false,
        melody_out: true,
    },
    Variant {
        name: "...melody out, maj/min only",
        window: Window::Beat,
        bass: true,
        change_cost: Some(0.25),
        majmin: true,
        melody_out: true,
    },
    Variant {
        name: "bar+bass",
        window: Window::Bar,
        bass: true,
        change_cost: None,
        majmin: false,
        melody_out: false,
    },
    Variant {
        name: "beat+bass+smooth, maj/min only",
        window: Window::Beat,
        bass: true,
        change_cost: Some(0.25),
        majmin: true,
        melody_out: false,
    },
    Variant {
        name: "beat, maj/min only",
        window: Window::Beat,
        bass: false,
        change_cost: None,
        majmin: true,
        melody_out: false,
    },
];

/// The costs of a change of chord tried with the main variant.
const COSTS: [f32; 6] = [0.04, 0.08, 0.15, 0.25, 0.4, 0.6];

/// The variant the per-file list and `CHORDS_SHOW` use.
const MAIN_VARIANT: usize = 2;

/// The score added when the lowest note is the chord's root.
const BASS_ROOT_BONUS: f32 = 0.10;

/// A prior against each kind, subtracted from its score: the rarer, the more.
fn prior(kind: Kind) -> f32 {
    match kind {
        Kind::Maj | Kind::Min => 0.0,
        Kind::Dom7 | Kind::Min7 => 0.02,
        Kind::Maj7 => 0.03,
        Kind::Sus4 | Kind::Dim => 0.04,
        Kind::HalfDim7 => 0.05,
        _ => 0.06,
    }
}

/// The windows a song is read in, `[start, end)` in microseconds.
fn windows(song: &Song, window: Window) -> Vec<(u64, u64)> {
    let beats = &song.tempo_map.beats;
    let mut starts: Vec<u64> = match window {
        Window::Beat => beats.iter().map(|b| b.time_us).collect(),
        Window::Bar => beats
            .iter()
            .filter(|b| b.is_downbeat())
            .map(|b| b.time_us)
            .collect(),
    };
    if starts.is_empty() {
        starts = (0..=song.duration_us / 500_000)
            .map(|i| i * 500_000)
            .collect();
    }
    starts.push(
        song.duration_us
            .max(starts.last().copied().unwrap_or(0) + 1),
    );
    starts.windows(2).map(|w| (w[0], w[1])).collect()
}

/// A window's pitch classes, weighted by how long each sounds, and its bass: the lowest note that
/// sounds through at least a quarter of the window, or the lowest of all.
fn chroma(song: &Song, (from, to): (u64, u64), left_out: Option<u8>) -> Option<([f32; 12], u8)> {
    let mut x = [0f32; 12];
    let mut lowest: Option<u8> = None;
    let mut lowest_long: Option<u8> = None;
    let len = (to - from).max(1);
    for (_, note) in song.notes_between(from, to) {
        if note.drums || Some(note.channel) == left_out {
            continue;
        }
        let overlap = note.end_us.min(to) - note.start_us.max(from);
        x[usize::from(note.key % 12)] += overlap as f32 / len as f32;
        lowest = Some(lowest.map_or(note.key, |l| l.min(note.key)));
        if overlap * 4 >= len {
            lowest_long = Some(lowest_long.map_or(note.key, |l| l.min(note.key)));
        }
    }
    let total: f32 = x.iter().sum();
    if total <= 0.0 {
        return None;
    }
    Some((x, lowest_long.or(lowest)? % 12))
}

/// A guess at the channel that carries the tune, as a karaoke file plays the sung line: of the
/// channels with at least 100 notes that seldom overlap, the highest on average.
fn melody_channel(song: &Song) -> Option<u8> {
    // Notes, notes starting before the one before ends, and the sum of keys.
    let mut stats = [(0u64, 0u64, 0u64); 16];
    let mut last_end = [0u64; 16];
    for note in song.notes.iter().filter(|n| !n.drums) {
        let c = usize::from(note.channel);
        stats[c].0 += 1;
        if note.start_us + 20_000 < last_end[c] {
            stats[c].1 += 1;
        }
        last_end[c] = last_end[c].max(note.end_us);
        stats[c].2 += u64::from(note.key);
    }
    (0..16u8)
        .filter(|&c| {
            let (n, overlapping, _) = stats[usize::from(c)];
            n >= 100 && overlapping * 10 < n
        })
        .max_by_key(|&c| {
            let (n, _, keys) = stats[usize::from(c)];
            keys / n
        })
}

/// Every chord the variant may name, with its tones as a mask of pitch classes.
fn vocabulary(variant: &Variant) -> Vec<(u8, Kind, u16)> {
    let kinds: &[Kind] = if variant.majmin {
        &[Kind::Maj, Kind::Min]
    } else {
        &Kind::DETECTED
    };
    let mut out = Vec::new();
    for root in 0..12u8 {
        for &kind in kinds {
            let mask = kind
                .tones()
                .iter()
                .fold(0u16, |m, t| m | 1 << ((root + t) % 12));
            out.push((root, kind, mask));
        }
    }
    out
}

/// The chord detected in each window, `None` where nothing pitched sounds.
fn detect(song: &Song, variant: &Variant) -> Vec<((u64, u64), Option<Chord>)> {
    let vocab = vocabulary(variant);
    let wins = windows(song, variant.window);
    let left_out = if variant.melody_out {
        melody_channel(song)
    } else {
        None
    };
    let chromas: Vec<_> = wins.iter().map(|&w| chroma(song, w, left_out)).collect();
    // Each window's score for each chord of the vocabulary.
    let scores: Vec<Option<Vec<f32>>> = chromas
        .iter()
        .map(|c| {
            let (x, bass) = (*c)?;
            let norm = x.iter().map(|v| v * v).sum::<f32>().sqrt();
            Some(
                vocab
                    .iter()
                    .map(|&(root, kind, mask)| {
                        let inside: f32 =
                            (0..12).filter(|p| mask & 1 << p != 0).map(|p| x[p]).sum();
                        let n = kind.tones().len() as f32;
                        let mut s = inside / (norm * n.sqrt()) - prior(kind);
                        if variant.bass && bass == root {
                            s += BASS_ROOT_BONUS;
                        }
                        s
                    })
                    .collect(),
            )
        })
        .collect();
    let choice: Vec<Option<usize>> = match variant.change_cost {
        None => scores
            .iter()
            .map(|s| s.as_ref().map(|s| argmax(s)))
            .collect(),
        Some(cost) => viterbi(&scores, vocab.len(), cost),
    };
    wins.iter()
        .zip(&choice)
        .zip(&chromas)
        .map(|((&w, c), x)| {
            let chord = c.zip(*x).map(|(i, (_, bass))| {
                let (root, kind, mask) = vocab[i];
                Chord {
                    root,
                    kind,
                    bass: if mask & 1 << bass != 0 { bass } else { root },
                }
            });
            (w, chord)
        })
        .collect()
}

fn argmax(s: &[f32]) -> usize {
    let mut best = 0;
    for (i, &v) in s.iter().enumerate() {
        if v > s[best] {
            best = i;
        }
    }
    best
}

/// The best path through the windows' scores, `cost` taken off at each change of chord. A
/// silent window keeps the path where it was.
fn viterbi(scores: &[Option<Vec<f32>>], states: usize, cost: f32) -> Vec<Option<usize>> {
    let mut total = vec![0f32; states];
    let mut back: Vec<Vec<u16>> = Vec::with_capacity(scores.len());
    for s in scores {
        let best_prev = argmax(&total);
        let best_total = total[best_prev];
        let mut from = vec![0u16; states];
        let mut next = vec![0f32; states];
        for j in 0..states {
            let (stay, switch) = (total[j], best_total - cost);
            let (t, f) = if stay >= switch {
                (stay, j)
            } else {
                (switch, best_prev)
            };
            next[j] = t + s.as_ref().map_or(0.0, |s| s[j]);
            from[j] = f as u16;
        }
        total = next;
        back.push(from);
    }
    let mut path = vec![None; scores.len()];
    let mut state = argmax(&total);
    for i in (0..scores.len()).rev() {
        if scores[i].is_some() {
            path[i] = Some(state);
        }
        state = usize::from(back[i][state]);
    }
    path
}

// ---------------------------------------------------------------------------------------------
// Scoring

/// Samples scored and samples right, for each measure.
#[derive(Clone, Copy, Default)]
struct Tally {
    root: (u64, u64),
    majmin: (u64, u64),
    triad: (u64, u64),
    full: (u64, u64),
    bass: (u64, u64),
}

impl Tally {
    fn add(&mut self, o: &Tally) {
        for (a, b) in self.pairs_mut().into_iter().zip(o.pairs()) {
            a.0 += b.0;
            a.1 += b.1;
        }
    }

    fn pairs(&self) -> [(u64, u64); 5] {
        [self.root, self.majmin, self.triad, self.full, self.bass]
    }

    fn pairs_mut(&mut self) -> [&mut (u64, u64); 5] {
        [
            &mut self.root,
            &mut self.majmin,
            &mut self.triad,
            &mut self.full,
            &mut self.bass,
        ]
    }
}

fn count(pair: &mut (u64, u64), right: bool) {
    pair.0 += 1;
    pair.1 += u64::from(right);
}

fn pct((n, right): (u64, u64)) -> f64 {
    if n == 0 {
        return f64::NAN;
    }
    right as f64 * 100.0 / n as f64
}

/// The chart's symbol at `t`.
fn symbol_at(symbols: &[(u64, Symbol)], t: u64) -> Option<Symbol> {
    let i = symbols.partition_point(|s| s.0 <= t);
    symbols.get(i.checked_sub(1)?).map(|s| s.1)
}

/// The detection at `t`.
fn detected_at(detection: &[((u64, u64), Option<Chord>)], t: u64) -> Option<Chord> {
    let i = detection.partition_point(|d| d.0.0 <= t);
    detection.get(i.checked_sub(1)?).and_then(|d| d.1)
}

/// `t` moved by `k` beats, keeping its place within the beat.
fn shift(beats: &[Beat], t: u64, k: i32) -> u64 {
    if k == 0 || beats.len() < 2 {
        return t;
    }
    let last = beats.len() - 2;
    let i = beats
        .partition_point(|b| b.time_us <= t)
        .saturating_sub(1)
        .min(last);
    let (a, b) = (beats[i].time_us, beats[i + 1].time_us);
    let within = (t as f64 - a as f64) / (b - a).max(1) as f64;
    let j = (i as i64 + i64::from(k)).clamp(0, last as i64) as usize;
    let (a, b) = (beats[j].time_us, beats[j + 1].time_us);
    (a as f64 + within * (b - a) as f64).max(0.0) as u64
}

/// The chart against the detection, the chart read `offset_beats` beats ahead of the music and
/// transposed by `transpose` semitones.
fn score(
    chart: &Chart,
    detection: &[((u64, u64), Option<Chord>)],
    beats: &[Beat],
    end_us: u64,
    offset_beats: i32,
    transpose: u8,
) -> Tally {
    let mut tally = Tally::default();
    let Some(&(first, _)) = chart.symbols.first() else {
        return tally;
    };
    let mut t = first;
    while t < end_us {
        let chart_t = shift(beats, t, -offset_beats);
        let truth = symbol_at(&chart.symbols, chart_t);
        if let (Some(Symbol::Chord(truth)), Some(d)) = (truth, detected_at(detection, t)) {
            let truth = Chord {
                root: (truth.root + transpose) % 12,
                bass: (truth.bass + transpose) % 12,
                kind: truth.kind,
            };
            let root = d.root == truth.root;
            count(&mut tally.root, root);
            if let Some(major) = truth.kind.major() {
                count(&mut tally.majmin, root && d.kind.major() == Some(major));
            }
            if truth.kind != Kind::Power {
                count(
                    &mut tally.triad,
                    root && d.kind.triad() == truth.kind.triad(),
                );
                count(&mut tally.full, root && d.kind == truth.kind);
            }
            // Charts seldom write an inversion, so the bass is scored only where one is written.
            if truth.bass != truth.root {
                count(&mut tally.bass, d.bass == truth.bass);
            }
        }
        t += SAMPLE_US;
    }
    tally
}

/// The kinds of mistake, at the major-minor level: the root right and the quality wrong; another
/// root whose triad shares two tones with the chart's (its relative or a mediant: `Am` for `C`);
/// one a fifth away (`G` or `F` for `C`); anything else.
const CONFUSIONS: [&str; 4] = [
    "right root, wrong quality",
    "relative or mediant (two tones shared)",
    "a fifth away",
    "other",
];

fn confusions(chart: &Chart, detection: &[((u64, u64), Option<Chord>)], end_us: u64) -> [u64; 4] {
    let mask = |c: Chord| {
        c.kind
            .triad()
            .tones()
            .iter()
            .fold(0u16, |m, t| m | 1 << ((c.root + t) % 12))
    };
    let mut out = [0u64; 4];
    let Some(&(mut t, _)) = chart.symbols.first() else {
        return out;
    };
    while t < end_us {
        if let (Some(Symbol::Chord(truth)), Some(d)) =
            (symbol_at(&chart.symbols, t), detected_at(detection, t))
            && let Some(major) = truth.kind.major()
            && !(d.root == truth.root && d.kind.major() == Some(major))
        {
            let interval = (d.root + 12 - truth.root) % 12;
            let i = if d.root == truth.root {
                0
            } else if (mask(d) & mask(truth)).count_ones() >= 2 {
                1
            } else if interval == 5 || interval == 7 {
                2
            } else {
                3
            };
            out[i] += 1;
        }
        t += SAMPLE_US;
    }
    out
}

// ---------------------------------------------------------------------------------------------

fn walk(dir: &Path, out: &mut Vec<PathBuf>, limit: usize) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= limit {
            return;
        }
        let path = entry.path();
        if path.is_dir() {
            walk(&path, out, limit);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "mid" | "midi" | "kar"))
        {
            out.push(path);
        }
    }
}

/// FNV-1a, to read identical files once.
fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(root) = args.next() else {
        eprintln!("usage: chords <folder> [limit]");
        std::process::exit(2);
    };
    let limit = args
        .next()
        .and_then(|l| l.parse().ok())
        .unwrap_or(usize::MAX);
    let list = std::env::var_os("CHORDS_LIST").is_some();
    let show = std::env::var("CHORDS_SHOW").ok();
    let exclude = std::env::var("CHORDS_EXCLUDE")
        .ok()
        .filter(|e| !e.is_empty());

    let started = Instant::now();
    let mut files = Vec::new();
    walk(Path::new(&root), &mut files, limit);

    let mut seen = HashSet::new();
    let (mut read, mut duplicates, mut unreadable) = (0usize, 0usize, 0usize);
    let mut sources: BTreeMap<Source, usize> = BTreeMap::new();
    let mut truth_kinds: BTreeMap<Kind, u64> = BTreeMap::new();
    let mut unread: BTreeMap<String, usize> = BTreeMap::new();
    let mut totals = [Tally::default(); VARIANTS.len()];
    let mut per_file_majmin: Vec<Vec<f64>> = vec![Vec::new(); VARIANTS.len()];
    let mut offsets = [Tally::default(); OFFSETS_BEATS.len()];
    let mut shifted: BTreeMap<i32, usize> = BTreeMap::new();
    let mut aligned = Tally::default();
    let mut sweep = [Tally::default(); COSTS.len()];
    let mut mistakes = [0u64; CONFUSIONS.len()];
    let mut transposed = 0usize;
    let mut corrected = Tally::default();
    let mut detect_time = Duration::ZERO;
    let mut song_time = Duration::ZERO;

    for path in &files {
        if exclude
            .as_ref()
            .is_some_and(|e| path.to_string_lossy().contains(e.as_str()))
        {
            continue;
        }
        let Ok(bytes) = std::fs::read(path) else {
            unreadable += 1;
            continue;
        };
        if !seen.insert(fingerprint(&bytes)) {
            duplicates += 1;
            continue;
        }
        read += 1;
        let Ok(smf) = Smf::parse(&bytes) else {
            unreadable += 1;
            continue;
        };
        let Some(chart) = find_chart(&smf) else {
            continue;
        };
        let Ok(song) = Song::from_bytes(&bytes) else {
            unreadable += 1;
            continue;
        };
        *sources.entry(chart.source).or_default() += 1;
        for text in &chart.unread {
            *unread.entry(text.clone()).or_default() += 1;
        }
        let end_us = song.notes.iter().map(|n| n.end_us).max().unwrap_or(0);
        let beats = &song.tempo_map.beats;
        for w in chart.symbols.windows(2) {
            if let Symbol::Chord(c) = w[0].1 {
                *truth_kinds.entry(c.kind).or_default() += (w[1].0 - w[0].0) / SAMPLE_US;
            }
        }
        song_time += Duration::from_micros(song.duration_us);

        let mut main = None;
        for (v, variant) in VARIANTS.iter().enumerate() {
            let t0 = Instant::now();
            let detection = detect(&song, variant);
            if v == MAIN_VARIANT {
                detect_time += t0.elapsed();
            }
            let tally = score(&chart, &detection, beats, end_us, 0, 0);
            totals[v].add(&tally);
            if tally.majmin.0 > 0 {
                per_file_majmin[v].push(pct(tally.majmin));
            }
            if v == MAIN_VARIANT {
                main = Some((detection, tally));
            }
        }
        let (detection, tally) = main.expect("the main variant ran");
        for (m, n) in mistakes
            .iter_mut()
            .zip(confusions(&chart, &detection, end_us))
        {
            *m += n;
        }
        for (c, &cost) in COSTS.iter().enumerate() {
            let variant = Variant {
                change_cost: Some(cost),
                ..VARIANTS[MAIN_VARIANT]
            };
            sweep[c].add(&score(
                &chart,
                &detect(&song, &variant),
                beats,
                end_us,
                0,
                0,
            ));
        }

        let by_offset: Vec<Tally> = OFFSETS_BEATS
            .iter()
            .map(|&k| score(&chart, &detection, beats, end_us, k, 0))
            .collect();
        for (total, t) in offsets.iter_mut().zip(&by_offset) {
            total.add(t);
        }
        let best_offset = (0..OFFSETS_BEATS.len())
            .max_by(|&a, &b| {
                pct(by_offset[a].majmin)
                    .partial_cmp(&pct(by_offset[b].majmin))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(NO_OFFSET);
        let best_offset =
            if pct(by_offset[best_offset].majmin) - pct(by_offset[NO_OFFSET].majmin) >= 25.0 {
                *shifted.entry(OFFSETS_BEATS[best_offset]).or_default() += 1;
                best_offset
            } else {
                NO_OFFSET
            };
        aligned.add(&by_offset[best_offset]);
        let by_transposition: Vec<Tally> = (0..12)
            .map(|k| score(&chart, &detection, beats, end_us, 0, k))
            .collect();
        let best_k = (0..12)
            .max_by(|&a, &b| {
                pct(by_transposition[a].majmin)
                    .partial_cmp(&pct(by_transposition[b].majmin))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(0);
        let gain = pct(by_transposition[best_k].majmin) - pct(tally.majmin);
        let best_k = if best_k != 0 && gain >= 25.0 {
            transposed += 1;
            best_k
        } else {
            0
        };
        corrected.add(&by_transposition[best_k]);

        if list {
            println!(
                "{:5.1}% maj/min {:5.1}% root {:5} samples  {:?}  transpose {:+} ahead {:+} beats  {}",
                pct(tally.majmin),
                pct(tally.root),
                tally.root.0,
                chart.source,
                best_k,
                OFFSETS_BEATS[best_offset],
                path.display()
            );
        }
        if let Some(needle) = &show
            && path.to_string_lossy().contains(needle.as_str())
        {
            show_bars(path, &song, &chart, &detection);
        }
    }

    println!(
        "\n{} files listed, {} read, {} duplicates skipped, {} unreadable, in {:.1?}",
        files.len(),
        read,
        duplicates,
        unreadable,
        started.elapsed()
    );
    let charts: usize = sources.values().sum();
    println!("{charts} files with a chart: {sources:?}");
    let all: u64 = truth_kinds.values().sum();
    println!("\nThe charts' chords, by time:");
    let mut kinds: Vec<_> = truth_kinds.iter().collect();
    kinds.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
    for (kind, n) in kinds {
        println!(
            "  {:>6} {:5.1}%",
            kind.suffix(),
            *n as f64 * 100.0 / all as f64
        );
    }
    println!(
        "\nAccuracy, by time (root / maj-min / triad / with sevenths / bass), median maj-min per file:"
    );
    for (v, variant) in VARIANTS.iter().enumerate() {
        let t = totals[v];
        let median = median(&mut per_file_majmin[v]);
        println!(
            "  {:32} {:5.1}% {:5.1}% {:5.1}% {:5.1}% {:5.1}%   median {:5.1}%",
            variant.name,
            pct(t.root),
            pct(t.majmin),
            pct(t.triad),
            pct(t.full),
            pct(t.bass),
            median
        );
    }
    println!(
        "\n{transposed} charts read best transposed; with each transposed, {}: maj-min {:.1}%",
        VARIANTS[MAIN_VARIANT].name,
        pct(corrected.majmin)
    );
    println!(
        "\n{} with other costs of a change (root / maj-min / with sevenths):",
        VARIANTS[MAIN_VARIANT].name
    );
    for (c, &cost) in COSTS.iter().enumerate() {
        println!(
            "  {cost:4.2} {:5.1}% {:5.1}% {:5.1}%",
            pct(sweep[c].root),
            pct(sweep[c].majmin),
            pct(sweep[c].full)
        );
    }
    let wrong: u64 = mistakes.iter().sum();
    println!("\nThe maj-min mistakes of {}:", VARIANTS[MAIN_VARIANT].name);
    for (name, n) in CONFUSIONS.iter().zip(mistakes) {
        println!("  {name:40} {:5.1}%", n as f64 * 100.0 / wrong as f64);
    }
    println!("\nMaj-min accuracy with every chart read ahead of the music by:");
    for (o, &offset) in OFFSETS_BEATS.iter().enumerate() {
        println!("  {offset:+3} beats {:5.1}%", pct(offsets[o].majmin));
    }
    println!(
        "Charts that read best ahead or behind, by beats: {shifted:?}; with each moved: maj-min {:.1}%",
        pct(aligned.majmin)
    );
    println!(
        "\nDetection ({}): {:.0?} for {:.0?} of music",
        VARIANTS[MAIN_VARIANT].name, detect_time, song_time
    );
    let mut unread: Vec<_> = unread.into_iter().collect();
    unread.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    println!(
        "\nSymbols not understood ({} kinds): {:?}",
        unread.len(),
        unread.iter().take(30).collect::<Vec<_>>()
    );
}

fn median(values: &mut [f64]) -> f64 {
    if values.is_empty() {
        return f64::NAN;
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    values[values.len() / 2]
}

/// The chart and the detection, bar by bar: the chart's symbol and the detection on each beat.
fn show_bars(path: &Path, song: &Song, chart: &Chart, detection: &[((u64, u64), Option<Chord>)]) {
    println!("\n{}", path.display());
    println!(
        "{:?}, written: {:?}",
        chart.source,
        chart.written.iter().take(16).collect::<Vec<_>>()
    );
    let mut line = String::new();
    for beat in &song.tempo_map.beats {
        if beat.is_downbeat() && !line.is_empty() {
            println!("{line}");
            line.clear();
        }
        if beat.is_downbeat() {
            line.push_str(&format!("{:4} ", beat.bar + 1));
        }
        let truth = match symbol_at(&chart.symbols, beat.time_us) {
            Some(Symbol::Chord(c)) => c.to_string(),
            Some(Symbol::NoChord) => "N.C.".into(),
            None => "-".into(),
        };
        let found = detected_at(detection, beat.time_us).map_or("-".into(), |c| c.to_string());
        let mark = if truth == found { ' ' } else { '*' };
        line.push_str(&format!("| {truth:>8} {found:>8}{mark}"));
    }
    println!("{line}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chord(s: &str, latin: bool) -> String {
        match parse_symbol(s, latin) {
            Some(Symbol::Chord(c)) => c.to_string(),
            Some(Symbol::NoChord) => "N.C.".into(),
            None => "?".into(),
        }
    }

    #[test]
    fn symbols_are_read_in_both_spellings() {
        for (s, want) in [
            ("Bm7", "Bm7"),
            ("F#m7", "F#m7"),
            ("Bb7/Ab", "Bb7/Ab"),
            ("Dm7(add11)", "Dm7"),
            ("Asus2", "Asus2"),
            ("Bm7(b5)", "Bm7b5"),
            ("E4_7", "Esus4"),
            ("Db7M", "C#maj7"),
            ("no_chord", "N.C."),
            ("E  min", "Em"),
            ("B7/4", "Bsus4"),
            ("Bbm7_5b", "Bbm7b5"),
            ("B5+", "Baug"),
            ("D  Maj_7th    /F#", "Dmaj7/F#"),
            ("E  min_7th", "Em7"),
            ("F  7th", "F7"),
            ("Hello", "?"),
        ] {
            assert_eq!(chord(s, false), want, "{s}");
        }
        for (s, want) in [
            ("SOL", "G"),
            ("LA-", "Am"),
            ("FA7+", "Fmaj7"),
            ("SIb-7", "Bbm7"),
            ("DO#-", "C#m"),
            ("LA/DO#", "A/C#"),
        ] {
            assert_eq!(chord(s, true), want, "{s}");
        }
        assert_eq!(chord("LA", false), "?", "solfège only when marked");
    }
}
