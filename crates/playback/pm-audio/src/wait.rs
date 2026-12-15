//! Wait mode: the song stops at each point of one lane until the player strikes its keys on a
//! MIDI instrument.
//!
//! * [`Presses`] counts each key's note-ons from the MIDI input, melodic keys and drums apart. The
//!   input's callback (in `pm-midi`) bumps them; the sequencer reads them. No locks.
//! * [`WaitPoints`] are the moments the song waits at and the keys it waits for, built on the UI
//!   thread from the wait lane's notes and handed to the player ([`crate::Command::Wait`]). A
//!   bent note passes with its own key or any key its bend takes it to.
//! * The gate, in [`crate::Sequencer::advance`], stops the position on the next point until each
//!   of its keys' counts has moved since the point before it was passed. Keys struck there but not
//!   all of them are forgotten after [`CHORD_RESET_US`] without another.
//! * [`AtomicKeys`] and [`Awaited`] carry the keys awaited and struck to the screen, in
//!   [`crate::Shared`].

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// Note-ons of the wait lane starting within this long of a point's first are part of it: a file
/// recorded from playing never starts a chord's notes together. Song microseconds.
pub const CHORD_WINDOW_US: u64 = 40_000;

/// How many octaves away from its own a melodic key may be struck and count, by default: one,
/// either way, for a keyboard whose octaves are not the song's. [`ANY_OCTAVE`] is any octave, and 0
/// only the key itself. Drums are always their own key.
pub const WAIT_OCTAVES: u8 = 1;

/// Octaves away from its own a key may be struck: any at all.
pub const ANY_OCTAVE: u8 = u8::MAX;

/// How long a point's keys, some struck, wait for the next before none counts struck: the player
/// has to strike them all again. Keys may come one at a time, each within this long of the one
/// before, but a chord is not built up over minutes. Real microseconds.
pub const CHORD_RESET_US: u64 = 1_000_000;

/// How much later than the lag to the sound ([`crate::Shared::heard_lag_us`]) the keys may come
/// and the song still go on as though it had never stopped. Real microseconds.
pub const LAG_TOLERANCE_US: u64 = 60_000;

/// How many times each key has been struck on the MIDI input since it opened, melodic keys and
/// drum keys apart (as `pm-midi` tells them: channel 10, unless the input's GS SysEx says
/// otherwise). Counts only rise, wrapping; the gate compares them with a snapshot, so a key held
/// down from before is not struck until it is struck again.
#[derive(Debug)]
pub struct Presses {
    melodic: [AtomicU32; 128],
    drums: [AtomicU32; 128],
}

impl Default for Presses {
    fn default() -> Self {
        Self {
            melodic: std::array::from_fn(|_| AtomicU32::new(0)),
            drums: std::array::from_fn(|_| AtomicU32::new(0)),
        }
    }
}

impl Presses {
    /// Counts a note-on of `key`, a drum sound if `drum`. Never blocks.
    pub fn press(&self, key: u8, drum: bool) {
        self.counts(drum)[usize::from(key & 0x7F)].fetch_add(1, Ordering::Release);
    }

    /// How many times `key` has been struck.
    pub fn count(&self, key: u8, drum: bool) -> u32 {
        self.counts(drum)[usize::from(key & 0x7F)].load(Ordering::Acquire)
    }

    fn counts(&self, drum: bool) -> &[AtomicU32; 128] {
        if drum { &self.drums } else { &self.melodic }
    }

    /// Every count now: melodic keys, then drums.
    fn snapshot(&self) -> Counts {
        let load = |counts: &[AtomicU32; 128]| {
            std::array::from_fn(|key| counts[key].load(Ordering::Acquire))
        };
        [load(&self.melodic), load(&self.drums)]
    }
}

/// Each key's count at a moment: melodic keys, then drums.
type Counts = [[u32; 128]; 2];

/// A note the song waits for: when it starts, in song microseconds; its key as the song has it,
/// untransposed; whether it is a drum hit rather than a pitch; and the keys its pitch bend takes
/// it to ([`pm_song::Bend::keys`]), one bit per key, any of which passes for it as well as its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WaitNote {
    /// Song microseconds.
    pub time_us: u64,
    /// The key, as the song has it.
    pub key: u8,
    /// Whether it is a drum hit: its key a drum sound.
    pub drum: bool,
    /// The keys its bend takes it to, untransposed; 0 for a note played as written. A drum never
    /// bends.
    pub bent: u128,
}

impl From<(u64, u8, bool)> for WaitNote {
    /// A note played as written.
    fn from((time_us, key, drum): (u64, u8, bool)) -> Self {
        Self {
            time_us,
            key,
            drum,
            bent: 0,
        }
    }
}

/// One moment the song waits at, and the keys it waits for there, untransposed, one bit per key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaitPoint {
    /// Song microseconds.
    pub time_us: u64,
    /// The melodic keys, as the song has them: the sequencer compares them transposed.
    pub keys: u128,
    /// The drum keys, never transposed.
    pub drums: u128,
    /// Where the point's bent keys are in [`WaitPoints::bends`]: from the first, up to the second.
    pub bends: (u32, u32),
}

/// The points of a song the sequencer waits at, sorted by time, none at the same time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WaitPoints {
    points: Vec<WaitPoint>,
    /// Every point's bent keys, a point's together: each a key awaited and a key its bend takes it
    /// to, untransposed.
    bends: Vec<(u8, u8)>,
}

impl WaitPoints {
    /// The points for the wait lane's note-ons ([`WaitNote`], or `(time_us, key, drum)` for a note
    /// played as written), in any order. Notes starting within [`CHORD_WINDOW_US`] of a point's
    /// first are one point, at the first's time. Allocates: build it on the UI thread.
    pub fn new<N: Into<WaitNote>>(notes: impl IntoIterator<Item = N>) -> Self {
        let mut notes: Vec<WaitNote> = notes.into_iter().map(Into::into).collect();
        notes.sort_by_key(|note| note.time_us);
        let mut points: Vec<WaitPoint> = Vec::new();
        let mut bends: Vec<(u8, u8)> = Vec::new();
        for note in notes {
            let point = match points.last_mut() {
                Some(point) if note.time_us - point.time_us < CHORD_WINDOW_US => point,
                _ => {
                    let at = bends.len() as u32;
                    points.push(WaitPoint {
                        time_us: note.time_us,
                        keys: 0,
                        drums: 0,
                        bends: (at, at),
                    });
                    points.last_mut().expect("just pushed")
                }
            };
            let key = note.key & 0x7F;
            let bit = 1u128 << key;
            if note.drum {
                point.drums |= bit;
                continue;
            }
            point.keys |= bit;
            for bent in bits(note.bent & !bit) {
                if !bends[point.bends.0 as usize..].contains(&(key, bent)) {
                    bends.push((key, bent));
                }
            }
            point.bends.1 = bends.len() as u32;
        }
        Self { points, bends }
    }

    /// The points, by time.
    pub fn points(&self) -> &[WaitPoint] {
        &self.points
    }

    /// `point`'s bent keys: each a key awaited and a key its bend takes it to, untransposed.
    pub fn bends(&self, point: &WaitPoint) -> &[(u8, u8)] {
        self.bends
            .get(point.bends.0 as usize..point.bends.1 as usize)
            .unwrap_or_default()
    }

    /// The index of the first point at or after `position_us`; [`WaitPoints::points`]'s length
    /// if none is.
    pub fn first_from(&self, position_us: u64) -> usize {
        self.points.partition_point(|p| p.time_us < position_us)
    }

    /// The index of the first point after `position_us`.
    pub fn first_after(&self, position_us: u64) -> usize {
        self.points.partition_point(|p| p.time_us <= position_us)
    }
}

/// `keys` shifted by `semitones`, each clamped to 0–127 as the sequencer sends them.
pub fn transpose_keys(keys: u128, semitones: i8) -> u128 {
    if semitones == 0 {
        return keys;
    }
    let mut shifted = 0;
    for key in bits(keys) {
        shifted |= 1u128 << crate::sequencer::transposed(key, semitones);
    }
    shifted
}

/// The keys set in `keys`, lowest first.
fn bits(mut keys: u128) -> impl Iterator<Item = u8> {
    std::iter::from_fn(move || {
        if keys == 0 {
            return None;
        }
        let key = keys.trailing_zeros() as u8;
        keys &= keys - 1;
        Some(key)
    })
}

/// The most octaves apart two of the 128 keys can be.
const MOST_OCTAVES: u8 = 10;

/// Of the melodic keys `awaited`, those a key struck (`pressed`) stands for, one bit per key: a
/// key awaited passes with its own key, or any key its bend takes it to (`bent`, by the key
/// awaited), each in its own octave or up to `reach` octaves away; and each key struck stands for
/// one key awaited at most. As many pass as can (a key awaited taking a struck one in another's
/// stead hands the other on), each first to its own key, so with one key struck it is that key
/// that turns struck on the screen. Never allocates; it goes no deeper than one call per key
/// awaited.
fn match_keys(awaited: u128, pressed: u128, reach: u8, bent: &dyn Fn(u8) -> u128) -> u128 {
    const FREE: u8 = u8::MAX;
    /// Finds a struck key for `key`, moving the key awaited holding it elsewhere if it can.
    fn place(
        key: u8,
        (pressed, reach, bent): (u128, u8, &dyn Fn(u8) -> u128),
        holder: &mut [u8; 128],
        tried: &mut u128,
    ) -> bool {
        let bases = bent(key) & !(1u128 << key);
        // Nearest first: the key itself and those it bends to, then an octave either side, and
        // so on.
        for distance in 0..=reach.min(MOST_OCTAVES) {
            let shift = 12 * distance;
            for base in std::iter::once(key).chain(bits(bases)) {
                let above = (distance > 0).then(|| base + shift).filter(|&k| k < 128);
                for struck in [base.checked_sub(shift), above].into_iter().flatten() {
                    let bit = 1u128 << struck;
                    if pressed & bit == 0 || *tried & bit != 0 {
                        continue;
                    }
                    *tried |= bit;
                    let held = holder[usize::from(struck)];
                    if held == FREE || place(held, (pressed, reach, bent), holder, tried) {
                        holder[usize::from(struck)] = key;
                        return true;
                    }
                }
            }
        }
        false
    }
    let mut holder = [FREE; 128];
    // Each key struck on its own key first.
    let mut matched = awaited & pressed;
    for key in bits(matched) {
        holder[usize::from(key)] = key;
    }
    for key in bits(awaited & !matched) {
        let mut tried = 0;
        if place(key, (pressed, reach, bent), &mut holder, &mut tried) {
            matched |= 1u128 << key;
        }
    }
    matched
}

/// The keys the song waits for, and those of them struck so far, one bit per key. Melodic keys
/// are transposed, as the sequencer sends them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Awaited {
    /// The melodic keys awaited.
    pub keys: u128,
    /// The drum keys awaited.
    pub drums: u128,
    /// The melodic keys awaited that have been struck.
    pub struck_keys: u128,
    /// The drum keys awaited that have been struck.
    pub struck_drums: u128,
    /// The keys that pass for a melodic key awaited and not struck yet, other than its own: those
    /// its bend takes it to, not awaited themselves.
    pub also: u128,
}

impl Awaited {
    /// Whether every key awaited has been struck.
    pub fn complete(&self) -> bool {
        self.keys == self.struck_keys && self.drums == self.struck_drums
    }
}

/// 128 keys, one bit each, shared without a lock: the low and the high 64.
#[derive(Debug, Default)]
pub struct AtomicKeys([AtomicU64; 2]);

impl AtomicKeys {
    /// Sets the keys.
    pub fn store(&self, keys: u128) {
        self.0[0].store(keys as u64, Ordering::Release);
        self.0[1].store((keys >> 64) as u64, Ordering::Release);
    }

    /// The keys. The halves are read one after the other, so a change between them can be seen
    /// half made for a moment: good enough for the screen.
    pub fn load(&self) -> u128 {
        u128::from(self.0[0].load(Ordering::Acquire))
            | (u128::from(self.0[1].load(Ordering::Acquire)) << 64)
    }
}

/// The sequencer's side of wait mode: the points, where it is among them, and since when keys
/// count. Built on the audio thread without allocating: the points and the counts are shared.
#[derive(Debug, Clone)]
pub(crate) struct Gate {
    points: Arc<WaitPoints>,
    presses: Arc<Presses>,
    /// The index of the next point not passed.
    next: usize,
    /// The counts when the last point was passed, or the gate set or rewound: a key struck
    /// since is one whose count differs.
    base: Counts,
    /// While stopped at the next point: the real microseconds since the position reached it.
    pub(crate) waited_us: Option<u64>,
    /// How many of the next point's keys were struck when last looked at while stopped.
    struck: u32,
    /// The real microseconds waited since one more of them was struck ([`CHORD_RESET_US`]).
    idle_us: u64,
}

impl Gate {
    /// A gate on `points` whose next is the one at index `next`, counting keys from now.
    pub(crate) fn new(points: Arc<WaitPoints>, presses: Arc<Presses>, next: usize) -> Self {
        let base = presses.snapshot();
        Self {
            points,
            presses,
            next,
            base,
            waited_us: None,
            struck: 0,
            idle_us: 0,
        }
    }

    /// The points, to hand back.
    pub(crate) fn into_points(self) -> Arc<WaitPoints> {
        self.points
    }

    /// Makes the point at or after `position_us` the next, counting keys from now, as a seek
    /// does.
    pub(crate) fn rewind(&mut self, position_us: u64) {
        self.next = self.points.first_from(position_us);
        self.count_afresh();
        self.waited_us = None;
    }

    /// The next point not passed.
    pub(crate) fn next_point(&self) -> Option<WaitPoint> {
        self.points.points().get(self.next).copied()
    }

    /// The next point's keys, transposed by `transpose`, and those struck, a melodic key counting
    /// struck in any octave up to `octaves` away ([`WAIT_OCTAVES`]), or as a key its bend takes it
    /// to.
    pub(crate) fn awaited(&self, transpose: i8, octaves: u8) -> Option<Awaited> {
        let point = self.next_point()?;
        let bends = self.points.bends(&point);
        let moved = |key: u8, drum: bool| {
            self.presses.count(key, drum) != self.base[usize::from(drum)][usize::from(key)]
        };
        let shift = |key: u8| crate::sequencer::transposed(key, transpose);
        // The keys a key awaited, as sent, bends to, as sent.
        let bent = |key: u8| {
            bends
                .iter()
                .filter(|&&(awaited, _)| shift(awaited) == key)
                .fold(0u128, |all, &(_, to)| all | (1u128 << shift(to)))
        };
        let keys = transpose_keys(point.keys, transpose);
        let pressed = (0..128u8)
            .filter(|&key| moved(key, false))
            .fold(0u128, |all, key| all | (1u128 << key));
        let struck_keys = match_keys(keys, pressed, octaves, &bent);
        let also = bits(keys & !struck_keys).fold(0, |all, key| all | bent(key)) & !keys;
        // A drum key counts struck on any channel: a keyboard read on its hands' channels (a
        // Yamaha arranger's 1 to 4) never sends the drum channel, and plays a kit there as keys,
        // so a lane of drums would otherwise wait for ever.
        let struck_drums = bits(point.drums)
            .filter(|&key| moved(key, true) || moved(key, false))
            .fold(0, |struck, key| struck | (1u128 << key));
        Some(Awaited {
            keys,
            drums: point.drums,
            struck_keys,
            struck_drums,
            also,
        })
    }

    /// Whether every key of the next point has been struck, as [`Gate::awaited`] counts them.
    pub(crate) fn complete(&self, transpose: i8, octaves: u8) -> bool {
        self.awaited(transpose, octaves)
            .is_none_or(|a| a.complete())
    }

    /// Passes the next point: keys count afresh from now.
    pub(crate) fn pass(&mut self) {
        self.next += 1;
        self.count_afresh();
        self.waited_us = None;
    }

    /// While stopped at the next point and its keys not all struck: counts `elapsed_us` more
    /// waited. Once some are struck and no more for [`CHORD_RESET_US`], keys count afresh, so
    /// those struck must be struck again.
    pub(crate) fn wait_more(&mut self, elapsed_us: u64, transpose: i8, octaves: u8) {
        if let Some(waited_us) = self.waited_us {
            self.waited_us = Some(waited_us.saturating_add(elapsed_us));
        }
        let struck = self.awaited(transpose, octaves).map_or(0, |a| {
            a.struck_keys.count_ones() + a.struck_drums.count_ones()
        });
        let more = struck > self.struck;
        self.struck = struck;
        if more || struck == 0 {
            self.idle_us = 0;
            return;
        }
        self.idle_us = self.idle_us.saturating_add(elapsed_us);
        if self.idle_us >= CHORD_RESET_US {
            self.count_afresh();
        }
    }

    /// Counts keys from now: none is struck.
    fn count_afresh(&mut self) {
        self.base = self.presses.snapshot();
        self.struck = 0;
        self.idle_us = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(list: &[u8]) -> u128 {
        list.iter().fold(0, |all, key| all | (1u128 << key))
    }

    #[test]
    fn notes_within_the_chord_window_are_one_point_and_drums_are_kept_apart() {
        let points = WaitPoints::new([
            (1_000_000, 64, false),
            (0, 60, false),
            (39_999, 64, false),
            (10_000, 36, true),
            (40_000, 67, false),
            (40_000, 60, true),
            (1_000_000, 64, false),
        ]);
        assert_eq!(
            points.points(),
            [
                WaitPoint {
                    time_us: 0,
                    keys: keys(&[60, 64]),
                    drums: keys(&[36]),
                    bends: (0, 0),
                },
                WaitPoint {
                    time_us: 40_000,
                    keys: keys(&[67]),
                    drums: keys(&[60]),
                    bends: (0, 0),
                },
                WaitPoint {
                    time_us: 1_000_000,
                    keys: keys(&[64]),
                    drums: 0,
                    bends: (0, 0),
                },
            ]
        );
        assert_eq!(points.first_from(40_000), 1);
        assert_eq!(points.first_after(40_000), 2);
        assert_eq!(points.first_from(2_000_000), 3);
        assert!(WaitPoints::new::<WaitNote>([]).points().is_empty());
    }

    #[test]
    fn a_window_counts_from_the_points_first_note_not_the_last() {
        let points = WaitPoints::new([(0, 60, false), (30_000, 62, false), (60_000, 64, false)]);
        let times: Vec<u64> = points.points().iter().map(|p| p.time_us).collect();
        assert_eq!(times, [0, 60_000]);
    }

    #[test]
    fn transposed_keys_clamp_as_they_are_sent() {
        assert_eq!(transpose_keys(keys(&[60, 64]), 2), keys(&[62, 66]));
        assert_eq!(transpose_keys(keys(&[1, 126]), -3), keys(&[0, 123]));
        assert_eq!(transpose_keys(keys(&[125, 127]), 5), keys(&[127]));
        assert_eq!(transpose_keys(keys(&[0, 127]), 0), keys(&[0, 127]));
    }

    #[test]
    fn presses_count_melodic_keys_and_drums_apart() {
        let presses = Presses::default();
        presses.press(36, true);
        presses.press(36, false);
        presses.press(36, false);
        assert_eq!(presses.count(36, false), 2);
        assert_eq!(presses.count(36, true), 1);
        assert_eq!(presses.count(37, false), 0);
    }

    #[test]
    fn atomic_keys_keep_all_128() {
        let shared = AtomicKeys::default();
        let all = keys(&[0, 63, 64, 127]);
        shared.store(all);
        assert_eq!(shared.load(), all);
    }

    #[test]
    fn the_gate_counts_keys_struck_since_its_base() {
        let presses = Arc::new(Presses::default());
        presses.press(60, false);
        let points = Arc::new(WaitPoints::new([(0, 60, false), (0, 64, false)]));
        let mut gate = Gate::new(points, Arc::clone(&presses), 0);
        assert!(!gate.complete(0, 0), "60 was struck before the gate");
        presses.press(64, false);
        let awaited = gate.awaited(0, 0).unwrap();
        assert_eq!(awaited.struck_keys, keys(&[64]));
        presses.press(60, false);
        assert!(gate.complete(0, 0));
        gate.pass();
        assert!(gate.next_point().is_none());
        assert!(gate.complete(0, 0), "nothing left to wait for");
    }

    #[test]
    fn a_drum_key_counts_struck_on_any_channel_and_a_melodic_key_only_on_its_own() {
        let presses = Arc::new(Presses::default());
        let points = Arc::new(WaitPoints::new([(0, 36, true), (500_000, 60, false)]));
        let mut gate = Gate::new(points, Arc::clone(&presses), 0);
        // A keyboard read on its hands' channels plays the kit as keys.
        presses.press(36, false);
        assert!(gate.complete(0, 0), "the drum struck as a key");
        gate.pass();
        // A drum pad of the same number is not the key.
        presses.press(60, true);
        assert!(!gate.complete(0, 0), "a pad is not a key");
        presses.press(60, false);
        assert!(gate.complete(0, 0));
    }

    #[test]
    fn a_melodic_key_counts_struck_in_another_octave_within_reach() {
        let presses = Arc::new(Presses::default());
        let points = Arc::new(WaitPoints::new([(0, 60, false), (0, 64, false)]));
        let gate = Gate::new(points, Arc::clone(&presses), 0);
        presses.press(72, false);
        presses.press(40, false);
        let exact = gate.awaited(0, 0).unwrap();
        assert_eq!(exact.struck_keys, 0, "only the keys themselves");
        let near = gate.awaited(0, 1).unwrap();
        assert_eq!(
            near.struck_keys,
            keys(&[60]),
            "72 is an octave up; 40 two down"
        );
        assert!(!gate.complete(0, 1));
        assert!(gate.complete(0, 2));
        assert!(gate.complete(0, ANY_OCTAVE));
        presses.press(61, false);
        assert!(!gate.complete(0, 0), "a key off by a semitone is no octave");
    }

    #[test]
    fn one_note_in_two_octaves_needs_a_key_struck_for_each() {
        let presses = Arc::new(Presses::default());
        // C3, C4 and E4, as one point.
        let points = Arc::new(WaitPoints::new([
            (0, 48, false),
            (0, 60, false),
            (0, 64, false),
        ]));
        let gate = Gate::new(points, Arc::clone(&presses), 0);
        presses.press(60, false);
        presses.press(60, false);
        presses.press(64, false);
        let awaited = gate.awaited(0, 1).unwrap();
        assert_eq!(
            awaited.struck_keys,
            keys(&[60, 64]),
            "C4 struck twice is still one C, and the key itself is the one lit"
        );
        assert!(!gate.complete(0, ANY_OCTAVE));
        presses.press(72, false);
        assert!(gate.complete(0, 1), "C4 and C5: the C's an octave up");
        assert!(!gate.complete(0, 0), "C3 itself not struck");
        presses.press(48, false);
        assert!(gate.complete(0, 0));
    }

    #[test]
    fn each_key_struck_stands_for_one_octave_awaited() {
        // The C's of the octaves listed.
        let cs = |list: &[u8]| list.iter().fold(0u128, |all, o| all | (1 << (12 * o)));
        let none = |_: u8| 0;
        let matched = |awaited: &[u8], pressed: &[u8], reach: u8| {
            match_keys(cs(awaited), cs(pressed), reach, &none)
        };
        // Both matched by moving 4 up to 5 so 3 can take 4.
        assert_eq!(matched(&[3, 4], &[4, 5], 1), cs(&[3, 4]));
        // One key struck: its own octave is the one matched.
        assert_eq!(matched(&[3, 4], &[4], 1), cs(&[4]));
        assert_eq!(matched(&[3, 4], &[3], 1), cs(&[3]));
        assert_eq!(matched(&[3, 4], &[4, 5], 0), cs(&[4]));
        assert_eq!(matched(&[3, 4], &[6], 1), 0);
        assert_eq!(matched(&[3, 4], &[0, 10], ANY_OCTAVE), cs(&[3, 4]));
        // Three awaited, three struck, all a step off: a chain of hand-ons.
        assert_eq!(matched(&[2, 3, 4], &[3, 4, 5], 1), cs(&[2, 3, 4]));
    }

    #[test]
    fn a_bent_key_passes_with_its_own_key_or_the_key_it_bends_to() {
        // B3 bent up to C4.
        let bent = |key: u8| if key == 59 { keys(&[60]) } else { 0 };
        assert_eq!(match_keys(keys(&[59]), keys(&[59]), 0, &bent), keys(&[59]));
        assert_eq!(match_keys(keys(&[59]), keys(&[60]), 0, &bent), keys(&[59]));
        assert_eq!(match_keys(keys(&[59]), keys(&[61]), 0, &bent), 0);
        // The octaves reach the key bent to as they do its own.
        assert_eq!(match_keys(keys(&[59]), keys(&[72]), 0, &bent), 0);
        assert_eq!(match_keys(keys(&[59]), keys(&[72]), 1, &bent), keys(&[59]));
        // With a C4 awaited too, one C struck is one key: it goes to the C, and the B still waits.
        assert_eq!(
            match_keys(keys(&[59, 60]), keys(&[60]), 0, &bent),
            keys(&[60])
        );
        // A B and a C pass both, or two C's an octave apart.
        assert_eq!(
            match_keys(keys(&[59, 60]), keys(&[59, 60]), 0, &bent),
            keys(&[59, 60])
        );
        assert_eq!(
            match_keys(keys(&[59, 60]), keys(&[60, 72]), 1, &bent),
            keys(&[59, 60])
        );
    }

    #[test]
    fn a_bent_note_waits_for_either_key_and_shows_the_other_as_passing_too() {
        let presses = Arc::new(Presses::default());
        let note = WaitNote {
            time_us: 0,
            key: 59,
            drum: false,
            bent: keys(&[60, 61]),
        };
        let points = Arc::new(WaitPoints::new([note, (0, 64, false).into()]));
        assert_eq!(points.bends(&points.points()[0]), [(59, 60), (59, 61)]);
        let gate = Gate::new(points, Arc::clone(&presses), 0);
        let awaited = gate.awaited(0, 0).unwrap();
        assert_eq!(awaited.keys, keys(&[59, 64]));
        assert_eq!(awaited.also, keys(&[60, 61]));
        presses.press(61, false);
        let awaited = gate.awaited(0, 0).unwrap();
        assert_eq!(
            awaited.struck_keys,
            keys(&[59]),
            "the B passed as the C sharp"
        );
        assert_eq!(awaited.also, 0, "nothing left that the B bends to");
        presses.press(64, false);
        assert!(gate.complete(0, 0));
        // Transposed, the keys bent to move with it.
        let transposed = Gate::new(Arc::new(WaitPoints::new([note])), Arc::clone(&presses), 0);
        assert_eq!(transposed.awaited(2, 0).unwrap().also, keys(&[62, 63]));
        presses.press(62, false);
        assert!(transposed.complete(2, 0));
    }

    #[test]
    fn a_drum_never_bends() {
        let note = WaitNote {
            time_us: 0,
            key: 36,
            drum: true,
            bent: keys(&[37]),
        };
        let points = WaitPoints::new([note]);
        assert!(points.bends(&points.points()[0]).is_empty());
    }

    #[test]
    fn a_drum_is_its_own_key_whatever_the_octaves() {
        let presses = Arc::new(Presses::default());
        let points = Arc::new(WaitPoints::new([(0, 36, true)]));
        let gate = Gate::new(points, Arc::clone(&presses), 0);
        presses.press(48, true);
        presses.press(24, false);
        assert!(!gate.complete(0, ANY_OCTAVE));
    }

    #[test]
    fn the_reach_stops_at_the_keyboards_ends() {
        let presses = Arc::new(Presses::default());
        let points = Arc::new(WaitPoints::new([(0, 5, false), (0, 125, false)]));
        let gate = Gate::new(points, Arc::clone(&presses), 0);
        presses.press(113, false);
        presses.press(17, false);
        assert!(gate.complete(0, 1));
    }
}
