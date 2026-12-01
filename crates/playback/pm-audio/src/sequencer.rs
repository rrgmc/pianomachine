//! Sends a song's events at the right moment, leaving out muted parts, and seeks; and applies the
//! practice aids, so the screen, which follows the position, and the sound stay together.
//!
//! * **Speed**: [`Sequencer::advance`] takes the time that passed and moves the song by that
//!   times the speed. The position stays in the song's own microseconds.
//! * **Transpose**: melodic keys are shifted as they are sent, clamped to 0–127; drums are not.
//! * **A–B loop**: when the position reaches B it goes back to A, as a seek does, so nothing is
//!   left sounding.

use std::sync::Arc;

use pm_song::{DRUM_CHANNEL, NO_PART, Parts, Song};

use crate::mutes::Mutes;

/// Where the sequencer sends MIDI.
pub trait MidiSink {
    /// One channel message.
    fn message(&mut self, channel: u8, command: u8, data1: u8, data2: u8);
    /// Silences every voice at once and resets every channel to its power-on state.
    fn reset(&mut self);
}

/// Plays a song's events in order from a position.
#[derive(Debug, Clone)]
pub struct Sequencer {
    song: Arc<Song>,
    parts: Arc<Parts>,
    /// Index of the next event to send.
    next: usize,
    /// Microseconds from the start of the song.
    position_us: u64,
    /// The part of each note sounding now, by channel and the key sent (transposed); `None` where
    /// none sounds, [`NO_PART`] for a note in no part.
    /// the note is in no part.
    sounding: [[Option<u8>; 128]; 16],
    /// How fast the song plays, in percent of its own tempo.
    speed_percent: u32,
    /// What scaling by the speed left over, in hundredths of a microsecond, so time does not
    /// drift.
    speed_remainder: u64,
    /// The loop, `(A, B)` in microseconds with A before B.
    loop_us: Option<(u64, u64)>,
    /// Semitones every melodic key is shifted by as it is sent.
    transpose: i8,
}

/// `key` shifted by `semitones`, clamped to 0–127.
fn transposed(key: u8, semitones: i8) -> u8 {
    (i16::from(key) + i16::from(semitones)).clamp(0, 127) as u8
}

/// The slowest and fastest speeds the sequencer takes, in percent.
pub const SPEED_RANGE: std::ops::RangeInclusive<u16> = 10..=400;

impl Sequencer {
    /// A sequencer at the start of `song`, split into `parts`.
    pub fn new(song: Arc<Song>, parts: Arc<Parts>) -> Self {
        Self {
            song,
            parts,
            next: 0,
            position_us: 0,
            sounding: [[None; 128]; 16],
            speed_percent: 100,
            speed_remainder: 0,
            loop_us: None,
            transpose: 0,
        }
    }

    /// Shifts melodic keys by `semitones` from now on. The notes sounding are ended first: their
    /// note-offs would otherwise go to the new keys and leave them hanging.
    pub fn set_transpose(&mut self, semitones: i8, sink: &mut impl MidiSink) {
        if semitones == self.transpose {
            return;
        }
        for (channel, keys) in self.sounding.iter_mut().enumerate() {
            for (key, part) in keys.iter_mut().enumerate() {
                if part.take().is_some() {
                    sink.message(channel as u8, 0x80, key as u8, 0);
                }
            }
        }
        self.transpose = semitones;
    }

    /// The semitones melodic keys are shifted by.
    pub fn transpose(&self) -> i8 {
        self.transpose
    }

    /// Loops from A to B, `(A, B)` in microseconds; `None`, or a B not after A, plays on.
    pub fn set_loop(&mut self, loop_us: Option<(u64, u64)>) {
        self.loop_us = loop_us.filter(|(a, b)| b > a);
    }

    /// The loop, `(A, B)`, if one is set.
    pub fn loop_us(&self) -> Option<(u64, u64)> {
        self.loop_us
    }

    /// Plays at `percent` of the song's tempo, clamped to [`SPEED_RANGE`].
    pub fn set_speed(&mut self, percent: u16) {
        let percent = percent.clamp(*SPEED_RANGE.start(), *SPEED_RANGE.end());
        self.speed_percent = u32::from(percent);
    }

    /// The speed, in percent of the song's tempo.
    pub fn speed(&self) -> u16 {
        self.speed_percent as u16
    }

    /// How far the song moves in `elapsed_us` of real time, at the speed.
    fn scale(&mut self, elapsed_us: u64) -> u64 {
        if self.speed_percent == 100 {
            return elapsed_us;
        }
        let scaled = elapsed_us * u64::from(self.speed_percent) + self.speed_remainder;
        self.speed_remainder = scaled % 100;
        scaled / 100
    }

    /// The song being played.
    pub fn song(&self) -> &Arc<Song> {
        &self.song
    }

    /// The parts the song is split into.
    pub fn parts(&self) -> &Arc<Parts> {
        &self.parts
    }

    /// Microseconds from the start of the song.
    pub fn position_us(&self) -> u64 {
        self.position_us
    }

    /// Whether the position has reached the end of the song.
    pub fn finished(&self) -> bool {
        self.position_us >= self.song.duration_us
    }

    /// Moves forward by `elapsed_us` of real time, scaled by the speed, sending every event up to
    /// the new position except the note-ons of muted parts. Reaching the loop's B seeks to A and
    /// goes on from there with the time left over.
    pub fn advance(&mut self, elapsed_us: u64, mutes: &Mutes, sink: &mut impl MidiSink) {
        let song_us = self.scale(elapsed_us);
        let mut target = self.position_us.saturating_add(song_us);
        if let Some((a, b)) = self.loop_us
            && self.position_us < b
            && target >= b
        {
            // What starts at B is not played: the loop is [A, B).
            self.send_until(b - 1, mutes, sink);
            let overshoot = (target - b) % (b - a);
            self.seek(a, sink);
            target = a + overshoot;
        }
        self.send_until(target, mutes, sink);
        self.position_us = target;
    }

    /// Sends every event due at or before `until_us`, except the note-ons of muted parts.
    fn send_until(&mut self, until_us: u64, mutes: &Mutes, sink: &mut impl MidiSink) {
        let events = &self.song.events;
        while let Some(e) = events.get(self.next) {
            if e.time_us > until_us {
                break;
            }
            let part = self
                .parts
                .event_part
                .get(self.next)
                .copied()
                .unwrap_or(NO_PART);
            self.next += 1;
            let mut key = e.data1;
            if matches!(e.command, 0x80 | 0x90 | 0xA0) && e.channel != DRUM_CHANNEL {
                key = transposed(key, self.transpose);
            }
            let slot = &mut self.sounding[usize::from(e.channel & 0x0F)][usize::from(key & 0x7F)];
            if e.is_note_on() {
                if mutes.is_muted(part) {
                    continue;
                }
                *slot = Some(part);
            } else if e.is_note_off() {
                *slot = None;
            }
            sink.message(e.channel, e.command, key, e.data2);
        }
    }

    /// Ends the notes of muted parts that are still sounding.
    pub fn silence_muted(&mut self, mutes: &Mutes, sink: &mut impl MidiSink) {
        for (channel, keys) in self.sounding.iter_mut().enumerate() {
            for (key, slot) in keys.iter_mut().enumerate() {
                if slot.is_some_and(|part| mutes.is_muted(part)) {
                    *slot = None;
                    sink.message(channel as u8, 0x80, key as u8, 0);
                }
            }
        }
    }

    /// Jumps to `position_us`. The sink is reset, then every program, controller and pitch bend
    /// before the new position is sent again, so the instruments are the ones the song has there.
    /// Notes already sounding at the new position are not struck again.
    pub fn seek(&mut self, position_us: u64, sink: &mut impl MidiSink) {
        let position_us = position_us.min(self.song.duration_us);
        sink.reset();
        self.sounding = [[None; 128]; 16];
        let events = &self.song.events;
        let next = events.partition_point(|e| e.time_us < position_us);
        for e in &events[..next] {
            if !matches!(e.command, 0x80 | 0x90 | 0xA0) {
                sink.message(e.channel, e.command, e.data1, e.data2);
            }
        }
        self.next = next;
        self.position_us = position_us;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pm_song::{Event, Part, Selector};

    #[derive(Default)]
    struct Recorder {
        sent: Vec<(u8, u8, u8)>,
        resets: usize,
    }

    impl MidiSink for Recorder {
        fn message(&mut self, _channel: u8, command: u8, data1: u8, _data2: u8) {
            self.sent.push((command, data1, 0));
        }
        fn reset(&mut self) {
            self.resets += 1;
        }
    }

    fn event(time_us: u64, command: u8, data1: u8, data2: u8) -> Event {
        Event {
            time_us,
            channel: 0,
            command,
            data1,
            data2,
            track: 0,
        }
    }

    fn sequencer() -> Sequencer {
        let song = song();
        let parts = Arc::new(Parts::automatic(&song));
        Sequencer::new(song, parts)
    }

    fn song() -> Arc<Song> {
        Arc::new(Song {
            events: vec![
                event(0, 0xC0, 5, 0),
                event(0, 0x90, 60, 100),
                event(1_000, 0x80, 60, 0),
                event(2_000, 0xC0, 7, 0),
                event(2_000, 0x90, 62, 100),
                event(3_000, 0x80, 62, 0),
            ],
            notes: Vec::new(),
            duration_us: 3_000,
            longest_note_us: 1_000,
            discarded_events: 0,
            ..Song::default()
        })
    }

    #[test]
    fn sends_events_up_to_the_position() {
        let mut seq = sequencer();
        let mut sink = Recorder::default();
        seq.advance(0, &Mutes::default(), &mut sink);
        assert_eq!(sink.sent, vec![(0xC0, 5, 0), (0x90, 60, 0)]);
        seq.advance(1_500, &Mutes::default(), &mut sink);
        assert_eq!(sink.sent.len(), 3);
        assert!(!seq.finished());
        seq.advance(5_000, &Mutes::default(), &mut sink);
        assert_eq!(sink.sent.len(), 6);
        assert!(seq.finished());
    }

    #[test]
    fn seek_restores_programs_but_strikes_no_notes() {
        let mut seq = sequencer();
        let mut sink = Recorder::default();
        seq.seek(2_500, &mut sink);
        assert_eq!(sink.resets, 1);
        assert_eq!(sink.sent, vec![(0xC0, 5, 0), (0xC0, 7, 0)]);
        sink.sent.clear();
        seq.advance(500, &Mutes::default(), &mut sink);
        assert_eq!(sink.sent, vec![(0x80, 62, 0)]);
    }

    #[test]
    fn seek_back_replays_from_there() {
        let mut seq = sequencer();
        let mut sink = Recorder::default();
        seq.advance(3_000, &Mutes::default(), &mut sink);
        sink.sent.clear();
        seq.seek(0, &mut sink);
        assert!(sink.sent.is_empty());
        seq.advance(0, &Mutes::default(), &mut sink);
        assert_eq!(sink.sent, vec![(0xC0, 5, 0), (0x90, 60, 0)]);
    }

    #[test]
    fn a_muted_part_is_not_struck_and_is_cut_when_muted_mid_note() {
        let song = Arc::new(Song {
            events: vec![
                Event {
                    channel: 1,
                    ..event(0, 0x90, 40, 100)
                },
                event(0, 0x90, 60, 100),
                event(1_000, 0x80, 60, 0),
                Event {
                    channel: 1,
                    ..event(1_000, 0x80, 40, 0)
                },
            ],
            notes: Vec::new(),
            duration_us: 1_000,
            longest_note_us: 1_000,
            discarded_events: 0,
            ..Song::default()
        });
        let part = |channel| Part {
            name: String::new(),
            program: None,
            selectors: vec![Selector::channel(channel)],
        };
        let parts = Arc::new(Parts::new(&song, vec![part(0), part(1)]));
        let mut seq = Sequencer::new(song, parts);
        let mut sink = Recorder::default();
        let mutes = Mutes::default();
        mutes.set(0, true);
        seq.advance(0, &mutes, &mut sink);
        assert_eq!(
            sink.sent,
            vec![(0x90, 40, 0)],
            "part 0's note-on is left out"
        );
        sink.sent.clear();
        mutes.set(1, true);
        seq.silence_muted(&mutes, &mut sink);
        assert_eq!(
            sink.sent,
            vec![(0x80, 40, 0)],
            "part 1's sounding note is ended"
        );
        sink.sent.clear();
        seq.silence_muted(&mutes, &mut sink);
        assert!(sink.sent.is_empty(), "only once");
    }

    #[test]
    fn speed_scales_how_far_the_song_moves() {
        let mut seq = sequencer();
        let mut sink = Recorder::default();
        seq.set_speed(50);
        seq.advance(1_999, &Mutes::default(), &mut sink);
        assert_eq!(seq.position_us(), 999);
        assert_eq!(sink.sent.len(), 2, "the note-off at 1 000 is not due yet");
        seq.advance(1, &Mutes::default(), &mut sink);
        assert_eq!(seq.position_us(), 1_000, "the half microsecond is carried");
        assert_eq!(sink.sent.len(), 3);
        seq.set_speed(150);
        seq.advance(1_000, &Mutes::default(), &mut sink);
        assert_eq!(seq.position_us(), 2_500);
        seq.set_speed(1);
        assert_eq!(seq.speed(), 10, "clamped");
    }

    #[test]
    fn the_loop_goes_back_to_a_and_leaves_nothing_sounding() {
        let mut seq = sequencer();
        let mut sink = Recorder::default();
        let mutes = Mutes::default();
        seq.set_loop(Some((500, 2_500)));
        seq.advance(2_400, &mutes, &mut sink);
        assert_eq!(sink.sent.len(), 5, "up to the note-on of 62 at 2 000");
        assert_eq!(sink.resets, 0);
        sink.sent.clear();
        seq.advance(200, &mutes, &mut sink);
        assert_eq!(sink.resets, 1, "B silences what sounds, as a seek does");
        assert_eq!(seq.position_us(), 600, "A plus the time past B");
        assert_eq!(
            sink.sent,
            vec![(0xC0, 5, 0)],
            "the program at A, and no note"
        );
        sink.sent.clear();
        seq.advance(500, &mutes, &mut sink);
        assert_eq!(sink.sent, vec![(0x80, 60, 0)], "plays on from A");
    }

    #[test]
    fn a_loop_without_b_after_a_does_not_loop() {
        let mut seq = sequencer();
        let mut sink = Recorder::default();
        seq.set_loop(Some((2_000, 2_000)));
        assert_eq!(seq.loop_us(), None);
        seq.advance(3_000, &Mutes::default(), &mut sink);
        assert!(seq.finished());
        assert_eq!(sink.resets, 0);
    }

    #[test]
    fn transpose_shifts_melodic_keys_and_ends_what_sounds_when_changed() {
        let song = Arc::new(Song {
            events: vec![
                event(0, 0x90, 60, 100),
                Event {
                    channel: DRUM_CHANNEL,
                    ..event(0, 0x90, 36, 100)
                },
                event(1_000, 0x80, 60, 0),
                event(1_000, 0x90, 126, 100),
                event(2_000, 0x80, 126, 0),
            ],
            duration_us: 2_000,
            ..Song::default()
        });
        let parts = Arc::new(Parts::automatic(&song));
        let mut seq = Sequencer::new(song, parts);
        let mut sink = Recorder::default();
        let mutes = Mutes::default();
        seq.set_transpose(3, &mut sink);
        assert!(sink.sent.is_empty(), "nothing sounds yet");
        seq.advance(0, &mutes, &mut sink);
        assert_eq!(sink.sent, vec![(0x90, 63, 0), (0x90, 36, 0)], "drums stay");
        sink.sent.clear();
        seq.set_transpose(-2, &mut sink);
        assert_eq!(
            sink.sent,
            vec![(0x80, 63, 0), (0x80, 36, 0)],
            "the sounding notes end at the keys they sound on"
        );
        sink.sent.clear();
        seq.set_transpose(5, &mut sink);
        seq.advance(1_000, &mutes, &mut sink);
        assert_eq!(
            sink.sent,
            vec![(0x80, 65, 0), (0x90, 127, 0)],
            "clamped at the top"
        );
    }
}
