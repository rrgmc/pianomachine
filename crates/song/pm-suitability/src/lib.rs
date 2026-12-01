//! How well a song suits PianoMachine, from 0 to 10, with the reasons.
//!
//! A song that is pleasant to listen to can still be a poor one to play along to, if its
//! instruments are tangled across channels. So besides the file's quality ([`Breakdown::arrangement`])
//! the score rates how cleanly its parts separate: one instrument per channel, parts that need no
//! ranges to pick out, parts an instrument can actually play, and a curator's ear.
//!
//! **The number alone would be untrustworthy**, so every score carries its breakdown and warnings
//! saying what is wrong, and the [`REVISION`] of the rubric that made it, so a package can be
//! rescored when the rubric changes. Tuning numbers are in [`thresholds`].
//!
//! **How well its words serve singing along is a second score** ([`assess_lyrics`], KaraokeMachine's
//! lyric components): PianoMachine needs no words, so they never move the first. Nor does
//! [`detect_melody`], KaraokeMachine's search for the channel that plays the sung line.

pub mod channel;
mod lyrics;
pub mod melody;
pub mod thresholds;

pub use lyrics::{
    LYRICS_COMPONENT_MAX, LYRICS_REVISION, LyricsBreakdown, LyricsSuitability, LyricsWarning,
    LyricsWarningCode, assess_lyrics,
};
pub use melody::{Abstention, MelodyChannel, MelodyEvidence, MelodyOutcome, MelodySignal};

/// Which channel carries the sung line, KaraokeMachine's melody detection, or why none is claimed.
pub fn detect_melody(song: &Song) -> MelodyOutcome {
    melody::detect(song, &channel::measure(song))
}

/// Every non-drum channel weighed as the sung line, strongest first, gates reported rather than
/// applied: what [`detect_melody`] weighed, without the choosing.
pub fn rank_melody(song: &Song) -> Vec<MelodyEvidence> {
    melody::rank(song, &channel::measure(song))
}

use pm_song::{NO_PART, Part, Parts, Song, is_drums};
use serde::{Deserialize, Serialize};

use thresholds::{FAMILIES, Family};

/// The revision of the rubric; raised whenever a component or a threshold changes meaning.
pub const REVISION: u32 = 1;

/// The most a component scores.
pub const COMPONENT_MAX: u8 = 2;

/// The score of each component, each 0 to [`COMPONENT_MAX`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Breakdown {
    /// A real arrangement, not a sketch: enough channels, length and notes.
    pub arrangement: u8,
    /// One instrument per channel: no channel moves to another GM family mid-song.
    pub channels: u8,
    /// Selectors needed: parts that are whole channels score highest.
    pub selectors: u8,
    /// Playable range: each part fits its instrument's keys and polyphony.
    pub range: u8,
    /// The curator's rating of how cleanly it separates, scaled to 0–2; absent when not rated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub curator: Option<u8>,
}

impl Breakdown {
    /// The components summed.
    pub fn total(&self) -> u8 {
        self.arrangement + self.channels + self.selectors + self.range + self.curator.unwrap_or(0)
    }

    /// The most [`Breakdown::total`] can be: 10 with a curator's rating, 8 without.
    pub fn max(&self) -> u8 {
        COMPONENT_MAX * if self.curator.is_some() { 5 } else { 4 }
    }
}

/// What a warning is about, stable across revisions of the wording.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WarningCode {
    /// Fewer instrument channels than a real arrangement.
    FewChannels,
    /// Shorter than a song.
    ShortSong,
    /// Very few notes for its length.
    SparseNotes,
    /// A channel moves to another instrument family mid-song.
    MixedChannel,
    /// Parts need track, time or key ranges to be picked out.
    RangedSelectors,
    /// The song has no parts.
    NoParts,
    /// A part plays keys its instrument does not have.
    OutOfRange,
    /// A part plays more notes at once than its instrument can.
    TooManyNotes,
    /// No curator has rated it.
    NotRated,
    /// A code from a newer rubric.
    #[serde(other)]
    Other,
}

/// A problem, in words a curator can act on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Warning {
    /// What it is about.
    pub code: WarningCode,
    /// What is wrong.
    pub message: String,
}

impl Warning {
    fn new(code: WarningCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// How well a song suits PianoMachine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Suitability {
    /// 0 to 10.
    pub value: u8,
    /// Where it came from.
    pub breakdown: Breakdown,
    /// The curator's rating, 0 to 10, as given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u8>,
    /// What is wrong.
    #[serde(default)]
    pub warnings: Vec<Warning>,
    /// The [`REVISION`] of the rubric that scored it.
    #[serde(default)]
    pub revision: u32,
}

/// Scores `song` with its curated `parts`.
///
/// `song` is the song as loaded, fixes applied, with its file's own keys: `parts`' selectors name
/// them. `transpose` is the song's default transpose, which moves the keys the range component
/// checks. `rating` is the curator's, 0 to 10 (higher is clamped).
pub fn assess(song: &Song, parts: &[Part], transpose: i8, rating: Option<u8>) -> Suitability {
    let mut warnings = Vec::new();
    let rating = rating.map(|r| r.min(10));
    let mut breakdown = Breakdown {
        arrangement: arrangement(song, &mut warnings),
        channels: channels(song, &mut warnings),
        selectors: selectors(parts, &mut warnings),
        range: range(song, parts, transpose, &mut warnings),
        curator: rating.map(|r| (r + 2) / 5),
    };
    breakdown.curator = breakdown.curator.map(|c| c.min(COMPONENT_MAX));
    if rating.is_none() {
        warnings.push(Warning::new(
            WarningCode::NotRated,
            "not rated by a curator",
        ));
    }
    let (total, max) = (u32::from(breakdown.total()), u32::from(breakdown.max()));
    Suitability {
        value: ((total * 10 + max / 2) / max) as u8,
        breakdown,
        rating,
        warnings,
        revision: REVISION,
    }
}

/// A real arrangement rather than a sketch: one point for enough channels, one for enough length
/// and notes.
fn arrangement(song: &Song, warnings: &mut Vec<Warning>) -> u8 {
    let mut channels = [false; 16];
    let mut drums = false;
    for n in &song.notes {
        if n.drums {
            drums = true;
        } else {
            channels[usize::from(n.channel & 0x0F)] = true;
        }
    }
    let melodic = channels.iter().filter(|c| **c).count();
    let enough_channels = melodic >= thresholds::MIN_MELODIC_CHANNELS
        || (drums && melodic >= thresholds::MIN_MELODIC_CHANNELS_WITH_DRUMS);
    if !enough_channels {
        warnings.push(Warning::new(
            WarningCode::FewChannels,
            format!(
                "only {melodic} instrument channel(s){}; an arrangement has at least {} with \
                 drums or {} without",
                if drums { " and drums" } else { ", no drums" },
                thresholds::MIN_MELODIC_CHANNELS_WITH_DRUMS,
                thresholds::MIN_MELODIC_CHANNELS
            ),
        ));
    }
    let long_enough = song.duration_us >= thresholds::MIN_DURATION_US;
    if !long_enough {
        warnings.push(Warning::new(
            WarningCode::ShortSong,
            format!(
                "it lasts {:.0} s, less than the {} s of a song",
                song.duration_us as f64 / 1e6,
                thresholds::MIN_DURATION_US / 1_000_000
            ),
        ));
    }
    let minutes = (song.duration_us as f64 / 60e6).max(1.0 / 60.0);
    let per_minute = song.notes.len() as f64 / minutes;
    let dense_enough = per_minute >= thresholds::MIN_NOTES_PER_MINUTE;
    if !dense_enough {
        warnings.push(Warning::new(
            WarningCode::SparseNotes,
            format!(
                "only {per_minute:.0} notes a minute, fewer than the {} of a real arrangement",
                thresholds::MIN_NOTES_PER_MINUTE
            ),
        ));
    }
    u8::from(enough_channels) + u8::from(long_enough && dense_enough)
}

/// One instrument per channel: 2 when no melodic channel plays notes in more than one GM family, 1
/// when one does, 0 when more do.
fn channels(song: &Song, warnings: &mut Vec<Warning>) -> u8 {
    let mut program = [0u8; 16];
    let mut first_family: [Option<u8>; 16] = [None; 16];
    let mut mixed = [false; 16];
    let drums = song.drum_channels();
    for e in &song.events {
        let c = usize::from(e.channel & 0x0F);
        if e.command == 0xC0 {
            program[c] = e.data1 & 0x7F;
        } else if e.is_note_on() && !is_drums(drums, e.channel) {
            let family = program[c] / 8;
            match first_family[c] {
                None => first_family[c] = Some(family),
                Some(first) if first != family => mixed[c] = true,
                Some(_) => {}
            }
        }
    }
    let mixed: Vec<String> = (0..16)
        .filter(|&c| mixed[c])
        .map(|c| c.to_string())
        .collect();
    if !mixed.is_empty() {
        warnings.push(Warning::new(
            WarningCode::MixedChannel,
            format!(
                "channel(s) {} change to another instrument family mid-song",
                mixed.join(", ")
            ),
        ));
    }
    match mixed.len() {
        0 => 2,
        1 => 1,
        _ => 0,
    }
}

/// Selectors needed: 2 when every part is whole channels, 1 when at most half need a track, time or
/// key range, 0 otherwise.
fn selectors(parts: &[Part], warnings: &mut Vec<Warning>) -> u8 {
    if parts.is_empty() {
        warnings.push(Warning::new(WarningCode::NoParts, "it has no parts"));
        return 0;
    }
    let ranged: Vec<&str> = parts
        .iter()
        .filter(|p| {
            p.selectors
                .iter()
                .any(|s| s.track.is_some() || s.time_us.is_some() || s.keys.is_some())
        })
        .map(|p| p.name.as_str())
        .collect();
    if ranged.is_empty() {
        return 2;
    }
    warnings.push(Warning::new(
        WarningCode::RangedSelectors,
        format!(
            "{} of {} parts need track, time or key ranges: {}",
            ranged.len(),
            parts.len(),
            ranged.join(", ")
        ),
    ));
    if ranged.len() * 2 <= parts.len() {
        1
    } else {
        0
    }
}

/// Playable range: 2 when every melodic part fits its family's keys and polyphony, 1 when no part
/// is out by more than a little, 0 otherwise. Drum parts (no program) are skipped.
fn range(song: &Song, parts: &[Part], transpose: i8, warnings: &mut Vec<Warning>) -> u8 {
    let assigned = Parts::new(song, parts.to_vec());
    let mut worst = 0u8;
    for (index, part) in assigned.parts.iter().enumerate() {
        let Some(program) = part.program else {
            continue;
        };
        let family = &FAMILIES[usize::from(program & 0x7F) / 8];
        let notes: Vec<(u64, u64, u8)> = song
            .notes
            .iter()
            .zip(&assigned.note_part)
            .filter(|(n, p)| **p != NO_PART && usize::from(**p) == index && !n.drums)
            .map(|(n, _)| {
                let key = (i16::from(n.key) + i16::from(transpose)).clamp(0, 127) as u8;
                (n.start_us, n.end_us, key)
            })
            .collect();
        if notes.is_empty() {
            continue;
        }
        worst = worst.max(fit(&part.name, family, &notes, warnings));
    }
    COMPONENT_MAX - worst
}

/// How badly a part's notes miss `family`: 0 they fit, 1 a little, 2 more. Warns when they miss.
fn fit(name: &str, family: &Family, notes: &[(u64, u64, u8)], warnings: &mut Vec<Warning>) -> u8 {
    let outside = notes
        .iter()
        .filter(|(_, _, k)| *k < family.lowest || *k > family.highest)
        .count();
    let share = outside as f64 / notes.len() as f64;
    let polyphony = polyphony(notes);
    if outside > 0 {
        warnings.push(Warning::new(
            WarningCode::OutOfRange,
            format!(
                "part \"{name}\": {outside} of {} notes ({:.0}%) are outside keys {}-{}, the {} \
                 family's range",
                notes.len(),
                share * 100.0,
                family.lowest,
                family.highest,
                family.name
            ),
        ));
    }
    if polyphony > family.polyphony {
        warnings.push(Warning::new(
            WarningCode::TooManyNotes,
            format!(
                "part \"{name}\" plays up to {polyphony} notes at once; the {} family plays {}",
                family.name, family.polyphony
            ),
        ));
    }
    if outside == 0 && polyphony <= family.polyphony {
        0
    } else if share <= thresholds::SMALL_OUT_OF_RANGE
        && polyphony <= family.polyphony + thresholds::SMALL_POLYPHONY_EXCESS
    {
        1
    } else {
        2
    }
}

/// The most notes sounding at once. A note ending as another starts does not overlap it, nor does
/// one ending up to [`thresholds::LEGATO_OVERLAP_US`] after; a note with no length counts as one
/// sounding at its start.
fn polyphony(notes: &[(u64, u64, u8)]) -> usize {
    let mut edges: Vec<(u64, i32)> = Vec::with_capacity(notes.len() * 2);
    for &(start, end, _) in notes {
        let end = end
            .saturating_sub(thresholds::LEGATO_OVERLAP_US)
            .max(start + 1);
        edges.push((start, 1));
        edges.push((end, -1));
    }
    // Ends before starts at the same moment.
    edges.sort_unstable();
    let (mut now, mut most) = (0i32, 0i32);
    for (_, step) in edges {
        now += step;
        most = most.max(now);
    }
    most as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use pm_song::{Event, Note, Selector, suggest_parts};

    /// A song from `(start_ms, length_ms, key, channel)` notes, with `(channel, program)` set at
    /// the start and `(time_ms, channel, program)` changes later.
    fn song(
        notes: &[(u64, u64, u8, u8)],
        programs: &[(u8, u8)],
        changes: &[(u64, u8, u8)],
    ) -> Song {
        let program = |time_us, channel, program| Event {
            time_us,
            channel,
            command: 0xC0,
            data1: program,
            data2: 0,
            track: 0,
        };
        let mut events: Vec<Event> = programs.iter().map(|&(c, p)| program(0, c, p)).collect();
        events.extend(changes.iter().map(|&(t, c, p)| program(t * 1000, c, p)));
        let mut list: Vec<Note> = Vec::new();
        for &(start, length, key, channel) in notes {
            let note = Note {
                start_us: start * 1000,
                end_us: (start + length) * 1000,
                key,
                velocity: 100,
                channel,
                track: 0,
                drums: channel == pm_song::DRUM_CHANNEL,
            };
            for (time_us, command, data2) in [(note.start_us, 0x90, 100), (note.end_us, 0x80, 0)] {
                events.push(Event {
                    time_us,
                    channel,
                    command,
                    data1: key,
                    data2,
                    track: 0,
                });
            }
            list.push(note);
        }
        let rank = |e: &Event| match e.command {
            0x80 => 0,
            0x90 => 2,
            _ => 1,
        };
        events.sort_by_key(|e| (e.time_us, rank(e)));
        list.sort_by_key(|n| (n.start_us, n.key));
        let duration_us = events.last().map_or(0, |e| e.time_us);
        Song {
            events,
            notes: list,
            duration_us,
            longest_note_us: 0,
            discarded_events: 0,
            ..Song::default()
        }
    }

    /// Ninety seconds of piano (channel 0), bass (1), strings (2) and drums, a note each per second.
    fn band() -> Vec<(u64, u64, u8, u8)> {
        (0..90)
            .flat_map(|s| {
                let t = s * 1000;
                [
                    (t, 500, 60, 0),
                    (t, 500, 36, 1),
                    (t, 900, 67, 2),
                    (t, 100, 38, 9),
                ]
            })
            .collect()
    }

    fn codes(s: &Suitability) -> Vec<WarningCode> {
        s.warnings.iter().map(|w| w.code).collect()
    }

    #[test]
    fn a_clean_band_with_suggested_parts_scores_ten() {
        let song = song(&band(), &[(0, 0), (1, 33), (2, 48)], &[]);
        let parts = suggest_parts(&song);
        let rated = assess(&song, &parts, 0, Some(10));
        assert_eq!(rated.value, 10, "{rated:?}");
        assert!(rated.warnings.is_empty(), "{rated:?}");
        let unrated = assess(&song, &parts, 0, None);
        assert_eq!(unrated.value, 10);
        assert_eq!(unrated.breakdown.curator, None);
        assert_eq!(codes(&unrated), [WarningCode::NotRated]);
        // A middling rating pulls it down.
        assert_eq!(assess(&song, &parts, 0, Some(5)).value, 9);
    }

    #[test]
    fn a_short_sketch_loses_the_arrangement() {
        let song = song(&[(0, 500, 60, 0), (10_000, 500, 62, 0)], &[], &[]);
        let s = assess(&song, &suggest_parts(&song), 0, Some(10));
        assert_eq!(s.breakdown.arrangement, 0);
        assert_eq!(
            codes(&s),
            [
                WarningCode::FewChannels,
                WarningCode::ShortSong,
                WarningCode::SparseNotes
            ]
        );
    }

    #[test]
    fn a_channel_moving_to_another_family_costs_a_point() {
        // Channel 2 goes from strings to a trumpet half way; channel 0 from one piano to another.
        let song = song(
            &band(),
            &[(0, 0), (1, 33), (2, 48)],
            &[(45_000, 2, 56), (45_000, 0, 1)],
        );
        let s = assess(&song, &suggest_parts(&song), 0, None);
        assert_eq!(s.breakdown.channels, 1);
        assert!(s.warnings[0].message.contains("channel(s) 2 "), "{s:?}");
        let worse = self::song(
            &band(),
            &[(0, 0), (1, 33), (2, 48)],
            &[(45_000, 2, 56), (45_000, 0, 24)],
        );
        assert_eq!(
            assess(&worse, &suggest_parts(&worse), 0, None)
                .breakdown
                .channels,
            0
        );
    }

    #[test]
    fn parts_needing_ranges_score_lower() {
        let song = song(&band(), &[(0, 0), (1, 33), (2, 48)], &[]);
        let whole = |name: &str, channel| Part {
            name: name.into(),
            program: Some(0),
            selectors: vec![Selector::channel(channel)],
        };
        let hand = |name: &str, keys| Part {
            name: name.into(),
            program: Some(0),
            selectors: vec![Selector {
                keys: Some(keys),
                ..Selector::channel(2)
            }],
        };
        let half = [
            whole("Piano", 0),
            whole("Bass", 1),
            hand("Low", (0, 66)),
            hand("High", (67, 127)),
        ];
        assert_eq!(assess(&song, &half, 0, None).breakdown.selectors, 1);
        let most = [
            whole("Piano", 0),
            hand("Low", (0, 66)),
            hand("High", (67, 127)),
        ];
        let s = assess(&song, &most, 0, None);
        assert_eq!(s.breakdown.selectors, 0);
        assert!(codes(&s).contains(&WarningCode::RangedSelectors));
        assert_eq!(assess(&song, &[], 0, None).breakdown.selectors, 0);
    }

    #[test]
    fn a_part_its_instrument_cannot_play_loses_the_range() {
        // A bass (two notes at once) playing three-note chords.
        let chords: Vec<_> = (0..90)
            .flat_map(|s| {
                [
                    (s * 1000, 500, 36, 1),
                    (s * 1000, 500, 40, 1),
                    (s * 1000, 500, 43, 1),
                ]
            })
            .chain(band().into_iter().filter(|n| n.3 != 1))
            .collect();
        let song = song(&chords, &[(0, 0), (1, 33), (2, 48)], &[]);
        let s = assess(&song, &suggest_parts(&song), 0, None);
        assert_eq!(s.breakdown.range, 1, "{s:?}");
        assert!(s.warnings.iter().any(|w| {
            w.code == WarningCode::TooManyNotes
                && w.message
                    .contains("\"Electric Bass (finger)\" plays up to 3")
        }));

        // Transposed up three octaves, every bass note is out of range.
        let s = assess(&song, &suggest_parts(&song), 36, None);
        assert_eq!(s.breakdown.range, 0);
        assert!(codes(&s).contains(&WarningCode::OutOfRange));
    }

    #[test]
    fn a_few_notes_out_of_range_is_a_small_violation() {
        // One bass note in 90 above its range.
        let mut notes = band();
        notes.push((90_000, 500, 80, 1));
        let song = song(&notes, &[(0, 0), (1, 33), (2, 48)], &[]);
        let s = assess(&song, &suggest_parts(&song), 0, None);
        assert_eq!(s.breakdown.range, 1, "{s:?}");
    }

    #[test]
    fn polyphony_counts_overlaps_not_neighbors() {
        let ms = 1000;
        assert_eq!(
            polyphony(&[
                (0, 500 * ms, 60),
                (500 * ms, 900 * ms, 62),
                (600 * ms, 700 * ms, 64)
            ]),
            2
        );
        assert_eq!(polyphony(&[(5, 5, 60), (5, 5, 62)]), 2);
        // A legato line overlapping by a few milliseconds is one note at a time.
        assert_eq!(
            polyphony(&[(0, 520 * ms, 60), (500 * ms, 1020 * ms, 62)]),
            1
        );
    }

    #[test]
    fn a_suitability_round_trips_and_reads_newer_codes() {
        let song = song(&band(), &[(0, 0), (1, 33), (2, 48)], &[]);
        let s = assess(&song, &suggest_parts(&song), 0, None);
        let json = serde_json::to_string(&s).unwrap();
        assert!(
            !json.contains("\"curator\":") && !json.contains("\"rating\":"),
            "{json}"
        );
        assert_eq!(serde_json::from_str::<Suitability>(&json).unwrap(), s);
        let newer: Warning =
            serde_json::from_str(r#"{"code":"something_new","message":"m"}"#).unwrap();
        assert_eq!(newer.code, WarningCode::Other);
    }
}
