//! How a note's pitch bends while it sounds: its channel's pitch bend, read through the channel's
//! bend range, as a short curve the display can draw.
//!
//! A file bends a note with a stream of pitch-bend messages on its channel: a saxophone's scoop
//! up to a note, a guitar's bend a tone up and back, a singer's slide. The sound already follows
//! them; this is what the screen shows. Only a bend of [`Bend::SHOWN_CENTS`] or more makes a
//! curve: the small wobble a file adds for expression would mark nearly every note of a part.

use crate::{Event, Note};

/// One point of a [`Bend`]: how far the note sounds from its key at a moment of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BendPoint {
    /// Microseconds after the note's start.
    pub at_us: u32,
    /// Hundredths of a semitone from the note's key, up when positive.
    pub cents: i16,
}

/// A stretch of a bent note that sounds nearer another key than the one struck
/// ([`Bend::keys`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BentKey {
    /// The key it sounds nearest.
    pub key: u8,
    /// Its start, in microseconds after the note's.
    pub from_us: u32,
    /// Its end, in microseconds after the note's start.
    pub to_us: u32,
}

/// A note's pitch bend while it sounds, as up to [`Bend::POINTS`] points joined by straight lines:
/// none for a note played as written. Before its first point the note sounds as the first says,
/// and after its last as the last does; a curve starts and ends where the pitch leaves its key and
/// comes back, so the stretches played as written are not part of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Bend {
    points: [BendPoint; Bend::POINTS],
    len: u8,
}

impl Bend {
    /// A note that does not bend.
    pub const NONE: Self = Self {
        points: [BendPoint { at_us: 0, cents: 0 }; Self::POINTS],
        len: 0,
    };

    /// The most points a curve keeps: enough for a bend up and back, or a scoop and a fall.
    pub const POINTS: usize = 4;

    /// The least a note must bend, in cents, to have a curve: half a semitone, so the pitch is
    /// nearer another key than its own at some moment.
    pub const SHOWN_CENTS: i16 = 50;

    /// How far from its key, in cents, the pitch is taken to have left it: a curve starts at the
    /// last moment before the pitch goes past this and ends at the first after it comes back.
    const LEAVES_CENTS: i32 = 10;

    /// How far from the bend as played, in cents, a curve may pass between its points.
    const TOLERANCE_CENTS: i32 = 15;

    /// A curve through `points`, in time order: the first [`Bend::POINTS`] of them.
    pub fn new(points: &[BendPoint]) -> Self {
        let mut bend = Self::NONE;
        let len = points.len().min(Self::POINTS);
        bend.points[..len].copy_from_slice(&points[..len]);
        bend.len = len as u8;
        bend
    }

    /// The curve's points, in time order; empty for a note that does not bend.
    pub fn points(&self) -> &[BendPoint] {
        &self.points[..usize::from(self.len)]
    }

    /// Whether the note sounds as written.
    pub fn is_none(&self) -> bool {
        self.len == 0
    }

    /// How far from its key, in cents, the note sounds `at_us` after its start.
    pub fn cents_at(&self, at_us: u64) -> i16 {
        let points = self.points();
        let (Some(first), Some(last)) = (points.first(), points.last()) else {
            return 0;
        };
        if at_us <= u64::from(first.at_us) {
            return first.cents;
        }
        for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if at_us < u64::from(b.at_us) {
                let span = (b.at_us - a.at_us).max(1) as f32;
                let t = (at_us - u64::from(a.at_us)) as f32 / span;
                return (f32::from(a.cents) + t * f32::from(b.cents - a.cents)).round() as i16;
            }
        }
        last.cents
    }

    /// The stretches of a note struck on `key` its bend takes nearer another key than its own, in
    /// time order: where the pitch passes halfway between two keys, one stretch ends and the next
    /// begins. A bend to a key and back is one stretch on that key; a glide over several keys is a
    /// stretch on each. The stretches on the key struck are left out, and so is a moment.
    pub fn keys(&self, key: u8) -> Vec<BentKey> {
        let points = self.points();
        let pitch = |p: BendPoint| f32::from(key) + f32::from(p.cents) / 100.0;
        let nearest = |pitch: f32| pitch.round().clamp(0.0, 127.0) as u8;
        let mut out: Vec<BentKey> = Vec::new();
        let Some(&first) = points.first() else {
            return out;
        };
        let mut on = BentKey {
            key: nearest(pitch(first)),
            from_us: first.at_us,
            to_us: first.at_us,
        };
        for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (pa, pb) = (pitch(a), pitch(b));
            let (ka, kb) = (nearest(pa), nearest(pb));
            // Each halfway point it passes, in the order it passes them.
            let halfways: Vec<f32> = if kb > ka {
                (ka..kb).map(|k| f32::from(k) + 0.5).collect()
            } else {
                (kb..ka).rev().map(|k| f32::from(k) + 0.5).collect()
            };
            for halfway in halfways {
                let along = (halfway - pa) / (pb - pa);
                let at = a.at_us + ((b.at_us - a.at_us) as f32 * along).round() as u32;
                out.push(BentKey { to_us: at, ..on });
                on = BentKey {
                    key: nearest(halfway + (pb - pa).signum() * 0.5),
                    from_us: at,
                    to_us: at,
                };
            }
        }
        if let Some(last) = points.last() {
            out.push(BentKey {
                to_us: last.at_us,
                ..on
            });
        }
        out.retain(|k| k.key != key && k.to_us > k.from_us);
        out
    }

    /// The farthest the note bends from its key, in cents, either way.
    pub fn widest_cents(&self) -> i16 {
        self.points()
            .iter()
            .map(|p| p.cents)
            .max_by_key(|c| c.unsigned_abs())
            .unwrap_or(0)
    }

    /// The curve of a note bent `(at, cents)`: the bend in force at its start (at 0), then each
    /// change while it sounds, held until the next, ending at the note's end. `None` when it
    /// never bends [`Bend::SHOWN_CENTS`].
    fn of(steps: &[(u32, i32)]) -> Option<Self> {
        if steps
            .iter()
            .all(|&(_, c)| c.abs() < i32::from(Self::SHOWN_CENTS))
        {
            return None;
        }
        // A message holds its bend until the next: each change is a step, so a bend held still
        // and then moved is not drawn as a slow glide between the two. A change of less than the
        // tolerance from the step before is the same step drifting, not a new one; a return to
        // the key always is one.
        let mut held: Vec<(u32, i32)> = Vec::with_capacity(steps.len() * 2);
        let mut level: Option<i32> = None;
        for &(at, cents) in steps {
            match level {
                None => held.push((at, cents)),
                Some(was)
                    if (cents - was).abs() >= Self::TOLERANCE_CENTS || (cents == 0 && was != 0) =>
                {
                    held.push((at, was));
                    held.push((at, cents));
                }
                Some(_) => continue,
            }
            level = Some(cents);
        }
        if let (Some(&(end, _)), Some(level)) = (steps.last(), level)
            && held.last().is_some_and(|&(at, _)| at != end)
        {
            held.push((end, level));
        }
        // Only where the pitch has left the key, from the moment before it goes to the moment
        // after it is back.
        let leaves = |&(_, c): &(u32, i32)| c.abs() >= Self::LEAVES_CENTS;
        let first = held.iter().position(leaves)?;
        let last = held.iter().rposition(leaves)?;
        let held = &held[first.saturating_sub(1)..(last + 2).min(held.len())];
        let kept = simplify(held, Self::POINTS, Self::TOLERANCE_CENTS);
        let mut bend = Self::NONE;
        for (slot, &i) in bend.points.iter_mut().zip(&kept) {
            let (at_us, cents) = held[i];
            *slot = BendPoint {
                at_us,
                cents: cents.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16,
            };
        }
        bend.len = kept.len().min(Self::POINTS) as u8;
        Some(bend)
    }
}

/// Which of `points` to keep, by index, at most `most` of them: the first and the last, then
/// again and again the one farthest from the line between the kept points either side of it, until
/// none is more than `tolerance` cents off it.
fn simplify(points: &[(u32, i32)], most: usize, tolerance: i32) -> Vec<usize> {
    let mut kept = vec![0, points.len().saturating_sub(1)];
    kept.dedup();
    while kept.len() < most {
        let mut worst: Option<(i32, usize, usize)> = None;
        for (slot, pair) in kept.windows(2).enumerate() {
            let (a, b) = (points[pair[0]], points[pair[1]]);
            for (i, &p) in points.iter().enumerate().take(pair[1]).skip(pair[0] + 1) {
                let off = (p.1 - line_at(a, b, p.0)).abs();
                if worst.is_none_or(|(w, _, _)| off > w) {
                    worst = Some((off, slot + 1, i));
                }
            }
        }
        match worst {
            Some((off, slot, i)) if off > tolerance => kept.insert(slot, i),
            _ => break,
        }
    }
    kept
}

/// The cents on the line from `a` to `b` at `at`; `a`'s where the two are at one moment.
fn line_at(a: (u32, i32), b: (u32, i32), at: u32) -> i32 {
    if b.0 <= a.0 {
        return a.1;
    }
    let t = f64::from(at - a.0) / f64::from(b.0 - a.0);
    (f64::from(a.1) + t * f64::from(b.1 - a.1)).round() as i32
}

/// The bend range General MIDI starts a channel with: two semitones either way.
const DEFAULT_RANGE_CENTS: i32 = 200;

/// The middle of the pitch-bend wheel: no bend.
const CENTER: i32 = 8192;

/// Each channel's bend over the song, as `(time, cents)` at each change: its pitch-bend messages
/// read through its bend range (registered parameter 0, set by data entry), and Reset All
/// Controllers putting it back to center.
fn bends_by_channel(events: &[Event]) -> [Vec<(u64, i32)>; 16] {
    let mut out: [Vec<(u64, i32)>; 16] = Default::default();
    let mut wheel = [CENTER; 16];
    let mut range = [DEFAULT_RANGE_CENTS; 16];
    // The registered parameter each channel's data entry sets, MSB and LSB; 127 for none.
    let mut rpn = [(127u8, 127u8); 16];
    for e in events {
        let c = usize::from(e.channel & 0x0F);
        match (e.command, e.data1) {
            (0xE0, _) => wheel[c] = i32::from(e.data1 & 0x7F) | (i32::from(e.data2 & 0x7F) << 7),
            (0xB0, 101) => {
                rpn[c].0 = e.data2;
                continue;
            }
            (0xB0, 100) => {
                rpn[c].1 = e.data2;
                continue;
            }
            (0xB0, 6) if rpn[c] == (0, 0) => {
                range[c] = i32::from(e.data2) * 100 + range[c] % 100;
            }
            (0xB0, 38) if rpn[c] == (0, 0) => {
                range[c] = range[c] / 100 * 100 + i32::from(e.data2.min(99));
            }
            (0xB0, 121) => {
                wheel[c] = CENTER;
                rpn[c] = (127, 127);
            }
            _ => continue,
        }
        let cents = (wheel[c] - CENTER) * range[c] / CENTER;
        if out[c].last().is_none_or(|&(_, last)| last != cents) {
            out[c].push((e.time_us, cents));
        }
    }
    out
}

/// Sets each pitched note's [`Note::bend`] from `events`, the song's in time order.
pub(crate) fn bend_notes(events: &[Event], notes: &mut [Note]) {
    let bends = bends_by_channel(events);
    let mut steps: Vec<(u32, i32)> = Vec::new();
    for note in notes.iter_mut() {
        note.bend = Bend::NONE;
        let channel = &bends[usize::from(note.channel & 0x0F)];
        if note.drums || channel.is_empty() {
            continue;
        }
        // A bend at the note's own moment is in force for it: the events sort bends before the
        // note-ons of their tick.
        let from = channel.partition_point(|&(t, _)| t <= note.start_us);
        let at_start = from.checked_sub(1).map_or(0, |i| channel[i].1);
        steps.clear();
        steps.push((0, at_start));
        let offset = |t: u64| u32::try_from(t - note.start_us).unwrap_or(u32::MAX);
        for &(t, cents) in channel[from..]
            .iter()
            .take_while(|&&(t, _)| t < note.end_us)
        {
            steps.push((offset(t), cents));
        }
        let last = steps.last().map_or(0, |&(_, c)| c);
        steps.push((offset(note.end_us), last));
        if let Some(bend) = Bend::of(&steps) {
            note.bend = bend;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bend(time_us: u64, channel: u8, value: i32) -> Event {
        let v = (value + CENTER).clamp(0, 16383);
        Event {
            time_us,
            channel,
            command: 0xE0,
            data1: (v & 0x7F) as u8,
            data2: (v >> 7) as u8,
            track: 0,
        }
    }

    fn cc(time_us: u64, channel: u8, number: u8, value: u8) -> Event {
        Event {
            time_us,
            channel,
            command: 0xB0,
            data1: number,
            data2: value,
            track: 0,
        }
    }

    fn note(start_us: u64, end_us: u64, channel: u8) -> Note {
        Note {
            start_us,
            end_us,
            key: 71,
            velocity: 100,
            channel,
            track: 0,
            drums: false,
            bend: Bend::NONE,
        }
    }

    fn points(bend: Bend) -> Vec<(u32, i16)> {
        bend.points().iter().map(|p| (p.at_us, p.cents)).collect()
    }

    #[test]
    fn a_note_bent_a_semitone_up_after_it_starts_ends_on_the_key_above() {
        // The shape of a saxophone's B bent to C: struck, then a semitone up 80 ms in, a few cents
        // sharper later, back to center only after it ends.
        let events = [
            bend(0, 8, 0),
            bend(80_000, 8, 4096),
            bend(110_000, 8, 4160),
            bend(360_000, 8, 4224),
            bend(400_000, 8, 0),
        ];
        let mut notes = [note(0, 414_000, 8)];
        bend_notes(&events, &mut notes);
        let b = notes[0].bend;
        // The few cents sharper are within the tolerance of the semitone.
        assert_eq!(
            points(b),
            [(80_000, 0), (80_000, 100), (400_000, 100), (400_000, 0)]
        );
        assert_eq!(b.cents_at(0), 0, "played as written until the bend");
        assert_eq!(b.cents_at(200_000), 100);
        assert_eq!(b.widest_cents(), 100);
    }

    fn curve(points: &[(u32, i16)]) -> Bend {
        let points: Vec<BendPoint> = points
            .iter()
            .map(|&(at_ms, cents)| BendPoint {
                at_us: at_ms * 1000,
                cents,
            })
            .collect();
        Bend::new(&points)
    }

    fn keys(bend: Bend, key: u8) -> Vec<(u8, u32, u32)> {
        bend.keys(key)
            .iter()
            .map(|k| (k.key, k.from_us / 1000, k.to_us / 1000))
            .collect()
    }

    #[test]
    fn a_semitone_up_at_once_rests_on_the_key_above() {
        let b = curve(&[(80, 0), (80, 100), (400, 100), (400, 0)]);
        assert_eq!(keys(b, 71), [(72, 80, 400)]);
    }

    #[test]
    fn a_glide_a_tone_up_and_back_passes_the_key_between_both_ways() {
        let b = curve(&[(0, 0), (200, 200), (600, 200), (800, 0)]);
        assert_eq!(keys(b, 60), [(61, 50, 150), (62, 150, 650), (61, 650, 750)]);
    }

    #[test]
    fn a_scoop_from_below_starts_on_the_key_under() {
        let b = curve(&[(0, -100), (100, 0)]);
        assert_eq!(keys(b, 64), [(63, 0, 50)]);
    }

    #[test]
    fn a_small_wobble_is_not_a_bend() {
        let events = [bend(0, 0, 128), bend(50_000, 0, 384), bend(90_000, 0, -256)];
        let mut notes = [note(0, 100_000, 0)];
        bend_notes(&events, &mut notes);
        assert!(notes[0].bend.is_none());
    }

    #[test]
    fn a_bend_on_another_channel_or_before_the_note_ended_does_not_count() {
        let events = [bend(0, 1, 8191), bend(10_000, 1, 0), bend(200_000, 0, 8191)];
        let mut notes = [note(20_000, 100_000, 1), note(0, 100_000, 0)];
        bend_notes(&events, &mut notes);
        assert!(notes[0].bend.is_none(), "back to center before the note");
        assert!(notes[1].bend.is_none(), "bent only after the note ended");
    }

    #[test]
    fn a_bend_held_from_before_the_note_shifts_all_of_it() {
        let events = [bend(0, 0, 8191)];
        let mut notes = [note(500_000, 700_000, 0)];
        bend_notes(&events, &mut notes);
        assert_eq!(points(notes[0].bend), [(0, 199), (200_000, 199)]);
    }

    #[test]
    fn the_bend_range_set_by_data_entry_scales_the_bend() {
        // Registered parameter 0 (bend range) set to 12 semitones: half the wheel is 6.
        let events = [
            cc(0, 0, 101, 0),
            cc(0, 0, 100, 0),
            cc(0, 0, 6, 12),
            cc(0, 0, 38, 0),
            bend(50_000, 0, 4096),
        ];
        let mut notes = [note(0, 100_000, 0)];
        bend_notes(&events, &mut notes);
        assert_eq!(notes[0].bend.widest_cents(), 600);
    }

    #[test]
    fn data_entry_for_another_parameter_leaves_the_range() {
        // Fine tuning (parameter 1) is not the bend range.
        let events = [
            cc(0, 0, 101, 0),
            cc(0, 0, 100, 1),
            cc(0, 0, 6, 12),
            bend(50_000, 0, 4096),
        ];
        let mut notes = [note(0, 100_000, 0)];
        bend_notes(&events, &mut notes);
        assert_eq!(notes[0].bend.widest_cents(), 100);
    }

    #[test]
    fn reset_all_controllers_puts_the_bend_back() {
        let events = [bend(0, 0, 8191), cc(10, 0, 121, 0)];
        let mut notes = [note(100, 100_000, 0)];
        bend_notes(&events, &mut notes);
        assert!(notes[0].bend.is_none());
    }

    #[test]
    fn a_long_smooth_bend_is_kept_in_a_few_points() {
        // A tone up over 200 ms in 20 steps, held, and back down over 200 ms.
        let mut events: Vec<Event> = (0..=20)
            .map(|i| bend(i * 10_000, 0, i as i32 * 409))
            .collect();
        events.extend((0..=20).map(|i| bend(600_000 + i * 10_000, 0, (20 - i as i32) * 409)));
        let mut notes = [note(0, 1_000_000, 0)];
        bend_notes(&events, &mut notes);
        let b = notes[0].bend;
        assert!(b.points().len() <= Bend::POINTS);
        assert!(
            (i32::from(b.widest_cents()) - 200).abs() <= 15,
            "{:?}",
            b.points()
        );
        for at in (0..1_000_000).step_by(25_000) {
            let played = if at <= 200_000 {
                at as i32 / 10_000 * 10
            } else if at < 600_000 {
                200
            } else if at <= 800_000 {
                200 - (at as i32 - 600_000) / 10_000 * 10
            } else {
                0
            };
            let drawn = i32::from(b.cents_at(at));
            assert!(
                (drawn - played).abs() <= 25,
                "at {at}: drawn {drawn}, played {played}"
            );
        }
    }

    #[test]
    fn drums_do_not_bend() {
        let events = [bend(0, 9, 8191)];
        let mut notes = [Note {
            drums: true,
            ..note(0, 100_000, 9)
        }];
        bend_notes(&events, &mut notes);
        assert!(notes[0].bend.is_none());
    }
}
