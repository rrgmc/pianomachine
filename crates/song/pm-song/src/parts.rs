//! Parts: named slices of a song the player turns on and off as one unit.
//!
//! A [`Part`] is a list of [`Selector`]s. [`Parts::new`] works out once, at load, which part each
//! event and note belongs to, so the audio thread only looks a number up.

use crate::{DRUM_CHANNEL, Song};

/// The part number of an event or note no part covers. Such notes always play.
pub const NO_PART: u8 = u8::MAX;

/// The most parts a song can have; part numbers fit in a byte, with [`NO_PART`] left over.
pub const MAX_PARTS: usize = NO_PART as usize;

/// Picks notes by where they are: `(track?, channel, time range?, note range?)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selector {
    /// The track the note comes from; `None` matches every track.
    pub track: Option<u16>,
    /// MIDI channel, 0–15.
    pub channel: u8,
    /// `[from, to)` in microseconds, by the note's start; `None` matches the whole song.
    pub time_us: Option<(u64, u64)>,
    /// Lowest and highest key, inclusive; `None` matches every key.
    pub keys: Option<(u8, u8)>,
}

impl Selector {
    /// A selector for everything on `channel`.
    pub fn channel(channel: u8) -> Self {
        Self {
            track: None,
            channel,
            time_us: None,
            keys: None,
        }
    }

    /// Whether a note on `channel` from `track`, with `key`, starting at `time_us`, is selected.
    pub fn matches(&self, track: u16, channel: u8, key: u8, time_us: u64) -> bool {
        self.channel == channel
            && self.track.is_none_or(|t| t == track)
            && self
                .time_us
                .is_none_or(|(from, to)| from <= time_us && time_us < to)
            && self.keys.is_none_or(|(lo, hi)| lo <= key && key <= hi)
    }
}

/// A named slice of a song.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// What the player sees, such as "Acoustic Grand Piano".
    pub name: String,
    /// The GM program it plays, 0–127; `None` for percussion.
    pub program: Option<u8>,
    /// The notes it covers: those any selector matches.
    pub selectors: Vec<Selector>,
}

/// A song's parts, and which part each of its events and notes belongs to.
#[derive(Debug, Clone, Default)]
pub struct Parts {
    /// The parts, numbered by position.
    pub parts: Vec<Part>,
    /// For each of [`Song::events`]: the part of a note-on or note-off, else [`NO_PART`].
    pub event_part: Vec<u8>,
    /// For each of [`Song::notes`]: its part, or [`NO_PART`].
    pub note_part: Vec<u8>,
}

impl Parts {
    /// Assigns `song`'s notes to `parts`. A note two parts select goes to the first; parts past
    /// [`MAX_PARTS`] are dropped.
    pub fn new(song: &Song, mut parts: Vec<Part>) -> Self {
        parts.truncate(MAX_PARTS);
        let part_of = |track: u16, channel: u8, key: u8, time_us: u64| -> u8 {
            parts
                .iter()
                .position(|p| {
                    p.selectors
                        .iter()
                        .any(|s| s.matches(track, channel, key, time_us))
                })
                .map_or(NO_PART, |i| i as u8)
        };

        // A note-off belongs to the part of the note-on it ends, which may differ from what the
        // selectors say at the note-off's own time.
        let mut open = [[NO_PART; 128]; 16];
        let event_part = song
            .events
            .iter()
            .map(|e| {
                let slot = &mut open[usize::from(e.channel & 0x0F)][usize::from(e.data1 & 0x7F)];
                if e.is_note_on() {
                    *slot = part_of(e.track, e.channel, e.data1, e.time_us);
                    *slot
                } else if e.is_note_off() {
                    std::mem::replace(slot, NO_PART)
                } else {
                    NO_PART
                }
            })
            .collect();
        let note_part = song
            .notes
            .iter()
            .map(|n| part_of(n.track, n.channel, n.key, n.start_us))
            .collect();
        Self {
            parts,
            event_part,
            note_part,
        }
    }

    /// Parts for a loose file: one per channel that plays notes, named by the GM program it
    /// starts with, in the order they first play. Per channel, not per track: many files put
    /// each drum on a track of its own, and the synthesizer hears 16 channels anyway.
    pub fn automatic(song: &Song) -> Self {
        let mut seen: Vec<u8> = Vec::new();
        for n in &song.notes {
            if !seen.contains(&n.channel) {
                seen.push(n.channel);
            }
        }
        let parts = seen
            .iter()
            .map(|&channel| {
                let program = (channel != DRUM_CHANNEL).then(|| first_program(song, channel));
                Part {
                    name: program
                        .map_or("Drums", |p| GM_PROGRAMS[usize::from(p)])
                        .into(),
                    program,
                    selectors: vec![Selector::channel(channel)],
                }
            })
            .collect::<Vec<_>>();
        let parts = number_repeated_names(parts);
        Self::new(song, parts)
    }

    /// The number of notes in each part.
    pub fn note_counts(&self) -> Vec<usize> {
        let mut counts = vec![0; self.parts.len()];
        for &p in &self.note_part {
            if let Some(c) = counts.get_mut(usize::from(p)) {
                *c += 1;
            }
        }
        counts
    }
}

/// The program `channel` has when its first note plays (0, a piano, if none was set).
fn first_program(song: &Song, channel: u8) -> u8 {
    let mut program = 0;
    for e in song.events.iter().filter(|e| e.channel == channel) {
        if e.is_note_on() {
            break;
        }
        if e.command == 0xC0 {
            program = e.data1 & 0x7F;
        }
    }
    program
}

/// Adds " 2", " 3"… to the second and later parts sharing a name.
fn number_repeated_names(mut parts: Vec<Part>) -> Vec<Part> {
    let names: Vec<String> = parts.iter().map(|p| p.name.clone()).collect();
    for (i, part) in parts.iter_mut().enumerate() {
        let before = names[..i].iter().filter(|n| **n == names[i]).count();
        if before > 0 {
            part.name = format!("{} {}", names[i], before + 1);
        }
    }
    parts
}

/// General MIDI program names, by program number.
pub const GM_PROGRAMS: [&str; 128] = [
    "Acoustic Grand Piano",
    "Bright Acoustic Piano",
    "Electric Grand Piano",
    "Honky-tonk Piano",
    "Electric Piano 1",
    "Electric Piano 2",
    "Harpsichord",
    "Clavinet",
    "Celesta",
    "Glockenspiel",
    "Music Box",
    "Vibraphone",
    "Marimba",
    "Xylophone",
    "Tubular Bells",
    "Dulcimer",
    "Drawbar Organ",
    "Percussive Organ",
    "Rock Organ",
    "Church Organ",
    "Reed Organ",
    "Accordion",
    "Harmonica",
    "Tango Accordion",
    "Acoustic Guitar (nylon)",
    "Acoustic Guitar (steel)",
    "Electric Guitar (jazz)",
    "Electric Guitar (clean)",
    "Electric Guitar (muted)",
    "Overdriven Guitar",
    "Distortion Guitar",
    "Guitar Harmonics",
    "Acoustic Bass",
    "Electric Bass (finger)",
    "Electric Bass (pick)",
    "Fretless Bass",
    "Slap Bass 1",
    "Slap Bass 2",
    "Synth Bass 1",
    "Synth Bass 2",
    "Violin",
    "Viola",
    "Cello",
    "Contrabass",
    "Tremolo Strings",
    "Pizzicato Strings",
    "Orchestral Harp",
    "Timpani",
    "String Ensemble 1",
    "String Ensemble 2",
    "Synth Strings 1",
    "Synth Strings 2",
    "Choir Aahs",
    "Voice Oohs",
    "Synth Voice",
    "Orchestra Hit",
    "Trumpet",
    "Trombone",
    "Tuba",
    "Muted Trumpet",
    "French Horn",
    "Brass Section",
    "Synth Brass 1",
    "Synth Brass 2",
    "Soprano Sax",
    "Alto Sax",
    "Tenor Sax",
    "Baritone Sax",
    "Oboe",
    "English Horn",
    "Bassoon",
    "Clarinet",
    "Piccolo",
    "Flute",
    "Recorder",
    "Pan Flute",
    "Blown Bottle",
    "Shakuhachi",
    "Whistle",
    "Ocarina",
    "Lead 1 (square)",
    "Lead 2 (sawtooth)",
    "Lead 3 (calliope)",
    "Lead 4 (chiff)",
    "Lead 5 (charang)",
    "Lead 6 (voice)",
    "Lead 7 (fifths)",
    "Lead 8 (bass + lead)",
    "Pad 1 (new age)",
    "Pad 2 (warm)",
    "Pad 3 (polysynth)",
    "Pad 4 (choir)",
    "Pad 5 (bowed)",
    "Pad 6 (metallic)",
    "Pad 7 (halo)",
    "Pad 8 (sweep)",
    "FX 1 (rain)",
    "FX 2 (soundtrack)",
    "FX 3 (crystal)",
    "FX 4 (atmosphere)",
    "FX 5 (brightness)",
    "FX 6 (goblins)",
    "FX 7 (echoes)",
    "FX 8 (sci-fi)",
    "Sitar",
    "Banjo",
    "Shamisen",
    "Koto",
    "Kalimba",
    "Bagpipe",
    "Fiddle",
    "Shanai",
    "Tinkle Bell",
    "Agogo",
    "Steel Drums",
    "Woodblock",
    "Taiko Drum",
    "Melodic Tom",
    "Synth Drum",
    "Reverse Cymbal",
    "Guitar Fret Noise",
    "Breath Noise",
    "Seashore",
    "Bird Tweet",
    "Telephone Ring",
    "Helicopter",
    "Applause",
    "Gunshot",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Event, Note};

    fn note(start_us: u64, key: u8, channel: u8, track: u16) -> Note {
        Note {
            start_us,
            end_us: start_us + 100,
            key,
            velocity: 100,
            channel,
            track,
        }
    }

    fn event(time_us: u64, command: u8, key: u8, channel: u8, track: u16) -> Event {
        Event {
            time_us,
            channel,
            command,
            data1: key,
            data2: if command == 0x90 { 100 } else { 0 },
            track,
        }
    }

    /// A song from `(start, key, channel, track)` notes, each 100 µs long.
    fn song(notes: &[(u64, u8, u8, u16)], programs: &[(u8, u8)]) -> Song {
        let mut events: Vec<Event> = programs
            .iter()
            .map(|&(channel, program)| event(0, 0xC0, program, channel, 0))
            .collect();
        for &(t, k, c, tr) in notes {
            events.push(event(t, 0x90, k, c, tr));
            events.push(event(t + 100, 0x80, k, c, tr));
        }
        events.sort_by_key(|e| (e.time_us, u8::from(e.command == 0x90)));
        Song {
            notes: notes
                .iter()
                .map(|&(t, k, c, tr)| note(t, k, c, tr))
                .collect(),
            events,
            duration_us: 10_000,
            longest_note_us: 100,
            discarded_events: 0,
        }
    }

    #[test]
    fn a_selector_matches_by_track_channel_time_and_key() {
        let s = Selector {
            track: Some(2),
            channel: 1,
            time_us: Some((1_000, 2_000)),
            keys: Some((60, 72)),
        };
        assert!(s.matches(2, 1, 60, 1_000));
        assert!(!s.matches(3, 1, 60, 1_000), "track");
        assert!(!s.matches(2, 0, 60, 1_000), "channel");
        assert!(!s.matches(2, 1, 60, 2_000), "time is half-open");
        assert!(!s.matches(2, 1, 73, 1_500), "key");
        assert!(Selector::channel(1).matches(9, 1, 0, u64::MAX));
    }

    #[test]
    fn a_split_channel_gives_each_hand_its_part() {
        let song = song(&[(0, 40, 0, 0), (0, 70, 0, 0), (500, 80, 1, 0)], &[]);
        let hand = |name: &str, keys| Part {
            name: name.into(),
            program: Some(0),
            selectors: vec![Selector {
                keys: Some(keys),
                ..Selector::channel(0)
            }],
        };
        let parts = Parts::new(&song, vec![hand("Left", (0, 59)), hand("Right", (60, 127))]);
        assert_eq!(parts.note_part, vec![0, 1, NO_PART]);
        // Note-on, then note-off, for each note in time order.
        let on_off: Vec<_> = song
            .events
            .iter()
            .zip(&parts.event_part)
            .map(|(e, p)| (e.data1, *p))
            .collect();
        assert!(on_off.contains(&(40, 0)) && on_off.contains(&(70, 1)));
        assert!(on_off.contains(&(80, NO_PART)));
        assert_eq!(parts.note_counts(), vec![1, 1]);
    }

    #[test]
    fn a_note_off_follows_its_note_on_across_a_time_boundary() {
        // The note starts inside the selected time range and ends after it.
        let song = song(&[(950, 60, 0, 0)], &[]);
        let parts = Parts::new(
            &song,
            vec![Part {
                name: "Intro".into(),
                program: None,
                selectors: vec![Selector {
                    time_us: Some((0, 1_000)),
                    ..Selector::channel(0)
                }],
            }],
        );
        assert_eq!(parts.event_part, vec![0, 0]);
    }

    #[test]
    fn automatic_parts_are_per_channel_named_by_program() {
        // Two tracks on channel 0 share a part; channel 2 plays the same program as channel 0.
        let song = song(
            &[
                (0, 60, 0, 1),
                (0, 36, 9, 2),
                (100, 40, 1, 3),
                (200, 62, 0, 4),
                (300, 64, 2, 5),
            ],
            &[(0, 0), (1, 33), (2, 0)],
        );
        let parts = Parts::automatic(&song);
        let names: Vec<_> = parts.parts.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Acoustic Grand Piano",
                "Drums",
                "Electric Bass (finger)",
                "Acoustic Grand Piano 2"
            ]
        );
        assert_eq!(parts.parts[1].program, None);
        assert_eq!(parts.note_part, vec![0, 1, 2, 0, 3]);
    }
}
