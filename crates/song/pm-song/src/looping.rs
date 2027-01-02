//! Where the ends of a practice loop go when they are marked by a press: on the song's beats, or on
//! its notes where the beats do not match them. See [the
//! decision](../../../../docs/decisions/playback.md#a-loops-ends-land-on-the-beat).

use std::f64::consts::TAU;

use crate::{Beat, Song};

/// How far before a beat a loop's ends go for a note played ahead of it, in microseconds.
pub const LOOP_LEAD_US: u64 = 40_000;

/// How far a mark goes to the nearest note in a song whose beats do not match its notes, in
/// microseconds: farther, it stays where it was pressed.
const NOTE_REACH_US: u64 = 500_000;

/// How alike the places of the notes within the beat are, from 0 to 1, for the beats to be the
/// music's ([`Song::beats_match`]). The songs measured are nearly all under 0.15 or over 0.45.
const BEATS_MATCH: f64 = 0.3;

/// The fewest note starts that say whether the beats match.
const BEATS_MATCH_LEAST: u32 = 50;

impl Song {
    /// Whether the file's beats are the music's: its notes start at the same places within the
    /// beat, on it or on even parts of it, swung or not. False for a song played in without a
    /// click, whose tempo says nothing of the music; true where there are too few notes to tell.
    #[must_use]
    pub fn beats_match(&self) -> bool {
        // For each way to part a beat evenly, where in its part each note starts, as an angle: the
        // sum is long when they all start at the same place, and short when they are spread out.
        let parts = [1.0, 2.0, 3.0, 4.0, 6.0];
        let mut sums = [(0.0_f64, 0.0_f64); 5];
        let (mut count, mut last) = (0_u32, None);
        let mut beats = self.tempo_map.beats.array_windows::<2>().peekable();
        for note in &self.notes {
            // A chord is one start.
            if last.replace(note.start_us) == Some(note.start_us) {
                continue;
            }
            while beats.next_if(|w| w[1].time_us <= note.start_us).is_some() {}
            let Some(&&[from, to]) = beats.peek() else {
                break;
            };
            if note.start_us < from.time_us {
                continue;
            }
            let place = (note.start_us - from.time_us) as f64 / (to.time_us - from.time_us) as f64;
            count += 1;
            for (sum, part) in sums.iter_mut().zip(parts) {
                let (sin, cos) = (place * part * TAU).sin_cos();
                *sum = (sum.0 + cos, sum.1 + sin);
            }
        }
        count < BEATS_MATCH_LEAST
            || (sums.iter()).any(|(x, y)| x.hypot(*y) >= BEATS_MATCH * f64::from(count))
    }

    /// Where a loop marked to start at `at_us` starts: on the nearest beat a player counts, or on
    /// the nearest note where the beats do not match the notes.
    #[must_use]
    pub fn loop_start(&self, at_us: u64) -> u64 {
        if !self.beats_match() {
            return self.nearest_start(at_us, 0).unwrap_or(at_us);
        }
        nearest(&self.counted_beats(), at_us).map_or(at_us, |beat| beat.time_us)
    }

    /// The loop from `start_us` marked to end at `at_us`, at least `least_us` long, as `(A, B)`.
    ///
    /// It is a whole number of bars long where that is within a beat of the mark, else a whole
    /// number of beats. A start off the beat is kept, and the end is as far off its own beat, so
    /// the loop still repeats evenly. From a start on a beat, both ends are moved ahead alike, by
    /// [`LOOP_LEAD_US`] at most, for a note played ahead of either: it is then heard with the beat
    /// it belongs to, and not cut off at the end. Past the last beat, the loop ends with the song.
    /// Where the beats do not match the notes, it ends on the nearest note.
    #[must_use]
    pub fn loop_end(&self, start_us: u64, at_us: u64, least_us: u64) -> (u64, u64) {
        let least = start_us + least_us;
        if !self.beats_match() {
            let end = self.nearest_start(at_us, least).unwrap_or(at_us);
            return (start_us, end.max(least));
        }
        let beats = self.counted_beats();
        let Some(from) = nearest(&beats, start_us) else {
            return (start_us, at_us.max(least));
        };
        // Times are those of the beats: how far the start is off its own is put back at the end.
        let off = start_us as i64 - from.time_us as i64;
        let on_beat = |us: u64| us.saturating_add_signed(-off);
        let (at, least) = (on_beat(at_us), on_beat(least));
        let after: Vec<Beat> = (beats.iter().copied())
            .filter(|b| b.time_us >= least)
            .collect();
        let past_last = beats.last().is_none_or(|last| {
            let long = beat_length(&beats, last.time_us);
            at > last.time_us + long / 2
        });
        let Some(beat) = nearest(&after, at).filter(|_| !past_last) else {
            let end = self.duration_us.max(start_us + least_us);
            return (start_us, end);
        };
        let bars: Vec<Beat> = (after.iter().copied())
            .filter(|b| b.beat == from.beat)
            .collect();
        let end = nearest(&bars, at)
            .filter(|bar| bar.time_us.abs_diff(at) < beat_length(&beats, at))
            .unwrap_or(beat)
            .time_us;
        if off != 0 {
            return (start_us, end.saturating_add_signed(off));
        }
        let lead = self.early(start_us).max(self.early(end)).min(start_us);
        (start_us - lead, end - lead)
    }

    /// The beats a player counts ([`crate::TempoMap::is_counted`]).
    fn counted_beats(&self) -> Vec<Beat> {
        let map = &self.tempo_map;
        (map.beats.iter().copied())
            .filter(|b| map.is_counted(b))
            .collect()
    }

    /// How far before `us` the first of the notes played just ahead of it starts, within
    /// [`LOOP_LEAD_US`]; 0 with none.
    fn early(&self, us: u64) -> u64 {
        let from = us.saturating_sub(LOOP_LEAD_US);
        let first = self.notes.partition_point(|n| n.start_us < from);
        (self.notes.get(first)).map_or(0, |n| us.saturating_sub(n.start_us))
    }

    /// The start of the note nearest to `at_us`, `least_us` or later and within
    /// [`NOTE_REACH_US`]: the first of its chord, however loosely that is played.
    fn nearest_start(&self, at_us: u64, least_us: u64) -> Option<u64> {
        let after = self.notes.partition_point(|n| n.start_us < at_us);
        let near = [after.checked_sub(1), Some(after)];
        let start = (near.into_iter().flatten())
            .filter_map(|i| Some(self.notes.get(i)?.start_us))
            .filter(|us| *us >= least_us && us.abs_diff(at_us) <= NOTE_REACH_US)
            .min_by_key(|us| us.abs_diff(at_us))?;
        Some((start - self.early(start)).max(least_us))
    }
}

/// The one of `beats`, in order, nearest to `us`.
fn nearest(beats: &[Beat], us: u64) -> Option<Beat> {
    let after = beats.partition_point(|b| b.time_us < us);
    (beats[after.saturating_sub(1)..].iter().take(2).copied())
        .min_by_key(|b| b.time_us.abs_diff(us))
}

/// How long the beat of `beats` at `us` is, in microseconds; the last one is as long as the one
/// before it.
fn beat_length(beats: &[Beat], us: u64) -> u64 {
    let after = beats.partition_point(|b| b.time_us <= us);
    let to = after.clamp(1, beats.len().saturating_sub(1).max(1));
    match (beats.get(to - 1), beats.get(to)) {
        (Some(from), Some(to)) => to.time_us - from.time_us,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Bend, Note, TempoMap};

    /// Half a second, a beat.
    const BEAT: u64 = 500_000;
    const LEAST: u64 = 250_000;

    /// 16 bars of 4/4 at 120 beats a minute, a note on every beat moved by `off` microseconds.
    fn song(off: impl Fn(u64) -> i64) -> Song {
        let notes: Vec<Note> = (0..64)
            .map(|i| {
                let start_us = (i * BEAT).saturating_add_signed(off(i));
                Note {
                    start_us,
                    end_us: start_us + 100_000,
                    key: 60,
                    velocity: 80,
                    channel: 0,
                    track: 0,
                    drums: false,
                    bend: Bend::NONE,
                }
            })
            .collect();
        let beats = (0..64)
            .map(|i| Beat {
                time_us: i * BEAT,
                bar: (i / 4) as u32,
                beat: (i % 4) as u8,
                beats_in_bar: 4,
            })
            .collect();
        Song {
            notes,
            duration_us: 64 * BEAT,
            tempo_map: TempoMap {
                beats,
                ..TempoMap::default()
            },
            ..Song::default()
        }
    }

    #[test]
    fn a_goes_to_the_nearest_beat_and_b_makes_whole_bars_or_beats() {
        let song = song(|_| 0);
        assert!(song.beats_match());
        assert_eq!(song.loop_start(4 * BEAT + 200_000), 4 * BEAT);
        assert_eq!(song.loop_start(4 * BEAT - 200_000), 4 * BEAT);
        let end = |from: u64, at: u64| song.loop_end(from, at, LEAST);
        // Within a beat of two bars, either side.
        assert_eq!(end(4 * BEAT, 12 * BEAT + 400_000), (4 * BEAT, 12 * BEAT));
        assert_eq!(end(4 * BEAT, 12 * BEAT - 400_000), (4 * BEAT, 12 * BEAT));
        // Two beats: not within one of a bar.
        assert_eq!(end(4 * BEAT, 6 * BEAT + 100_000), (4 * BEAT, 6 * BEAT));
        // Just after A: one beat, as no loop is empty.
        assert_eq!(end(4 * BEAT, 4 * BEAT + 260_000), (4 * BEAT, 5 * BEAT));
        // From a pickup on beat 4, whole bars end on beat 4.
        assert_eq!(end(3 * BEAT, 11 * BEAT + 300_000), (3 * BEAT, 11 * BEAT));
    }

    #[test]
    fn both_ends_go_ahead_alike_for_a_note_played_early() {
        // The note at the end is 25 ms early, and the one at the start 10 ms.
        let song = song(|i| match i {
            4 => -10_000,
            8 => -25_000,
            _ => 0,
        });
        let (a, b) = song.loop_end(4 * BEAT, 8 * BEAT, LEAST);
        assert_eq!((a, b), (4 * BEAT - 25_000, 8 * BEAT - 25_000));
        assert_eq!(b - a, 4 * BEAT, "still a bar long");
        // Never before the song, and no farther than the lead.
        assert_eq!(song.loop_end(0, 8 * BEAT, LEAST), (0, 8 * BEAT));
    }

    #[test]
    fn a_start_off_the_beat_is_kept_and_the_loop_is_even() {
        let song = song(|_| 0);
        let a = 4 * BEAT + 120_000;
        assert_eq!(song.loop_end(a, 8 * BEAT, LEAST), (a, a + 4 * BEAT));
        let a = 4 * BEAT - 30_000;
        assert_eq!(song.loop_end(a, 8 * BEAT, LEAST), (a, a + 4 * BEAT));
    }

    #[test]
    fn past_the_last_beat_a_loop_ends_with_the_song() {
        let song = song(|_| 0);
        let a = 56 * BEAT;
        assert_eq!(
            song.loop_end(a, 64 * BEAT - 100_000, LEAST),
            (a, song.duration_us)
        );
    }

    #[test]
    fn notes_that_do_not_follow_the_beats_take_the_marks_themselves() {
        // Played at another tempo than the file's: every start a little later in its beat.
        let song = song(|i| i as i64 * 137_000);
        assert!(!song.beats_match());
        let start = |i: usize| song.notes[i].start_us;
        assert_eq!(song.loop_start(start(5) + 200_000), start(5));
        assert_eq!(
            song.loop_end(start(5), start(9) - 200_000, LEAST),
            (start(5), start(9))
        );
        // Away from any note, a mark stays.
        let far = song.notes[63].start_us + 2_000_000;
        assert_eq!(song.loop_start(far), far);
    }

    #[test]
    fn swung_and_loosely_played_songs_match_their_beats() {
        // Every other note two thirds into its beat.
        let swung = song(|i| if i % 2 == 1 { 333_333 } else { 0 });
        assert!(swung.beats_match());
        let loose = song(|i| (i as i64 * 7919 % 60_001) - 30_000);
        assert!(loose.beats_match());
        // Too few notes to tell.
        let mut few = song(|i| i as i64 * 137_000);
        few.notes.truncate(20);
        assert!(few.beats_match());
    }

    #[test]
    fn a_song_with_no_beats_keeps_the_marks() {
        let song = Song::default();
        assert_eq!(song.loop_start(1_234_567), 1_234_567);
        assert_eq!(song.loop_end(1_000, 2_000_000, LEAST), (1_000, 2_000_000));
    }
}
