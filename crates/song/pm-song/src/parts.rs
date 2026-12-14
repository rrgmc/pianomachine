//! Parts: named slices of a song the player turns on and off as one unit.
//!
//! A [`Part`] is a list of [`Selector`]s. [`Parts::new`] works out once, at load, which part each
//! event and note belongs to, so the audio thread only looks a number up.

use crate::{Song, is_drums};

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

/// Where a part playing GM `program` (`None` for the drums) falls in a parts list: by the kind of
/// instrument it plays, so the parts that share a kind sit together, in GM's own broad order, and
/// the drums come last. Every song's list then reads the same way: the keys first, the basses
/// together, the drums last.
///
/// This folds the sixteen General MIDI families into the eleven kinds a player can see, and it is
/// the folding that must agree with what the parts list draws beside each name: GM puts the
/// chromatic percussion between the pianos and the organs, which would split the keys in two and
/// leave the same picture twice in the list with another picture between. Keep in step with
/// `PartKind::of_program` in `pm-display`, which colors and pictures the parts by the same kinds;
/// `pm-display` has a test over both.
pub fn family_order(program: Option<u8>) -> u8 {
    let Some(program) = program else {
        return 10;
    };
    match program & 0x7F {
        0..=7 | 16..=23 => 0,          // keys: pianos and organs
        8..=15 | 108 | 112..=114 => 1, // mallets: struck pitched percussion
        24..=31 | 104..=107 => 2,      // guitars, and the plucked ethnic strings
        32..=39 => 3,                  // basses
        40..=51 | 110 => 4,            // bowed strings and ensembles
        52..=54 | 85 => 5,             // voices
        56..=63 => 6,                  // brass
        64..=79 | 109 | 111 => 7,      // reeds and pipes
        80..=103 => 8,                 // synth leads, pads and note-playing effects
        115..=119 => 10,               // the unpitched percussion programs, with the drums
        _ => 9,                        // the orchestra hit and the sound effects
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
    /// starts with, by kind of instrument ([`family_order`]: the keys first, the drums last), and within a
    /// family in the order they first play. Per channel, not per track: many files put each drum on
    /// a track of its own, and the synthesizer hears 16 channels anyway.
    pub fn automatic(song: &Song) -> Self {
        let drums = song.drum_channels();
        let mut seen: Vec<u8> = Vec::new();
        for n in &song.notes {
            if !seen.contains(&n.channel) {
                seen.push(n.channel);
            }
        }
        let mut channels: Vec<(u8, Option<u8>)> = seen
            .iter()
            .map(|&channel| {
                let program = (!is_drums(drums, channel)).then(|| first_program(song, channel));
                (channel, program)
            })
            .collect();
        channels.sort_by_key(|&(_, program)| family_order(program));
        let parts = channels
            .into_iter()
            .map(|(channel, program)| Part {
                name: program
                    .map_or("Drums", |p| GM_PROGRAMS[usize::from(p)])
                    .into(),
                program,
                selectors: vec![Selector::channel(channel)],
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

    /// The same parts grouped by kind of instrument ([`family_order`]: the keys first, the drums last),
    /// keeping their order within a family, and every event and note following its part to its new
    /// number. A package's parts are listed this way whatever order the curator saved them in.
    #[must_use]
    pub fn by_family(self) -> Self {
        let mut order: Vec<usize> = (0..self.parts.len()).collect();
        order.sort_by_key(|&i| family_order(self.parts[i].program));
        if order.iter().enumerate().all(|(new, &old)| new == old) {
            return self;
        }
        let mut renumber = vec![NO_PART; self.parts.len()];
        for (new, &old) in order.iter().enumerate() {
            renumber[old] = new as u8;
        }
        let moved = |p: u8| renumber.get(usize::from(p)).copied().unwrap_or(NO_PART);
        let mut parts: Vec<Option<Part>> = self.parts.into_iter().map(Some).collect();
        Self {
            parts: order.iter().filter_map(|&i| parts[i].take()).collect(),
            event_part: self.event_part.into_iter().map(moved).collect(),
            note_part: self.note_part.into_iter().map(moved).collect(),
        }
    }
}

/// The parts the Package Builder suggests for `song`: one per instrument, by GM family
/// ([`family_order`]: the keys first, the drums last), and within a kind in the order they
/// first play.
///
/// A channel is split into stretches where its program changes, after its first note, to another
/// one; each stretch is selected by a time range (half-open, by note start, starting on a whole
/// millisecond so a package records it exactly), the first from 0 and the last to the end of
/// time. Stretches of every channel playing the same program are merged into one part, a selector
/// each. The drum channels are one part, "Drums", never merged with a melodic one. Parts are named
/// from [`GM_PROGRAMS`].
///
/// Every note belongs to exactly one stretch, so the parts never overlap, and a stretch only begins
/// at a note, so each part selects at least one.
pub fn suggest_parts(song: &Song) -> Vec<Part> {
    let drums = song.drum_channels();
    /// A run of one channel on one program.
    struct Stretch {
        channel: u8,
        from_us: u64,
        program: Option<u8>,
        first_note_us: u64,
        last_note_us: u64,
    }

    let mut program = [0u8; 16];
    let mut changed_at = [0u64; 16];
    // Stretches by channel; the last of each is the open one.
    let mut stretches: Vec<Vec<Stretch>> = (0..16).map(|_| Vec::new()).collect();
    for e in &song.events {
        let channel = e.channel & 0x0F;
        let c = usize::from(channel);
        if e.command == 0xC0 {
            program[c] = e.data1 & 0x7F;
            changed_at[c] = e.time_us;
            continue;
        }
        if !e.is_note_on() {
            continue;
        }
        let now = (!is_drums(drums, channel)).then_some(program[c]);
        let runs = &mut stretches[c];
        match runs.last_mut() {
            Some(open) if open.program == now => open.last_note_us = e.time_us,
            Some(open) => {
                // The new stretch starts at the program change, on a whole millisecond after the
                // open stretch's last note; if that is past this note, the change is ignored.
                let from_us = changed_at[c].max(open.last_note_us + 1).div_ceil(1000) * 1000;
                if from_us <= e.time_us {
                    runs.push(Stretch {
                        channel,
                        from_us,
                        program: now,
                        first_note_us: e.time_us,
                        last_note_us: e.time_us,
                    });
                } else {
                    open.last_note_us = e.time_us;
                }
            }
            None => runs.push(Stretch {
                channel,
                from_us: 0,
                program: now,
                first_note_us: e.time_us,
                last_note_us: e.time_us,
            }),
        }
    }

    // Group by instrument: the drum channel apart, every other by program.
    let mut groups: Vec<(Option<u8>, u64, Vec<Selector>)> = Vec::new();
    for runs in &stretches {
        for (i, run) in runs.iter().enumerate() {
            let selector = Selector {
                time_us: (runs.len() > 1).then(|| {
                    let to = runs.get(i + 1).map_or(u64::MAX, |next| next.from_us);
                    (run.from_us, to)
                }),
                ..Selector::channel(run.channel)
            };
            match groups.iter_mut().find(|(p, _, _)| *p == run.program) {
                Some((_, first, selectors)) => {
                    *first = (*first).min(run.first_note_us);
                    selectors.push(selector);
                }
                None => groups.push((run.program, run.first_note_us, vec![selector])),
            }
        }
    }
    groups.sort_by_key(|(program, first, selectors)| {
        (family_order(*program), *first, selectors[0].channel)
    });
    let parts = groups
        .into_iter()
        .map(|(program, _, selectors)| Part {
            name: program
                .map_or("Drums", |p| GM_PROGRAMS[usize::from(p)])
                .into(),
            program,
            selectors,
        })
        .collect();
    number_repeated_names(parts)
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
            drums: channel == crate::DRUM_CHANNEL,
            bend: crate::Bend::NONE,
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
            ..Song::default()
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
        // Two tracks on channel 0 share a part; channel 2 plays the same program as channel 0, so
        // comes beside it, before the bass that plays earlier; the drums, though they play first,
        // come last.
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
                "Acoustic Grand Piano 2",
                "Electric Bass (finger)",
                "Drums"
            ]
        );
        assert_eq!(parts.parts[3].program, None);
        assert_eq!(parts.note_part, vec![0, 3, 2, 0, 1]);
    }

    #[test]
    fn parts_are_grouped_by_gm_family_whenever_they_first_play() {
        // In first-play order: strings, bass, piano, drums, organ, bass again.
        let song = song(
            &[
                (0, 60, 0, 0),
                (100, 40, 1, 0),
                (200, 62, 2, 0),
                (300, 36, 9, 0),
                (400, 64, 3, 0),
                (500, 41, 4, 0),
            ],
            &[(0, 48), (1, 33), (2, 0), (3, 16), (4, 38)],
        );
        let expected = [
            "Acoustic Grand Piano",
            "Drawbar Organ",
            "Electric Bass (finger)",
            "Synth Bass 1",
            "String Ensemble 1",
            "Drums",
        ];
        let automatic = Parts::automatic(&song);
        let names: Vec<_> = automatic.parts.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, expected);
        let suggested = suggest_parts(&song);
        let names: Vec<_> = suggested.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, expected);
        assert_sound(&song, &suggested);
    }

    #[test]
    fn curated_parts_are_regrouped_by_family_keeping_their_order_within_one() {
        // Saved as a curator might: the bass, the drums, a second piano, then the first.
        let song = song(
            &[
                (0, 40, 1, 0),
                (100, 36, 9, 0),
                (200, 60, 0, 0),
                (300, 64, 2, 0),
            ],
            &[(0, 0), (1, 33), (2, 1)],
        );
        let part = |name: &str, program, channel| Part {
            name: name.into(),
            program,
            selectors: vec![Selector::channel(channel)],
        };
        let saved = Parts::new(
            &song,
            vec![
                part("Bass", Some(33), 1),
                part("Drums", None, 9),
                part("Bright", Some(1), 2),
                part("Grand", Some(0), 0),
            ],
        );
        assert_eq!(saved.note_part, vec![0, 1, 3, 2]);
        let grouped = saved.clone().by_family();
        let names: Vec<_> = grouped.parts.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Bright", "Grand", "Bass", "Drums"]);
        assert_eq!(
            grouped.note_part,
            vec![2, 3, 1, 0],
            "every note follows its part"
        );
        let name = |parts: &Parts, i: u8| parts.parts.get(usize::from(i)).map(|p| p.name.clone());
        for (&was, &now) in saved.event_part.iter().zip(&grouped.event_part) {
            assert_eq!(
                name(&grouped, now),
                name(&saved, was),
                "every event follows its part"
            );
        }
        let again = grouped.clone().by_family();
        assert_eq!(again.parts, grouped.parts, "already grouped, nothing moves");
    }

    #[test]
    fn families_follow_the_kinds_of_instrument_with_the_drums_last() {
        assert_eq!(family_order(Some(0)), 0, "a piano leads");
        assert_eq!(family_order(Some(7)), 0);
        assert_eq!(
            family_order(Some(16)),
            family_order(Some(0)),
            "an organ is a keyboard, so it sits with the pianos rather than past the vibraphone"
        );
        assert_ne!(
            family_order(Some(11)),
            family_order(Some(0)),
            "a vibraphone is not a keyboard"
        );
        assert_eq!(family_order(Some(32)), 3, "the basses");
        assert!(
            family_order(None) > family_order(Some(127)),
            "the drums come after the sound effects"
        );
        assert_eq!(
            family_order(Some(115)),
            family_order(None),
            "an unpitched percussion program sits with the drum kits"
        );
    }

    /// Checks the promises of [`suggest_parts`]: no note in two parts, and none of them empty.
    fn assert_sound(song: &Song, parts: &[Part]) {
        for n in &song.notes {
            let owners = parts
                .iter()
                .filter(|p| {
                    p.selectors
                        .iter()
                        .any(|s| s.matches(n.track, n.channel, n.key, n.start_us))
                })
                .count();
            assert_eq!(owners, 1, "{n:?} is in {owners} parts");
        }
        let counts = Parts::new(song, parts.to_vec()).note_counts();
        assert!(counts.iter().all(|&c| c > 0), "{counts:?}");
    }

    #[test]
    fn suggested_parts_merge_channels_playing_one_instrument() {
        let song = song(
            &[
                (0, 60, 0, 1),
                (0, 36, 9, 2),
                (1000, 40, 1, 3),
                (2000, 62, 0, 4),
                (3000, 64, 2, 5),
            ],
            &[(0, 0), (1, 33), (2, 0)],
        );
        let parts = suggest_parts(&song);
        let names: Vec<_> = parts.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            names,
            ["Acoustic Grand Piano", "Electric Bass (finger)", "Drums"],
            "the drums last, though they play first"
        );
        assert_eq!(
            parts[0].selectors,
            [Selector::channel(0), Selector::channel(2)]
        );
        assert_eq!(parts[2].program, None);
        assert_sound(&song, &parts);
    }

    #[test]
    fn a_program_change_mid_song_splits_the_channel_by_time() {
        // Channel 0: piano, then strings from 4.5 ms; channel 1 plays strings throughout.
        let mut song = song(
            &[
                (0, 60, 0, 0),
                (1000, 62, 0, 0),
                (5000, 64, 0, 0),
                (7000, 65, 0, 0),
                (500, 70, 1, 0),
            ],
            &[(0, 0), (1, 48)],
        );
        song.events.push(event(4_500, 0xC0, 48, 0, 0));
        song.events
            .sort_by_key(|e| (e.time_us, u8::from(e.command == 0x90)));
        let parts = suggest_parts(&song);
        let names: Vec<_> = parts.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Acoustic Grand Piano", "String Ensemble 1"]);
        assert_eq!(
            parts[0].selectors,
            [Selector {
                time_us: Some((0, 5000)),
                ..Selector::channel(0)
            }]
        );
        assert_eq!(
            parts[1].selectors,
            [
                Selector {
                    time_us: Some((5000, u64::MAX)),
                    ..Selector::channel(0)
                },
                Selector::channel(1)
            ]
        );
        assert_sound(&song, &parts);
    }

    #[test]
    fn a_change_too_close_to_the_last_note_does_not_split() {
        // The change and the next note fall in the millisecond after the last note.
        let mut song = song(&[(10_100, 60, 0, 0), (10_600, 62, 0, 0)], &[]);
        song.events.push(event(10_300, 0xC0, 40, 0, 0));
        song.events
            .sort_by_key(|e| (e.time_us, u8::from(e.command == 0x90)));
        let parts = suggest_parts(&song);
        assert_eq!(parts.len(), 1);
        assert_sound(&song, &parts);
    }

    #[test]
    fn programs_set_before_the_first_note_split_nothing() {
        let mut song = song(&[(1000, 60, 0, 0), (2000, 62, 0, 0)], &[(0, 5)]);
        song.events.insert(1, event(500, 0xC0, 24, 0, 0));
        let parts = suggest_parts(&song);
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].program, Some(24));
        assert_eq!(parts[0].selectors, [Selector::channel(0)]);
    }
}
