//! The notes wait mode waits for: the note-ons of the parts on the wait lane ([`Lanes::wait`]),
//! as that lane draws them. See [the
//! decision](../../../docs/decisions/playback.md#the-song-can-wait-for-the-players-notes-on-one-lane).
//!
//! **What the lane draws, no more**: a lane of notes with a melodic part on it draws its parts'
//! melodic notes, and their drum notes fall in the strip beside the keys, so only the melodic
//! notes are waited for; a lane where only drum notes fall is a lane of drums, and its hits are.
//! A stray key the keyboard is not fitted to ([`Song::shown_key_range`]) is drawn on no key, so
//! it is not waited for either, and it does not make a lane of drums one of keys. On a lane set
//! to simplify its notes, only the strikes it draws are waited for
//! ([`pm_display::simplified_strikes`], the merge the lane is drawn with).
//!
//! **Both hands wait on two lanes**: with [both hands](Lanes::both_hands), the second wait lane's
//! notes are waited for too, each note saying its lane, so the song keeps the hands apart. A key
//! both lanes play is awaited in each.
//!
//! **A bent note passes with the key it bends to as well**: each note carries the keys its pitch
//! bend takes it to ([`pm_song::Bend::keys`], the keys Show bends draws), any of which the player
//! may strike for it.

use pm_display::{LaneShows, LaneSimplify, Letter};
use pm_song::{Note, Parts, Song};

use crate::lanes::Lanes;

pub use pm_audio::WaitNote;

/// The notes the song waits for on `lanes`' wait lanes, `song`'s notes grouped by `parts`, sorted
/// by time, then key, then drums, each once a lane; each says its lane's hand
/// ([`WaitNote::hand`]): 0 on the wait lane, 1 on the second one with [both
/// hands](Lanes::both_hands). None when there is no wait lane.
#[must_use]
pub fn wait_notes(song: &Song, parts: &Parts, lanes: &Lanes) -> Vec<WaitNote> {
    let mut out: Vec<WaitNote> = (lanes.waits().into_iter().enumerate())
        .filter_map(|(hand, letter)| Some((hand as u8, letter?)))
        .flat_map(|(hand, letter)| lane_notes(song, parts, lanes, letter, hand))
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// The notes the song waits for on lane `letter`, as hand `hand`'s; none on a lane that does not
/// show notes.
fn lane_notes(
    song: &Song,
    parts: &Parts,
    lanes: &Lanes,
    letter: Letter,
    hand: u8,
) -> Vec<WaitNote> {
    let Some(lane) = lanes.lane(letter).filter(|l| l.shows == LaneShows::Notes) else {
        return Vec::new();
    };
    let on = lanes.parts_on(letter);
    let shown = song.shown_key_range();
    let melodic =
        |note: &Note| !note.drums && shown.is_some_and(|(lo, hi)| (lo..=hi).contains(&note.key));
    let notes = || {
        song.notes.iter().enumerate().filter(|&(i, _)| {
            parts
                .note_part
                .get(i)
                .is_some_and(|&part| on.contains(&usize::from(part)))
        })
    };
    let drums = !notes().any(|(_, note)| melodic(note));
    let struck = (lane.simplify == LaneSimplify::On && !drums)
        .then(|| pm_display::simplified_strikes(&song.notes, &parts.note_part));
    notes()
        .filter(|&(i, note)| {
            if drums {
                note.drums
            } else {
                melodic(note)
                    && struck
                        .as_ref()
                        .is_none_or(|struck| struck.get(i).copied().unwrap_or(true))
            }
        })
        .map(|(_, note)| WaitNote {
            time_us: note.start_us,
            key: note.key,
            drum: note.drums,
            bent: if note.drums {
                0
            } else {
                note.bend
                    .keys(note.key)
                    .iter()
                    .fold(0, |all, bent| all | (1u128 << (bent.key & 0x7F)))
            },
            hand,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pm_song::Part;

    /// A note of `key` from `start_ms` for 200 ms, a drum hit when `drums`.
    fn note(start_ms: u64, key: u8, drums: bool) -> Note {
        Note {
            start_us: start_ms * 1000,
            end_us: start_ms * 1000 + 200_000,
            key,
            velocity: 100,
            channel: if drums { 9 } else { 0 },
            track: 0,
            drums,
            bend: pm_song::Bend::NONE,
        }
    }

    /// The notes waited for, each as `(time_us, key, drum)`, for a song that bends none.
    fn plain(song: &Song, parts: &Parts, lanes: &Lanes) -> Vec<(u64, u8, bool)> {
        wait_notes(song, parts, lanes)
            .into_iter()
            .map(|n| {
                assert_eq!(n.bent, 0, "no note bends");
                (n.time_us, n.key, n.drum)
            })
            .collect()
    }

    /// A song of `notes` (each with its part), in start order, and its parts.
    fn song(notes: &[(Note, u8)], count: usize) -> (Song, Parts) {
        let mut notes = notes.to_vec();
        notes.sort_by_key(|(note, _)| note.start_us);
        let song = Song {
            notes: notes.iter().map(|&(note, _)| note).collect(),
            ..Song::default()
        };
        let parts = Parts {
            parts: (0..count)
                .map(|i| Part {
                    name: format!("Part {i}"),
                    program: Some(0),
                    selectors: Vec::new(),
                })
                .collect(),
            event_part: Vec::new(),
            note_part: notes.iter().map(|&(_, part)| part).collect(),
        };
        (song, parts)
    }

    /// Melody on part 0 (a strummed G twice, with G an octave up), bass on part 1, drums on part 2.
    fn band() -> (Song, Parts) {
        song(
            &[
                (note(0, 55, false), 0),
                (note(0, 59, false), 0),
                (note(0, 67, false), 0),
                (note(250, 55, false), 0),
                (note(250, 59, false), 0),
                (note(250, 67, false), 0),
                (note(1000, 60, false), 0),
                (note(0, 40, false), 1),
                (note(500, 43, false), 1),
                (note(0, 36, true), 2),
                (note(500, 38, true), 2),
                (note(500, 42, true), 2),
            ],
            3,
        )
    }

    #[test]
    fn no_wait_lane_waits_for_nothing() {
        let (song, parts) = band();
        let mut lanes = Lanes::new(3);
        assert!(wait_notes(&song, &parts, &lanes).is_empty());
        lanes.add(LaneShows::Chords).unwrap();
        assert!(
            wait_notes(&song, &parts, &lanes).is_empty(),
            "chords never wait"
        );
    }

    #[test]
    fn a_lane_of_notes_waits_for_its_parts_melodic_notes_in_order() {
        let (song, parts) = band();
        let mut lanes = Lanes::new(3);
        let a = lanes.put_on_new(1).unwrap();
        lanes.put(0, Some(a));
        // The drums beside the melody fall in the strip, not on the lane: not waited for.
        lanes.put(2, Some(a));
        assert_eq!(lanes.wait(), Some(a));
        assert_eq!(
            plain(&song, &parts, &lanes),
            [
                (0, 40, false),
                (0, 55, false),
                (0, 59, false),
                (0, 67, false),
                (250_000, 55, false),
                (250_000, 59, false),
                (250_000, 67, false),
                (500_000, 43, false),
                (1_000_000, 60, false),
            ]
        );
        // Another lane chosen, its own parts' only.
        lanes.put(1, None);
        let b = lanes.put_on_new(1).unwrap();
        assert!(lanes.set_wait(b));
        assert_eq!(
            plain(&song, &parts, &lanes),
            [(0, 40, false), (500_000, 43, false)]
        );
    }

    #[test]
    fn both_hands_wait_for_each_lane_s_notes_as_its_hand_s() {
        let (song, parts) = band();
        let mut lanes = Lanes::new(3);
        let a = lanes.put_on_new(0).unwrap();
        let b = lanes.put_on_new(1).unwrap();
        let hands = |lanes: &Lanes| {
            wait_notes(&song, &parts, lanes)
                .into_iter()
                .map(|n| (n.time_us, n.key, n.hand))
                .collect::<Vec<_>>()
        };
        assert!(
            hands(&lanes).iter().all(|&(_, _, hand)| hand == 0),
            "A's alone"
        );
        assert!(!hands(&lanes).iter().any(|&(_, key, _)| key == 40));
        lanes.set_both_hands(true);
        assert_eq!(lanes.waits(), [Some(a), Some(b)]);
        let notes = hands(&lanes);
        assert!(notes.contains(&(0, 40, 1)) && notes.contains(&(500_000, 43, 1)));
        assert!(notes.contains(&(0, 55, 0)) && notes.contains(&(1_000_000, 60, 0)));
        assert_eq!(notes.len(), 9);
        // The hands swapped, so are the notes'.
        assert!(lanes.set_wait(b));
        assert!(hands(&lanes).contains(&(0, 40, 0)));
        assert!(hands(&lanes).contains(&(0, 55, 1)));
    }

    #[test]
    fn a_simplified_lane_waits_for_what_it_draws() {
        let (song, parts) = band();
        let mut lanes = Lanes::new(3);
        let a = lanes.put_on_new(0).unwrap();
        lanes.edit(a, |lane| lane.simplify = LaneSimplify::On);
        // The strum again merged into the first, the G an octave up folded.
        assert_eq!(
            plain(&song, &parts, &lanes),
            [(0, 55, false), (0, 59, false), (1_000_000, 60, false)]
        );
    }

    #[test]
    fn a_lane_of_drums_waits_for_its_hits() {
        let (song, parts) = band();
        let mut lanes = Lanes::new(3);
        let a = lanes.put_on_new(2).unwrap();
        // Simplify leaves drums as they are.
        lanes.edit(a, |lane| lane.simplify = LaneSimplify::On);
        assert_eq!(lanes.wait(), Some(a));
        assert_eq!(
            plain(&song, &parts, &lanes),
            [(0, 36, true), (500_000, 38, true), (500_000, 42, true)]
        );
    }

    #[test]
    fn a_stray_key_is_not_waited_for_and_leaves_a_lane_of_drums_one() {
        // Part 0 plays two octaves of a tune, 120 notes; part 1, drums, has one stray key-0 note.
        let mut notes: Vec<(Note, u8)> = (0..120u64)
            .map(|i| (note(i * 100, 60 + (i % 24) as u8, false), 0))
            .collect();
        notes.push((note(0, 36, true), 1));
        notes.push((note(100, 0, false), 1));
        let (song, parts) = song(&notes, 2);
        assert!(song.shown_key_range().is_some_and(|(lo, _)| lo > 0));
        let mut lanes = Lanes::new(2);
        lanes.put_on_new(1).unwrap();
        assert_eq!(lanes.wait(), Letter::parse("A"));
        assert_eq!(plain(&song, &parts, &lanes), [(0, 36, true)]);
    }

    #[test]
    fn a_bent_note_waits_for_the_keys_its_bend_takes_it_to_as_well() {
        use pm_song::{Bend, BendPoint};
        // B3 bent up a semitone 50 ms in, and held there.
        let mut bent = note(0, 59, false);
        bent.bend = Bend::new(&[
            BendPoint { at_us: 0, cents: 0 },
            BendPoint {
                at_us: 50_000,
                cents: 100,
            },
        ]);
        let (song, parts) = song(&[(bent, 0), (note(500, 64, false), 0)], 1);
        let mut lanes = Lanes::new(1);
        lanes.put_on_new(0).unwrap();
        let notes = wait_notes(&song, &parts, &lanes);
        assert_eq!(
            notes.iter().map(|n| (n.key, n.bent)).collect::<Vec<_>>(),
            [(59, 1u128 << 60), (64, 0)]
        );
    }
}
