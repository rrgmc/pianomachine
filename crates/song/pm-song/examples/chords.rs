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
//! `CHORDS_PARTS` scores the detection per part as well, as the app shows it on a part's roll:
//! each part of `Parts::automatic` on its own notes, against the chart where the part sounds, by
//! the part's General MIDI family, for several ways of telling the windows that hold a chord.
//!
//! ```text
//! cargo run --release -p pm-song --example chords -- <folder> [limit]
//! ```

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use midly::{MetaMessage, Smf, Timing, TrackEventKind};
use pm_song::chords::{ChordSymbol as Symbol, read_symbol as parse_symbol};
use pm_song::{
    Beat, Chord, ChordKind as Kind, ChordSpan, Detector, Gate, Parts, Song, Windows, chord_at,
    rate_chords,
};

/// How often the chart and the detection are compared, in microseconds.
const SAMPLE_US: u64 = 50_000;
/// Fewest chord symbols a chart needs to be scored.
const MIN_SYMBOLS: usize = 8;
/// The share of an unmarked event stream that must read as chord symbols for it to be a chart.
const UNMARKED_SHARE: f64 = 0.8;
/// The share of `%`-marked events that must read as chord symbols for them to be a chart.
const MARKED_SHARE: f64 = 0.5;
/// The least a chart and a detection must be compared over for the song to count in [`Ratings`].
const MIN_RATED_US: u64 = 30_000_000;
/// The offsets tried between the chart and the music, in beats (positive: the chart is written
/// that many beats ahead of the music it names).
const OFFSETS_BEATS: [i32; 9] = [-8, -4, -2, -1, 0, 1, 2, 4, 8];
/// The offset that is no offset, as an index into [`OFFSETS_BEATS`].
const NO_OFFSET: usize = 4;

// ---------------------------------------------------------------------------------------------
// Chords

// The chords, their kinds, their names and reading their symbols are the library's:
// `pm_song::chords`.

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
    /// Yamaha XF chord events.
    Xf,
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
    if let Some(chart) = xf_chart(smf, &clock) {
        return Some(chart);
    }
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

/// The chart of a file's Yamaha XF chord events, if it has one: sequencer-specific events
/// `43 7B 01 root type bass-root bass-type`, each a chord until the next.
fn xf_chart(smf: &Smf, clock: &Clock) -> Option<Chart> {
    let mut symbols = Vec::new();
    for track in &smf.tracks {
        let mut tick = 0u64;
        for event in track {
            tick += u64::from(event.delta.as_int());
            if let TrackEventKind::Meta(MetaMessage::SequencerSpecific(
                &[0x43, 0x7B, 0x01, root, kind, bass, _],
            )) = event.kind
                && let Some(symbol) = xf_symbol(root, kind, bass)
            {
                symbols.push((clock.micros(tick), symbol));
            }
        }
    }
    symbols.sort_by_key(|s| s.0);
    (symbols.len() >= MIN_SYMBOLS).then(|| Chart {
        source: Source::Xf,
        symbols,
        written: Vec::new(),
        unread: Vec::new(),
    })
}

/// An XF chord event's chord: the root's letter in the low half of its byte (1 is C) and its
/// accidental in the high half (3 is natural); a bass of 127 is none.
fn xf_symbol(root: u8, kind: u8, bass: u8) -> Option<Symbol> {
    let note = |b: u8| {
        let letter = [0i32, 2, 4, 5, 7, 9, 11].get(usize::from(b & 0x0F).checked_sub(1)?)?;
        Some((letter + i32::from(b >> 4) - 3).rem_euclid(12) as u8)
    };
    let kind = match kind {
        0 | 4 => Kind::Maj,
        1 | 6 => Kind::Maj6,
        2 | 3 | 5 => Kind::Maj7,
        7 | 28 | 29 => Kind::Aug,
        8 | 12 => Kind::Min,
        9 => Kind::Min6,
        10 | 13 | 14 => Kind::Min7,
        11 => Kind::HalfDim7,
        15 | 16 => Kind::MinMaj7,
        17 => Kind::Dim,
        18 => Kind::Dim7,
        19 | 21..=27 => Kind::Dom7,
        20 | 32 => Kind::Sus4,
        // A root alone, or with its fifth: neither major nor minor.
        30 | 31 => Kind::Power,
        33 => Kind::Sus2,
        34 => return Some(Symbol::NoChord),
        _ => return None,
    };
    let root = note(root)?;
    Some(Symbol::Chord(Chord {
        root,
        kind,
        bass: note(bass).filter(|_| bass != 127).unwrap_or(root),
    }))
}

// ---------------------------------------------------------------------------------------------
// The detector

#[derive(Clone, Copy)]
struct Variant {
    name: &'static str,
    detector: Detector,
    /// Leaves out the channel [`melody_channel`] guesses carries the tune.
    melody_out: bool,
}

const VARIANTS: [Variant; 8] = [
    Variant {
        name: "beat",
        detector: Detector {
            bass: false,
            change_cost: None,
            ..Detector::ARRANGEMENT
        },
        melody_out: false,
    },
    Variant {
        name: "beat+bass",
        detector: Detector {
            change_cost: None,
            ..Detector::ARRANGEMENT
        },
        melody_out: false,
    },
    Variant {
        name: "beat+bass+smooth",
        detector: Detector::ARRANGEMENT,
        melody_out: false,
    },
    Variant {
        name: "beat+bass+smooth, melody out",
        detector: Detector::ARRANGEMENT,
        melody_out: true,
    },
    Variant {
        name: "...melody out, maj/min only",
        detector: Detector {
            major_minor_only: true,
            ..Detector::ARRANGEMENT
        },
        melody_out: true,
    },
    Variant {
        name: "bar+bass",
        detector: Detector {
            windows: Windows::Bars,
            change_cost: None,
            ..Detector::ARRANGEMENT
        },
        melody_out: false,
    },
    Variant {
        name: "beat+bass+smooth, maj/min only",
        detector: Detector {
            major_minor_only: true,
            ..Detector::ARRANGEMENT
        },
        melody_out: false,
    },
    Variant {
        name: "beat, maj/min only",
        detector: Detector {
            bass: false,
            change_cost: None,
            major_minor_only: true,
            ..Detector::ARRANGEMENT
        },
        melody_out: false,
    },
];

/// The costs of a change of chord tried with the main variant.
const COSTS: [f32; 6] = [0.04, 0.08, 0.15, 0.25, 0.4, 0.6];

/// The variant the per-file list and `CHORDS_SHOW` use.
const MAIN_VARIANT: usize = 2;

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

/// The chords `variant` detects over the whole arrangement.
fn detect(song: &Song, variant: &Variant) -> Vec<ChordSpan> {
    let left_out = if variant.melody_out {
        melody_channel(song)
    } else {
        None
    };
    variant
        .detector
        .detect(song, |_, note| Some(note.channel) != left_out)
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
fn detected_at(detection: &[ChordSpan], t: u64) -> Option<Chord> {
    chord_at(detection, t)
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
    detection: &[ChordSpan],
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

fn confusions(chart: &Chart, detection: &[ChordSpan], end_us: u64) -> [u64; 4] {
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
// Per part (`CHORDS_PARTS`)

/// The ways of telling a part's windows that hold a chord tried per part; the first is what the
/// app shows on a part's roll: three pitch classes at one moment, and every window of a part that
/// holds three in at least half the windows it sounds in.
const GATES: [(&str, Detector); 8] = [
    ("the app's: and over half", Detector::PART),
    (
        "3 together a beat",
        Detector {
            gate: Gate::Together(3),
            ..Detector::PART
        },
    ),
    (
        "...and the part over 33%",
        Detector {
            gate: Gate::Chordal {
                together: 3,
                percent: 33,
            },
            ..Detector::PART
        },
    ),
    (
        "...and the part over 66%",
        Detector {
            gate: Gate::Chordal {
                together: 3,
                percent: 66,
            },
            ..Detector::PART
        },
    ),
    (
        "the app's, maj/min only",
        Detector {
            major_minor_only: true,
            ..Detector::PART
        },
    ),
    (
        "2 together",
        Detector {
            gate: Gate::Together(2),
            ..Detector::PART
        },
    ),
    (
        "3 distinct in the beat",
        Detector {
            gate: Gate::Distinct(3),
            ..Detector::PART
        },
    ),
    (
        "any note",
        Detector {
            gate: Gate::Any,
            hold_silence: 0,
            ..Detector::PART
        },
    ),
];

/// The General MIDI program families, by program / 8.
const FAMILIES: [&str; 16] = [
    "piano",
    "chromatic percussion",
    "organ",
    "guitar",
    "bass",
    "strings",
    "ensemble",
    "brass",
    "reed",
    "pipe",
    "synth lead",
    "synth pad",
    "synth effects",
    "ethnic",
    "percussive",
    "sound effects",
];

/// What one way of detecting per part scored, over some parts.
#[derive(Clone, Copy, Default)]
struct PartTally {
    /// Parts scored.
    parts: u64,
    /// Parts that named any chord.
    naming: u64,
    /// Samples where the chart names a chord and the part sounds.
    sounding: u64,
    /// Of those, the samples where the part names a chord.
    named: u64,
    /// The named samples against the chart.
    tally: Tally,
}

impl PartTally {
    fn add(&mut self, o: &PartTally) {
        self.parts += o.parts;
        self.naming += o.naming;
        self.sounding += o.sounding;
        self.named += o.named;
        self.tally.add(&o.tally);
    }

    fn print(&self, name: &str) {
        println!(
            "  {name:28} {:5} parts, {:5.1}% naming any; named {:5.1}% of the chart where it sounds; root {:5.1}% maj-min {:5.1}% sevenths {:5.1}%",
            self.parts,
            self.naming as f64 * 100.0 / self.parts.max(1) as f64,
            self.named as f64 * 100.0 / self.sounding.max(1) as f64,
            pct(self.tally.root),
            pct(self.tally.majmin),
            pct(self.tally.full),
        );
    }
}

/// The per-part scores of every file, for each of [`GATES`].
#[derive(Default)]
struct PartScores {
    /// By gate, then by family (16 for a part with no program).
    families: Vec<Vec<PartTally>>,
    /// By gate: the part of each file that names a chord longest, as a roll holding all the
    /// song's parts would show.
    top: Vec<PartTally>,
    /// The whole arrangement on the samples where the top part (the app's gate) names a chord.
    arrangement_on_top: Tally,
    /// By gate: the part guessed to carry the tune.
    melody: Vec<PartTally>,
    /// The detection time of the app's gate.
    time: Duration,
}

impl PartScores {
    fn new() -> Self {
        Self {
            families: vec![vec![PartTally::default(); FAMILIES.len() + 1]; GATES.len()],
            top: vec![PartTally::default(); GATES.len()],
            arrangement_on_top: Tally::default(),
            melody: vec![PartTally::default(); GATES.len()],
            time: Duration::ZERO,
        }
    }

    /// Scores each part of `song`, as `Parts::automatic` makes them, against `chart`.
    fn add(&mut self, song: &Song, chart: &Chart, arrangement: &[ChordSpan], end_us: u64) {
        let parts = Parts::automatic(song);
        let Some(&(first, _)) = chart.symbols.first() else {
            return;
        };
        let samples = (end_us.saturating_sub(first) / SAMPLE_US + 1) as usize;
        // Whether each part sounds at each sample, its program family, and its channel.
        let mut sounds = vec![vec![false; samples]; parts.parts.len()];
        let mut drums = vec![false; parts.parts.len()];
        let mut channel = vec![None; parts.parts.len()];
        for (i, note) in song.notes.iter().enumerate() {
            let Some(&p) = parts.note_part.get(i) else {
                continue;
            };
            let p = usize::from(p);
            if p >= parts.parts.len() {
                continue;
            }
            if note.drums {
                drums[p] = true;
                continue;
            }
            channel[p].get_or_insert(note.channel);
            if note.end_us <= first {
                continue;
            }
            let from = (note.start_us.saturating_sub(first)).div_ceil(SAMPLE_US) as usize;
            let to = ((note.end_us - 1).saturating_sub(first) / SAMPLE_US) as usize;
            for s in sounds[p].iter_mut().take(to + 1).skip(from) {
                *s = true;
            }
        }
        let melody = melody_channel(song);
        for (g, (_, detector)) in GATES.iter().enumerate() {
            let t0 = Instant::now();
            let detected = detector.detect_groups(song, parts.parts.len(), |i, _| {
                parts.note_part.get(i).map(|&p| usize::from(p))
            });
            if g == 0 {
                self.time += t0.elapsed();
            }
            let mut per_part: Vec<PartTally> = Vec::new();
            for (p, spans) in detected.iter().enumerate() {
                let mut t = PartTally {
                    parts: 1,
                    naming: u64::from(!spans.is_empty()),
                    ..PartTally::default()
                };
                for (s, &on) in sounds[p].iter().enumerate() {
                    let at = first + s as u64 * SAMPLE_US;
                    let Some(Symbol::Chord(truth)) = symbol_at(&chart.symbols, at) else {
                        continue;
                    };
                    if !on {
                        continue;
                    }
                    t.sounding += 1;
                    if let Some(d) = chord_at(spans, at) {
                        t.named += 1;
                        tally_one(&mut t.tally, truth, d);
                    }
                }
                per_part.push(t);
            }
            for (p, t) in per_part.iter().enumerate() {
                if drums[p] && channel[p].is_none() {
                    continue;
                }
                let family = parts.parts[p]
                    .program
                    .map_or(FAMILIES.len(), |pr| usize::from(pr / 8));
                self.families[g][family].add(t);
                if melody.is_some() && channel[p] == melody {
                    self.melody[g].add(t);
                }
            }
            // The part naming a chord longest.
            let longest = |p: &usize| {
                detected[*p]
                    .iter()
                    .map(|s| s.end_us - s.start_us)
                    .sum::<u64>()
            };
            if let Some(top) = (0..detected.len())
                .filter(|p| !detected[*p].is_empty())
                .max_by_key(longest)
            {
                self.top[g].add(&per_part[top]);
                if g == 0 {
                    for (s, &on) in sounds[top].iter().enumerate() {
                        let at = first + s as u64 * SAMPLE_US;
                        if let (true, Some(Symbol::Chord(truth)), Some(_), Some(d)) = (
                            on,
                            symbol_at(&chart.symbols, at),
                            chord_at(&detected[top], at),
                            chord_at(arrangement, at),
                        ) {
                            tally_one(&mut self.arrangement_on_top, truth, d);
                        }
                    }
                }
            }
        }
    }

    fn print(&self) {
        println!(
            "\nPer part (`Parts::automatic`), against the chart where the part sounds; detection with the app's gate: {:.0?}",
            self.time
        );
        for (g, (name, _)) in GATES.iter().enumerate() {
            println!("\n{name}:");
            let mut all = PartTally::default();
            let mut rows: Vec<(usize, &PartTally)> = self.families[g].iter().enumerate().collect();
            rows.sort_by_key(|(_, t)| std::cmp::Reverse(t.named));
            for (f, t) in rows {
                all.add(t);
                if t.parts > 0 {
                    t.print(FAMILIES.get(f).copied().unwrap_or("no program"));
                }
            }
            all.print("every part");
            self.top[g].print("the part naming longest");
            self.melody[g].print("the tune, guessed");
        }
        let a = self.arrangement_on_top;
        println!(
            "\nThe whole arrangement where the part naming longest names a chord (3 together): root {:5.1}% maj-min {:5.1}% sevenths {:5.1}%",
            pct(a.root),
            pct(a.majmin),
            pct(a.full)
        );
    }
}

/// Counts detection `d` against the chart's `truth` in `tally`, as [`score`] does.
fn tally_one(tally: &mut Tally, truth: Chord, d: Chord) {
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
    if truth.bass != truth.root {
        count(&mut tally.bass, d.bass == truth.bass);
    }
}

// ---------------------------------------------------------------------------------------------
// The confidence, against the charts

/// How far the library's confidence ([`rate_chords`]) says what the charts say.
#[derive(Default)]
struct Ratings {
    /// Each song's confidence in percent, and its maj-min accuracy.
    songs: Vec<(u8, f64)>,
    /// Samples and samples right, by their chord's confidence in tenths.
    chords: [(u64, u64); 10],
}

impl Ratings {
    fn add(&mut self, song: &Song, chart: &Chart, end_us: u64, majmin: f64) {
        let rated = rate_chords(song);
        if let Some(confidence) = rated.confidence {
            self.songs.push((confidence, majmin));
        }
        for c in &rated.chords {
            let tenth = ((c.confidence * 10.0) as usize).min(9);
            let mut t = c.span.start_us.next_multiple_of(SAMPLE_US);
            while t < c.span.end_us.min(end_us) {
                if let Some(Symbol::Chord(truth)) = symbol_at(&chart.symbols, t)
                    && let Some(major) = truth.kind.major()
                {
                    let found = c.span.chord;
                    let right = found.root == truth.root && found.kind.major() == Some(major);
                    count(&mut self.chords[tenth], right);
                }
                t += SAMPLE_US;
            }
        }
    }

    fn print(&self) {
        println!("\nThe confidence, song by song: songs, median maj-min, songs under 70%:");
        for (from, to) in [
            (0, 65),
            (65, 75),
            (75, 80),
            (80, 85),
            (85, 90),
            (90, 95),
            (95, 101),
        ] {
            let mut right: Vec<f64> = self
                .songs
                .iter()
                .filter(|s| (from..to).contains(&s.0))
                .map(|s| s.1)
                .collect();
            if right.is_empty() {
                continue;
            }
            let under = right.iter().filter(|r| **r < 70.0).count();
            println!(
                "  {from:3}-{:3}% {:5} {:5.1}% {:5.1}%",
                to - 1,
                right.len(),
                median(&mut right),
                under as f64 * 100.0 / right.len() as f64
            );
        }
        let all: u64 = self.chords.iter().map(|c| c.0).sum();
        println!("The confidence, chord by chord: share of the time, and right:");
        for (tenth, &(n, right)) in self.chords.iter().enumerate() {
            println!(
                "  {:3}%+ {:5.1}% {:5.1}%",
                tenth * 10,
                n as f64 * 100.0 / all.max(1) as f64,
                pct((n, right))
            );
        }
    }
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
    let mut by_part = std::env::var_os("CHORDS_PARTS").map(|_| PartScores::new());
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
    let mut ratings = Ratings::default();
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
        if tally.majmin.0 * SAMPLE_US >= MIN_RATED_US {
            ratings.add(&song, &chart, end_us, pct(tally.majmin));
        }
        if let Some(scores) = by_part.as_mut() {
            scores.add(&song, &chart, &detection, end_us);
        }
        for (m, n) in mistakes
            .iter_mut()
            .zip(confusions(&chart, &detection, end_us))
        {
            *m += n;
        }
        for (c, &cost) in COSTS.iter().enumerate() {
            let variant = Variant {
                detector: Detector {
                    change_cost: Some(cost),
                    ..VARIANTS[MAIN_VARIANT].detector
                },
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
    ratings.print();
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
    if let Some(scores) = &by_part {
        scores.print();
    }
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
fn show_bars(path: &Path, song: &Song, chart: &Chart, detection: &[ChordSpan]) {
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
