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
//! a song is loaded. Each note carries its [`Bend`], how its channel's pitch bend moves it while
//! it sounds.

mod bend;
pub mod chords;
mod fixes;
mod key_estimate;
mod looping;
mod lyrics;
mod parts;
mod tempo;

use std::path::Path;

pub use bend::{Bend, BendPoint, BentKey};
pub use chords::{
    Agreement, Chord, ChordKind, ChordRating, ChordSpan, ChordSymbol, Detector, Gate, RatedChord,
    RatedChords, Windows, agreement, chord_at, chord_score, detect_parts, name_held, rate_chords,
    read_chart, read_symbol, struck_parts,
};
pub use fixes::{
    BEND_CENTER, CC_BANK_SELECT_LSB, CC_BANK_SELECT_MSB, CC_VOLUME, CHANNELS, FIRST_KIT_BANK, Fix,
    RECENTER_GAP_US, automatic_fixes, silent_channels, suggested_fixes,
};
pub use key_estimate::{MAJOR_PROFILE, MINOR_PROFILE, estimate_key};
pub use looping::LOOP_LEAD_US;
pub use lyrics::{
    ChordMark, LyricLine, LyricsHints, SYLLABLE_DIVIDER, Syllable, is_known_encoding,
};
pub use parts::{
    GM_PROGRAMS, MAX_PARTS, NO_PART, Part, Parts, Selector, family_order, suggest_parts,
};
pub use tempo::{Beat, DEFAULT_US_PER_QUARTER, KeySignature, Tempo, TempoMap, TimeSignature};

use midly::{MidiMessage, Smf, TrackEventKind};

use crate::tempo::TickClock;

/// The General MIDI percussion channel (channel 10, zero-based 9).
pub const DRUM_CHANNEL: u8 = 9;

/// The drum parts General MIDI starts with, one bit per channel: [`DRUM_CHANNEL`] alone.
pub const GM_DRUM_CHANNELS: u16 = 1 << DRUM_CHANNEL;

/// The [`Event::command`] of a drum part change, from Roland GS's "Use for Rhythm Part" SysEx
/// (`F0 41 dev 42 12 40 1x 15 vv sum F7`): the event's channel becomes a drum part when `data1` is
/// 1 or 2 (drum map 1 or 2), and a melodic one when it is 0. A GS Reset or a GM System On puts the
/// parts back as General MIDI has them, as such events. Only changes are kept, so a file that
/// names channel 10 drums again has none. Not a MIDI status: a sink sends it as the SysEx, or
/// tells its synthesizer.
pub const DRUM_PART: u8 = 0xF0;

/// Whether `channel` has its bit in `drums`, a mask such as [`Song::drum_channels`].
pub fn is_drums(drums: u16, channel: u8) -> bool {
    drums & (1 << (channel & 0x0F)) != 0
}

/// The GS "Use for Rhythm Part" SysEx for `channel` and `map` ([`DRUM_PART`]'s `data1`), `F0` to
/// `F7`, to device 10h: what a [`DRUM_PART`] event is sent as on a MIDI port.
pub fn drum_part_sysex(channel: u8, map: u8) -> [u8; 11] {
    let part = gs_channel_part(channel & 0x0F);
    let body = [0x40, 0x10 | part, 0x15, map.min(2)];
    let sum = body.iter().map(|&b| u32::from(b)).sum::<u32>();
    let checksum = ((128 - sum % 128) % 128) as u8;
    [
        0xF0, ROLAND, 0x10, 0x42, 0x12, body[0], body[1], body[2], body[3], checksum, 0xF7,
    ]
}

/// Roland's manufacturer ID, the byte after a SysEx's `F0`.
const ROLAND: u8 = 0x41;

/// What a SysEx does to the drum parts ([`drum_part_change`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrumPartChange {
    /// GS "Use for Rhythm Part": a channel becomes a drum part, or a melodic one.
    Part {
        /// The channel, 0–15.
        channel: u8,
        /// Drum map 1 or 2, or 0 for melodic.
        map: u8,
    },
    /// GS Reset, GM System On or GM2 System On: the parts go back as General MIDI has them, drums
    /// on [`DRUM_CHANNEL`] alone.
    Reset,
}

impl DrumPartChange {
    /// `drums`, a mask such as [`Song::drum_channels`], after this change.
    pub fn apply(self, drums: u16) -> u16 {
        match self {
            Self::Part { channel, map } => {
                let bit = 1 << (channel & 0x0F);
                if map != 0 { drums | bit } else { drums & !bit }
            }
            Self::Reset => GM_DRUM_CHANNELS,
        }
    }
}

/// What a SysEx, from its `F0` (or from the byte after it, as `midly` gives a file's), does to the
/// drum parts, if anything. Any device ID; the checksum is not checked.
pub fn drum_part_change(sysex: &[u8]) -> Option<DrumPartChange> {
    let data = sysex.strip_prefix(&[0xF0]).unwrap_or(sysex);
    match *data {
        // GS DT1 to address 40 1x 15: part x's rhythm mode.
        [ROLAND, _, 0x42, 0x12, 0x40, part, 0x15, map, ..] if part & 0xF0 == 0x10 => {
            Some(DrumPartChange::Part {
                channel: gs_part_channel(part & 0x0F),
                map: map.min(2),
            })
        }
        // GS Reset: 40 00 7F 00.
        [ROLAND, _, 0x42, 0x12, 0x40, 0x00, 0x7F, 0x00, ..] => Some(DrumPartChange::Reset),
        // GM System On (09 01) and GM2 System On (09 03), universal non-real-time.
        [0x7E, _, 0x09, 0x01 | 0x03, ..] => Some(DrumPartChange::Reset),
        _ => None,
    }
}

/// The drum part changes a SysEx makes, as `(channel, map)` pairs with [`DRUM_PART`]'s meaning: a
/// reset sets all sixteen.
fn drum_parts(data: &[u8]) -> Vec<(u8, u8)> {
    match drum_part_change(data) {
        Some(DrumPartChange::Part { channel, map }) => vec![(channel, map)],
        Some(DrumPartChange::Reset) => (0..16u8)
            .map(|c| (c, u8::from(c == DRUM_CHANNEL)))
            .collect(),
        None => Vec::new(),
    }
}

/// The zero-based channel of zero-based GS part `part`: part 1 is channel 10, parts 2 to 10
/// channels 1 to 9, parts 11 to 16 channels 11 to 16.
fn gs_part_channel(part: u8) -> u8 {
    match part {
        0 => DRUM_CHANNEL,
        1..=9 => part - 1,
        _ => part,
    }
}

/// The zero-based GS part of zero-based `channel`, the inverse of [`gs_part_channel`].
fn gs_channel_part(channel: u8) -> u8 {
    match channel {
        DRUM_CHANNEL => 0,
        0..=8 => channel + 1,
        _ => channel,
    }
}

/// Drops the [`DRUM_PART`] events that change nothing, so a reset, or a file naming channel 10
/// drums again, leaves no event behind.
fn keep_drum_part_changes(events: &mut Vec<Event>) {
    let mut drums = GM_DRUM_CHANNELS;
    events.retain(|e| {
        if e.command != DRUM_PART {
            return true;
        }
        let was = is_drums(drums, e.channel);
        let bit = 1 << (e.channel & 0x0F);
        if e.data1 != 0 {
            drums |= bit;
        } else {
            drums &= !bit;
        }
        was != (e.data1 != 0)
    });
}

/// [`Song::drum_channels`] of `events`.
fn drum_channels(events: &[Event]) -> u16 {
    let mut now = GM_DRUM_CHANNELS;
    // Note-ons per channel while it is drums, and while it is not.
    let mut counts = [(0u32, 0u32); 16];
    for e in events {
        let c = usize::from(e.channel & 0x0F);
        if e.command == DRUM_PART {
            if e.data1 != 0 {
                now |= 1 << c;
            } else {
                now &= !(1 << c);
            }
        } else if e.is_note_on() {
            if is_drums(now, e.channel) {
                counts[c].0 += 1;
            } else {
                counts[c].1 += 1;
            }
        }
    }
    (0..16).fold(0, |mask, c| {
        let (drums, melodic) = counts[c];
        let is = if drums + melodic == 0 {
            now & (1 << c) != 0
        } else {
            drums > melodic
        };
        if is { mask | (1 << c) } else { mask }
    })
}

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
    /// Whether the note is a drum sound rather than a pitch: it is on a drum part
    /// ([`Song::drum_channels`]).
    pub drums: bool,
    /// How its pitch bends while it sounds, from its channel's pitch bend: [`Bend::NONE`] for a
    /// note played as written, and for every drum note.
    pub bend: Bend,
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
    /// The chord symbols the file marks among its words, by time, as written; empty for a file
    /// that marks none. [`Song::transpose`] leaves them as written.
    pub chord_marks: Vec<ChordMark>,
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
                match event.kind {
                    TrackEventKind::Midi { channel, message } => {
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
                    TrackEventKind::SysEx(data) => {
                        for (channel, map) in drum_parts(data) {
                            raw.push((
                                tick,
                                Event {
                                    time_us: 0,
                                    channel,
                                    command: DRUM_PART,
                                    data1: map,
                                    data2: 0,
                                    track: track_index,
                                },
                            ));
                        }
                    }
                    _ => {}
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
        keep_drum_part_changes(&mut events);
        events.shrink_to_fit();

        let mut notes = pair_notes(&events, drum_channels(&events));
        bend::bend_notes(&events, &mut notes);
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
            chord_marks: lyrics.chord_marks,
            track_names: lyrics.track_names,
        })
    }

    /// The lowest and highest key played on the melodic (non-drum) channels, if any.
    pub fn melodic_key_range(&self) -> Option<(u8, u8)> {
        let mut keys = self.notes.iter().filter(|n| !n.drums).map(|n| n.key);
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
        for n in self.notes.iter().filter(|n| !n.drums) {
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

    /// Shifts every melodic (non-drum) note by `semitones`, clamping keys to 0–127, and the key
    /// signatures with them. Events and notes keep their indices, so [`Parts`] worked out before
    /// (on the file's own keys, which selectors name) stay valid.
    pub fn transpose(&mut self, semitones: i8) {
        if semitones == 0 {
            return;
        }
        self.tempo_map.transpose(semitones);
        let shift = |key: u8| (i16::from(key) + i16::from(semitones)).clamp(0, 127) as u8;
        let drums = self.drum_channels();
        for e in &mut self.events {
            if !is_drums(drums, e.channel) && matches!(e.command, 0x80 | 0x90 | 0xA0) {
                e.data1 = shift(e.data1);
            }
        }
        for n in &mut self.notes {
            if !n.drums {
                n.key = shift(n.key);
            }
        }
    }

    /// The key signature in effect at `time_us` ([`TempoMap::key_at`]); `None` when the file
    /// sets none.
    pub fn key_at(&self, time_us: u64) -> Option<KeySignature> {
        self.tempo_map.key_at(time_us)
    }

    /// The channels that are drum parts, one bit per channel ([`is_drums`]): [`DRUM_CHANNEL`]
    /// unless a [`DRUM_PART`] event makes it melodic, and any other channel a [`DRUM_PART`] event
    /// makes drums. A channel that changes during the song is what it is for most of its notes
    /// (with none, what it is at the end). Worked out from the events at each call.
    pub fn drum_channels(&self) -> u16 {
        drum_channels(&self.events)
    }

    /// Whether `channel` is a drum part ([`Song::drum_channels`]).
    pub fn is_drums(&self, channel: u8) -> bool {
        is_drums(self.drum_channels(), channel)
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

/// Sort rank of an event among others at the same tick: note-offs, then drum part changes (so a
/// bank and program after them find the channel's kind set), then other messages, then note-ons.
fn order(e: &Event) -> u8 {
    if e.is_note_off() {
        0
    } else if e.command == DRUM_PART {
        1
    } else if e.is_note_on() {
        3
    } else {
        2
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
fn pair_notes(events: &[Event], drums: u16) -> Vec<Note> {
    let mut open: [[Option<(u64, u8, u16)>; 128]; 16] = [[None; 128]; 16];
    let mut notes = Vec::new();
    let end = events.last().map_or(0, |e| e.time_us);
    for e in events {
        let slot = &mut open[usize::from(e.channel & 0x0F)][usize::from(e.data1 & 0x7F)];
        if e.is_note_on() {
            if let Some((start, velocity, track)) = slot.take() {
                notes.push(note(start, e.time_us, e, velocity, track, drums));
            }
            *slot = Some((e.time_us, e.data2, e.track));
        } else if e.is_note_off()
            && let Some((start, velocity, track)) = slot.take()
        {
            notes.push(note(start, e.time_us, e, velocity, track, drums));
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
                    drums: is_drums(drums, channel as u8),
                    bend: Bend::NONE,
                });
            }
        }
    }
    notes.sort_by_key(|n| (n.start_us, n.key));
    notes
}

fn note(start: u64, end: u64, e: &Event, velocity: u8, track: u16, drums: u16) -> Note {
    Note {
        start_us: start,
        end_us: end,
        key: e.data1,
        velocity,
        channel: e.channel,
        track,
        drums: is_drums(drums, e.channel),
        bend: Bend::NONE,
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

    fn key(delta: u32, fifths: i8, minor: bool) -> TrackEvent<'static> {
        TrackEvent {
            delta: u28::new(delta),
            kind: TrackEventKind::Meta(MetaMessage::KeySignature(fifths, minor)),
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

    /// A SysEx event, `data` its bytes after `F0`.
    fn sysex(delta: u32, data: &'static [u8]) -> TrackEvent<'static> {
        TrackEvent {
            delta: u28::new(delta),
            kind: TrackEventKind::SysEx(data),
        }
    }

    /// GS "Use for Rhythm Part" for part 11 (channel 11, zero-based 10), drum map 1.
    const PART_11_DRUMS: &[u8] = &[0x41, 0x10, 0x42, 0x12, 0x40, 0x1A, 0x15, 0x01, 0x10, 0xF7];
    /// GS "Use for Rhythm Part" for part 1 (channel 10), off.
    const PART_1_MELODIC: &[u8] = &[0x41, 0x10, 0x42, 0x12, 0x40, 0x10, 0x15, 0x00, 0x1B, 0xF7];
    /// GS Reset.
    const GS_RESET: &[u8] = &[0x41, 0x10, 0x42, 0x12, 0x40, 0x00, 0x7F, 0x00, 0x41, 0xF7];

    #[test]
    fn a_gs_rhythm_part_sysex_makes_its_channel_drums() {
        let song = Song::from_bytes(&bytes(vec![vec![
            sysex(0, GS_RESET),
            sysex(0, PART_11_DRUMS),
            on(10, 480, 36),
            on(9, 0, 38),
            on(0, 0, 60),
            off(10, 480, 36),
            off(9, 0, 38),
            off(0, 0, 60),
        ]]))
        .expect("song");
        assert_eq!(song.drum_channels(), 1 << 9 | 1 << 10);
        assert!(song.is_drums(10) && !song.is_drums(0));
        let drums: Vec<_> = song.notes.iter().map(|n| (n.channel, n.drums)).collect();
        assert_eq!(drums, vec![(10, true), (9, true), (0, false)]);
        assert_eq!(song.melodic_key_range(), Some((60, 60)));
        // The reset changes nothing and leaves no event; the part change leaves one, first.
        let parts: Vec<_> = song
            .events
            .iter()
            .filter(|e| e.command == DRUM_PART)
            .collect();
        assert_eq!(parts.len(), 1);
        assert_eq!((parts[0].channel, parts[0].data1), (10, 1));
        // Both drum channels are drum parts, with no program, after the melody; suggested, they
        // are one part.
        let automatic = Parts::automatic(&song);
        let kinds: Vec<_> = automatic
            .parts
            .iter()
            .map(|p| (p.name.as_str(), p.program))
            .collect();
        assert_eq!(
            kinds,
            vec![
                ("Acoustic Grand Piano", Some(0)),
                ("Drums", None),
                ("Drums 2", None)
            ]
        );
        let suggested = suggest_parts(&song);
        assert_eq!(suggested.len(), 2);
        assert_eq!(
            (suggested[1].program, suggested[1].selectors.len()),
            (None, 2)
        );
    }

    #[test]
    fn channel_10_turned_melodic_is_not_drums() {
        let song = Song::from_bytes(&bytes(vec![vec![
            sysex(0, PART_1_MELODIC),
            on(9, 0, 60),
            off(9, 480, 60),
        ]]))
        .expect("song");
        assert_eq!(song.drum_channels(), 0);
        assert!(!song.notes[0].drums);
    }

    #[test]
    fn a_reset_after_a_rhythm_part_puts_the_channel_back() {
        let song = Song::from_bytes(&bytes(vec![vec![
            sysex(0, PART_11_DRUMS),
            on(10, 0, 36),
            off(10, 480, 36),
            sysex(0, GS_RESET),
            on(10, 0, 60),
            off(10, 480, 60),
            on(10, 0, 62),
            off(10, 480, 62),
        ]]))
        .expect("song");
        let parts: Vec<_> = song
            .events
            .iter()
            .filter(|e| e.command == DRUM_PART)
            .map(|e| (e.channel, e.data1))
            .collect();
        assert_eq!(parts, vec![(10, 1), (10, 0)]);
        // Melodic for two notes of three: the channel is melodic.
        assert!(!song.is_drums(10));
    }

    #[test]
    fn gs_parts_map_to_channels_and_back() {
        let channels: Vec<u8> = (0..16).map(gs_part_channel).collect();
        assert_eq!(
            channels,
            [9, 0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15]
        );
        for channel in 0..16 {
            assert_eq!(gs_part_channel(gs_channel_part(channel)), channel);
        }
        // The SysEx a port gets is the one a file carries, checksum included.
        assert_eq!(drum_part_sysex(10, 1)[1..], *PART_11_DRUMS);
        assert_eq!(drum_part_sysex(9, 0)[1..], *PART_1_MELODIC);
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
        // Counted in dotted quarters: two a bar.
        let map = &song.tempo_map;
        let counted: Vec<u8> = beats
            .iter()
            .take(6)
            .filter(|b| map.is_counted(b))
            .map(|b| b.beat)
            .collect();
        assert_eq!(counted, [0, 3]);
    }

    #[test]
    fn keeps_key_signatures_and_their_changes() {
        // G major from the start, E flat minor after a bar at 120 bpm, then out of range.
        let song = Song::from_bytes(&bytes(vec![
            vec![
                tempo(0, 500_000),
                key(0, 1, false),
                key(1920, -6, true),
                key(1920, 9, false),
            ],
            vec![on(0, 0, 60), off(0, 1920 * 3, 60)],
        ]))
        .expect("song");
        let keys = &song.tempo_map.key_signatures;
        assert_eq!(
            keys.iter()
                .map(|k| (k.time_us, k.fifths, k.minor))
                .collect::<Vec<_>>(),
            [(0, 1, false), (2_000_000, -6, true), (4_000_000, 7, false)]
        );
        assert_eq!(song.key_at(0).map(|k| k.fifths), Some(1));
        assert_eq!(song.key_at(1_999_999).map(|k| k.fifths), Some(1));
        assert_eq!(song.key_at(2_000_000).map(|k| k.fifths), Some(-6));
        assert_eq!(song.key_at(9_000_000).map(|k| k.fifths), Some(7));
    }

    #[test]
    fn a_file_without_a_key_signature_has_none() {
        let song =
            Song::from_bytes(&bytes(vec![vec![on(0, 0, 60), off(0, 1920, 60)]])).expect("song");
        assert!(song.tempo_map.key_signatures.is_empty());
        assert_eq!(song.key_at(0), None);
    }

    #[test]
    fn a_late_key_signature_stands_from_the_start() {
        let song = Song::from_bytes(&bytes(vec![
            vec![key(480, -2, false)],
            vec![on(0, 0, 60), off(0, 1920, 60)],
        ]))
        .expect("song");
        assert_eq!(song.key_at(0).map(|k| k.fifths), Some(-2));
    }

    #[test]
    fn transposing_moves_the_key_signature() {
        let mut song = Song::from_bytes(&bytes(vec![
            vec![key(0, 0, false)],
            vec![on(0, 0, 60), off(0, 1920, 60)],
        ]))
        .expect("song");
        song.transpose(2);
        assert_eq!(song.key_at(0).map(|k| k.fifths), Some(2), "C up to D");
        song.transpose(-3);
        assert_eq!(song.key_at(0).map(|k| k.fifths), Some(5), "D down to B");
        let k = |fifths| KeySignature {
            time_us: 0,
            fifths,
            minor: false,
        };
        assert_eq!(k(0).transposed(1).fifths, -5, "C up to D flat");
        assert_eq!(k(0).transposed(6).fifths, 6, "C up to F sharp");
        assert_eq!(k(7).transposed(12).fifths, 7, "an octave keeps C sharp");
        assert_eq!(k(-1).transposed(-5).fifths, 0, "F down to C");
    }

    #[test]
    fn a_key_is_named_and_found_by_its_name() {
        let k = |fifths, minor| KeySignature {
            time_us: 0,
            fifths,
            minor,
        };
        for (fifths, minor, name) in [
            (0, false, "C"),
            (0, true, "Am"),
            (-2, false, "Bb"),
            (3, true, "F#m"),
            (6, false, "F#"),
            (-5, false, "Db"),
            (-3, true, "Cm"),
            (5, false, "B"),
        ] {
            assert_eq!(k(fifths, minor).name(), name);
            assert_eq!(KeySignature::from_name(name), Some(k(fifths, minor)));
        }
        assert_eq!(KeySignature::from_name("H"), None);
    }

    #[test]
    fn only_six_nine_and_twelve_eighths_are_compound() {
        let sig = |numerator, denominator| TimeSignature {
            time_us: 0,
            bar: 0,
            numerator,
            denominator,
        };
        assert!(sig(6, 8).is_compound() && sig(9, 8).is_compound() && sig(12, 8).is_compound());
        assert!(sig(12, 16).is_compound());
        assert!(!sig(3, 8).is_compound() && !sig(7, 8).is_compound());
        assert!(!sig(6, 4).is_compound() && !sig(4, 4).is_compound());
    }

    #[test]
    fn the_time_signature_at_a_moment_is_the_last_one_set_before_it() {
        let sig = |time_us, numerator| TimeSignature {
            time_us,
            bar: 0,
            numerator,
            denominator: 4,
        };
        let mut map = TempoMap::default();
        assert_eq!(map.time_signature_at(0), None);
        map.time_signatures = vec![sig(1_000, 4), sig(5_000, 3)];
        let at = |t| map.time_signature_at(t).map(|s| s.numerator);
        assert_eq!(at(0), Some(4), "the first, before it is set");
        assert_eq!(at(4_999), Some(4));
        assert_eq!(at(5_000), Some(3));
    }
}
