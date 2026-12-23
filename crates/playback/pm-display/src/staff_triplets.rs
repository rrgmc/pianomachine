//! Which beats of a staff lane are played in triplets, and the values notes take in them.
//!
//! Each quarter-note beat of a staff is looked at by itself ([`Triplets::of`]): when the notes
//! starting inside it stand clearly nearer its thirds than its quarters, it is a triplet, and its
//! notes and silences are written in thirds of a beat. One start alone inside a beat lands near a
//! third by chance one time in four, so it counts only where the beats around it agree
//! ([`agreed`]). See [the
//! decision](../../../docs/decisions/display.md#a-lane-of-notes-can-be-drawn-on-a-staff-that-scrolls-sideways).

use pm_song::TempoMap;
use pm_staff::{Clef, Duration};

use crate::staff_roll::{CLUSTER_US, Geometry, RollNote, written_end};

/// Where in a beat a start says how the beat is divided, as shares of it: nearer either end it is
/// a note on the beat, played early or late.
const INSIDE: std::ops::Range<f64> = 0.12..0.88;

/// How far the starts in a triplet stand from the thirds at most, on average, of a beat.
const MOST_OFF: f64 = 0.06;

/// How far they stand from the thirds at most, on average, of how far from the quarters.
const CLEARLY_NEARER: f64 = 0.6;

/// The longest note written in thirds, in beats: a longer one is a beat or more.
const LONGEST: f64 = 0.85;

/// How many beats either side of one are asked whether it is a triplet, when it has one start
/// inside alone.
const AROUND: usize = 4;

/// How early a note may start, of a beat, and still be in the beat it leads into.
const EARLY: f64 = 1.0 / 12.0;

/// How a note is written: its symbol, and whether it is one of a triplet, where it lasts two
/// thirds as long.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Value {
    /// Its symbol.
    pub duration: Duration,
    /// Whether it is in a triplet.
    pub triplet: bool,
}

impl Value {
    /// How long it is, in quarter-note beats.
    #[must_use]
    pub fn beats(self) -> f64 {
        self.duration.beats() * if self.triplet { 2.0 / 3.0 } else { 1.0 }
    }
}

/// A beat played in triplets on one staff.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TripletBeat {
    /// The staff.
    pub clef: Clef,
    /// When it starts, in microseconds.
    pub from_us: u64,
    /// When it ends.
    pub until_us: u64,
    /// Whether a note of it lasts into the next, a triplet too, so one mark takes in both: three
    /// quarter notes over two beats.
    pub into_next: bool,
}

impl TripletBeat {
    /// The beat from `from_us` to `until_us` on `clef`'s staff, by itself.
    fn new(clef: Clef, from_us: u64, until_us: u64) -> Self {
        Self {
            clef,
            from_us,
            until_us,
            into_next: false,
        }
    }

    /// How far into it `time_us` is, as a share of it: negative before it.
    fn share(&self, time_us: u64) -> f64 {
        (time_us as f64 - self.from_us as f64) / (self.until_us - self.from_us) as f64
    }

    /// Whether `time_us` is in it, a little early counted in.
    #[must_use]
    pub fn holds(&self, time_us: u64) -> bool {
        let (from, until) = self.reach();
        (from..until).contains(&time_us)
    }

    /// The moments in it: a little before its start to as little before its end.
    #[must_use]
    pub fn reach(&self) -> (u64, u64) {
        let early = ((self.until_us - self.from_us) as f64 * EARLY) as u64;
        (
            self.from_us.saturating_sub(early),
            self.until_us.saturating_sub(early),
        )
    }
}

/// The beats of a lane played in triplets, by staff and then by time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Triplets(Vec<TripletBeat>);

impl Triplets {
    /// The triplet beats of `notes` (by start, transposed) on each of `geometry`'s staves. A beat
    /// is a quarter note: a longer beat of the meter is taken a quarter at a time, and a shorter
    /// one, an eighth in 6/8, never, its three to a beat being the meter's own. With no beats in
    /// `map`, none.
    ///
    /// A beat nothing starts inside, but which a note of the triplet before it ends inside, is one
    /// too, so what is left of it is a rest of a triplet's length.
    #[must_use]
    pub fn of(geometry: &Geometry, map: &TempoMap, notes: &[RollNote]) -> Self {
        let (Some(first), Some(last)) = (notes.first(), notes.last()) else {
            return Self::default();
        };
        let quarters = quarters(map, first.start_us, last.start_us);
        let mut out = Vec::new();
        for (clef, _) in geometry.staves() {
            // Each moment something starts on the staff, and each note's start and written length.
            let mut starts: Vec<u64> = Vec::new();
            let mut lengths: Vec<(u64, u64)> = Vec::new();
            for (at, note) in notes.iter().enumerate() {
                if geometry.staff_for_key(note.key).0 != clef {
                    continue;
                }
                if starts
                    .last()
                    .is_none_or(|&s| note.start_us > s + CLUSTER_US)
                {
                    starts.push(note.start_us);
                }
                let end = written_end(geometry, map, notes, at);
                lengths.push((note.start_us, end.saturating_sub(note.start_us)));
            }
            let says: Vec<Says> = quarters
                .iter()
                .map(|&(from_us, until_us)| {
                    let beat = TripletBeat::new(clef, from_us, until_us);
                    let (from, until) = beat.reach();
                    let shares = in_span(&starts, |&s| s, from, until)
                        .iter()
                        .map(|&s| beat.share(s));
                    Says::of(&shares.collect::<Vec<f64>>())
                })
                .collect();
            let mut spills = false;
            for (i, &(from_us, until_us)) in quarters.iter().enumerate() {
                let mut beat = TripletBeat::new(clef, from_us, until_us);
                let (from, until) = beat.reach();
                let long = (until_us - from_us) as f64;
                if !agreed(&says, i) && !(spills && says[i] == Says::Nothing) {
                    spills = false;
                    continue;
                }
                // Its notes written in thirds: from which third, and how many.
                let mut written = in_span(&lengths, |l| l.0, from, until)
                    .iter()
                    .map(|&(start, length)| (beat.share(start), length as f64 / long))
                    .filter(|&(_, length)| length < LONGEST)
                    .map(|(at, length)| (at * 3.0).round() as i64 + i64::from(thirds(length)))
                    .peekable();
                // With none, a 3 would stand over plain values alone.
                if says[i] != Says::Nothing && written.peek().is_none() {
                    spills = false;
                    continue;
                }
                spills = written.any(|end| end > 3);
                beat.into_next = spills;
                out.push(beat);
            }
        }
        // A note lasting into a beat that is no triplet is in no mark with it.
        for i in 0..out.len() {
            let follows = out
                .get(i + 1)
                .is_some_and(|n| n.clef == out[i].clef && n.from_us == out[i].until_us);
            out[i].into_next &= follows;
        }
        Self(out)
    }

    /// The triplet beat on `clef`'s staff holding `time_us`, if it is one.
    #[must_use]
    pub fn at(&self, clef: Clef, time_us: u64) -> Option<&TripletBeat> {
        self.0.iter().find(|b| b.clef == clef && b.holds(time_us))
    }

    /// What one mark takes in, each: the staff, and the first and last beat.
    pub fn groups(&self) -> impl Iterator<Item = (Clef, TripletBeat, TripletBeat)> {
        self.0
            .chunk_by(|a, _| a.into_next)
            .map(|g| (g[0].clef, g[0], g[g.len() - 1]))
    }

    /// The value of a note on `clef`'s staff starting at `start_us` and written as `length_us`
    /// long, `us_per_quarter` being the tempo there: in a triplet beat a third or two of it,
    /// whichever is nearer by ratio, unless it lasts about a beat or more; else the plain value
    /// nearest ([`Duration::nearest`]).
    #[must_use]
    pub fn value(&self, clef: Clef, start_us: u64, length_us: u64, us_per_quarter: f64) -> Value {
        let beats = length_us as f64 / us_per_quarter;
        if beats < LONGEST && self.at(clef, start_us).is_some() {
            return third_value(thirds(beats));
        }
        Value {
            duration: Duration::nearest(beats),
            triplet: false,
        }
    }

    /// The silence from `from` to `until` on `clef`'s staff cut where a triplet beat starts or
    /// ends, each piece with whether it is in one.
    #[must_use]
    pub fn cut(&self, clef: Clef, from: u64, until: u64) -> Vec<(u64, u64, bool)> {
        let mut pieces = Vec::new();
        let mut start = from;
        let beats = self.0.iter().filter(|b| b.clef == clef);
        for beat in beats.filter(|b| b.from_us < until && b.until_us > from) {
            if beat.from_us > start {
                pieces.push((start, beat.from_us, false));
                start = beat.from_us;
            }
            let end = beat.until_us.min(until);
            pieces.push((start, end, true));
            start = end;
        }
        if until > start {
            pieces.push((start, until, false));
        }
        pieces
    }
}

/// The value lasting `thirds` of a beat in a triplet: an eighth for one, a quarter for two.
#[must_use]
pub const fn third_value(thirds: u32) -> Value {
    Value {
        duration: if thirds < 2 {
            Duration::Eighth
        } else {
            Duration::Quarter
        },
        triplet: true,
    }
}

/// How many thirds of a beat a note of `beats` is written as, one or two: the nearer by ratio.
fn thirds(beats: f64) -> u32 {
    if beats * 3.0 < std::f64::consts::SQRT_2 {
        1
    } else {
        2
    }
}

/// What the starts in a beat say of how it is divided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Says {
    /// Nothing: none starts inside it.
    Nothing,
    /// Not in three.
    Plain,
    /// In three, by two starts or more.
    Thirds,
    /// In three, by one start alone near this third, `1` or `2`, and whether another is on the
    /// beat.
    One(u8, bool),
}

impl Says {
    /// What starts at `shares` of a beat say.
    fn of(shares: &[f64]) -> Self {
        let inside: Vec<f64> = shares
            .iter()
            .copied()
            .filter(|p| INSIDE.contains(p))
            .collect();
        match inside[..] {
            [] => Self::Nothing,
            _ if !in_thirds(&inside) => Self::Plain,
            [p] => {
                let on_beat = shares.iter().any(|&p| p <= INSIDE.start);
                Self::One(if p < 0.5 { 1 } else { 2 }, on_beat)
            }
            _ => Self::Thirds,
        }
    }
}

/// Whether beat `i` of `says` is a triplet: by two starts or more in it, or by one that the beats
/// beside it bear out. Those are three even notes over it and the next or the one before (one
/// start in each, two thirds and one third in, and none on the beat between), or, of the beats
/// within [`AROUND`] that say anything, itself in, two or more in three and two thirds of them.
fn agreed(says: &[Says], i: usize) -> bool {
    let even = |a: usize| {
        matches!(
            (says.get(a), says.get(a + 1)),
            (Some(Says::One(2, true)), Some(Says::One(1, false)))
        )
    };
    match says[i] {
        Says::Nothing | Says::Plain => false,
        Says::Thirds => true,
        Says::One(..) => {
            if even(i) || i > 0 && even(i - 1) {
                return true;
            }
            let near = &says[i.saturating_sub(AROUND)..(i + AROUND + 1).min(says.len())];
            let plain = near.iter().filter(|s| **s == Says::Plain).count();
            let silent = near.iter().filter(|s| **s == Says::Nothing).count();
            let thirds = near.len() - plain - silent;
            thirds >= 2 && thirds >= 2 * plain
        }
    }
}

/// Whether starts at `inside`, shares of a beat, say it is divided in three: they stand near its
/// thirds, and clearly nearer them than its quarters. No start says nothing.
fn in_thirds(inside: &[f64]) -> bool {
    if inside.is_empty() {
        return false;
    }
    let off = |parts: f64| {
        let each = |p: &f64| (p * parts - (p * parts).round()).abs() / parts;
        inside.iter().map(each).sum::<f64>() / inside.len() as f64
    };
    let thirds = off(3.0);
    thirds < MOST_OFF && thirds < CLEARLY_NEARER * off(4.0)
}

/// The part of `items`, by time, whose `time` is from `from` to before `until`.
fn in_span<T>(items: &[T], time: impl Fn(&T) -> u64, from: u64, until: u64) -> &[T] {
    let first = items.partition_point(|i| time(i) < from);
    let last = items.partition_point(|i| time(i) < until);
    &items[first..last.max(first)]
}

/// The quarter notes of `map`'s beats from the one holding `from_us` to the one holding
/// `until_us`, each its start and end: a beat as long as several is cut into them, and one
/// shorter than a quarter is left out.
fn quarters(map: &TempoMap, from_us: u64, until_us: u64) -> Vec<(u64, u64)> {
    let first = map
        .beats
        .partition_point(|b| b.time_us <= from_us)
        .saturating_sub(1);
    let mut out = Vec::new();
    for pair in map.beats[first..].windows(2) {
        let (start, end) = (pair[0].time_us, pair[1].time_us);
        // One more past the last start: a note early to its beat is in the next.
        if start > until_us.saturating_add(end.saturating_sub(start)) {
            break;
        }
        let us_per_q = f64::from(map.tempo_at(start).us_per_quarter.max(1));
        let long = end.saturating_sub(start) as f64;
        let n = (long / us_per_q).round() as u64;
        // A dotted or shorter beat is no whole number of quarters.
        if n == 0 || (long / us_per_q - n as f64).abs() > 0.2 {
            continue;
        }
        let at = |i: u64| start + (long * i as f64 / n as f64) as u64;
        out.extend((0..n).map(|i| (at(i), at(i + 1))));
    }
    out
}

#[cfg(test)]
mod tests {
    use pm_song::{Beat, Tempo, TimeSignature};
    use pm_staff::StaffMetrics;

    use super::*;

    /// `n` beats of `beat_ms` each at 120 quarter notes a minute, four to a bar.
    fn beats(n: u64, beat_ms: u64) -> TempoMap {
        TempoMap {
            tempos: vec![Tempo {
                time_us: 0,
                us_per_quarter: 500_000,
            }],
            beats: (0..n)
                .map(|i| Beat {
                    time_us: i * beat_ms * 1000,
                    bar: (i / 4) as u32,
                    beat: (i % 4) as u8,
                    beats_in_bar: 4,
                })
                .collect(),
            ..TempoMap::default()
        }
    }

    fn treble() -> Geometry {
        Geometry::One(Clef::Treble, StaffMetrics::with_line_gap(200.0, 10.0))
    }

    /// Notes one after another from the start, each as many milliseconds long as given.
    fn line(lengths: &[u64]) -> Vec<RollNote> {
        let mut at = 0;
        lengths
            .iter()
            .map(|&ms| {
                let start = at;
                at += ms;
                RollNote {
                    start_us: start * 1000,
                    end_us: at * 1000,
                    key: 72,
                    color: (0, 0, 0),
                    part: 0,
                    sounds: true,
                }
            })
            .collect()
    }

    /// Each beat of `notes` in triplets, by its index, and whether it goes into the next.
    fn found(map: &TempoMap, notes: &[RollNote]) -> Vec<(u64, bool)> {
        Triplets::of(&treble(), map, notes)
            .0
            .iter()
            .map(|b| (b.from_us / 500_000, b.into_next))
            .collect()
    }

    /// The values `notes` are written as.
    fn values(map: &TempoMap, notes: &[RollNote]) -> Vec<(Duration, bool)> {
        let g = treble();
        let triplets = Triplets::of(&g, map, notes);
        (0..notes.len())
            .map(|at| {
                let start = notes[at].start_us;
                let long = written_end(&g, map, notes, at) - start;
                let v = triplets.value(Clef::Treble, start, long, 500_000.0);
                (v.duration, v.triplet)
            })
            .collect()
    }

    const E: Duration = Duration::Eighth;
    const Q: Duration = Duration::Quarter;

    #[test]
    fn a_beat_in_thirds_is_a_triplet_and_one_in_quarters_is_not() {
        let map = beats(8, 500);
        // A triplet, two eighths, four sixteenths, a dotted eighth and a sixteenth, a quarter.
        let notes = line(&[167, 167, 166, 250, 250, 125, 125, 125, 125, 375, 125, 500]);
        assert_eq!(found(&map, &notes), [(0, false)]);
        let got = values(&map, &notes);
        assert_eq!(got[..3], [(E, true); 3]);
        assert!(got[3..].iter().all(|v| !v.1));
        // Played by hand, up to 20 ms off, it is one still.
        assert_eq!(found(&map, &line(&[180, 145, 190, 500])), [(0, false)]);
    }

    #[test]
    fn swung_eighths_are_a_quarter_and_an_eighth_of_a_triplet() {
        let map = beats(8, 500);
        let notes = line(&[333, 167, 333, 167, 500]);
        assert_eq!(found(&map, &notes), [(0, false), (1, false)]);
        assert_eq!(
            values(&map, &notes),
            [(Q, true), (E, true), (Q, true), (E, true), (Q, false)]
        );
    }

    #[test]
    fn one_start_alone_near_a_third_needs_the_beats_around_it() {
        let map = beats(12, 500);
        // An eighth played late among eighths, a third of the way in from its end: an eighth.
        let notes = line(&[250, 250, 250, 250, 330, 170, 250, 250, 250, 250]);
        assert_eq!(found(&map, &notes), []);
        // Alone among quarters: nothing to say it is one.
        assert_eq!(found(&map, &line(&[500, 330, 170, 500, 500])), []);
        // Over notes of a beat or more alone, no beat is marked.
        assert_eq!(found(&map, &line(&[333, 667, 667, 833, 500])), [(0, false)]);
    }

    #[test]
    fn three_notes_over_two_beats_are_one_group() {
        let map = beats(8, 500);
        let notes = line(&[333, 333, 334, 1000]);
        assert_eq!(found(&map, &notes), [(0, true), (1, false)]);
        assert_eq!(values(&map, &notes)[..3], [(Q, true); 3]);
        let triplets = Triplets::of(&treble(), &map, &notes);
        let groups: Vec<(u64, u64)> = triplets
            .groups()
            .map(|(_, a, b)| (a.from_us, b.until_us))
            .collect();
        assert_eq!(groups, [(0, 1_000_000)]);
        // The last note let go in a beat nothing starts in: that beat has its rest in thirds.
        let mut held = line(&[167, 166, 333, 834, 500]);
        held.remove(3);
        assert_eq!(found(&map, &held), [(0, true), (1, false)]);
        let triplets = Triplets::of(&treble(), &map, &held);
        assert_eq!(
            triplets.cut(Clef::Treble, 666_000, 1_500_000),
            [(666_000, 1_000_000, true), (1_000_000, 1_500_000, false)]
        );
    }

    #[test]
    fn a_beat_is_a_quarter_note_whatever_the_meter() {
        // Eighths in 6/8, three to a dotted beat: the meter's own, no triplet.
        let mut map = beats(12, 250);
        map.time_signatures = vec![TimeSignature {
            time_us: 0,
            bar: 0,
            numerator: 6,
            denominator: 8,
        }];
        assert_eq!(found(&map, &line(&[250; 6])), []);
        // Half-note beats: the second quarter alone in thirds.
        let map = beats(4, 1000);
        let notes = line(&[500, 167, 167, 166, 1000]);
        assert_eq!(found(&map, &notes), [(1, false)]);
        // No beats, none.
        assert_eq!(found(&TempoMap::default(), &notes), []);
    }
}
