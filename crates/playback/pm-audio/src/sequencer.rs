//! Sends a song's events at the right moment, and seeks.

use std::sync::Arc;

use pm_song::Song;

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
    /// Index of the next event to send.
    next: usize,
    /// Microseconds from the start of the song.
    position_us: u64,
}

impl Sequencer {
    /// A sequencer at the start of `song`.
    pub fn new(song: Arc<Song>) -> Self {
        Self {
            song,
            next: 0,
            position_us: 0,
        }
    }

    /// The song being played.
    pub fn song(&self) -> &Arc<Song> {
        &self.song
    }

    /// Microseconds from the start of the song.
    pub fn position_us(&self) -> u64 {
        self.position_us
    }

    /// Whether the position has reached the end of the song.
    pub fn finished(&self) -> bool {
        self.position_us >= self.song.duration_us
    }

    /// Moves forward by `elapsed_us`, sending every event up to the new position.
    pub fn advance(&mut self, elapsed_us: u64, sink: &mut impl MidiSink) {
        self.position_us = self.position_us.saturating_add(elapsed_us);
        let events = &self.song.events;
        while let Some(e) = events.get(self.next) {
            if e.time_us > self.position_us {
                break;
            }
            sink.message(e.channel, e.command, e.data1, e.data2);
            self.next += 1;
        }
    }

    /// Jumps to `position_us`. The sink is reset, then every program, controller and pitch bend
    /// before the new position is sent again, so the instruments are the ones the song has there.
    /// Notes already sounding at the new position are not struck again.
    pub fn seek(&mut self, position_us: u64, sink: &mut impl MidiSink) {
        let position_us = position_us.min(self.song.duration_us);
        sink.reset();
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
    use pm_song::Event;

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
        })
    }

    #[test]
    fn sends_events_up_to_the_position() {
        let mut seq = Sequencer::new(song());
        let mut sink = Recorder::default();
        seq.advance(0, &mut sink);
        assert_eq!(sink.sent, vec![(0xC0, 5, 0), (0x90, 60, 0)]);
        seq.advance(1_500, &mut sink);
        assert_eq!(sink.sent.len(), 3);
        assert!(!seq.finished());
        seq.advance(5_000, &mut sink);
        assert_eq!(sink.sent.len(), 6);
        assert!(seq.finished());
    }

    #[test]
    fn seek_restores_programs_but_strikes_no_notes() {
        let mut seq = Sequencer::new(song());
        let mut sink = Recorder::default();
        seq.seek(2_500, &mut sink);
        assert_eq!(sink.resets, 1);
        assert_eq!(sink.sent, vec![(0xC0, 5, 0), (0xC0, 7, 0)]);
        sink.sent.clear();
        seq.advance(500, &mut sink);
        assert_eq!(sink.sent, vec![(0x80, 62, 0)]);
    }

    #[test]
    fn seek_back_replays_from_there() {
        let mut seq = Sequencer::new(song());
        let mut sink = Recorder::default();
        seq.advance(3_000, &mut sink);
        sink.sent.clear();
        seq.seek(0, &mut sink);
        assert!(sink.sent.is_empty());
        seq.advance(0, &mut sink);
        assert_eq!(sink.sent, vec![(0xC0, 5, 0), (0x90, 60, 0)]);
    }
}
