//! Sends a song's events at the right moment, leaving out muted parts, and seeks; and applies the
//! practice aids, so the screen, which follows the position, and the sound stay together.
//!
//! * **Speed**: [`Sequencer::advance`] takes the time that passed and moves the song by that
//!   times the speed. The position stays in the song's own microseconds.
//! * **Transpose**: melodic keys are shifted as they are sent, clamped to 0–127; drums are not.
//! * **Count-in and metronome**: a bar of clicks before the song plays on, and a click on every
//!   beat while it plays, both from the song's tempo map. Clicks go to [`MidiSink::click`], not
//!   to the synthesizer, so no part's mute or the song's own drums change them.
//! * **A–B loop**: when the position reaches B it goes back to A, as a seek does, so nothing is
//!   left sounding.

use std::sync::Arc;

use pm_song::{NO_PART, Parts, Song, is_drums};

use crate::chase::Chase;
use crate::mutes::Mutes;

/// Where the sequencer sends MIDI.
pub trait MidiSink {
    /// One channel message.
    fn message(&mut self, channel: u8, command: u8, data1: u8, data2: u8);
    /// Silences every voice at once and resets every channel to its power-on state.
    fn reset(&mut self);
    /// A metronome click, `accent` on the first beat of a bar. A sink with no click ignores it.
    fn click(&mut self, accent: bool) {
        let _ = accent;
    }
}

/// A count-in under way: a bar of clicks before the song moves.
#[derive(Debug, Clone, Copy)]
struct CountIn {
    /// Clicks in the bar.
    beats: u8,
    /// Song microseconds between clicks.
    beat_us: u64,
    /// Song microseconds counted so far.
    elapsed_us: u64,
    /// Clicks given so far.
    clicked: u8,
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
    /// The song's drum parts ([`Song::drum_channels`]): their keys are not transposed, and drum
    /// key mutes apply to them.
    drums: u16,
    /// Semitones every melodic key is shifted by as it is sent.
    transpose: i8,
    /// Whether a click is sent on every beat.
    metronome: bool,
    /// Index of the next beat in the song's tempo map.
    next_beat: usize,
    /// The count-in under way, if any.
    count_in: Option<CountIn>,
    /// What a seek sends, built in place on each seek. Held inline, not boxed: the player makes
    /// a sequencer on the audio thread when a song is loaded, where nothing may allocate.
    chase: Chase,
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
        let drums = song.drum_channels();
        Self {
            song,
            parts,
            next: 0,
            position_us: 0,
            sounding: [[None; 128]; 16],
            speed_percent: 100,
            speed_remainder: 0,
            loop_us: None,
            drums,
            transpose: 0,
            metronome: false,
            next_beat: 0,
            count_in: None,
            chase: Chase::default(),
        }
    }

    /// Clicks on every beat while playing, or stops.
    pub fn set_metronome(&mut self, on: bool) {
        self.metronome = on;
    }

    /// Starts a count-in: the next [`Sequencer::advance`]s click one bar, as the bar at the
    /// position goes at the speed, and only then move the song.
    pub fn start_count_in(&mut self) {
        let (beats, beat_us) = self.song.tempo_map.count_in_at(self.position_us);
        self.count_in = Some(CountIn {
            beats,
            beat_us: beat_us.max(1),
            elapsed_us: 0,
            clicked: 0,
        });
    }

    /// Stops a count-in under way.
    pub fn cancel_count_in(&mut self) {
        self.count_in = None;
    }

    /// The clicks a count-in under way has still to give; 0 when there is none.
    pub fn counting_in(&self) -> u8 {
        self.count_in.map_or(0, |c| c.beats - c.clicked)
    }

    /// Clicks the count-in for `song_us` and returns what is left of it once the bar is over.
    fn count(&mut self, song_us: u64, sink: &mut impl MidiSink) -> Option<u64> {
        let Some(count) = &mut self.count_in else {
            return Some(song_us);
        };
        let to = count.elapsed_us + song_us;
        while count.clicked < count.beats && u64::from(count.clicked) * count.beat_us <= to {
            sink.click(count.clicked == 0);
            count.clicked += 1;
        }
        let bar = count.beat_us * u64::from(count.beats);
        if to < bar {
            count.elapsed_us = to;
            return None;
        }
        self.count_in = None;
        Some(to - bar)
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
        let Some(song_us) = self.count(song_us, sink) else {
            return;
        };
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
            let drums = is_drums(self.drums, e.channel);
            if matches!(e.command, 0x80 | 0x90 | 0xA0) && !drums {
                key = transposed(key, self.transpose);
            }
            let slot = &mut self.sounding[usize::from(e.channel & 0x0F)][usize::from(key & 0x7F)];
            if e.is_note_on() {
                if mutes.is_muted(part) || drums && mutes.is_drum_key_muted(key) {
                    continue;
                }
                *slot = Some(part);
            } else if e.is_note_off() {
                *slot = None;
            }
            sink.message(e.channel, e.command, key, e.data2);
        }
        let beats = &self.song.tempo_map.beats;
        while let Some(beat) = beats.get(self.next_beat) {
            if beat.time_us > until_us {
                break;
            }
            self.next_beat += 1;
            if self.metronome {
                sink.click(beat.is_downbeat());
            }
        }
    }

    /// Ends the notes of muted parts, and of muted drum keys, that are still sounding.
    pub fn silence_muted(&mut self, mutes: &Mutes, sink: &mut impl MidiSink) {
        for (channel, keys) in self.sounding.iter_mut().enumerate() {
            let drums = is_drums(self.drums, channel as u8);
            for (key, slot) in keys.iter_mut().enumerate() {
                let drum_muted = drums && mutes.is_drum_key_muted(key as u8);
                if slot.is_some_and(|part| drum_muted || mutes.is_muted(part)) {
                    *slot = None;
                    sink.message(channel as u8, 0x80, key as u8, 0);
                }
            }
        }
    }

    /// Jumps to `position_us`. The sink is reset, then the instruments are brought to where the
    /// song has them there: the last program, each controller's last value, the channel pressure
    /// and the pitch bend before the new position, on each channel ([`Chase`]). Notes already
    /// sounding at the new position are not struck again.
    pub fn seek(&mut self, position_us: u64, sink: &mut impl MidiSink) {
        let position_us = position_us.min(self.song.duration_us);
        sink.reset();
        self.sounding = [[None; 128]; 16];
        let events = &self.song.events;
        let next = events.partition_point(|e| e.time_us < position_us);
        let not_note = |e: &&pm_song::Event| !matches!(e.command, 0x80 | 0x90 | 0xA0);
        self.chase.clear();
        for e in events[..next].iter().filter(not_note) {
            self.chase.hear(e.channel, e.command, e.data1, e.data2);
        }
        if self.chase.replay_all() {
            for e in events[..next].iter().filter(not_note) {
                sink.message(e.channel, e.command, e.data1, e.data2);
            }
        } else {
            self.chase.send(sink);
        }
        self.next = next;
        self.next_beat = self.song.tempo_map.next_beat(position_us);
        self.count_in = None;
        self.position_us = position_us;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pm_song::{DRUM_CHANNEL, Event, Part, Selector};

    #[derive(Default)]
    struct Recorder {
        sent: Vec<(u8, u8, u8)>,
        /// Every message whole: channel, command, data1, data2.
        full: Vec<[u8; 4]>,
        resets: usize,
        clicks: Vec<bool>,
    }

    impl MidiSink for Recorder {
        fn message(&mut self, channel: u8, command: u8, data1: u8, data2: u8) {
            self.sent.push((command, data1, 0));
            self.full.push([channel, command, data1, data2]);
        }
        fn reset(&mut self) {
            self.resets += 1;
        }
        fn click(&mut self, accent: bool) {
            self.clicks.push(accent);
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
    fn seek_restores_the_program_but_strikes_no_notes() {
        let mut seq = sequencer();
        let mut sink = Recorder::default();
        seq.seek(2_500, &mut sink);
        assert_eq!(sink.resets, 1);
        assert_eq!(sink.sent, vec![(0xC0, 7, 0)], "only the last program");
        sink.sent.clear();
        seq.advance(500, &Mutes::default(), &mut sink);
        assert_eq!(sink.sent, vec![(0x80, 62, 0)]);
    }

    fn on(channel: u8, time_us: u64, command: u8, data1: u8, data2: u8) -> Event {
        Event {
            channel,
            ..event(time_us, command, data1, data2)
        }
    }

    /// What a seek to `position_us` in a song of `events` sends.
    fn seek_sends(events: Vec<Event>, position_us: u64) -> Vec<[u8; 4]> {
        let song = Arc::new(Song {
            events,
            duration_us: 1_000_000,
            ..Song::default()
        });
        let parts = Arc::new(Parts::automatic(&song));
        let mut seq = Sequencer::new(song, parts);
        let mut sink = Recorder::default();
        seq.seek(position_us, &mut sink);
        assert_eq!(sink.resets, 1);
        sink.full
    }

    #[test]
    fn seek_sends_the_last_value_of_each_controller_and_bend() {
        let mut events = vec![on(2, 0, 0xC0, 5, 0), on(2, 0, 0xB0, 7, 90)];
        for i in 0..2_000u64 {
            events.push(on(2, 10 + i, 0xE0, (i % 128) as u8, 64));
            events.push(on(2, 10 + i, 0xB0, 11, (i % 100) as u8));
        }
        events.push(on(2, 5_000, 0xB0, 7, 80));
        events.push(on(2, 5_000, 0xD0, 33, 0));
        events.push(on(2, 5_000, 0x90, 60, 100));
        events.push(on(4, 6_000, 0xE0, 0, 70));
        events.push(on(4, 900_000, 0xE0, 0, 10));
        assert_eq!(
            seek_sends(events, 10_000),
            vec![
                [2, 0xC0, 5, 0],
                [2, 0xB0, 7, 80],
                [2, 0xB0, 11, 99],
                [2, 0xD0, 33, 0],
                [2, 0xE0, 79, 64],
                [4, 0xE0, 0, 70],
            ],
            "programs, then controllers by number, then pressure and bend; nothing after the position"
        );
    }

    #[test]
    fn seek_sends_the_bank_as_it_was_at_the_program_then_as_it_is() {
        let events = vec![
            on(0, 0, 0xB0, 0, 8),
            on(0, 0, 0xB0, 32, 1),
            on(0, 0, 0xC0, 20, 0),
            on(0, 10, 0xB0, 0, 0),
            on(1, 0, 0xC0, 3, 0),
            on(1, 10, 0xB0, 0, 121),
        ];
        assert_eq!(
            seek_sends(events, 100),
            vec![
                [0, 0xB0, 0, 8],
                [0, 0xB0, 32, 1],
                [0, 0xC0, 20, 0],
                [0, 0xB0, 0, 0],
                [1, 0xC0, 3, 0],
                [1, 0xB0, 0, 121],
            ]
        );
    }

    #[test]
    fn seek_keeps_the_pitch_bend_range_and_the_rpn_selection() {
        let events = vec![
            // Pitch-bend range: 12 semitones, then 7; and fine tuning, left selected.
            on(0, 0, 0xB0, 101, 0),
            on(0, 0, 0xB0, 100, 0),
            on(0, 0, 0xB0, 6, 12),
            on(0, 0, 0xB0, 38, 0),
            on(0, 10, 0xB0, 101, 0),
            on(0, 10, 0xB0, 100, 1),
            on(0, 10, 0xB0, 6, 70),
            on(0, 20, 0xB0, 101, 0),
            on(0, 20, 0xB0, 100, 0),
            on(0, 20, 0xB0, 6, 7),
            on(0, 30, 0xB0, 100, 1),
            on(0, 40, 0xE0, 0, 96),
            // A GS drum key's pitch, an NRPN, then the RPN selected again and set to null.
            on(9, 0, 0xB0, 99, 0x18),
            on(9, 0, 0xB0, 98, 38),
            on(9, 0, 0xB0, 6, 60),
            on(9, 10, 0xB0, 101, 127),
            on(9, 10, 0xB0, 100, 127),
        ];
        assert_eq!(
            seek_sends(events, 100),
            vec![
                [0, 0xB0, 101, 0],
                [0, 0xB0, 100, 0],
                [0, 0xB0, 6, 7],
                [0, 0xB0, 38, 0],
                [0, 0xB0, 101, 0],
                [0, 0xB0, 100, 1],
                [0, 0xB0, 6, 70],
                [0, 0xB0, 101, 0],
                [0, 0xB0, 100, 1],
                [0, 0xE0, 0, 96],
                [9, 0xB0, 99, 0x18],
                [9, 0xB0, 98, 38],
                [9, 0xB0, 6, 60],
                [9, 0xB0, 99, 0x18],
                [9, 0xB0, 98, 38],
                [9, 0xB0, 101, 127],
                [9, 0xB0, 100, 127],
            ],
            "each parameter's last data, then the selection as the song left it"
        );
    }

    #[test]
    fn reset_all_controllers_forgets_what_it_resets() {
        let events = vec![
            on(0, 0, 0xB0, 7, 90),
            on(0, 0, 0xB0, 11, 50),
            on(0, 0, 0xB0, 64, 127),
            on(0, 0, 0xE0, 0, 90),
            on(0, 0, 0xB0, 101, 0),
            on(0, 0, 0xB0, 100, 0),
            on(0, 0, 0xB0, 6, 12),
            on(0, 10, 0xB0, 121, 0),
            on(0, 20, 0xB0, 1, 30),
        ];
        assert_eq!(
            seek_sends(events, 100),
            vec![
                [0, 0xB0, 1, 30],
                [0, 0xB0, 7, 90],
                [0, 0xB0, 101, 0],
                [0, 0xB0, 100, 0],
                [0, 0xB0, 6, 12],
                [0, 0xB0, 101, 127],
                [0, 0xB0, 100, 127],
            ],
            "volume and the bend range stay; expression, sustain, bend and the selection go"
        );
    }

    #[test]
    fn data_increment_makes_a_seek_send_everything_in_order() {
        let events = vec![
            on(0, 0, 0xB0, 101, 0),
            on(0, 0, 0xB0, 100, 0),
            on(0, 0, 0xB0, 6, 2),
            on(0, 10, 0xB0, 96, 0),
            on(0, 20, 0xE0, 0, 64),
            on(0, 30, 0xE0, 0, 70),
        ];
        let sent = seek_sends(events.clone(), 100);
        let all: Vec<[u8; 4]> = events
            .iter()
            .map(|e| [e.channel, e.command, e.data1, e.data2])
            .collect();
        assert_eq!(sent, all);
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
    fn a_muted_drum_key_is_not_struck_and_is_cut_when_muted_mid_note() {
        let drum = |time_us, command, key| Event {
            channel: DRUM_CHANNEL,
            ..event(time_us, command, key, 100)
        };
        let song = Arc::new(Song {
            events: vec![
                drum(0, 0x90, 36),
                drum(0, 0x90, 38),
                event(0, 0x90, 36, 100),
                drum(1_000, 0x80, 36),
                drum(1_000, 0x80, 38),
                event(1_000, 0x80, 36, 0),
            ],
            duration_us: 1_000,
            ..Song::default()
        });
        let parts = Arc::new(Parts::automatic(&song));
        let mut seq = Sequencer::new(song, parts);
        let mut sink = Recorder::default();
        let mutes = Mutes::default();
        mutes.set_drum_key(36, true);
        seq.advance(0, &mutes, &mut sink);
        assert_eq!(
            sink.full,
            vec![[DRUM_CHANNEL, 0x90, 38, 100], [0, 0x90, 36, 100]],
            "the drum's 36 is left out, the melodic 36 is not"
        );
        sink.full.clear();
        mutes.set_drum_key(38, true);
        seq.silence_muted(&mutes, &mut sink);
        assert_eq!(sink.full, vec![[DRUM_CHANNEL, 0x80, 38, 0]]);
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

    #[test]
    fn a_count_in_clicks_a_bar_before_the_song_moves() {
        // No tempo map: four beats at 120 bpm, half a second each.
        let mut seq = sequencer();
        let mut sink = Recorder::default();
        let mutes = Mutes::default();
        seq.start_count_in();
        assert_eq!(seq.counting_in(), 4);
        seq.advance(0, &mutes, &mut sink);
        assert_eq!(sink.clicks, vec![true], "the first at once, accented");
        seq.advance(1_000_000, &mutes, &mut sink);
        assert_eq!(sink.clicks, vec![true, false, false], "at 0.5 s and 1 s");
        assert_eq!(seq.position_us(), 0);
        assert!(sink.sent.is_empty(), "the song waits");
        assert_eq!(seq.counting_in(), 1);
        seq.advance(1_000_100, &mutes, &mut sink);
        assert_eq!(sink.clicks, vec![true, false, false, false]);
        assert_eq!(seq.counting_in(), 0);
        assert_eq!(
            seq.position_us(),
            100,
            "the time past the bar plays the song"
        );
        assert_eq!(sink.sent.len(), 2);
    }

    #[test]
    fn a_count_in_goes_at_the_speed() {
        let mut seq = sequencer();
        let mut sink = Recorder::default();
        seq.set_speed(50);
        seq.start_count_in();
        seq.advance(999_999, &Mutes::default(), &mut sink);
        assert_eq!(
            sink.clicks.len(),
            1,
            "half speed: the second click is 1 s away"
        );
        seq.advance(1, &Mutes::default(), &mut sink);
        assert_eq!(sink.clicks.len(), 2);
    }

    #[test]
    fn the_metronome_clicks_every_beat_and_accents_bars() {
        let beat = |time_us, bar, beat| pm_song::Beat {
            time_us,
            bar,
            beat,
            beats_in_bar: 2,
        };
        let mut song = (*song()).clone();
        song.tempo_map.beats = vec![beat(0, 0, 0), beat(1_000, 0, 1), beat(2_000, 1, 0)];
        let song = Arc::new(song);
        let parts = Arc::new(Parts::automatic(&song));
        let mut seq = Sequencer::new(song, parts);
        let mut sink = Recorder::default();
        let mutes = Mutes::default();
        seq.advance(0, &mutes, &mut sink);
        assert!(sink.clicks.is_empty(), "off until turned on");
        seq.set_metronome(true);
        seq.advance(2_500, &mutes, &mut sink);
        assert_eq!(sink.clicks, vec![false, true]);
        sink.clicks.clear();
        seq.seek(500, &mut sink);
        seq.advance(600, &mutes, &mut sink);
        assert_eq!(sink.clicks, vec![false], "from the beat after the seek");
    }
}
