//! Sends a song's events at the right moment, leaving out muted parts, and seeks; and applies the
//! practice aids, so the screen, which follows the position, and the sound stay together.
//!
//! * **Speed**: [`Sequencer::advance`] takes the time that passed and moves the song by that
//!   times the speed. The position stays in the song's own microseconds.

use std::sync::Arc;

use pm_song::{NO_PART, Parts, Song};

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
    /// The part of each note sounding now, by channel and key; [`NO_PART`] where none sounds or
    /// the note is in no part.
    sounding: [[u8; 128]; 16],
    /// How fast the song plays, in percent of its own tempo.
    speed_percent: u32,
    /// What scaling by the speed left over, in hundredths of a microsecond, so time does not
    /// drift.
    speed_remainder: u64,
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
            sounding: [[NO_PART; 128]; 16],
            speed_percent: 100,
            speed_remainder: 0,
        }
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
    /// the new position except the note-ons of muted parts.
    pub fn advance(&mut self, elapsed_us: u64, mutes: &Mutes, sink: &mut impl MidiSink) {
        let song_us = self.scale(elapsed_us);
        self.position_us = self.position_us.saturating_add(song_us);
        let events = &self.song.events;
        while let Some(e) = events.get(self.next) {
            if e.time_us > self.position_us {
                break;
            }
            let part = self
                .parts
                .event_part
                .get(self.next)
                .copied()
                .unwrap_or(NO_PART);
            self.next += 1;
            let slot =
                &mut self.sounding[usize::from(e.channel & 0x0F)][usize::from(e.data1 & 0x7F)];
            if e.is_note_on() {
                if mutes.is_muted(part) {
                    continue;
                }
                *slot = part;
            } else if e.is_note_off() {
                *slot = NO_PART;
            }
            sink.message(e.channel, e.command, e.data1, e.data2);
        }
    }

    /// Ends the notes of muted parts that are still sounding.
    pub fn silence_muted(&mut self, mutes: &Mutes, sink: &mut impl MidiSink) {
        for (channel, keys) in self.sounding.iter_mut().enumerate() {
            for (key, part) in keys.iter_mut().enumerate() {
                if mutes.is_muted(*part) {
                    *part = NO_PART;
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
        self.sounding = [[NO_PART; 128]; 16];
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
}
