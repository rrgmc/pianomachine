//! What a song is: a Standard MIDI File read into a timeline the player and the display share.
//!
//! A [`Song`] holds two views of the same file, both in microseconds from the start:
//!
//! * [`Song::events`]: every channel message, merged across tracks and sorted, which is what the
//!   sequencer sends to the synthesizer;
//! * [`Song::notes`]: note-on/note-off pairs, sorted by start, which is what the display draws.
//!
//! Ticks are converted once, at load, through the file's tempo map, so nothing downstream needs to
//! know about ticks or tempo; the tempo map is kept as beats and bars for the metronome, and a
//! KAR or MIDI file's words as timed [`LyricLine`]s. [`Parts`] split a song into what the player
//! toggles; [`Fix`]es and [`Song::transpose`] are a package's corrections, applied in memory when
//! a song is loaded.

mod fixes;
mod lyrics;
mod parts;
mod tempo;

use std::path::Path;

pub use fixes::{
    BEND_CENTER, CC_BANK_SELECT_LSB, CC_BANK_SELECT_MSB, CHANNELS, FIRST_KIT_BANK, Fix,
    RECENTER_GAP_US, automatic_fixes,
};
pub use lyrics::{LyricLine, LyricsHints, SYLLABLE_DIVIDER, Syllable, is_known_encoding};
pub use parts::{GM_PROGRAMS, MAX_PARTS, NO_PART, Part, Parts, Selector, suggest_parts};
pub use tempo::{Beat, DEFAULT_US_PER_QUARTER, Tempo, TempoMap, TimeSignature};

use midly::{MidiMessage, Smf, TrackEventKind};

use crate::tempo::TickClock;

/// The General MIDI percussion channel (channel 10, zero-based 9).
pub const DRUM_CHANNEL: u8 = 9;

/// Why a file could not be read as a song.
#[derive(Debug, thiserror::Error)]
pub enum SongError {
    /// The file could not be read.
    #[error("cannot read the file: {0}")]
    Io(#[from] std::io::Error),
    /// The bytes are not a MIDI file `midly` can parse.
    #[error("not a readable MIDI file: {0}")]
    Parse(#[from] midly::Error),
    /// The file parsed but plays no notes.
    #[error("the file has no notes")]
    NoNotes,
}

/// One channel message at a moment of the song, in the shape a synthesizer takes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    /// Microseconds from the start of the song.
    pub time_us: u64,
    /// MIDI channel, 0–15.
    pub channel: u8,
    /// Status high nibble: `0x80` note off, `0x90` note on, `0xA0` key pressure, `0xB0`
    /// controller, `0xC0` program, `0xD0` channel pressure, `0xE0` pitch bend.
    pub command: u8,
    /// First data byte.
    pub data1: u8,
    /// Second data byte (0 where the message has one data byte).
    pub data2: u8,
    /// Index of the track the event came from.
    pub track: u16,
}

impl Event {
    /// Whether this is a note-on with a non-zero velocity.
    pub fn is_note_on(&self) -> bool {
        self.command == 0x90 && self.data2 > 0
    }

    /// Whether this ends a note: a note-off, or a note-on with velocity zero.
    pub fn is_note_off(&self) -> bool {
        self.command == 0x80 || (self.command == 0x90 && self.data2 == 0)
    }
}

/// A sounding note, from its note-on to its note-off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Note {
    /// Start, in microseconds from the start of the song.
    pub start_us: u64,
    /// End, in microseconds from the start of the song.
    pub end_us: u64,
    /// MIDI key number, 0–127 (60 is middle C).
    pub key: u8,
    /// Note-on velocity, 1–127.
    pub velocity: u8,
    /// MIDI channel, 0–15.
    pub channel: u8,
    /// Index of the track the note came from.
    pub track: u16,
}

/// A MIDI file read into a timeline.
#[derive(Debug, Clone, Default)]
pub struct Song {
    /// Every channel message, sorted by time.
    pub events: Vec<Event>,
    /// Every note, sorted by start.
    pub notes: Vec<Note>,
    /// Microseconds from the start to the last event or note end.
    pub duration_us: u64,
    /// The longest note, used to find notes still sounding at a moment without scanning all.
    pub longest_note_us: u64,
    /// Events dropped because they came after [`MAX_SILENCE_US`] of nothing: debris of a
    /// damaged track rather than music.
    pub discarded_events: usize,
    /// Tempo changes, time signatures, and every beat up to the end, for the count-in and the
    /// metronome.
    pub tempo_map: TempoMap,
    /// The words, in lines of timed syllables; empty when the file has none.
    pub lyrics: Vec<LyricLine>,
    /// Whether the file spaces every syllable of its words or none, so nothing in it says where a
    /// word ends and its syllables are drawn apart on a [`SYLLABLE_DIVIDER`].
    pub lyrics_divided: bool,
    /// Whether the file marks where its lines of words break, rather than leaving them inferred.
    pub lyrics_marked: bool,
    /// Each track's name, decoded as the words are; `None` for a track without one.
    pub track_names: Vec<Option<String>>,
}

/// The longest silence a song may contain. Everything after a longer one is dropped: in the
/// corpus such events are a damaged track's debris, hours past the real end of the song.
pub const MAX_SILENCE_US: u64 = 5 * 60 * 1_000_000;

/// Drops every event after the first silence longer than [`MAX_SILENCE_US`] once the music has
/// started, returning how many were dropped. A long wait before the first note is left alone:
/// the corpus has a real song that starts eight minutes in.
fn cut_after_long_silence(events: &mut Vec<Event>) -> usize {
    let first_note = events.iter().position(Event::is_note_on).unwrap_or(0);
    let cut = events[first_note..]
        .windows(2)
        .position(|w| w[1].time_us - w[0].time_us > MAX_SILENCE_US)
        .map_or(events.len(), |i| first_note + i + 1);
    let dropped = events.len() - cut;
    events.truncate(cut);
    dropped
}

impl Song {
    /// Reads a song from a file.
    pub fn load(path: &Path) -> Result<Self, SongError> {
        let bytes = std::fs::read(path)?;
        Self::from_bytes(&bytes)
    }

    /// Reads a song from the bytes of a MIDI file.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SongError> {
        Self::from_bytes_with_lyrics(bytes, LyricsHints::default())
    }

    /// The encoding the lyrics of the MIDI file in `bytes` are decoded in, as `hints` and detection
    /// decide it: its `encoding_rs` name, such as `windows-1252`, `UTF-8` or `Shift_JIS`; a file
    /// without text is `UTF-8`. For surveys of a corpus: [`Song::from_bytes_with_lyrics`] decides
    /// the same way.
    pub fn lyrics_encoding(bytes: &[u8], hints: LyricsHints) -> Result<&'static str, SongError> {
        let smf = Smf::parse(bytes)?;
        Ok(lyrics::encoding_of(&smf, hints))
    }

    /// Reads a song from the bytes of a MIDI file, decoding its lyrics as `hints` say: in their
    /// declared encoding when it names one, else detected, the guess hinted by their language.
    /// Default hints detect as [`Song::from_bytes`] does.
    pub fn from_bytes_with_lyrics(bytes: &[u8], hints: LyricsHints) -> Result<Self, SongError> {
        let smf = Smf::parse(bytes)?;
        let clock = TickClock::new(&smf);

        // Merge the tracks on absolute ticks.
        let mut raw: Vec<(u64, Event)> = Vec::new();
        for (track_index, track) in smf.tracks.iter().enumerate() {
            let track_index = u16::try_from(track_index).unwrap_or(u16::MAX);
            let mut tick: u64 = 0;
            for event in track {
                tick += u64::from(event.delta.as_int());
                if let TrackEventKind::Midi { channel, message } = event.kind {
                    let (command, data1, data2) = encode(message);
                    raw.push((
                        tick,
                        Event {
                            time_us: 0,
                            channel: channel.as_int(),
                            command,
                            data1,
                            data2,
                            track: track_index,
                        },
                    ));
                }
            }
        }
        // At the same tick: note-offs first, so a note struck again is not cut by its own end;
        // then controllers and programs, so a note-on sounds with them already applied.
        raw.sort_by_key(|(tick, e)| (*tick, order(e)));

        let mut events: Vec<Event> = raw
            .into_iter()
            .map(|(tick, mut e)| {
                e.time_us = clock.micros(tick);
                e
            })
            .collect();
        let discarded_events = cut_after_long_silence(&mut events);
        events.shrink_to_fit();

        let notes = pair_notes(&events);
        if notes.is_empty() {
            return Err(SongError::NoNotes);
        }
        let last_event = events.last().map_or(0, |e| e.time_us);
        let last_note = notes.iter().map(|n| n.end_us).max().unwrap_or(0);
        let longest_note_us = notes
            .iter()
            .map(|n| n.end_us - n.start_us)
            .max()
            .unwrap_or(0);
        let duration_us = last_event.max(last_note);
        let lyrics = lyrics::read(&smf, |tick| clock.micros(tick), hints);
        Ok(Self {
            events,
            notes,
            duration_us,
            longest_note_us,
            discarded_events,
            tempo_map: tempo::read(&smf, &clock, duration_us),
            lyrics: lyrics.lines,
            lyrics_divided: lyrics.divided,
            lyrics_marked: lyrics.marked,
            track_names: lyrics.track_names,
        })
    }

    /// The lowest and highest key played on the melodic (non-drum) channels, if any.
    pub fn melodic_key_range(&self) -> Option<(u8, u8)> {
        let mut keys = self
            .notes
            .iter()
            .filter(|n| n.channel != DRUM_CHANNEL)
            .map(|n| n.key);
        let first = keys.next()?;
        Some(keys.fold((first, first), |(lo, hi), k| (lo.min(k), hi.max(k))))
    }

    /// As [`Song::melodic_key_range`], leaving out stray keys at either end: a few notes (at most
    /// [`Song::STRAY_PERCENT`] of the melodic ones) an octave or more away from every other note,
    /// such as a handful of key-0 notes a broken file puts in one part. The keyboard is fitted to
    /// this, so a stray note does not leave octaves of it empty for the whole song.
    pub fn shown_key_range(&self) -> Option<(u8, u8)> {
        let mut counts = [0u32; 128];
        let mut total = 0u32;
        for n in self.notes.iter().filter(|n| n.channel != DRUM_CHANNEL) {
            counts[usize::from(n.key.min(127))] += 1;
            total += 1;
        }
        let played: Vec<(u8, u32)> = (0..128u8)
            .zip(counts)
            .filter(|&(_, count)| count > 0)
            .collect();
        let few = |count: u32| count * 100 <= total * Self::STRAY_PERCENT;
        let mut lo = 0;
        let mut dropped = 0;
        for i in 0..played.len().saturating_sub(1) {
            dropped += played[i].1;
            if !few(dropped) {
                break;
            }
            if played[i + 1].0 - played[i].0 >= Self::STRAY_GAP {
                lo = i + 1;
            }
        }
        let mut hi = played.len().checked_sub(1)?;
        dropped = 0;
        for i in (lo + 1..played.len()).rev() {
            dropped += played[i].1;
            if !few(dropped) {
                break;
            }
            if played[i].0 - played[i - 1].0 >= Self::STRAY_GAP {
                hi = i - 1;
            }
        }
        Some((played[lo].0, played[hi].0))
    }

    /// Most of the melodic notes, in percent, [`Song::shown_key_range`] leaves out at each end.
    pub const STRAY_PERCENT: u32 = 1;

    /// The fewest semitones between stray keys and the rest: an octave.
    pub const STRAY_GAP: u8 = 12;

    /// Shifts every melodic (non-drum) note by `semitones`, clamping keys to 0–127. Events and notes
    /// keep their indices, so [`Parts`] worked out before (on the file's own keys, which selectors
    /// name) stay valid.
    pub fn transpose(&mut self, semitones: i8) {
        if semitones == 0 {
            return;
        }
        let shift = |key: u8| (i16::from(key) + i16::from(semitones)).clamp(0, 127) as u8;
        for e in &mut self.events {
            if e.channel != DRUM_CHANNEL && matches!(e.command, 0x80 | 0x90 | 0xA0) {
                e.data1 = shift(e.data1);
            }
        }
        for n in &mut self.notes {
            if n.channel != DRUM_CHANNEL {
                n.key = shift(n.key);
            }
        }
    }

    /// The notes that sound at some point in `[from_us, to_us)`, in start order, each with its
    /// index in [`Song::notes`].
    pub fn notes_between(&self, from_us: u64, to_us: u64) -> impl Iterator<Item = (usize, &Note)> {
        // Notes are sorted by start: nothing starting before `from - longest` can still sound.
        let earliest = from_us.saturating_sub(self.longest_note_us);
        let first = self.notes.partition_point(|n| n.start_us < earliest);
        self.notes[first..]
            .iter()
            .enumerate()
            .map(move |(i, n)| (first + i, n))
            .take_while(move |(_, n)| n.start_us < to_us)
            .filter(move |(_, n)| n.end_us > from_us)
    }
}

/// Sort rank of an event among others at the same tick.
fn order(e: &Event) -> u8 {
    if e.is_note_off() {
        0
    } else if e.is_note_on() {
        2
    } else {
        1
    }
}

/// A `midly` message as status nibble and two data bytes.
fn encode(message: MidiMessage) -> (u8, u8, u8) {
    match message {
        MidiMessage::NoteOff { key, vel } => (0x80, key.as_int(), vel.as_int()),
        MidiMessage::NoteOn { key, vel } => (0x90, key.as_int(), vel.as_int()),
        MidiMessage::Aftertouch { key, vel } => (0xA0, key.as_int(), vel.as_int()),
        MidiMessage::Controller { controller, value } => {
            (0xB0, controller.as_int(), value.as_int())
        }
        MidiMessage::ProgramChange { program } => (0xC0, program.as_int(), 0),
        MidiMessage::ChannelAftertouch { vel } => (0xD0, vel.as_int(), 0),
        MidiMessage::PitchBend { bend } => {
            let v = bend.0.as_int();
            // The low and high seven bits, each below 0x80 by construction.
            (0xE0, (v & 0x7F) as u8, (v >> 7) as u8)
        }
    }
}

/// Pairs note-ons with note-offs. A key struck again before it was released ends the earlier
/// note; notes never released end with the song.
fn pair_notes(events: &[Event]) -> Vec<Note> {
    let mut open: [[Option<(u64, u8, u16)>; 128]; 16] = [[None; 128]; 16];
    let mut notes = Vec::new();
    let end = events.last().map_or(0, |e| e.time_us);
    for e in events {
        let slot = &mut open[usize::from(e.channel & 0x0F)][usize::from(e.data1 & 0x7F)];
        if e.is_note_on() {
            if let Some((start, velocity, track)) = slot.take() {
                notes.push(note(start, e.time_us, e, velocity, track));
            }
            *slot = Some((e.time_us, e.data2, e.track));
        } else if e.is_note_off()
            && let Some((start, velocity, track)) = slot.take()
        {
            notes.push(note(start, e.time_us, e, velocity, track));
        }
    }
    for (channel, keys) in open.iter().enumerate() {
        for (key, slot) in keys.iter().enumerate() {
            if let Some((start, velocity, track)) = *slot {
                notes.push(Note {
                    start_us: start,
                    end_us: end.max(start),
                    key: key as u8,
                    velocity,
                    channel: channel as u8,
                    track,
                });
            }
        }
    }
    notes.sort_by_key(|n| (n.start_us, n.key));
    notes
}

fn note(start: u64, end: u64, e: &Event, velocity: u8, track: u16) -> Note {
    Note {
        start_us: start,
        end_us: end,
        key: e.data1,
        velocity,
        channel: e.channel,
        track,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use midly::num::{u4, u7, u15, u24, u28};
    use midly::{Format, Header, MetaMessage, Timing, TrackEvent};

    fn midi(channel: u8, delta: u32, message: MidiMessage) -> TrackEvent<'static> {
        TrackEvent {
            delta: u28::new(delta),
            kind: TrackEventKind::Midi {
                channel: u4::new(channel),
                message,
            },
        }
    }

    fn on(channel: u8, delta: u32, key: u8) -> TrackEvent<'static> {
        midi(
            channel,
            delta,
            MidiMessage::NoteOn {
                key: u7::new(key),
                vel: u7::new(100),
            },
        )
    }

    fn off(channel: u8, delta: u32, key: u8) -> TrackEvent<'static> {
        midi(
            channel,
            delta,
            MidiMessage::NoteOff {
                key: u7::new(key),
                vel: u7::new(0),
            },
        )
    }

    fn tempo(delta: u32, us_per_beat: u32) -> TrackEvent<'static> {
        TrackEvent {
            delta: u28::new(delta),
            kind: TrackEventKind::Meta(MetaMessage::Tempo(u24::new(us_per_beat))),
        }
    }

    fn signature(delta: u32, numerator: u8, denominator_pow: u8) -> TrackEvent<'static> {
        TrackEvent {
            delta: u28::new(delta),
            kind: TrackEventKind::Meta(MetaMessage::TimeSignature(
                numerator,
                denominator_pow,
                24,
                8,
            )),
        }
    }

    fn bytes(tracks: Vec<Vec<TrackEvent<'static>>>) -> Vec<u8> {
        let smf = Smf {
            header: Header::new(Format::Parallel, Timing::Metrical(u15::new(480))),
            tracks,
        };
        let mut out = Vec::new();
        smf.write_std(&mut out).expect("write");
        out
    }

    #[test]
    fn converts_ticks_through_tempo_changes() {
        // 480 ticks per beat; 120 bpm for one beat, then 60 bpm.
        let song = Song::from_bytes(&bytes(vec![
            vec![tempo(0, 500_000), tempo(480, 1_000_000)],
            vec![on(0, 0, 60), off(0, 480, 60), on(0, 0, 62), off(0, 480, 62)],
        ]))
        .expect("song");
        let starts: Vec<_> = song.notes.iter().map(|n| (n.start_us, n.end_us)).collect();
        assert_eq!(starts, vec![(0, 500_000), (500_000, 1_500_000)]);
        assert_eq!(song.duration_us, 1_500_000);
    }

    #[test]
    fn restruck_key_at_the_same_tick_is_not_cut() {
        let song = Song::from_bytes(&bytes(vec![vec![
            on(0, 0, 60),
            on(0, 480, 60),
            off(0, 0, 60),
            off(0, 480, 60),
        ]]))
        .expect("song");
        assert_eq!(song.notes.len(), 2);
        assert_eq!(song.notes[1].start_us, 500_000);
        assert_eq!(song.notes[1].end_us, 1_000_000);
    }

    #[test]
    fn unreleased_note_ends_with_the_song() {
        let song = Song::from_bytes(&bytes(vec![vec![
            on(0, 0, 60),
            on(1, 960, 64),
            off(1, 0, 64),
        ]]))
        .expect("song");
        let held = song.notes.iter().find(|n| n.key == 60).expect("note");
        assert_eq!(held.end_us, 1_000_000);
    }

    #[test]
    fn events_after_a_long_silence_are_dropped() {
        // 120 bpm: 480 ticks is half a second, so 1_000 beats is 500 s of nothing.
        let song = Song::from_bytes(&bytes(vec![vec![
            on(0, 0, 60),
            off(0, 480, 60),
            on(0, 480_000, 62),
            off(0, 480, 62),
        ]]))
        .expect("song");
        assert_eq!(song.notes.len(), 1);
        assert_eq!(song.discarded_events, 2);
        assert_eq!(song.duration_us, 500_000);
    }

    #[test]
    fn a_long_wait_before_the_first_note_is_kept() {
        let song = Song::from_bytes(&bytes(vec![vec![
            tempo(0, 500_000),
            on(0, 480_000, 60),
            off(0, 480, 60),
        ]]))
        .expect("song");
        assert_eq!(song.notes.len(), 1);
        assert_eq!(song.discarded_events, 0);
    }

    #[test]
    fn a_file_without_notes_is_refused() {
        let result = Song::from_bytes(&bytes(vec![vec![tempo(0, 500_000)]]));
        assert!(matches!(result, Err(SongError::NoNotes)));
    }

    #[test]
    fn notes_between_finds_long_notes_still_sounding() {
        let song = Song::from_bytes(&bytes(vec![vec![
            on(0, 0, 48),
            on(0, 480, 60),
            off(0, 240, 60),
            off(0, 1200, 48),
        ]]))
        .expect("song");
        let keys: Vec<_> = song
            .notes_between(1_000_000, 1_100_000)
            .map(|(i, n)| (i, n.key))
            .collect();
        assert_eq!(keys, vec![(0, 48)]);
        assert_eq!(song.melodic_key_range(), Some((48, 60)));
        assert_eq!(song.shown_key_range(), Some((48, 60)));
    }

    /// A song of `body` notes from key 48 to 72 and `stray` notes on each of `extra`.
    fn song_with_strays(body: u32, extra: &[(u8, u32)]) -> Song {
        let mut events = Vec::new();
        for i in 0..body {
            let key = 48 + (i % 25) as u8;
            events.push(on(0, 0, key));
            events.push(off(0, 240, key));
        }
        for &(key, count) in extra {
            for _ in 0..count {
                events.push(on(1, 0, key));
                events.push(off(1, 240, key));
            }
        }
        Song::from_bytes(&bytes(vec![events])).expect("song")
    }

    #[test]
    fn a_few_far_notes_are_left_out_of_the_shown_range() {
        let song = song_with_strays(1000, &[(0, 6), (120, 3)]);
        assert_eq!(song.melodic_key_range(), Some((0, 120)));
        assert_eq!(song.shown_key_range(), Some((48, 72)));
    }

    #[test]
    fn near_or_many_notes_stay_in_the_shown_range() {
        // Within an octave of the rest: kept, however few.
        let near = song_with_strays(1000, &[(40, 1)]);
        assert_eq!(near.shown_key_range(), Some((40, 72)));
        // Far, but more than one percent of the notes: a real part, kept.
        let many = song_with_strays(1000, &[(20, 30)]);
        assert_eq!(many.shown_key_range(), Some((20, 72)));
        // Two keys, each the other's outlier: neither is dropped.
        let pair = song_with_strays(0, &[(30, 1), (90, 1)]);
        assert_eq!(pair.shown_key_range(), Some((30, 90)));
    }

    #[test]
    fn transposing_moves_melodic_keys_and_leaves_drums_and_indices() {
        let mut song = Song::from_bytes(&bytes(vec![vec![
            on(0, 0, 60),
            on(9, 0, 36),
            on(1, 0, 125),
            off(0, 480, 60),
            off(9, 0, 36),
            off(1, 0, 125),
        ]]))
        .expect("song");
        let order: Vec<_> = song.notes.iter().map(|n| n.channel).collect();
        song.transpose(5);
        let keys: Vec<_> = song.notes.iter().map(|n| (n.channel, n.key)).collect();
        assert_eq!(
            song.notes.iter().map(|n| n.channel).collect::<Vec<_>>(),
            order
        );
        assert!(keys.contains(&(0, 65)) && keys.contains(&(9, 36)) && keys.contains(&(1, 127)));
        let event_keys: Vec<_> = song.events.iter().map(|e| (e.channel, e.data1)).collect();
        assert!(event_keys.contains(&(0, 65)) && event_keys.contains(&(9, 36)));
        song.transpose(-70);
        assert!(song.notes.iter().any(|n| n.channel == 0 && n.key == 0));
    }

    #[test]
    fn keeps_tempo_changes_time_signatures_and_beats() {
        // 4/4 at 120 bpm for one bar, then 3/4 at 60 bpm; the song lasts six seconds.
        let song = Song::from_bytes(&bytes(vec![
            vec![
                tempo(0, 500_000),
                signature(0, 4, 2),
                tempo(1920, 1_000_000),
                signature(0, 3, 2),
            ],
            vec![on(0, 0, 60), off(0, 1920 + 1920, 60)],
        ]))
        .expect("song");
        let map = &song.tempo_map;
        assert_eq!(song.duration_us, 6_000_000);
        assert_eq!(
            map.tempos,
            vec![
                Tempo {
                    time_us: 0,
                    us_per_quarter: 500_000
                },
                Tempo {
                    time_us: 2_000_000,
                    us_per_quarter: 1_000_000
                },
            ]
        );
        assert_eq!(map.time_signatures.len(), 2);
        assert_eq!(map.time_signatures[1].bar, 1);
        assert_eq!(map.time_signatures[1].time_us, 2_000_000);
        assert_eq!(map.time_signatures[1].numerator, 3);
        let beats: Vec<_> = map
            .beats
            .iter()
            .map(|b| (b.time_us / 1000, b.bar, b.beat))
            .collect();
        assert_eq!(
            beats,
            vec![
                (0, 0, 0),
                (500, 0, 1),
                (1000, 0, 2),
                (1500, 0, 3),
                (2000, 1, 0),
                (3000, 1, 1),
                (4000, 1, 2),
                (5000, 2, 0),
                (6000, 2, 1),
            ]
        );
        assert_eq!(map.tempo_at(2_500_000).bpm(), 60.0);
        assert_eq!(map.count_in_at(0), (4, 500_000));
        assert_eq!(map.count_in_at(3_200_000), (3, 1_000_000));
        assert_eq!(map.next_beat(1_200_000), 3);
    }

    #[test]
    fn a_file_without_a_signature_counts_four_four() {
        let song =
            Song::from_bytes(&bytes(vec![vec![on(0, 0, 60), off(0, 1920, 60)]])).expect("song");
        let map = &song.tempo_map;
        assert_eq!(map.time_signatures[0].numerator, 4);
        assert_eq!(map.beats.len(), 5, "beats 0 to 4 of 2 s at 120 bpm");
        assert!(map.beats[4].is_downbeat());
    }

    #[test]
    fn a_signature_in_eighths_beats_in_eighths() {
        let song = Song::from_bytes(&bytes(vec![
            vec![signature(0, 6, 3)],
            vec![on(0, 0, 60), off(0, 1440, 60)],
        ]))
        .expect("song");
        let beats = &song.tempo_map.beats;
        assert_eq!(beats[1].time_us, 250_000);
        assert_eq!(beats[6].bar, 1);
        assert_eq!(beats[6].time_us, 1_500_000);
    }
}
