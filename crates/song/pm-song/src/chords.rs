//! Chords named from a song's notes: what the harmony is, beat by beat, for showing over a part's
//! piano roll.
//!
//! The method is the one `docs/research/chord-detection.md` measured against the charts some files
//! carry (about three beats in four agree on root and major or minor):
//!
//! 1. **Windows**: each beat of the tempo map (or each bar).
//! 2. **Pitch classes**: every note heard in the window, weighted by how long it sounds there; the
//!    bass is the lowest note sounding through at least a quarter of the window.
//! 3. **Scores**: for each root and each of the 15 [`ChordKind::DETECTED`] kinds, the cosine
//!    similarity of the window's pitch classes with the chord's tones, less a prior against rarer
//!    kinds, plus a bonus when the bass is the root. A power chord (`A5`) is a candidate only
//!    where its root (lowest) and fifth, alone, are what sounds together longest in the window,
//!    so one struck off the beat is named from the window it is struck in.
//! 4. **Smoothing**: the best path through the windows (Viterbi), with a fixed cost for each change
//!    of chord, so one passing beat does not become a chord.
//!
//! Over one part rather than the whole arrangement, a [`Gate`] keeps a part that plays one note at
//! a time (a melody, a bass line) from being named: a window is named where it holds a chord, and
//! every window of a part that holds one in at least half the windows it sounds in (see
//! [`Detector::PART`]). What is left unnamed stays so, rather than guessed.
//!
//! It runs once per song, at load: a few milliseconds a song, never in the audio callback.

use std::fmt;

use crate::{Note, Parts, Song};

mod confidence;

pub use confidence::{ChordRating, RatedChord, RatedChords, chord_score, rate_chords};

/// A chord's quality.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ChordKind {
    /// Major triad: `C`.
    Maj,
    /// Minor triad: `Cm`.
    Min,
    /// Diminished triad: `Cdim`.
    Dim,
    /// Augmented triad: `Caug`.
    Aug,
    /// Suspended second: `Csus2`.
    Sus2,
    /// Suspended fourth: `Csus4`.
    Sus4,
    /// Root and fifth only: `C5`. Detected only where the notes are those two and nothing
    /// else, sounding together, the root lowest, as a rock guitar plays it.
    Power,
    /// Dominant seventh: `C7`.
    Dom7,
    /// Major seventh: `Cmaj7`.
    Maj7,
    /// Minor seventh: `Cm7`.
    Min7,
    /// Half-diminished seventh: `Cm7b5`.
    HalfDim7,
    /// Diminished seventh: `Cdim7`.
    Dim7,
    /// Major sixth: `C6`.
    Maj6,
    /// Minor sixth: `Cm6`.
    Min6,
    /// Minor with a major seventh: `CmMaj7`.
    MinMaj7,
}

impl ChordKind {
    /// The kinds the detector names.
    pub const DETECTED: [ChordKind; 15] = [
        ChordKind::Maj,
        ChordKind::Min,
        ChordKind::Dim,
        ChordKind::Aug,
        ChordKind::Sus2,
        ChordKind::Sus4,
        ChordKind::Power,
        ChordKind::Dom7,
        ChordKind::Maj7,
        ChordKind::Min7,
        ChordKind::HalfDim7,
        ChordKind::Dim7,
        ChordKind::Maj6,
        ChordKind::Min6,
        ChordKind::MinMaj7,
    ];

    /// The chord's tones, as semitones above the root.
    pub fn tones(self) -> &'static [u8] {
        match self {
            ChordKind::Maj => &[0, 4, 7],
            ChordKind::Min => &[0, 3, 7],
            ChordKind::Dim => &[0, 3, 6],
            ChordKind::Aug => &[0, 4, 8],
            ChordKind::Sus2 => &[0, 2, 7],
            ChordKind::Sus4 => &[0, 5, 7],
            ChordKind::Power => &[0, 7],
            ChordKind::Dom7 => &[0, 4, 7, 10],
            ChordKind::Maj7 => &[0, 4, 7, 11],
            ChordKind::Min7 => &[0, 3, 7, 10],
            ChordKind::HalfDim7 => &[0, 3, 6, 10],
            ChordKind::Dim7 => &[0, 3, 6, 9],
            ChordKind::Maj6 => &[0, 4, 7, 9],
            ChordKind::Min6 => &[0, 3, 7, 9],
            ChordKind::MinMaj7 => &[0, 3, 7, 11],
        }
    }

    /// The triad under a four-note chord; a triad's own kind.
    pub fn triad(self) -> ChordKind {
        match self {
            ChordKind::Dom7 | ChordKind::Maj7 | ChordKind::Maj6 => ChordKind::Maj,
            ChordKind::Min7 | ChordKind::Min6 | ChordKind::MinMaj7 => ChordKind::Min,
            ChordKind::HalfDim7 | ChordKind::Dim7 => ChordKind::Dim,
            other => other,
        }
    }

    /// Major (`true`) or minor (`false`), for a chord whose triad is one of the two.
    pub fn major(self) -> Option<bool> {
        match self.triad() {
            ChordKind::Maj => Some(true),
            ChordKind::Min => Some(false),
            _ => None,
        }
    }

    /// What follows the root in the chord's name: `m`, `7`, `maj7`.
    pub fn suffix(self) -> &'static str {
        match self {
            ChordKind::Maj => "",
            ChordKind::Min => "m",
            ChordKind::Dim => "dim",
            ChordKind::Aug => "aug",
            ChordKind::Sus2 => "sus2",
            ChordKind::Sus4 => "sus4",
            ChordKind::Power => "5",
            ChordKind::Dom7 => "7",
            ChordKind::Maj7 => "maj7",
            ChordKind::Min7 => "m7",
            ChordKind::HalfDim7 => "m7b5",
            ChordKind::Dim7 => "dim7",
            ChordKind::Maj6 => "6",
            ChordKind::Min6 => "m6",
            ChordKind::MinMaj7 => "mMaj7",
        }
    }

    /// A prior against the kind, taken off its score: the rarer in charts, the more.
    fn prior(self) -> f32 {
        match self {
            ChordKind::Maj | ChordKind::Min => 0.0,
            ChordKind::Dom7 | ChordKind::Min7 => 0.02,
            ChordKind::Maj7 => 0.03,
            ChordKind::Sus4 | ChordKind::Dim => 0.04,
            ChordKind::HalfDim7 => 0.05,
            _ => 0.06,
        }
    }
}

/// A chord: its root, its kind and its bass, as pitch classes from C = 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Chord {
    /// The root.
    pub root: u8,
    /// The quality.
    pub kind: ChordKind,
    /// The bass: the root unless the chord is inverted or a slash chord.
    pub bass: u8,
}

/// The pitch classes' names, sharps or flats as each is most often written.
const NAMES: [&str; 12] = [
    "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
];

impl Chord {
    /// The chord moved by `semitones`.
    pub fn transposed(self, semitones: i8) -> Self {
        let up = |pc: u8| (i16::from(pc) + i16::from(semitones)).rem_euclid(12) as u8;
        Self {
            root: up(self.root),
            kind: self.kind,
            bass: up(self.bass),
        }
    }

    /// The chord's tones, one bit per pitch class.
    pub fn mask(self) -> u16 {
        mask(self.root, self.kind)
    }

    /// The chord in short: its triad, with no seventh or sixth and no bass of its own, so `G7/B`
    /// is `G` and `Am7` is `Am`.
    #[must_use]
    pub fn plain(self) -> Self {
        Self {
            root: self.root,
            kind: self.kind.triad(),
            bass: self.root,
        }
    }

    /// The chord's name in English, its root spelled as a song in `key` writes it: `Ab` in F
    /// major, `G#dim` in A minor. Its bass is spelled as the chord's own tone (`E/G#`, `Ab/C`).
    /// [`Chord`]'s `Display` is for a chord with no key known.
    #[must_use]
    pub fn spelled(self, key: crate::KeySignature) -> String {
        // Names stand on the line of fifths: F is -1, C 0, G 1, and seven on is a sharp more. A
        // key's chords are the twelve from a flat second to a raised fourth about its tonic; a
        // minor key reaches two more to the sharp side, for its leading note.
        let lowest = (i32::from(key.fifths) - 5 + 2 * i32::from(key.minor)).clamp(-6, -1);
        let root = lowest + (i32::from(self.root) * 7 - lowest).rem_euclid(12);
        let mut name = format!("{}{}", fifths_name(root), self.kind.suffix());
        if self.bass % 12 != self.root % 12 {
            let above = (self.bass % 12 + 12 - self.root % 12) % 12;
            let tone = self.kind.tones().contains(&above);
            // How far along the line each note above a root stands: a flat third is three back.
            let fifths = match above {
                6 if tone => -6,
                8 if tone => 8,
                _ => [0, -5, 2, -3, 4, -1, 6, 1, -4, 3, -2, 5][usize::from(above)],
            };
            name.push('/');
            name.push_str(&fifths_name(root + fifths));
        }
        name
    }
}

/// The name of the note `fifths` up the line of fifths from C: `F` at -1, `F#` at 6, `Bb` at -2. A
/// note past one sharp or flat is named plainly, as [`NAMES`] has it.
fn fifths_name(fifths: i32) -> String {
    let letter = ["F", "C", "G", "D", "A", "E", "B"][(fifths + 1).rem_euclid(7) as usize];
    match (fifths + 1).div_euclid(7) {
        0 => letter.to_owned(),
        1 => format!("{letter}#"),
        -1 => format!("{letter}b"),
        _ => NAMES[(fifths * 7).rem_euclid(12) as usize].to_owned(),
    }
}

impl fmt::Display for Chord {
    /// In English: `Am7`, `F#`, `C/E`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}{}",
            NAMES[usize::from(self.root % 12)],
            self.kind.suffix()
        )?;
        if self.bass != self.root {
            write!(f, "/{}", NAMES[usize::from(self.bass % 12)])?;
        }
        Ok(())
    }
}

/// The tones of `kind` on `root`, one bit per pitch class.
fn mask(root: u8, kind: ChordKind) -> u16 {
    kind.tones()
        .iter()
        .fold(0u16, |m, t| m | 1 << ((root + t) % 12))
}

/// The chord the keys of `keys` (one bit per key) spell exactly, if any: the pitch classes held
/// are a chord's tones, no more and no fewer, and the lowest key held is the bass, so an inversion
/// names itself (`C/E`). Three distinct pitch classes at least, as a window of a part needs; a
/// handful of keys that spell nothing this knows stays unnamed, rather than guessed at.
///
/// Where one set of pitch classes is two chords' (`Csus2` and `Gsus4`, `Cm7` and `Eb6`), the one
/// rooted on the bass wins, then the earlier of [`ChordKind::DETECTED`]: a player's own lowest
/// note says which chord they mean.
pub fn name_held(keys: u128) -> Option<Chord> {
    let mut held = 0u16;
    let mut lowest = None;
    for key in 0..128u8 {
        if keys & 1 << key != 0 {
            held |= 1 << (key % 12);
            lowest.get_or_insert(key);
        }
    }
    let bass = lowest? % 12;
    if held.count_ones() < 3 {
        return None;
    }
    let found = |root: u8| {
        ChordKind::DETECTED
            .into_iter()
            .find(|&kind| mask(root, kind) == held)
            .map(|kind| Chord { root, kind, bass })
    };
    found(bass).or_else(|| {
        ChordKind::DETECTED.into_iter().find_map(|kind| {
            (0..12u8)
                .find(|&root| mask(root, kind) == held)
                .map(|root| Chord { root, kind, bass })
        })
    })
}

/// A chord named from `start_us` to `end_us`, in microseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChordSpan {
    /// When the chord starts.
    pub start_us: u64,
    /// When it ends: the next chord's start, or where the notes stop naming one.
    pub end_us: u64,
    /// The chord.
    pub chord: Chord,
}

/// The chord of `spans` sounding at `t_us`, if one is named there.
pub fn chord_at(spans: &[ChordSpan], t_us: u64) -> Option<Chord> {
    let i = spans.partition_point(|s| s.start_us <= t_us);
    let span = spans.get(i.checked_sub(1)?)?;
    (t_us < span.end_us).then_some(span.chord)
}

/// What a song is read in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Windows {
    /// Each beat: the measured best.
    Beats,
    /// Each bar: a bar often holds two chords.
    Bars,
}

/// Which windows hold a chord, and so are named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    /// Any window with a note in it: right for a whole arrangement, where something always
    /// harmonizes.
    Any,
    /// Windows with at least this many distinct pitch classes, whenever in the window they sound.
    Distinct(u8),
    /// Windows where at least this many distinct pitch classes sound at one moment.
    Together(u8),
    /// [`Gate::Together`], and every window of a part that has proven it plays chords: where at
    /// least `percent` of the windows the part sounds in hold `together` distinct pitch classes
    /// at one moment, every window it sounds in is named, thin ones included. A part that plays
    /// a line never reaches the share, so it is named exactly as [`Gate::Together`] names it.
    Chordal {
        /// How many distinct pitch classes at one moment make a window a chord's.
        together: u8,
        /// How many of the windows the part sounds in must be that, in hundredths.
        percent: u8,
    },
}

/// How chords are detected.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Detector {
    /// What the song is read in.
    pub windows: Windows,
    /// Whether a bass on the root scores the chord up.
    pub bass: bool,
    /// What a change of chord costs the smoothing; `None` names each window alone.
    pub change_cost: Option<f32>,
    /// Only major and minor triads.
    pub major_minor_only: bool,
    /// Which windows are named.
    pub gate: Gate,
    /// The longest rest, in silent windows in a row, that keeps the chord before it, when the
    /// notes come back after it; a longer rest, or one the song ends in, names nothing from its
    /// start, so no chord is named over a rest where nothing is played. 0 names no silent window.
    pub hold_silence: usize,
}

/// The score added when the bass is the chord's root.
const BASS_ROOT_BONUS: f32 = 0.10;

impl Detector {
    /// The whole arrangement, as the research note scores it: beats, the bass, smoothing at 0.25
    /// a change, every kind, every window with a note named.
    pub const ARRANGEMENT: Detector = Detector {
        windows: Windows::Beats,
        bass: true,
        change_cost: Some(0.25),
        major_minor_only: false,
        gate: Gate::Any,
        hold_silence: 0,
    };

    /// One part, as the piano rolls show it: as [`Detector::ARRANGEMENT`], but a window is named
    /// only where three distinct pitch classes sound at one moment, so a melody or a bass line is
    /// left unnamed. A part that does that in at least half the windows it sounds in has proven
    /// it plays chords, and is then named wherever it sounds, so a bar of double stops in the
    /// middle of a comped part does not go nameless; a rest of up to a bar between its notes keeps
    /// the chord too.
    pub const PART: Detector = Detector {
        gate: Gate::Chordal {
            together: 3,
            percent: 50,
        },
        hold_silence: 4,
        ..Detector::ARRANGEMENT
    };

    /// The chords of the notes of `song` that `include` takes, by their index in
    /// [`Song::notes`]. Drum notes are never heard.
    pub fn detect(&self, song: &Song, include: impl Fn(usize, &Note) -> bool) -> Vec<ChordSpan> {
        self.detect_groups(song, 1, |i, n| include(i, n).then_some(0))
            .pop()
            .unwrap_or_default()
    }

    /// The chords of each of `groups` groups of the notes of `song`, `group_of` putting each note
    /// in one, or in none. Drum notes are never heard. One pass over the notes, then one detection
    /// per group.
    pub fn detect_groups(
        &self,
        song: &Song,
        groups: usize,
        group_of: impl Fn(usize, &Note) -> Option<usize>,
    ) -> Vec<Vec<ChordSpan>> {
        let wins = windows(song, self.windows);
        let heard = hear(song, &wins, groups, group_of);
        let vocab = vocabulary(self.major_minor_only);
        heard
            .iter()
            .map(|group| spans(&wins, &self.read(group, &wins, &vocab).labels))
            .collect()
    }

    /// One group read window by window, from its `notes` in each of `wins`.
    fn read(
        &self,
        notes: &[Vec<(u64, u64, u8)>],
        wins: &[(u64, u64)],
        vocab: &[(u8, ChordKind, u16)],
    ) -> Reading {
        let heard: Vec<Option<Heard>> = wins
            .iter()
            .zip(notes)
            .map(|(&w, notes)| Heard::of(notes, w))
            .collect();
        // A whole-part gate is decided once, over every window the part sounds in.
        let holds_chords = match self.gate {
            Gate::Chordal { together, percent } => {
                let sounding = heard.iter().flatten().count();
                let held = heard
                    .iter()
                    .flatten()
                    .filter(|h| h.together >= together || h.power.is_some())
                    .count();
                sounding > 0 && held as u64 * 100 >= sounding as u64 * u64::from(percent)
            }
            _ => false,
        };
        let chordal = |h: &Heard| match self.gate {
            Gate::Any => true,
            Gate::Distinct(n) => h.distinct >= n,
            Gate::Together(n) => h.together >= n,
            Gate::Chordal { together, .. } => {
                holds_chords || h.together >= together || h.power.is_some()
            }
        };
        let scores: Vec<Option<Vec<f32>>> = heard
            .iter()
            .map(|h| {
                let h = h.as_ref().filter(|h| chordal(h))?;
                Some(vocab.iter().map(|&c| self.score(h, c)).collect())
            })
            .collect();
        let path: Vec<Option<usize>> = match self.change_cost {
            None => scores
                .iter()
                .map(|s| s.as_ref().map(|s| argmax(s)))
                .collect(),
            Some(cost) => viterbi(&scores, vocab.len(), cost),
        };

        // Each window's chord and its length, then runs of one root and kind as spans.
        // A rest is bridged only when the part plays again within the hold: a rest it does not
        // come back from soon names nothing from its first silent window.
        let mut bridged = vec![false; heard.len()];
        let mut w = 0;
        while w < heard.len() {
            let run = heard[w..].iter().take_while(|h| h.is_none()).count();
            if run > 0 && run <= self.hold_silence && w + run < heard.len() {
                bridged[w..w + run].fill(true);
            }
            w += run.max(1);
        }
        let mut labels: Vec<Option<Chord>> = Vec::with_capacity(wins.len());
        for ((h, state), &bridged) in heard.iter().zip(&path).zip(&bridged) {
            let before = labels.last().copied().flatten();
            let label = match (h, state) {
                (Some(h), Some(state)) => {
                    let (root, kind, mask) = vocab[*state];
                    Some(Chord {
                        root,
                        kind,
                        bass: if mask & 1 << h.bass != 0 {
                            h.bass
                        } else {
                            root
                        },
                    })
                }
                // Notes that hold no chord: the chord before, while they are its tones.
                (Some(h), None) => before.filter(|c| h.mask & !c.mask() == 0),
                (None, _) => before.filter(|_| bridged),
            };
            labels.push(label);
        }
        Reading {
            scores,
            path,
            labels,
        }
    }

    /// Where each of `spans` (as [`Detector::detect`] gave them for the same `include`) is struck:
    /// the earliest start of a note that `include` takes, of one of the chord's tones that the
    /// chord before it lacks, from half the window before the span's start to the end of its first
    /// window; the span's start when none is struck there, as when the chord comes from a held
    /// note. With a chord before it of the same tones, or
    /// none just before it, any of its tones counts. Never before
    /// the span before it is struck.
    pub fn struck(
        &self,
        song: &Song,
        include: impl Fn(usize, &Note) -> bool,
        spans: &[ChordSpan],
    ) -> Vec<u64> {
        let wins = windows(song, self.windows);
        let notes = &song.notes;
        let mut out: Vec<u64> = Vec::with_capacity(spans.len());
        for (s, span) in spans.iter().enumerate() {
            let at = {
                let start = span.start_us;
                let w = wins.partition_point(|w| w.0 < start);
                let before = w
                    .checked_sub(1)
                    .and_then(|p| wins.get(p))
                    .map_or(start, |p| start - (start - p.0) / 2);
                let prev = s.checked_sub(1).map(|p| &spans[p]);
                // After the chord before is struck, so the lines keep their order.
                let from = out.last().map_or(before, |&p| before.max(p + 1));
                let to = wins.get(w).map_or(span.end_us, |w| w.1.min(span.end_us));
                let tones = span.chord.mask();
                let new = match prev {
                    Some(p) if p.end_us == start => tones & !p.chord.mask(),
                    _ => 0,
                };
                let wanted = if new == 0 { tones } else { new };
                let first = notes.partition_point(|n| n.start_us < from);
                notes[first..]
                    .iter()
                    .enumerate()
                    .take_while(|(_, n)| n.start_us < to)
                    .find(|&(i, n)| {
                        !n.drums
                            && n.end_us > n.start_us
                            && wanted & 1 << (n.key % 12) != 0
                            && include(first + i, n)
                    })
                    .map_or(start, |(_, n)| n.start_us)
            };
            out.push(at);
        }
        out
    }

    /// The score of chord `(root, kind, mask)` for the window heard as `h`.
    fn score(&self, h: &Heard, (root, kind, mask): (u8, ChordKind, u16)) -> f32 {
        if kind == ChordKind::Power {
            // Scored as if the window held nothing else, so the chord before ringing into it
            // does not outscore it.
            return if h.power == Some(root) {
                1.0 + BASS_ROOT_BONUS
            } else {
                f32::NEG_INFINITY
            };
        }
        let inside: f32 = (0..12).filter(|p| mask & 1 << p != 0).map(|p| h.x[p]).sum();
        let n = kind.tones().len() as f32;
        let mut s = inside / (h.norm * n.sqrt()) - kind.prior();
        if self.bass && h.bass == root {
            s += BASS_ROOT_BONUS;
        }
        s
    }
}

/// The chords each part of `parts` plays, by part number, as the piano rolls show them
/// ([`Detector::PART`]): empty for a part that never holds a chord.
pub fn detect_parts(song: &Song, parts: &Parts) -> Vec<Vec<ChordSpan>> {
    Detector::PART.detect_groups(song, parts.parts.len(), |i, _| {
        parts.note_part.get(i).map(|&p| usize::from(p))
    })
}

/// Where each chord of [`detect_parts`]' `detected` is struck, by part number
/// ([`Detector::struck`]).
pub fn struck_parts(song: &Song, parts: &Parts, detected: &[Vec<ChordSpan>]) -> Vec<Vec<u64>> {
    detected
        .iter()
        .enumerate()
        .map(|(p, spans)| {
            if spans.is_empty() {
                return Vec::new();
            }
            Detector::PART.struck(
                song,
                |i, _| parts.note_part.get(i).map(|&q| usize::from(q)) == Some(p),
                spans,
            )
        })
        .collect()
}

/// One group's notes read: for each window, every chord's score (`None` for a window not named),
/// the vocabulary's chord on the best path, and the chord it is named.
struct Reading {
    scores: Vec<Option<Vec<f32>>>,
    path: Vec<Option<usize>>,
    labels: Vec<Option<Chord>>,
}

/// The notes of each of `groups` groups in each of `wins`, clipped to it: `(start, end, key)`.
/// `group_of` puts each note of `song` in a group, or in none; drum notes are never heard.
fn hear(
    song: &Song,
    wins: &[(u64, u64)],
    groups: usize,
    group_of: impl Fn(usize, &Note) -> Option<usize>,
) -> Vec<Vec<Vec<(u64, u64, u8)>>> {
    let mut heard: Vec<Vec<Vec<(u64, u64, u8)>>> = vec![vec![Vec::new(); wins.len()]; groups];
    for (i, note) in song.notes.iter().enumerate() {
        if note.drums || note.end_us <= note.start_us {
            continue;
        }
        let Some(group) = group_of(i, note).filter(|&g| g < groups) else {
            continue;
        };
        let first = wins.partition_point(|w| w.1 <= note.start_us);
        for (w, &(from, to)) in wins.iter().enumerate().skip(first) {
            if from >= note.end_us {
                break;
            }
            heard[group][w].push((note.start_us.max(from), note.end_us.min(to), note.key));
        }
    }
    heard
}

/// A window as heard.
#[derive(Debug, Clone, Copy)]
struct Heard {
    /// Each pitch class's share of the window.
    x: [f32; 12],
    /// The length of `x`.
    norm: f32,
    /// The pitch classes heard, one bit each.
    mask: u16,
    /// The bass: the lowest note sounding through at least a quarter of the window, or the
    /// lowest of all.
    bass: u8,
    /// How many distinct pitch classes are heard.
    distinct: u8,
    /// The most distinct pitch classes sounding at one moment.
    together: u8,
    /// The root of the power chord the window is, if it is one (see [`power`]); then the bass
    /// too.
    power: Option<u8>,
}

impl Heard {
    /// The window `(from, to)` with `notes` in it, clipped to it; `None` when silent.
    fn of(notes: &[(u64, u64, u8)], (from, to): (u64, u64)) -> Option<Self> {
        let len = (to - from).max(1) as f32;
        let mut x = [0f32; 12];
        let mut lowest: Option<u8> = None;
        let mut lowest_long: Option<u8> = None;
        for &(start, end, key) in notes {
            let overlap = end.saturating_sub(start);
            x[usize::from(key % 12)] += overlap as f32 / len;
            lowest = Some(lowest.map_or(key, |l| l.min(key)));
            if overlap as f32 * 4.0 >= len {
                lowest_long = Some(lowest_long.map_or(key, |l| l.min(key)));
            }
        }
        let norm = x.iter().map(|v| v * v).sum::<f32>().sqrt();
        if norm <= 0.0 {
            return None;
        }
        let mask = (0..12)
            .filter(|&p| x[p] > 0.0)
            .fold(0u16, |m, p| m | 1 << p);
        let power = power(notes);
        Some(Self {
            x,
            norm,
            mask,
            bass: power.unwrap_or(lowest_long.or(lowest)? % 12),
            distinct: mask.count_ones() as u8,
            together: together(notes),
            power,
        })
    }
}

/// The root of the power chord `notes` (one window's, clipped to it) make, if they make one:
/// the set of keys sounding at once that sounds longest is a root, lowest, and the fifth above
/// it (octaves of either aside), nothing else, and it sounds for at least half the time anything
/// does. So a power chord struck off the beat names the window it is struck in, the chord before
/// ringing on into it, or a note of it a few milliseconds past the beat, taking nothing away;
/// and a line, whose notes sound one at a time, is never one.
fn power(notes: &[(u64, u64, u8)]) -> Option<u8> {
    let mut edges: Vec<u64> = notes.iter().flat_map(|n| [n.0, n.1]).collect();
    edges.sort_unstable();
    edges.dedup();
    // How long each set of pitch classes, with its lowest, sounds at once; and anything at all.
    let mut held: Vec<((u16, u8), u64)> = Vec::new();
    let mut sounding = 0u64;
    for w in edges.windows(2) {
        let (from, to) = (w[0], w[1]);
        let now = notes.iter().filter(|n| n.0 <= from && to <= n.1);
        let (mask, lowest) = now.fold((0u16, u8::MAX), |(m, l), n| {
            (m | 1 << (n.2 % 12), l.min(n.2))
        });
        if mask == 0 {
            continue;
        }
        sounding += to - from;
        match held.iter_mut().find(|(set, _)| *set == (mask, lowest % 12)) {
            Some((_, us)) => *us += to - from,
            None => held.push(((mask, lowest % 12), to - from)),
        }
    }
    let &((mask, root), us) = held.iter().max_by_key(|(_, us)| *us)?;
    (mask == self::mask(root, ChordKind::Power) && us * 2 >= sounding).then_some(root)
}

/// The most distinct pitch classes of `notes` sounding at one moment; a note ending as another
/// starts does not sound with it.
fn together(notes: &[(u64, u64, u8)]) -> u8 {
    // (time, starts, pitch class), the ends before the starts at one time.
    let mut edges: Vec<(u64, bool, u8)> = notes
        .iter()
        .filter(|n| n.1 > n.0)
        .flat_map(|&(start, end, key)| [(start, true, key % 12), (end, false, key % 12)])
        .collect();
    edges.sort_unstable();
    let mut sounding = [0u16; 12];
    let mut most = 0u8;
    for (_, starts, pc) in edges {
        let count = &mut sounding[usize::from(pc)];
        if starts {
            *count += 1;
            let now = sounding.iter().filter(|&&c| c > 0).count() as u8;
            most = most.max(now);
        } else {
            *count = count.saturating_sub(1);
        }
    }
    most
}

/// The windows `song` is read in, `[start, end)` in microseconds: its beats or bars, or every
/// half second for a song with no tempo map.
fn windows(song: &Song, windows: Windows) -> Vec<(u64, u64)> {
    let beats = &song.tempo_map.beats;
    let mut starts: Vec<u64> = match windows {
        Windows::Beats => beats.iter().map(|b| b.time_us).collect(),
        Windows::Bars => beats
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
    starts.dedup();
    let last = starts.last().copied().unwrap_or(0);
    starts.push(song.duration_us.max(last + 1));
    starts.windows(2).map(|w| (w[0], w[1])).collect()
}

/// Every chord the detector may name, with its tones as a mask of pitch classes.
fn vocabulary(major_minor_only: bool) -> Vec<(u8, ChordKind, u16)> {
    let kinds: &[ChordKind] = if major_minor_only {
        &[ChordKind::Maj, ChordKind::Min]
    } else {
        &ChordKind::DETECTED
    };
    (0..12u8)
        .flat_map(|root| {
            kinds
                .iter()
                .map(move |&kind| (root, kind, mask(root, kind)))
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

/// The best path through the windows' scores, `cost` taken off at each change of chord. A window
/// with no score keeps the path where it was, and is given no state.
fn viterbi(scores: &[Option<Vec<f32>>], states: usize, cost: f32) -> Vec<Option<usize>> {
    let mut total = vec![0f32; states];
    let mut back: Vec<Vec<u16>> = Vec::with_capacity(scores.len());
    for s in scores {
        let Some(s) = s else {
            // Nothing heard: every state stays.
            back.push((0..states as u16).collect());
            continue;
        };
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
            next[j] = t + s[j];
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

/// The windows' chords as spans: a run of windows with one root and kind is one chord, its bass
/// the one heard longest through the run.
fn spans(wins: &[(u64, u64)], labels: &[Option<Chord>]) -> Vec<ChordSpan> {
    let mut out: Vec<ChordSpan> = Vec::new();
    // The run being gathered: its first window, and how long each bass is heard in it.
    let mut run: Option<(usize, [u64; 12])> = None;
    let close = |out: &mut Vec<ChordSpan>, first: usize, last: usize, basses: &[u64; 12]| {
        let Some(chord) = labels[first] else {
            return;
        };
        let bass = (0..12u8)
            .max_by_key(|&b| (basses[usize::from(b)], b == chord.root))
            .unwrap_or(chord.root);
        out.push(ChordSpan {
            start_us: wins[first].0,
            end_us: wins[last].1,
            chord: Chord { bass, ..chord },
        });
    };
    for (i, label) in labels.iter().enumerate() {
        let same = |first: usize| matches!((labels[first], label), (Some(a), Some(b)) if a.root == b.root && a.kind == b.kind);
        match run {
            Some((first, _)) if same(first) => {}
            Some((first, basses)) => {
                close(&mut out, first, i - 1, &basses);
                run = None;
            }
            None => {}
        }
        if let Some(chord) = label {
            let (_, basses) = run.get_or_insert((i, [0; 12]));
            basses[usize::from(chord.bass % 12)] += wins[i].1 - wins[i].0;
        }
    }
    if let Some((first, basses)) = run {
        close(&mut out, first, labels.len() - 1, &basses);
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Chord symbols, as a file's chart writes them

/// What one symbol of a chart says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordSymbol {
    /// A chord.
    Chord(Chord),
    /// `N.C.`: no chord until the next symbol.
    NoChord,
}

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

/// Reads a chord symbol, the whole of `s`, in English (`Bm7`, `F#7/A#`, `Dmaj7`) or, with
/// `latin`, in solfège as well (`LA-`, `FA7+`, `SIb-7`); `None` if any of it is not understood.
/// What a chord has beyond [`ChordKind::DETECTED`]'s kinds is read as the nearest of them: a
/// ninth as a seventh, `add9` as the triad.
pub fn read_symbol(s: &str, latin: bool) -> Option<ChordSymbol> {
    let s = s.trim();
    if matches!(
        s.to_ascii_lowercase().as_str(),
        "nc" | "n.c." | "n.c" | "no_chord" | "no chord" | "nochord" | "n/c"
    ) {
        return Some(ChordSymbol::NoChord);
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
        (Third::Major, Fifth::Perfect, Seventh::None) => ChordKind::Maj,
        (Third::Minor, Fifth::Perfect, Seventh::None) => ChordKind::Min,
        (Third::Minor, Fifth::Flat, Seventh::None) => ChordKind::Dim,
        (Third::Major, Fifth::Sharp, Seventh::None | Seventh::Minor) => ChordKind::Aug,
        (Third::Sus2, Fifth::Perfect, _) => ChordKind::Sus2,
        // A seventh over a suspension is scored as the suspension.
        (Third::Sus4, Fifth::Perfect, _) => ChordKind::Sus4,
        (Third::None, Fifth::Perfect, Seventh::None) => ChordKind::Power,
        (Third::Major, Fifth::Perfect, Seventh::Minor) => ChordKind::Dom7,
        (Third::Major, Fifth::Perfect, Seventh::Major) => ChordKind::Maj7,
        (Third::Minor, Fifth::Perfect, Seventh::Minor) => ChordKind::Min7,
        (Third::Minor, Fifth::Flat, Seventh::Minor) => ChordKind::HalfDim7,
        (Third::Minor, Fifth::Flat, Seventh::Diminished) => ChordKind::Dim7,
        (Third::Major, Fifth::Perfect, Seventh::Sixth) => ChordKind::Maj6,
        (Third::Minor, Fifth::Perfect, Seventh::Sixth) => ChordKind::Min6,
        (Third::Minor, Fifth::Perfect, Seventh::Major) => ChordKind::MinMaj7,
        _ => return None,
    };
    Some(ChordSymbol::Chord(Chord { root, kind, bass }))
}

/// A song's chord marks ([`crate::Song::chord_marks`]) read as a chart, by time; `None` unless at
/// least half of them read as chord symbols, English or solfège, so a stream of other notes under
/// the mark is not taken for one.
pub fn read_chart(marks: &[crate::ChordMark]) -> Option<Vec<(u64, ChordSymbol)>> {
    let chart: Vec<_> = marks
        .iter()
        .filter_map(|m| read_symbol(&m.symbol, true).map(|s| (m.time_us, s)))
        .collect();
    (!chart.is_empty() && chart.len() * 2 >= marks.len()).then_some(chart)
}

/// How often [`agreement`] compares a chart with a detection, in microseconds.
pub const AGREEMENT_SAMPLE_US: u64 = 50_000;

/// How far a detection agrees with a chart: of the time both name a major or minor chord, how
/// much they agree on its root and on major or minor (the research note's "maj-min").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Agreement {
    /// The time compared, in microseconds.
    pub compared_us: u64,
    /// Of that, the time they agree.
    pub agreed_us: u64,
}

impl Agreement {
    /// The agreement in percent, 0–100; `None` when nothing was compared.
    pub fn percent(self) -> Option<u8> {
        (self.compared_us > 0)
            .then(|| u8::try_from(self.agreed_us * 100 / self.compared_us).unwrap_or(100))
    }
}

/// How far `detection` agrees with `chart` up to `end_us`, sampled every
/// [`AGREEMENT_SAMPLE_US`]. A chart symbol holds until the next; a sample where either names
/// nothing, or the chart names a chord neither major nor minor (a suspension, a power chord), is
/// not compared.
pub fn agreement(chart: &[(u64, ChordSymbol)], detection: &[ChordSpan], end_us: u64) -> Agreement {
    let mut out = Agreement::default();
    let mut t = chart.first().map_or(end_us, |c| c.0);
    while t < end_us {
        let i = chart.partition_point(|c| c.0 <= t);
        if let Some(&(_, ChordSymbol::Chord(truth))) = i.checked_sub(1).and_then(|i| chart.get(i))
            && let Some(major) = truth.kind.major()
            && let Some(found) = chord_at(detection, t)
        {
            out.compared_us += AGREEMENT_SAMPLE_US;
            if found.root == truth.root && found.kind.major() == Some(major) {
                out.agreed_us += AGREEMENT_SAMPLE_US;
            }
        }
        t += AGREEMENT_SAMPLE_US;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Beat, TempoMap};

    /// A song of `notes` `(start beat, beats long, key, channel)`, at 120 beats a minute (half a
    /// second a beat), with a beat every half second.
    fn song(notes: &[(u64, u64, u8, u8)]) -> Song {
        const BEAT: u64 = 500_000;
        let mut notes: Vec<Note> = notes
            .iter()
            .map(|&(at, len, key, channel)| Note {
                start_us: at * BEAT,
                end_us: (at + len) * BEAT,
                key,
                velocity: 90,
                channel,
                track: 0,
                drums: false,
                bend: crate::Bend::NONE,
            })
            .collect();
        notes.sort_by_key(|n| n.start_us);
        let end = notes.iter().map(|n| n.end_us).max().unwrap_or(0);
        let beats = (0..end / BEAT)
            .map(|i| Beat {
                time_us: i * BEAT,
                bar: (i / 4) as u32,
                beat: (i % 4) as u8,
                beats_in_bar: 4,
            })
            .collect();
        Song {
            notes,
            duration_us: end,
            tempo_map: TempoMap {
                beats,
                ..TempoMap::default()
            },
            ..Song::default()
        }
    }

    /// A block chord of `keys` held `len` beats from beat `at`, on channel 0.
    fn block(at: u64, len: u64, keys: &[u8]) -> Vec<(u64, u64, u8, u8)> {
        keys.iter().map(|&k| (at, len, k, 0)).collect()
    }

    fn names(spans: &[ChordSpan]) -> Vec<(u64, String)> {
        spans
            .iter()
            .map(|s| (s.start_us / 500_000, s.chord.to_string()))
            .collect()
    }

    #[test]
    fn chords_are_spelled_as_their_key_writes_them() {
        let key = |fifths, minor| crate::KeySignature {
            time_us: 0,
            fifths,
            minor,
        };
        let c = |root, kind, bass| Chord { root, kind, bass };
        let maj = |root| c(root, ChordKind::Maj, root);
        let (c_major, a_minor) = (key(0, false), key(0, true));
        assert_eq!(maj(8).spelled(key(-1, false)), "Ab", "in F");
        assert_eq!(maj(8).spelled(key(4, false)), "G#", "in E");
        assert_eq!(maj(10).spelled(key(2, false)), "Bb", "in D");
        assert_eq!(c(8, ChordKind::Dim, 8).spelled(a_minor), "G#dim");
        assert_eq!(maj(10).spelled(a_minor), "Bb");
        assert_eq!(c(4, ChordKind::Maj, 8).spelled(a_minor), "E/G#");
        assert_eq!(c(8, ChordKind::Maj, 0).spelled(key(-3, false)), "Ab/C");
        assert_eq!(c(0, ChordKind::Dom7, 10).spelled(c_major), "C7/Bb");
        assert_eq!(c(2, ChordKind::Maj, 6).spelled(key(1, false)), "D/F#");
        assert_eq!(c(9, ChordKind::Min7, 7).spelled(c_major), "Am7/G");
        // Every chord has one name in every key, and it names its own root.
        for fifths in -7..=7 {
            for root in 0..12 {
                let name = maj(root).spelled(key(fifths, false));
                let Some(ChordSymbol::Chord(read)) = read_symbol(&name, false) else {
                    panic!("{name} does not read");
                };
                assert_eq!(read.root, root, "{name} in {fifths}");
            }
        }
    }

    #[test]
    fn a_plain_chord_is_its_triad() {
        let c = |root, kind, bass| Chord { root, kind, bass };
        assert_eq!(c(7, ChordKind::Dom7, 11).plain().to_string(), "G");
        assert_eq!(c(9, ChordKind::Min7, 9).plain().to_string(), "Am");
        assert_eq!(c(11, ChordKind::HalfDim7, 11).plain().to_string(), "Bdim");
    }

    #[test]
    fn chords_are_named_in_english() {
        let c = |root, kind, bass| Chord { root, kind, bass }.to_string();
        assert_eq!(c(9, ChordKind::Min7, 9), "Am7");
        assert_eq!(c(6, ChordKind::Maj, 6), "F#");
        assert_eq!(c(0, ChordKind::Maj, 4), "C/E");
        assert_eq!(c(10, ChordKind::Dom7, 8), "Bb7/Ab");
        let up = Chord {
            root: 11,
            kind: ChordKind::Maj,
            bass: 3,
        }
        .transposed(2);
        assert_eq!(up.to_string(), "C#/F");
        assert_eq!(up.transposed(-14).to_string(), "B/Eb");
    }

    #[test]
    fn block_chords_are_named_and_change_where_the_harmony_does() {
        // C for a bar, Am for a bar, F for a bar, then G7.
        let mut notes = block(0, 4, &[48, 64, 67, 72]);
        notes.extend(block(4, 4, &[45, 60, 64, 69]));
        notes.extend(block(8, 4, &[53, 60, 65, 69]));
        notes.extend(block(12, 4, &[43, 59, 62, 65]));
        let song = song(&notes);
        let spans = Detector::PART.detect(&song, |_, _| true);
        assert_eq!(
            names(&spans),
            [
                (0, "C".to_owned()),
                (4, "Am".to_owned()),
                (8, "F".to_owned()),
                (12, "G7".to_owned())
            ]
        );
        assert_eq!(
            spans[0].end_us, spans[1].start_us,
            "one chord runs to the next"
        );
        assert_eq!(
            chord_at(&spans, 5 * 500_000).map(|c| c.to_string()),
            Some("Am".into())
        );
        assert_eq!(chord_at(&spans, 99 * 500_000), None);
    }

    #[test]
    fn an_inversion_names_its_bass() {
        let song = song(&block(0, 4, &[52, 60, 67, 72]));
        let spans = Detector::PART.detect(&song, |_, _| true);
        assert_eq!(names(&spans), [(0, "C/E".to_owned())]);
    }

    #[test]
    fn a_line_of_single_notes_is_left_unnamed() {
        // A melody of quarter and eighth notes walking up and down a C major scale, and a bass
        // line: never three pitch classes at once.
        let scale = [60u8, 62, 64, 65, 67, 69, 71, 72];
        let mut notes: Vec<(u64, u64, u8, u8)> = Vec::new();
        for bar in 0..4u64 {
            for (i, &k) in scale.iter().enumerate().take(4) {
                notes.push((bar * 4 + i as u64, 1, k + (bar as u8 % 2) * 4, 0));
            }
            notes.push((bar * 4, 2, 36, 1));
            notes.push((bar * 4 + 2, 2, 43, 1));
        }
        let song = song(&notes);
        let parts = Detector::PART.detect_groups(&song, 2, |_, n| Some(usize::from(n.channel)));
        assert!(parts[0].is_empty(), "the melody: {:?}", names(&parts[0]));
        assert!(parts[1].is_empty(), "the bass: {:?}", names(&parts[1]));
        // The whole arrangement names every window with a note.
        assert!(!Detector::ARRANGEMENT.detect(&song, |_, _| true).is_empty());
    }

    #[test]
    fn a_part_keeps_its_chord_through_its_own_tones_and_a_short_rest() {
        // G for a beat, then its third alone, a beat's rest, its root and fifth, a bar's rest and
        // the G again: one G, held through both rests.
        let mut notes = block(0, 1, &[55, 59, 62]);
        notes.push((1, 1, 59, 0));
        notes.extend(block(3, 1, &[55, 62]));
        notes.extend(block(8, 1, &[55, 59, 62]));
        let spans = Detector::PART.detect(&song_of(notes.clone()), |_, _| true);
        assert_eq!(names(&spans), [(0, "G".to_owned())]);
        assert_eq!(spans[0].end_us, 9 * 500_000, "held through a bar's rest");
        // A rest of more than a bar ends the chord at the part's last note, not a bar into it.
        notes.extend(block(14, 1, &[55, 59, 62]));
        let spans = Detector::PART.detect(&song_of(notes.clone()), |_, _| true);
        assert_eq!(names(&spans), [(0, "G".to_owned()), (14, "G".to_owned())]);
        assert_eq!(spans[0].end_us, 9 * 500_000, "nothing over the long rest");
        // So does the rest at the end, with nothing after it.
        let mut notes = block(0, 1, &[55, 59, 62]);
        notes.push((1, 1, 59, 0));
        let mut ending = song_of(notes);
        ending.duration_us = 8 * 500_000;
        ending.tempo_map.beats = (0..8)
            .map(|i| Beat {
                time_us: i * 500_000,
                bar: (i / 4) as u32,
                beat: (i % 4) as u8,
                beats_in_bar: 4,
            })
            .collect();
        let spans = Detector::PART.detect(&ending, |_, _| true);
        assert_eq!(
            spans[0].end_us,
            2 * 500_000,
            "nothing over the closing rest"
        );
        // A note outside the chord, alone, ends it.
        let mut notes = block(0, 1, &[55, 59, 62]);
        notes.push((1, 1, 61, 0));
        let spans = Detector::PART.detect(&song_of(notes), |_, _| true);
        assert_eq!(spans[0].end_us, 500_000);
    }

    fn song_of(notes: Vec<(u64, u64, u8, u8)>) -> Song {
        song(&notes)
    }

    #[test]
    fn the_keys_held_are_named_only_where_they_spell_a_chord() {
        let held = |keys: &[u8]| {
            name_held(keys.iter().fold(0u128, |m, &k| m | 1 << k)).map(|c| c.to_string())
        };
        assert_eq!(held(&[60, 64, 67]), Some("C".to_owned()));
        assert_eq!(held(&[52, 60, 67]), Some("C/E".to_owned()), "an inversion");
        assert_eq!(
            held(&[48, 60, 64, 67, 72]),
            Some("C".to_owned()),
            "the same key in two octaves is one pitch class"
        );
        assert_eq!(held(&[57, 60, 64, 67]), Some("Am7".to_owned()));
        assert_eq!(held(&[50, 54, 57, 60]), Some("D7".to_owned()));
        // Two pitch classes name nothing, however many keys are down.
        assert_eq!(held(&[60, 67]), None);
        assert_eq!(held(&[48, 60, 67, 72]), None);
        assert_eq!(held(&[60]), None);
        assert_eq!(held(&[]), None);
        // Four notes that are no chord of the vocabulary stay unnamed.
        assert_eq!(held(&[60, 61, 62, 63]), None);
        // One set of pitch classes, two names: the bass says which.
        assert_eq!(held(&[60, 62, 67]), Some("Csus2".to_owned()));
        assert_eq!(held(&[55, 60, 62]), Some("Gsus4".to_owned()));
        assert_eq!(held(&[62, 67, 72]), Some("Csus2/D".to_owned()));
    }

    #[test]
    fn a_power_chord_is_named_where_root_and_fifth_sound_alone() {
        // A rock guitar's part: A5, E5 and D5 as root, fifth and octave, a bar each.
        let mut notes = Vec::new();
        for (bar, keys) in [[45, 52, 57], [40, 47, 52], [50, 57, 62]]
            .iter()
            .enumerate()
        {
            for beat in 0..4 {
                notes.extend(block(bar as u64 * 4 + beat, 1, keys));
            }
        }
        let spans = Detector::PART.detect(&song(&notes), |_, _| true);
        assert_eq!(
            names(&spans),
            [
                (0, "A5".to_owned()),
                (4, "E5".to_owned()),
                (8, "D5".to_owned())
            ]
        );
    }

    #[test]
    fn a_power_chord_keeps_its_name_past_the_last_chords_tail() {
        // D5 for a bar whose low D rings a sliver into the A5 bar, as played parts leave it.
        let mut notes = block(0, 4, &[50, 57, 62]);
        notes.extend(block(4, 4, &[45, 52, 57]));
        let mut song = song(&notes);
        song.notes.push(Note {
            start_us: 0,
            end_us: 4 * 500_000 + 10_000,
            key: 38,
            velocity: 90,
            channel: 0,
            track: 0,
            drums: false,
            bend: crate::Bend::NONE,
        });
        song.notes.sort_by_key(|n| n.start_us);
        let spans = Detector::PART.detect(&song, |_, _| true);
        assert_eq!(names(&spans), [(0, "D5".to_owned()), (4, "A5".to_owned())]);
    }

    #[test]
    fn a_power_chord_struck_off_the_beat_names_the_beat_it_is_struck_in() {
        // D5 from the start, then G5 pushed half a beat ahead of the second bar.
        const BEAT: u64 = 500_000;
        let note = |start_us, end_us, key| Note {
            start_us,
            end_us,
            key,
            velocity: 90,
            channel: 0,
            track: 0,
            drums: false,
            bend: crate::Bend::NONE,
        };
        let mut song = song(&block(0, 8, &[48]));
        song.notes = [50, 57, 62]
            .map(|k| note(0, 3 * BEAT + BEAT / 2, k))
            .into_iter()
            .chain([43, 50, 55].map(|k| note(3 * BEAT + BEAT / 2, 8 * BEAT, k)))
            .collect();
        let spans = Detector::PART.detect(&song, |_, _| true);
        assert_eq!(names(&spans), [(0, "D5".to_owned()), (3, "G5".to_owned())]);
    }

    #[test]
    fn a_fifth_with_anything_else_or_played_apart_is_no_power_chord() {
        // A third beside the fifth makes it a triad again.
        let spans = Detector::PART.detect(&song(&block(0, 4, &[45, 52, 60])), |_, _| true);
        assert_eq!(names(&spans), [(0, "Am".to_owned())]);
        // A line going root, fifth, root holds no chord.
        let line: Vec<_> = [45, 52, 57, 52]
            .iter()
            .enumerate()
            .flat_map(|(beat, &key)| block(beat as u64, 1, &[key]))
            .collect();
        assert!(Detector::PART.detect(&song(&line), |_, _| true).is_empty());
        // A fourth, a fifth with its root on top, is none either.
        assert!(
            Detector::PART
                .detect(&song(&block(0, 4, &[45, 50])), |_, _| true)
                .is_empty()
        );
    }

    #[test]
    fn a_part_that_plays_chords_is_named_through_a_bar_of_double_stops() {
        // A comping part: C for a bar, F for a bar, then a bar of D and F# two at a time, then G.
        // The thin bar holds no chord of its own and its notes are not the F's, so without the
        // whole-part gate it would go nameless.
        let mut notes = block(0, 4, &[48, 64, 67]);
        notes.extend(block(4, 4, &[53, 57, 60]));
        for beat in 8..12 {
            notes.extend(block(beat, 1, &[50, 66]));
        }
        notes.extend(block(12, 4, &[43, 59, 62]));
        let song = song(&notes);
        let spans = Detector::PART.detect(&song, |_, _| true);
        assert_eq!(
            names(&spans),
            [
                (0, "C".to_owned()),
                (4, "F".to_owned()),
                (8, "D".to_owned()),
                (12, "G".to_owned())
            ]
        );
        // Three windows in four hold a chord, so the part is named wherever it sounds.
        assert!(
            Detector {
                gate: Gate::Together(3),
                ..Detector::PART
            }
            .detect(&song, |_, _| true)
            .iter()
            .all(|s| s.start_us != 8 * 500_000),
            "the window gate alone leaves the thin bar unnamed"
        );
    }

    #[test]
    fn a_line_with_one_chord_in_it_is_named_only_there() {
        // A melody over three bars with a single block chord in the first: a quarter of the
        // windows hold a chord, under the half the whole-part gate asks for.
        let mut notes = block(0, 4, &[60, 64, 67]);
        for beat in 4..16u64 {
            notes.push((beat, 1, 60 + (beat % 8) as u8, 0));
        }
        let spans = Detector::PART.detect(&song(&notes), |_, _| true);
        assert_eq!(
            spans.len(),
            1,
            "only the block chord is named: {:?}",
            names(&spans)
        );
        assert_eq!(spans[0].start_us, 0);
        assert!(spans[0].end_us <= 8 * 500_000, "and it is not held on");
    }

    #[test]
    fn a_passing_beat_does_not_become_a_chord() {
        // C for two bars with one beat of Dm in the middle of it.
        let mut notes = block(0, 3, &[48, 64, 67]);
        notes.extend(block(3, 1, &[50, 65, 69]));
        notes.extend(block(4, 4, &[48, 64, 67]));
        let smooth = Detector::PART.detect(&song(&notes), |_, _| true);
        assert_eq!(
            names(&smooth),
            [
                (0, "C".to_owned()),
                (3, "Dm".to_owned()),
                (4, "C".to_owned())
            ],
            "a whole beat of another triad still counts"
        );
        let mut notes = block(0, 3, &[48, 64, 67]);
        // A passing tone over the C: the C holds.
        notes.extend(block(3, 1, &[48, 65, 67]));
        notes.extend(block(4, 4, &[48, 64, 67]));
        let smooth = Detector::PART.detect(&song(&notes), |_, _| true);
        assert_eq!(names(&smooth), [(0, "C".to_owned())]);
    }

    #[test]
    fn each_part_is_detected_from_its_own_notes() {
        // Channel 0 plays C then F as block chords; channel 1, a melody over them.
        let mut notes = block(0, 4, &[60, 64, 67]);
        notes.extend(block(4, 4, &[53, 60, 69]));
        for b in 0..8u64 {
            notes.push((b, 1, 74 + (b % 3) as u8, 1));
        }
        let song = song(&notes);
        let parts = Parts::new(
            &song,
            vec![
                crate::Part {
                    name: "Piano".into(),
                    program: Some(0),
                    selectors: vec![crate::Selector::channel(0)],
                },
                crate::Part {
                    name: "Voice".into(),
                    program: Some(73),
                    selectors: vec![crate::Selector::channel(1)],
                },
            ],
        );
        let chords = detect_parts(&song, &parts);
        assert_eq!(chords.len(), 2);
        assert_eq!(
            names(&chords[0]),
            [(0, "C".to_owned()), (4, "F".to_owned())]
        );
        assert!(chords[1].is_empty());
    }

    #[test]
    fn a_chord_is_struck_where_its_new_tones_start() {
        // In eighths: C for a bar less an eighth; F pushed an eighth before beat 4 and held; on
        // beat 8 its F holds on and G, B and D come in a quarter beat late, as G7.
        const BEAT: u64 = 500_000;
        let note = |from: u64, to: u64, key| Note {
            start_us: from,
            end_us: to,
            key,
            velocity: 90,
            channel: 0,
            track: 0,
            drums: false,
            bend: crate::Bend::NONE,
        };
        let push = 4 * BEAT - BEAT / 2;
        let late = 8 * BEAT + BEAT / 4;
        let mut song = song(&block(0, 12, &[]));
        song.notes = [48, 64, 67]
            .map(|k| note(0, push, k))
            .into_iter()
            .chain([53, 57, 60].map(|k| note(push, 8 * BEAT, k)))
            .chain([note(8 * BEAT, 12 * BEAT, 53)])
            .chain([55, 59, 62].map(|k| note(late, 12 * BEAT, k)))
            .collect();
        song.notes.sort_by_key(|n| n.start_us);
        song.duration_us = 12 * BEAT;
        song.tempo_map.beats = (0..12u64)
            .map(|i| crate::Beat {
                time_us: i * BEAT,
                bar: (i / 4) as u32,
                beat: (i % 4) as u8,
                beats_in_bar: 4,
            })
            .collect();
        let spans = Detector::PART.detect(&song, |_, _| true);
        assert_eq!(
            names(&spans),
            [
                (0, "C".to_owned()),
                (4, "F".to_owned()),
                (8, "G7/F".to_owned())
            ]
        );
        let struck = Detector::PART.struck(&song, |_, _| true, &spans);
        assert_eq!(struck, [0, push, late], "the push, then the late G");
        // With no note to strike it, a chord keeps its start.
        assert_eq!(
            Detector::PART.struck(&song, |_, _| false, &spans),
            [0, 4 * BEAT, 8 * BEAT]
        );
    }

    #[test]
    fn together_counts_pitch_classes_sounding_at_once() {
        assert_eq!(together(&[(0, 10, 60), (0, 10, 64), (0, 10, 72)]), 2);
        assert_eq!(together(&[(0, 10, 60), (5, 10, 64), (8, 12, 67)]), 3);
        assert_eq!(together(&[(0, 5, 60), (5, 10, 64), (10, 15, 67)]), 1);
    }

    fn chord(s: &str, latin: bool) -> String {
        match read_symbol(s, latin) {
            Some(ChordSymbol::Chord(c)) => c.to_string(),
            Some(ChordSymbol::NoChord) => "N.C.".into(),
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

    #[test]
    fn a_chart_agrees_where_both_name_a_major_or_minor_chord() {
        let c = |s: &str| read_symbol(s, true).unwrap();
        let marks = |list: &[(u64, &str)]| -> Vec<crate::ChordMark> {
            list.iter()
                .map(|&(t, s)| crate::ChordMark {
                    time_us: t,
                    symbol: s.to_owned(),
                })
                .collect()
        };
        // Half unread is still a chart; more is not.
        assert!(read_chart(&marks(&[(0, "LA-"), (1, "x y z")])).is_some());
        assert!(read_chart(&marks(&[(0, "LA-"), (1, "hello"), (2, "world")])).is_none());
        let chart = vec![(0, c("C")), (1_000_000, c("Am")), (2_000_000, c("Gsus4"))];
        let span = |from: u64, to: u64, s: &str| ChordSpan {
            start_us: from,
            end_us: to,
            chord: match c(s) {
                ChordSymbol::Chord(chord) => chord,
                ChordSymbol::NoChord => unreachable!(),
            },
        };
        // C agrees (a seventh still agrees), A minor is named A major, the suspension is not
        // compared, and the last half second names nothing.
        let detection = [span(0, 1_000_000, "C7"), span(1_000_000, 2_500_000, "A")];
        let a = agreement(&chart, &detection, 3_000_000);
        assert_eq!(a.compared_us, 2_000_000);
        assert_eq!(a.agreed_us, 1_000_000);
        assert_eq!(a.percent(), Some(50));
        assert_eq!(agreement(&chart, &[], 3_000_000).percent(), None);
    }
}
