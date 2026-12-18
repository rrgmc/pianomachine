//! Wait mode: the song stops at each point of one lane, or of two for both hands, until the
//! player strikes its keys on a MIDI instrument.
//!
//! * [`Presses`] counts each key's note-ons from the MIDI input, melodic keys and drums apart. The
//!   input's callback (in `pm-midi`) bumps them; the sequencer reads them. No locks.
//! * [`WaitPoints`] are the moments the song waits at and the keys it waits for, built on the UI
//!   thread from the wait lane's notes and handed to the player ([`crate::Command::Wait`]). A
//!   bent note passes with its own key or any key its bend takes it to.
//! * The gate, in [`crate::Sequencer::advance`], stops the position on the next point until each
//!   of its keys' counts has moved since the point before it was passed. Keys struck there but not
//!   all of them are forgotten after [`CHORD_RESET_US`] without another.
//! * **Two hands**: each note says which wait lane it is from ([`WaitNote::hand`]). A point keeps
//!   each hand's keys apart, and each hand's doublings and bass are its own: a C in one hand and
//!   a C an octave away in the other are two keys to strike, each key struck standing for one of
//!   them. A key both hands await is one key, struck once for both.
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

/// How many lanes the song may wait on at once: one, or two for both hands.
pub const HANDS: usize = 2;

/// How long a point's keys, some struck, wait for the next before none counts struck, at first:
/// the player has to strike them all again. Keys may come one at a time, each within this long of
/// the one before, but a chord is not built up over minutes. The player may give more time
/// ([`crate::Command::WaitChordTime`]). Real microseconds.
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
/// untransposed; whether it is a drum hit rather than a pitch; the keys its pitch bend takes
/// it to ([`pm_song::Bend::keys`]), one bit per key, any of which passes for it as well as its own;
/// and which wait lane it is from, for both hands.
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
    /// Which wait lane it is from: 0, the wait lane, or 1, the second one when the song waits for
    /// both hands. Anything higher is taken as 1.
    pub hand: u8,
}

impl From<(u64, u8, bool)> for WaitNote {
    /// A note played as written.
    fn from((time_us, key, drum): (u64, u8, bool)) -> Self {
        Self {
            time_us,
            key,
            drum,
            bent: 0,
            hand: 0,
        }
    }
}

/// One moment the song waits at, and the keys it waits for there, untransposed, one bit per key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaitPoint {
    /// Song microseconds.
    pub time_us: u64,
    /// Each hand's melodic keys, as the song has them: the sequencer compares them transposed.
    /// The second is empty while the song waits on one lane; a key both hands play is in both.
    pub keys: [u128; HANDS],
    /// The drum keys, never transposed, whichever hand's.
    pub drums: u128,
    /// Of each hand's `keys`, the bass the point may go on without when the player lets it
    /// ([`Doubles::NoBass`]): the lowest of three or more keys, when the same note
    /// is among them higher up, as a bass doubling the chord's note an octave or more below. None
    /// otherwise. The other hand's keys play no part: its C is no doubling of this hand's.
    pub bass: [u128; HANDS],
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
                        keys: [0; HANDS],
                        drums: 0,
                        bass: [0; HANDS],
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
            point.keys[usize::from(note.hand).min(HANDS - 1)] |= bit;
            for bent in bits(note.bent & !bit) {
                if !bends[point.bends.0 as usize..].contains(&(key, bent)) {
                    bends.push((key, bent));
                }
            }
            point.bends.1 = bends.len() as u32;
        }
        for point in &mut points {
            point.bass = point.keys.map(doubled_bass);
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

/// The lowest of `keys` when there are three or more and the same note is among them higher up:
/// a bass under a chord that has its note too. 0 otherwise.
fn doubled_bass(keys: u128) -> u128 {
    if keys.count_ones() < 3 {
        return 0;
    }
    let low = keys.trailing_zeros();
    let above = (low + 12..128)
        .step_by(12)
        .any(|key| keys & (1u128 << key) != 0);
    if above { 1u128 << low } else { 0 }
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

/// How many octaves a pitch class has among the 128 keys: C to G have 11, G♯ to B 10.
const OCTAVES: u8 = 11;

/// The octaves the keys struck stand from those awaited, all together: the shift, up to `reach`
/// octaves either way, at which the most keys struck are those awaited moved by it, of
/// `classes`, each pitch class's octaves `(awaited, pressed)`. A tie goes to the smaller shift,
/// none first. A chord played an octave low is all an octave low, so a note it has twice (a bass
/// and the same note above) is taken as the one played with the others.
fn chord_shift(classes: &[(u16, u16); 12], reach: u8) -> i8 {
    let most = reach.min(OCTAVES - 1) as i8;
    let mut best = (0, 0u32);
    for step in 0..=most {
        for shift in [-step, step] {
            let moved = |awaited: u16| {
                if shift >= 0 {
                    awaited << shift
                } else {
                    awaited >> -shift
                }
            };
            let hits = classes
                .iter()
                .map(|&(awaited, pressed)| (moved(awaited) & pressed).count_ones())
                .sum::<u32>();
            if hits > best.1 {
                best = (shift, hits);
            }
        }
    }
    best.0
}

/// The most octaves apart two of the 128 keys can be, plus one.
const KEY_SPAN: i16 = 2 * OCTAVES as i16;

/// One hand's part in [`match_keys`]: the keys it awaits that no hand before it does, those of
/// them the song can go on without, and its chord's shift ([`chord_shift`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Slots {
    awaited: u128,
    later: u128,
    shift: i8,
}

/// Of the melodic keys awaited, each hand's (`hands`), those a key struck (`pressed`) stands for,
/// one bit per key: a key awaited passes with its own key, or any key its bend takes it to
/// (`bent`, by the key awaited), each up to `reach` octaves away; and each key struck stands for
/// one key awaited at most, whichever hand's, so a C in each hand needs two C's struck. As many
/// pass as can (a key awaited taking a struck one in another's stead hands the other on), each to
/// its own key moved by its hand's chord `shift` first, then the nearest to that, so with one key
/// struck it is the key played with the rest of the chord that turns struck on the screen; the
/// keys it bends to come after its own. The keys `later`, of those awaited, the song can go on
/// without, are matched after the others, so they never take a key another needs. Never
/// allocates; it goes no deeper than one call per key awaited.
fn match_keys(hands: &[Slots; HANDS], pressed: u128, reach: u8, bent: &dyn Fn(u8) -> u128) -> u128 {
    /// No key awaited holds the key struck.
    const FREE: u16 = u16::MAX;
    /// A key awaited, as the hand and the key: `hand << 7 | key`.
    type Slot = u16;
    /// What `place` keeps the same: the keys struck, the reach, each hand's shift, and the keys
    /// bent to.
    struct Reach<'a> {
        pressed: u128,
        reach: u8,
        shifts: [i8; HANDS],
        bent: &'a dyn Fn(u8) -> u128,
    }
    impl Reach<'_> {
        /// Whether `key` is within reach of `base` and on the keyboard, and struck.
        fn struck(&self, key: i16, base: u8) -> bool {
            (0..128).contains(&key)
                && (key - i16::from(base)).unsigned_abs() <= 12 * u16::from(self.reach)
                && self.pressed & (1u128 << key) != 0
        }
    }
    /// Finds a struck key for `slot`, moving the key awaited holding it elsewhere if it can.
    fn place(slot: Slot, at: &Reach, holder: &mut [Slot; 128], tried: &mut u128) -> bool {
        let key = (slot & 0x7F) as u8;
        let shift = at.shifts[usize::from(slot >> 7)];
        let bases = (at.bent)(key) & !(1u128 << key);
        // The key itself and then those it bends to: each its own moved by the shift first, then
        // an octave either side, and so on.
        for base in std::iter::once(key).chain(bits(bases)) {
            let target = i16::from(base) + 12 * i16::from(shift);
            for distance in (0..KEY_SPAN).map(|d| 12 * d) {
                let above = (distance > 0).then_some(target + distance);
                for struck in [Some(target - distance), above].into_iter().flatten() {
                    if !at.struck(struck, base) || *tried & (1u128 << struck) != 0 {
                        continue;
                    }
                    *tried |= 1u128 << struck;
                    let held = holder[struck as usize];
                    if held == FREE || place(held, at, holder, tried) {
                        holder[struck as usize] = slot;
                        return true;
                    }
                }
            }
        }
        false
    }
    let at = Reach {
        pressed,
        reach,
        shifts: hands.map(|hand| hand.shift),
        bent,
    };
    let slot = |hand: usize, key: u8| ((hand as Slot) << 7) | Slot::from(key);
    let mut holder = [FREE; 128];
    let mut matched = [0u128; HANDS];
    // Those needed, then those that may be left out: a match made is never undone by a later one.
    for later in [false, true] {
        let round = |hand: &Slots| {
            if later {
                hand.awaited & hand.later
            } else {
                hand.awaited & !hand.later
            }
        };
        // Each key struck on its own key, moved by the shift, first.
        for (at_hand, hand) in hands.iter().enumerate() {
            for key in bits(round(hand)) {
                let target = i16::from(key) + 12 * i16::from(hand.shift);
                if at.struck(target, key) && holder[target as usize] == FREE {
                    holder[target as usize] = slot(at_hand, key);
                    matched[at_hand] |= 1u128 << key;
                }
            }
        }
        for (at_hand, hand) in hands.iter().enumerate() {
            for key in bits(round(hand) & !matched[at_hand]) {
                let mut tried = 0;
                if place(slot(at_hand, key), &at, &mut holder, &mut tried) {
                    matched[at_hand] |= 1u128 << key;
                }
            }
        }
    }
    matched.iter().fold(0, |all, hand| all | hand)
}

/// Which keys of a note a point has in more than one octave the song may go on without
/// ([`crate::Command::WaitDoubles`]). Whatever the choice, a point whose keys are all one note
/// goes on with any one of them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Doubles {
    /// Every key is needed.
    #[default]
    All,
    /// The point's [bass](WaitPoint::bass) may be left out.
    NoBass,
    /// One key of each note is enough, in whichever octave.
    One,
}

/// The keys the song waits for, and those of them struck so far, one bit per key. Melodic keys
/// are transposed, as the sequencer sends them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Awaited {
    /// The melodic keys awaited, both hands'.
    pub keys: u128,
    /// Each hand's melodic keys awaited: the second empty while the song waits on one lane. A
    /// key both hands await is in both.
    pub hands: [u128; HANDS],
    /// The drum keys awaited.
    pub drums: u128,
    /// The melodic keys awaited that have been struck.
    pub struck_keys: u128,
    /// The drum keys awaited that have been struck.
    pub struck_drums: u128,
    /// Of each hand's melodic keys awaited, those the song may go on without, as the player lets
    /// it ([`Doubles`]): the hand's bass, or every key of a note it has in more than one octave,
    /// so long as one key of that note is struck.
    pub optional: [u128; HANDS],
    /// The keys that pass for a melodic key awaited and not struck yet besides its own: those its
    /// bend takes it to, not awaited themselves.
    pub also: u128,
    /// Every key a bend takes a melodic key awaited to, struck or not, not awaited themselves.
    pub bent: u128,
}

impl Awaited {
    /// Whether, for each hand, every key it awaits has been struck, but those
    /// [optional](Awaited::optional), and at least one key of every note it awaits, optional or
    /// not; and every drum.
    pub fn complete(&self) -> bool {
        self.hands
            .iter()
            .zip(&self.optional)
            .all(|(&keys, &optional)| {
                let needed = keys & !optional;
                self.struck_keys & needed == needed && notes(self.struck_keys & keys) == notes(keys)
            })
            && self.drums == self.struck_drums
    }

    /// The melodic keys the song may go on without: those every hand awaiting them may.
    pub fn optional_keys(&self) -> u128 {
        let needed = self
            .hands
            .iter()
            .zip(&self.optional)
            .fold(0, |all, (&keys, &optional)| all | (keys & !optional));
        self.keys & !needed
    }
}

/// The notes of `keys`, whatever the octave: one bit per pitch class, C lowest.
fn notes(keys: u128) -> u16 {
    bits(keys).fold(0, |notes, key| notes | (1 << (key % 12)))
}

/// Of `keys`, those of a note that is among them in more than one octave: D♯4 and D♯5 of
/// A♯3, D♯4, D♯5.
fn doubled(keys: u128) -> u128 {
    (0..12u8).fold(0, |all, note| {
        let of_note = bits(keys)
            .filter(|key| key % 12 == note)
            .fold(0u128, |of, key| of | (1u128 << key));
        if of_note.count_ones() >= 2 {
            all | of_note
        } else {
            all
        }
    })
}

/// Whether `keys` are one note in two or more octaves and nothing else, as a C3 under a C4: a
/// doubling the player hears as one note, so one key of it is enough.
fn one_note(keys: u128) -> bool {
    keys != 0 && doubled(keys) == keys && notes(keys).count_ones() == 1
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
    /// Which keys of a note doubled in a point may be left out.
    pub(crate) doubles: Doubles,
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
            doubles: Doubles::All,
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
    /// to. Each hand's doublings and bass are its own.
    pub(crate) fn awaited(&self, transpose: i8, octaves: u8) -> Option<Awaited> {
        let point = self.next_point()?;
        let optional = std::array::from_fn(|hand| {
            let keys = point.keys[hand];
            let optional = match self.doubles {
                Doubles::All => 0,
                Doubles::NoBass => point.bass[hand],
                Doubles::One => doubled(keys),
            } | if one_note(keys) { keys } else { 0 };
            transpose_keys(optional, transpose)
        });
        let bends = self.points.bends(&point);
        let shift = |key: u8| crate::sequencer::transposed(key, transpose);
        // The keys a key awaited, as sent, bends to, as sent.
        let bent = |key: u8| {
            bends
                .iter()
                .filter(|&&(awaited, _)| shift(awaited) == key)
                .fold(0u128, |all, &(_, to)| all | (1u128 << shift(to)))
        };
        let hands = point.keys.map(|keys| transpose_keys(keys, transpose));
        let mut awaited = Awaited {
            keys: hands.iter().fold(0, |all, keys| all | keys),
            hands,
            drums: point.drums,
            optional,
            ..Awaited::default()
        };
        awaited.struck_keys = self.struck_melodic(&awaited, octaves, &bent);
        awaited.struck_drums = self.struck_drums(awaited.drums);
        let bent_to = |keys: u128| bits(keys).fold(0, |all, key| all | bent(key)) & !awaited.keys;
        awaited.bent = bent_to(awaited.keys);
        awaited.also = bent_to(awaited.keys & !awaited.struck_keys & !awaited.optional_keys());
        Some(awaited)
    }

    /// Whether `key` has been struck since the base, a drum key if `drum`.
    fn moved(&self, key: u8, drum: bool) -> bool {
        self.presses.count(key, drum) != self.base[usize::from(drum)][usize::from(key)]
    }

    /// Those of the drum keys `drums` struck since the base. A drum key counts struck on any
    /// channel: a keyboard read on its hands' channels (a Yamaha arranger's 1 to 4) never sends
    /// the drum channel, and plays a kit there as keys, so a lane of drums would otherwise wait
    /// for ever.
    fn struck_drums(&self, drums: u128) -> u128 {
        bits(drums)
            .filter(|&key| self.moved(key, true) || self.moved(key, false))
            .fold(0, |struck, key| struck | (1u128 << key))
    }

    /// Those of `awaited`'s melodic keys struck since the base. A key counts struck in another
    /// octave, up to `octaves` away, each key struck standing for one key awaited only: a point
    /// with one note in two octaves beside another needs two keys of that note struck
    /// ([`match_keys`]), though one note alone in two octaves passes with one, and with
    /// [`Doubles::One`] every note does; a chord may still be played partly an octave off; which
    /// of a note's octaves a key stands for follows where the rest of the hand's chord was played
    /// ([`chord_shift`]), each hand's apart, so one hand may play an octave off and not the
    /// other, a key struck that the other hand awaits as it is left out of it. A key both hands
    /// await is one key. A key a bend takes a key awaited to (`bent`, by
    /// the key awaited) stands for it too.
    fn struck_melodic(&self, awaited: &Awaited, octaves: u8, bent: &dyn Fn(u8) -> u128) -> u128 {
        let pressed = (0..128u8)
            .filter(|&key| self.moved(key, false))
            .fold(0u128, |all, key| all | (1u128 << key));
        let optional = awaited.optional_keys();
        let mut before = 0u128;
        let hands: [Slots; HANDS] = std::array::from_fn(|hand| {
            let keys = awaited.hands[hand];
            // A key struck that the other hand awaits as it is says nothing of where this hand
            // plays.
            let others = (awaited.hands.iter().enumerate())
                .filter(|&(other, _)| other != hand)
                .fold(0, |all, (_, keys)| all | keys);
            let pressed = pressed & !(others & !keys);
            let mut classes = [(0u16, 0u16); 12];
            for (class, (wanted, pressed_octaves)) in (0..12u8).zip(&mut classes) {
                for octave in (0..OCTAVES).filter(|octave| class + 12 * octave < 128) {
                    let key = class + 12 * octave;
                    if keys & (1u128 << key) != 0 {
                        *wanted |= 1 << octave;
                    }
                    if pressed & (1u128 << key) != 0 {
                        *pressed_octaves |= 1 << octave;
                    }
                }
            }
            let own = keys & !before;
            before |= keys;
            Slots {
                awaited: own,
                later: own & optional,
                shift: chord_shift(&classes, octaves),
            }
        });
        match_keys(&hands, pressed, octaves, bent)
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
    /// waited. Once some are struck and no more for `chord_us` ([`CHORD_RESET_US`] at first),
    /// keys count afresh, so those struck must be struck again.
    pub(crate) fn wait_more(
        &mut self,
        elapsed_us: u64,
        (transpose, octaves): (i8, u8),
        chord_us: u64,
    ) {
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
        if self.idle_us >= chord_us {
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

    /// [`match_keys`] for the C's of some octaves: `(awaited, later)`, `pressed`, one bit per
    /// octave, and the octaves matched, bending no key.
    fn match_octaves((awaited, later): (u16, u16), pressed: u16, reach: u8, shift: i8) -> u16 {
        let cs = |octaves: u16| {
            (0..11).fold(0u128, |all, o| {
                if octaves & (1 << o) != 0 {
                    all | (1u128 << (12 * o))
                } else {
                    all
                }
            })
        };
        let hands = [
            Slots {
                awaited: cs(awaited),
                later: cs(later),
                shift,
            },
            Slots::default(),
        ];
        let matched = match_keys(&hands, cs(pressed), reach, &|_| 0);
        (0..11).fold(0, |all, o| {
            if matched & (1u128 << (12 * o)) != 0 {
                all | (1 << o)
            } else {
                all
            }
        })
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
                    keys: [keys(&[60, 64]), 0],
                    drums: keys(&[36]),
                    bass: [0; HANDS],
                    bends: (0, 0),
                },
                WaitPoint {
                    time_us: 40_000,
                    keys: [keys(&[67]), 0],
                    drums: keys(&[60]),
                    bass: [0; HANDS],
                    bends: (0, 0),
                },
                WaitPoint {
                    time_us: 1_000_000,
                    keys: [keys(&[64]), 0],
                    drums: 0,
                    bass: [0; HANDS],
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
    fn one_note_alone_in_several_octaves_passes_with_one_key_of_it() {
        assert!(one_note(keys(&[48, 60])));
        assert!(
            one_note(keys(&[36, 60, 72])),
            "two octaves apart and three keys"
        );
        assert!(!one_note(keys(&[60])), "a single key is no doubling");
        assert!(!one_note(keys(&[48, 60, 64])), "another note beside it");
        assert!(!one_note(keys(&[48, 61])), "not an octave");
        assert!(!one_note(0));
        // C3 and C4: either C passes, and it is the key struck that lights.
        for (struck, octaves) in [(48, 0), (60, 0), (72, 1)] {
            let presses = Arc::new(Presses::default());
            let points = Arc::new(WaitPoints::new([(0, 48, false), (0, 60, false)]));
            let gate = Gate::new(points, Arc::clone(&presses), 0);
            assert!(!gate.complete(0, octaves), "nothing struck yet");
            presses.press(struck, false);
            assert!(gate.complete(0, octaves), "{struck} passes");
            let lit = gate.awaited(0, octaves).unwrap().struck_keys;
            assert_eq!(lit.count_ones(), 1);
        }
        // Out of reach, or another note, does not.
        let presses = Arc::new(Presses::default());
        let points = Arc::new(WaitPoints::new([(0, 48, false), (0, 60, false)]));
        let gate = Gate::new(points, Arc::clone(&presses), 0);
        presses.press(84, false);
        presses.press(62, false);
        assert!(!gate.complete(0, 1));
        // A drum awaited with it is still needed.
        let presses = Arc::new(Presses::default());
        let points = Arc::new(WaitPoints::new([
            (0, 48, false),
            (0, 60, false),
            (0, 36, true),
        ]));
        let gate = Gate::new(points, Arc::clone(&presses), 0);
        presses.press(60, false);
        assert!(!gate.complete(0, 1), "the drum still awaited");
        presses.press(36, true);
        assert!(gate.complete(0, 1));
        // Transposed, the same.
        let presses = Arc::new(Presses::default());
        let points = Arc::new(WaitPoints::new([(0, 48, false), (0, 60, false)]));
        let gate = Gate::new(points, Arc::clone(&presses), 0);
        presses.press(62, false);
        assert!(gate.complete(2, 0));
    }

    #[test]
    fn a_chord_played_an_octave_off_lights_the_notes_played_with_it_not_the_bass() {
        // A♯2 in the bass under F3, A♯3 and D4.
        let chord = [46, 53, 58, 62];
        let point = || {
            let presses = Arc::new(Presses::default());
            let points = Arc::new(WaitPoints::new(chord.map(|key| (0, key, false))));
            (Gate::new(points, Arc::clone(&presses), 0), presses)
        };
        // The three upper notes an octave low: the A♯ struck is the one played with F and D.
        let (gate, presses) = point();
        for key in [41, 46, 50] {
            presses.press(key, false);
        }
        let struck = gate.awaited(0, 1).unwrap().struck_keys;
        assert_eq!(struck, keys(&[53, 58, 62]), "the bass still awaited");
        // As written, the same.
        let (gate, presses) = point();
        for key in [53, 58, 62] {
            presses.press(key, false);
        }
        assert_eq!(gate.awaited(0, 1).unwrap().struck_keys, keys(&[53, 58, 62]));
        // The bass alone is the bass.
        let (gate, presses) = point();
        presses.press(46, false);
        assert_eq!(gate.awaited(0, 1).unwrap().struck_keys, keys(&[46]));
        // An octave low, with the bass an octave low too: all four.
        let (gate, presses) = point();
        for key in [34, 41, 46, 50] {
            presses.press(key, false);
        }
        assert!(gate.complete(0, 1));
        assert!(!gate.complete(0, 0), "not the keys themselves");
    }

    #[test]
    fn a_bass_doubled_above_may_be_left_out_when_the_player_lets_it() {
        assert_eq!(
            doubled_bass(keys(&[46, 53, 58, 62])),
            keys(&[46]),
            "A♯2 under A♯3"
        );
        assert_eq!(
            doubled_bass(keys(&[34, 53, 70])),
            keys(&[34]),
            "two octaves up"
        );
        assert_eq!(doubled_bass(keys(&[48, 52, 55])), 0, "C E G: no C above");
        assert_eq!(doubled_bass(keys(&[46, 58])), 0, "an octave alone");
        let chord = [46, 53, 58, 62];
        let points = Arc::new(WaitPoints::new(chord.map(|key| (0, key, false))));
        assert_eq!(points.points()[0].bass, [keys(&[46]), 0]);
        let presses = Arc::new(Presses::default());
        let mut gate = Gate::new(points, Arc::clone(&presses), 0);
        for key in [53, 58, 62] {
            presses.press(key, false);
        }
        assert!(!gate.complete(0, 1), "the bass needed at first");
        gate.doubles = Doubles::NoBass;
        let awaited = gate.awaited(0, 1).unwrap();
        assert_eq!(awaited.optional, [keys(&[46]), 0]);
        assert!(gate.complete(0, 1), "the rest is enough");
        assert!(
            gate.awaited(-2, 1).unwrap().optional == [keys(&[44]), 0],
            "transposed too"
        );
        // The upper notes an octave low: the A♯ struck still counts for the upper one, not the
        // bass, so the chord is whole.
        let presses = Arc::new(Presses::default());
        let points = Arc::new(WaitPoints::new(chord.map(|key| (0, key, false))));
        let mut gate = Gate::new(points, Arc::clone(&presses), 0);
        gate.doubles = Doubles::NoBass;
        for key in [41, 46, 50] {
            presses.press(key, false);
        }
        assert!(gate.complete(0, 1));
        // The bass alone is not enough.
        let presses = Arc::new(Presses::default());
        let points = Arc::new(WaitPoints::new(chord.map(|key| (0, key, false))));
        let mut gate = Gate::new(points, Arc::clone(&presses), 0);
        gate.doubles = Doubles::NoBass;
        presses.press(46, false);
        assert!(!gate.complete(0, 1));
    }

    #[test]
    fn with_one_key_of_each_note_a_note_doubled_needs_one_key_whatever_the_octave() {
        assert_eq!(
            doubled(keys(&[58, 63, 67, 75, 79])),
            keys(&[63, 67, 75, 79]),
            "D♯ and G twice, A♯ once"
        );
        assert_eq!(doubled(keys(&[48, 52, 55])), 0);
        assert_eq!(notes(keys(&[48, 60, 64])), 0b1_0001);
        // A♯3, D♯4, G4, D♯5, G5.
        let chord = [58, 63, 67, 75, 79];
        let gate = |doubles: Doubles, struck: &[u8], octaves: u8| {
            let presses = Arc::new(Presses::default());
            let points = Arc::new(WaitPoints::new(chord.map(|key| (0, key, false))));
            let mut gate = Gate::new(points, Arc::clone(&presses), 0);
            gate.doubles = doubles;
            for &key in struck {
                presses.press(key, false);
            }
            gate.complete(0, octaves)
        };
        assert!(gate(Doubles::One, &[58, 63, 67], 0), "the lower hand's");
        assert!(gate(Doubles::One, &[58, 75, 79], 0), "the upper hand's");
        assert!(gate(Doubles::One, &[58, 63, 79], 0), "one of each, mixed");
        assert!(!gate(Doubles::One, &[63, 67, 75, 79], 0), "A♯ is only once");
        assert!(!gate(Doubles::One, &[58, 63], 0), "no G");
        assert!(
            gate(Doubles::One, &[70, 63, 67], 1),
            "within the octaves' reach"
        );
        assert!(!gate(Doubles::All, &[58, 63, 67], 1), "every key, at first");
        assert!(
            !gate(Doubles::NoBass, &[58, 63, 67], 1),
            "A♯3 is no doubled bass"
        );
        assert!(gate(Doubles::All, &chord, 0));
    }

    /// A gate on one point of `left` and `right`'s keys, each the hand's, and its key presses.
    fn two_hands(left: &[u8], right: &[u8]) -> (Gate, Arc<Presses>) {
        let note = |key: u8, hand: u8| WaitNote {
            hand,
            ..(0, key, false).into()
        };
        let notes =
            (left.iter().map(|&key| note(key, 0))).chain(right.iter().map(|&key| note(key, 1)));
        let presses = Arc::new(Presses::default());
        let points = Arc::new(WaitPoints::new(notes));
        (Gate::new(points, Arc::clone(&presses), 0), presses)
    }

    #[test]
    fn each_hand_s_keys_are_kept_apart_in_a_point() {
        let (gate, _) = two_hands(&[48, 52], &[60, 64, 72]);
        let point = gate.next_point().unwrap();
        assert_eq!(point.keys, [keys(&[48, 52]), keys(&[60, 64, 72])]);
        assert_eq!(point.bass, [0, keys(&[60])], "each hand's own bass");
        let (gate, _) = two_hands(&[48, 64], &[60, 67]);
        assert_eq!(gate.next_point().unwrap().bass, [0, 0], "two keys a hand");
        let (gate, _) = two_hands(&[], &[60, 64, 72]);
        let awaited = gate.awaited(0, 1).unwrap();
        assert_eq!(awaited.keys, keys(&[60, 64, 72]));
        assert_eq!(awaited.hands, [0, keys(&[60, 64, 72])]);
    }

    #[test]
    fn a_note_in_each_hand_needs_a_key_struck_for_each() {
        // C3 in the left hand, C4 in the right: one C is not both, whatever the doubles.
        for doubles in [Doubles::All, Doubles::NoBass, Doubles::One] {
            let (mut gate, presses) = two_hands(&[48], &[60]);
            gate.doubles = doubles;
            presses.press(60, false);
            assert!(!gate.complete(0, 1), "{doubles:?}: C4 alone");
            assert_eq!(gate.awaited(0, 1).unwrap().struck_keys, keys(&[60]));
            presses.press(48, false);
            assert!(gate.complete(0, 1), "{doubles:?}: both");
        }
        // One hand alone, the same two C's are one note: either passes.
        let (gate, presses) = two_hands(&[48, 60], &[]);
        presses.press(60, false);
        assert!(gate.complete(0, 1));
    }

    #[test]
    fn a_key_both_hands_await_is_struck_once_for_both() {
        let (gate, presses) = two_hands(&[60, 52], &[60, 67]);
        presses.press(60, false);
        presses.press(52, false);
        assert!(!gate.complete(0, 0), "G4 still awaited");
        presses.press(67, false);
        assert!(gate.complete(0, 0));
        assert_eq!(gate.awaited(0, 0).unwrap().struck_keys, keys(&[52, 60, 67]));
    }

    #[test]
    fn a_bass_may_be_left_out_only_under_its_own_hand_s_chord() {
        // A♯2 in the left hand alone, F3 A♯3 D4 in the right: no bass to leave out.
        let (mut gate, presses) = two_hands(&[46], &[53, 58, 62]);
        gate.doubles = Doubles::NoBass;
        for key in [53, 58, 62] {
            presses.press(key, false);
        }
        assert_eq!(gate.awaited(0, 1).unwrap().optional, [0, 0]);
        assert!(!gate.complete(0, 1), "the left hand's A♯ is its own note");
        // The same four keys in one hand: A♯2 is a bass doubled above.
        let (mut gate, presses) = two_hands(&[46, 53, 58, 62], &[]);
        gate.doubles = Doubles::NoBass;
        for key in [53, 58, 62] {
            presses.press(key, false);
        }
        assert!(gate.complete(0, 1));
        // A key one hand may leave out but the other needs is needed.
        let (mut gate, presses) = two_hands(&[46, 53, 58], &[46]);
        gate.doubles = Doubles::NoBass;
        for key in [53, 58] {
            presses.press(key, false);
        }
        let awaited = gate.awaited(0, 1).unwrap();
        assert_eq!(awaited.optional, [keys(&[46]), 0]);
        assert_eq!(awaited.optional_keys(), 0);
        assert!(!gate.complete(0, 1), "the right hand needs A♯2");
    }

    #[test]
    fn each_hand_may_play_an_octave_off_on_its_own() {
        // C E G low and high; the right hand plays its chord an octave low, on the left's keys'
        // octave above.
        let (gate, presses) = two_hands(&[48, 52, 55], &[72, 76, 79]);
        for key in [48, 52, 55, 60, 64, 67] {
            presses.press(key, false);
        }
        assert!(gate.complete(0, 1));
        assert!(!gate.complete(0, 0), "not the keys themselves");
        // The right hand alone, an octave low: the left hand's keys still awaited.
        let (gate, presses) = two_hands(&[48, 52, 55], &[72, 76, 79]);
        for key in [60, 64, 67] {
            presses.press(key, false);
        }
        assert!(!gate.complete(0, 1));
    }

    #[test]
    fn a_key_wanted_by_a_needed_note_is_never_given_to_one_that_may_be_left_out() {
        let octaves = |list: &[u8]| list.iter().fold(0u16, |all, o| all | (1 << o));
        // 3 may be left out, 4 is needed; the one key struck is 3, within reach of both.
        assert_eq!(
            match_octaves((octaves(&[3, 4]), octaves(&[3])), octaves(&[3]), 1, 0),
            octaves(&[4])
        );
    }

    #[test]
    fn the_chord_s_shift_is_where_most_keys_struck_fall() {
        let one = |awaited: u16, pressed: u16| {
            let mut classes = [(0, 0); 12];
            classes[0] = (awaited, pressed);
            classes
        };
        assert_eq!(chord_shift(&one(0b1000, 0b0100), 1), -1);
        assert_eq!(chord_shift(&one(0b1000, 0b1_0000), 1), 1);
        assert_eq!(chord_shift(&one(0b1000, 0b1_0000), 0), 0, "out of reach");
        assert_eq!(chord_shift(&one(0b1100, 0b1000), 1), 0, "a tie keeps none");
        assert_eq!(chord_shift(&one(0b1000, 0), 1), 0, "nothing struck");
    }

    #[test]
    fn each_key_struck_stands_for_one_octave_awaited() {
        let octaves = |list: &[u8]| list.iter().fold(0u16, |all, o| all | (1 << o));
        // Both matched by moving 4 up to 5 so 3 can take 4.
        assert_eq!(
            match_octaves((octaves(&[3, 4]), 0), octaves(&[4, 5]), 1, 0),
            octaves(&[3, 4])
        );
        // One key struck: its own octave is the one matched.
        assert_eq!(
            match_octaves((octaves(&[3, 4]), 0), octaves(&[4]), 1, 0),
            octaves(&[4])
        );
        assert_eq!(
            match_octaves((octaves(&[3, 4]), 0), octaves(&[3]), 1, 0),
            octaves(&[3])
        );
        assert_eq!(
            match_octaves((octaves(&[3, 4]), 0), octaves(&[4, 5]), 0, 0),
            octaves(&[4])
        );
        assert_eq!(match_octaves((octaves(&[3, 4]), 0), octaves(&[6]), 1, 0), 0);
        assert_eq!(
            match_octaves((octaves(&[3, 4]), 0), octaves(&[0, 10]), ANY_OCTAVE, 0),
            octaves(&[3, 4])
        );
        // Three awaited, three struck, all a step off: a chain of hand-ons.
        assert_eq!(
            match_octaves((octaves(&[2, 3, 4]), 0), octaves(&[3, 4, 5]), 1, 0),
            octaves(&[2, 3, 4])
        );
    }

    #[test]
    fn a_bent_key_passes_with_its_own_key_or_the_key_it_bends_to() {
        // B3 bent up to C4.
        let bent = |key: u8| if key == 59 { keys(&[60]) } else { 0 };
        let matched = |awaited: &[u8], pressed: &[u8], reach: u8| {
            match_keys(
                &[
                    Slots {
                        awaited: keys(awaited),
                        ..Slots::default()
                    },
                    Slots::default(),
                ],
                keys(pressed),
                reach,
                &bent,
            )
        };
        assert_eq!(matched(&[59], &[59], 0), keys(&[59]));
        assert_eq!(matched(&[59], &[60], 0), keys(&[59]));
        assert_eq!(matched(&[59], &[61], 0), 0);
        // The octaves reach the key bent to as they do its own.
        assert_eq!(matched(&[59], &[72], 0), 0);
        assert_eq!(matched(&[59], &[72], 1), keys(&[59]));
        // With a C4 awaited too, one C struck is one key: it goes to the C, and the B still waits.
        assert_eq!(matched(&[59, 60], &[60], 0), keys(&[60]));
        // A B and a C pass both, or two C's an octave apart.
        assert_eq!(matched(&[59, 60], &[59, 60], 0), keys(&[59, 60]));
        assert_eq!(matched(&[59, 60], &[60, 72], 1), keys(&[59, 60]));
    }

    #[test]
    fn a_bent_note_waits_for_either_key_and_shows_the_other_as_passing_too() {
        let presses = Arc::new(Presses::default());
        let note = WaitNote {
            time_us: 0,
            key: 59,
            drum: false,
            bent: keys(&[60, 61]),
            hand: 0,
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
        assert_eq!(awaited.bent, keys(&[60, 61]), "still the keys it bends to");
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
            hand: 0,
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
