//! The song's tempo map: its tempo changes, its time and key signatures, and every beat and bar,
//! in microseconds.
//!
//! Ticks are converted once, at load, like everything else in a [`crate::Song`]; the beats are
//! worked out then too, so the sequencer clicks a metronome by walking a sorted list, as it walks
//! the events, with no arithmetic on tempo in the audio callback.

use midly::{MetaMessage, Smf, Timing, TrackEventKind};

/// Microseconds per quarter note when a file sets no tempo: 120 beats per minute.
pub const DEFAULT_US_PER_QUARTER: u32 = 500_000;

/// The most beats worked out for one song, so a damaged file cannot make the list huge.
const MAX_BEATS: usize = 200_000;

/// A tempo change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tempo {
    /// When it takes effect, in microseconds from the start.
    pub time_us: u64,
    /// Microseconds per quarter note.
    pub us_per_quarter: u32,
}

impl Tempo {
    /// Quarter notes per minute.
    pub fn bpm(&self) -> f64 {
        60_000_000.0 / f64::from(self.us_per_quarter.max(1))
    }
}

/// A time signature, from where it takes effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeSignature {
    /// When it takes effect, in microseconds from the start.
    pub time_us: u64,
    /// The bar it starts, counted from 0.
    pub bar: u32,
    /// Beats in a bar: the upper number.
    pub numerator: u8,
    /// The note that is a beat: 4 is a quarter note, 8 an eighth.
    pub denominator: u8,
}

impl TimeSignature {
    /// Whether the bar is counted in dotted beats, three of the written beats each: 6/8, 9/8 and
    /// 12/8 (and their sixteenths), as two, three and four.
    pub fn is_compound(&self) -> bool {
        self.denominator >= 8 && self.numerator >= 6 && self.numerator.is_multiple_of(3)
    }
}

/// A key signature, from where it takes effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeySignature {
    /// When it takes effect, in microseconds from the start.
    pub time_us: u64,
    /// Its sharps (above 0) or flats (below 0), −7..=7.
    pub fifths: i8,
    /// Whether the file calls the key minor.
    pub minor: bool,
}

impl KeySignature {
    /// The same signature, its key moved by `semitones`: seven fifths a semitone, written with
    /// five flats to six sharps (D♭ rather than C♯, F♯ rather than G♭). Whole octaves keep it
    /// as it is.
    #[must_use]
    pub fn transposed(self, semitones: i8) -> Self {
        if semitones % 12 == 0 {
            return self;
        }
        let fifths = (i32::from(self.fifths) + 7 * i32::from(semitones) + 5).rem_euclid(12) - 5;
        Self {
            fifths: fifths as i8,
            ..self
        }
    }

    /// The key's name in English: its tonic, and `m` for a minor key, as `Bb` or `F#m`.
    #[must_use]
    pub fn name(self) -> String {
        let root = (i32::from(self.fifths) * 7 + if self.minor { 9 } else { 0 }).rem_euclid(12);
        let root = root as u8;
        let kind = if self.minor {
            crate::ChordKind::Min
        } else {
            crate::ChordKind::Maj
        };
        crate::Chord {
            root,
            kind,
            bass: root,
        }
        .spelled(self)
    }

    /// The key [`KeySignature::name`] names `name`, from the start of the song, in the
    /// fewest sharps or flats it is written with.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        (0..=7)
            .flat_map(|n| [(n, false), (-n, false), (n, true), (-n, true)])
            .map(|(fifths, minor)| Self {
                time_us: 0,
                fifths,
                minor,
            })
            .find(|key| key.name() == name)
    }
}

/// One beat of the song.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Beat {
    /// When it falls, in microseconds from the start.
    pub time_us: u64,
    /// The bar it is in, counted from 0.
    pub bar: u32,
    /// Its place in the bar, from 0: beat 0 starts the bar.
    pub beat: u8,
    /// How many beats the bar has.
    pub beats_in_bar: u8,
}

impl Beat {
    /// Whether this beat starts a bar.
    pub fn is_downbeat(&self) -> bool {
        self.beat == 0
    }
}

/// A song's tempo changes, time signatures, and its beats up to the end of the song.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TempoMap {
    /// Tempo changes by time; the first is at 0. Empty only for a song built in code.
    pub tempos: Vec<Tempo>,
    /// Time signatures by time; the first is at 0. Empty only for a song built in code.
    pub time_signatures: Vec<TimeSignature>,
    /// Key signatures by time, one per time; empty when the file sets none.
    pub key_signatures: Vec<KeySignature>,
    /// Every beat from the start to the end of the song, by time.
    pub beats: Vec<Beat>,
}

impl TempoMap {
    /// The tempo in effect at `time_us`.
    pub fn tempo_at(&self, time_us: u64) -> Tempo {
        let i = self.tempos.partition_point(|t| t.time_us <= time_us);
        self.tempos
            .get(i.wrapping_sub(1))
            .copied()
            .unwrap_or(Tempo {
                time_us: 0,
                us_per_quarter: DEFAULT_US_PER_QUARTER,
            })
    }

    /// The key signature in effect at `time_us`: the last one at or before it, or the first
    /// when it comes later; `None` when the file sets none.
    pub fn key_at(&self, time_us: u64) -> Option<KeySignature> {
        let i = self
            .key_signatures
            .partition_point(|k| k.time_us <= time_us);
        self.key_signatures.get(i.saturating_sub(1)).copied()
    }

    /// The time signature in effect at `time_us`: the last one at or before it, or the first
    /// when it comes later; `None` with none at all.
    pub fn time_signature_at(&self, time_us: u64) -> Option<TimeSignature> {
        let i = self
            .time_signatures
            .partition_point(|s| s.time_us <= time_us);
        self.time_signatures.get(i.saturating_sub(1)).copied()
    }

    /// Moves every key signature by `semitones` ([`KeySignature::transposed`]).
    pub fn transpose(&mut self, semitones: i8) {
        for key in &mut self.key_signatures {
            *key = key.transposed(semitones);
        }
    }

    /// Whether `beat` is one a player counts: every beat, but in a compound meter
    /// ([`TimeSignature::is_compound`]) only every third, the dotted beats.
    pub fn is_counted(&self, beat: &Beat) -> bool {
        let i = self
            .time_signatures
            .partition_point(|s| s.time_us <= beat.time_us);
        let compound = i
            .checked_sub(1)
            .and_then(|i| self.time_signatures.get(i))
            .is_some_and(|s| s.is_compound());
        !compound || beat.beat.is_multiple_of(3)
    }

    /// The index of the first beat at or after `time_us`; `beats.len()` if none.
    pub fn next_beat(&self, time_us: u64) -> usize {
        self.beats.partition_point(|b| b.time_us < time_us)
    }

    /// The bar a count-in into `time_us` should give: how many beats, and how long each is, in
    /// microseconds of the song. It is the bar `time_us` lies in, at the length of the beat there;
    /// a song with no beats counts four at 120 beats per minute.
    pub fn count_in_at(&self, time_us: u64) -> (u8, u64) {
        let i = self.beats.partition_point(|b| b.time_us <= time_us);
        let (here, next) = if i == 0 {
            (self.beats.first(), self.beats.get(1))
        } else {
            (self.beats.get(i - 1), self.beats.get(i))
        };
        match (here, next) {
            (Some(here), Some(next)) if next.time_us > here.time_us => {
                (here.beats_in_bar.max(1), next.time_us - here.time_us)
            }
            (Some(here), _) => {
                // The last beat: its length from the tempo there.
                let quarter = u64::from(self.tempo_at(here.time_us).us_per_quarter);
                (here.beats_in_bar.max(1), quarter)
            }
            (None, _) => (4, u64::from(DEFAULT_US_PER_QUARTER)),
        }
    }
}

/// Converts absolute ticks to microseconds through a file's tempo changes.
pub(crate) struct TickClock {
    /// `(tick, microseconds at that tick, microseconds per tick from there)`, by tick.
    segments: Vec<(u64, f64, f64)>,
    /// Ticks per quarter note; `None` for a file timed in SMPTE frames.
    ppq: Option<f64>,
}

impl TickClock {
    pub(crate) fn new(smf: &Smf) -> Self {
        match smf.header.timing {
            Timing::Timecode(fps, subframes) => {
                let per_tick = 1_000_000.0 / (f64::from(fps.as_f32()) * f64::from(subframes));
                Self {
                    segments: vec![(0, 0.0, per_tick)],
                    ppq: None,
                }
            }
            Timing::Metrical(ppq) => {
                let ppq = f64::from(ppq.as_int().max(1));
                let mut segments = vec![(0, 0.0, f64::from(DEFAULT_US_PER_QUARTER) / ppq)];
                for (tick, us_per_quarter) in tempo_changes(smf) {
                    let &(start, at, per_tick) = segments.last().expect("never empty");
                    let here = at + (tick - start) as f64 * per_tick;
                    let per_tick = f64::from(us_per_quarter) / ppq;
                    if tick == start {
                        // A later change at the same tick wins.
                        *segments.last_mut().expect("never empty") = (tick, at, per_tick);
                    } else {
                        segments.push((tick, here, per_tick));
                    }
                }
                Self {
                    segments,
                    ppq: Some(ppq),
                }
            }
        }
    }

    pub(crate) fn micros(&self, tick: u64) -> u64 {
        self.micros_f(tick as f64).round() as u64
    }

    fn micros_f(&self, tick: f64) -> f64 {
        let i = self.segments.partition_point(|(t, _, _)| *t as f64 <= tick);
        let (start, at, per_tick) = self.segments[i.saturating_sub(1)];
        at + (tick - start as f64) * per_tick
    }
}

/// Every tempo change of a file, `(tick, microseconds per quarter)`, by tick.
fn tempo_changes(smf: &Smf) -> Vec<(u64, u32)> {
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
    changes.sort_by_key(|(tick, _)| *tick);
    changes
}

/// Every time signature of a file, `(tick, numerator, denominator)`, by tick, one per tick (the
/// last wins), with 4/4 at tick 0 unless the file sets one there.
fn signature_changes(smf: &Smf) -> Vec<(u64, u8, u8)> {
    let mut changes = Vec::new();
    for track in &smf.tracks {
        let mut tick = 0u64;
        for event in track {
            tick += u64::from(event.delta.as_int());
            if let TrackEventKind::Meta(MetaMessage::TimeSignature(num, den_pow, _, _)) = event.kind
            {
                let numerator = if num == 0 { 4 } else { num.min(64) };
                let denominator = 1u8 << den_pow.min(6);
                changes.push((tick, numerator, denominator));
            }
        }
    }
    // Stable: at one tick, the last in track order wins.
    changes.sort_by_key(|(tick, _, _)| *tick);
    let mut out: Vec<(u64, u8, u8)> = Vec::new();
    for change in changes {
        match out.last_mut() {
            Some(last) if last.0 == change.0 => *last = change,
            _ => out.push(change),
        }
    }
    if out.first().is_none_or(|first| first.0 != 0) {
        out.insert(0, (0, 4, 4));
    }
    out
}

/// Every key signature of a file, by time, one per time (the last in track order wins), its
/// sharps or flats held to −7..=7.
fn key_signatures(smf: &Smf, clock: &TickClock) -> Vec<KeySignature> {
    let mut changes = Vec::new();
    for track in &smf.tracks {
        let mut tick = 0u64;
        for event in track {
            tick += u64::from(event.delta.as_int());
            if let TrackEventKind::Meta(MetaMessage::KeySignature(fifths, minor)) = event.kind {
                changes.push((tick, fifths.clamp(-7, 7), minor));
            }
        }
    }
    // Stable: at one tick, the last in track order wins.
    changes.sort_by_key(|(tick, _, _)| *tick);
    let mut out: Vec<KeySignature> = Vec::new();
    for (tick, fifths, minor) in changes {
        let key = KeySignature {
            time_us: clock.micros(tick),
            fifths,
            minor,
        };
        match out.last_mut() {
            Some(last) if last.time_us == key.time_us => *last = key,
            _ => out.push(key),
        }
    }
    out
}

/// The tempo map of `smf`, with beats up to `duration_us`.
pub(crate) fn read(smf: &Smf, clock: &TickClock, duration_us: u64) -> TempoMap {
    let key_signatures = key_signatures(smf, clock);
    let Some(ppq) = clock.ppq else {
        // SMPTE time has no beats; count 4/4 at 120 beats per minute so the metronome still
        // keeps a pulse.
        let beat_us = u64::from(DEFAULT_US_PER_QUARTER);
        let beats = (0..)
            .map(|i: u64| Beat {
                time_us: i * beat_us,
                bar: (i / 4) as u32,
                beat: (i % 4) as u8,
                beats_in_bar: 4,
            })
            .take_while(|b| b.time_us <= duration_us)
            .take(MAX_BEATS)
            .collect();
        return TempoMap {
            tempos: vec![Tempo {
                time_us: 0,
                us_per_quarter: DEFAULT_US_PER_QUARTER,
            }],
            time_signatures: vec![TimeSignature {
                time_us: 0,
                bar: 0,
                numerator: 4,
                denominator: 4,
            }],
            key_signatures,
            beats,
        };
    };

    let mut tempos: Vec<Tempo> = vec![Tempo {
        time_us: 0,
        us_per_quarter: DEFAULT_US_PER_QUARTER,
    }];
    for (tick, us_per_quarter) in tempo_changes(smf) {
        let time_us = clock.micros(tick);
        match tempos.last_mut() {
            Some(last) if last.time_us == time_us => last.us_per_quarter = us_per_quarter,
            _ => tempos.push(Tempo {
                time_us,
                us_per_quarter,
            }),
        }
    }

    let signatures = signature_changes(smf);
    let mut time_signatures = Vec::with_capacity(signatures.len());
    let mut beats = Vec::new();
    let mut bar: u32 = 0;
    'segments: for (i, &(start, numerator, denominator)) in signatures.iter().enumerate() {
        let end = signatures.get(i + 1).map_or(f64::INFINITY, |s| s.0 as f64);
        time_signatures.push(TimeSignature {
            time_us: clock.micros(start),
            bar,
            numerator,
            denominator,
        });
        let beat_ticks = ppq * 4.0 / f64::from(denominator);
        let mut tick = start as f64;
        let mut beat: u8 = 0;
        while tick < end - 0.5 {
            let time_us = clock.micros_f(tick).round() as u64;
            if time_us > duration_us || beats.len() >= MAX_BEATS {
                break 'segments;
            }
            beats.push(Beat {
                time_us,
                bar,
                beat,
                beats_in_bar: numerator,
            });
            beat += 1;
            if beat == numerator {
                beat = 0;
                bar += 1;
            }
            tick += beat_ticks;
        }
        // A signature that changes mid-bar starts a new bar.
        if beat != 0 {
            bar += 1;
        }
    }
    TempoMap {
        tempos,
        time_signatures,
        key_signatures,
        beats,
    }
}
