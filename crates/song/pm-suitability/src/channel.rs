//! Per-channel measurements taken from a parsed song, for [`crate::melody`].
//!
//! KaraokeMachine's `km-suitability` `channel` module, measured from the song's paired notes in
//! microseconds rather than from its events in ticks.

use pm_song::Song;
use serde::Serialize;

use crate::thresholds::{VOCAL_KEY_MAX, VOCAL_KEY_MIN};

/// What one channel does over the course of a song.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ChannelStats {
    /// The channel, 0-based.
    pub channel: u8,
    /// Number of notes.
    pub note_count: u32,
    /// Note starts in milliseconds, ascending.
    pub onset_ms: Vec<u32>,
    /// Lowest note played.
    pub min_key: u8,
    /// Highest note played.
    pub max_key: u8,
    /// Median note, which describes the register better than the extremes.
    pub median_key: u8,
    /// Fraction of notes inside the plausible singing range.
    ///
    /// A fraction rather than a min/max test, so a single outlier note cannot disqualify a real
    /// melody line while a bass part is still ruled out decisively.
    pub vocal_key_fraction: f32,
    /// Fraction of sounding time with at most one note sounding, 0.0 to 1.0.
    ///
    /// A sung line is monophonic, so this is the cheapest way to rule a channel out.
    pub monophony: f32,
    /// Microseconds during which at least one note was sounding.
    pub sounding_us: u64,
    /// Whether the channel is a drum part ([`Song::drum_channels`]).
    pub drums: bool,
    /// Names of tracks that put notes on this channel.
    pub track_names: Vec<String>,
}

impl ChannelStats {
    /// Whether this is a drum channel.
    pub fn is_drums(&self) -> bool {
        self.drums
    }
}

/// Measures every channel that plays a note, ordered by channel number.
pub fn measure(song: &Song) -> Vec<ChannelStats> {
    (0..16u8)
        .filter_map(|channel| measure_one(song, channel))
        .collect()
}

fn measure_one(song: &Song, channel: u8) -> Option<ChannelStats> {
    let notes: Vec<_> = song.notes.iter().filter(|n| n.channel == channel).collect();
    if notes.is_empty() {
        return None;
    }

    let mut keys: Vec<u8> = notes.iter().map(|n| n.key).collect();
    keys.sort_unstable();
    let median_key = keys[keys.len() / 2];
    let in_range = keys
        .iter()
        .filter(|&&key| (VOCAL_KEY_MIN..=VOCAL_KEY_MAX).contains(&key))
        .count();
    let vocal_key_fraction = in_range as f32 / keys.len() as f32;

    // Sounding and polyphonic time, swept over every start and end: an end before a start at the
    // same moment, so a note struck again is not counted as overlapping itself.
    let mut edges: Vec<(u64, i32)> = notes
        .iter()
        .flat_map(|n| [(n.start_us, 1), (n.end_us, -1)])
        .collect();
    edges.sort_unstable();
    let (mut active, mut last, mut sounding_us, mut polyphonic_us) = (0i32, 0u64, 0u64, 0u64);
    for (time, step) in edges {
        let span = time.saturating_sub(last);
        if active >= 1 {
            sounding_us += span;
        }
        if active >= 2 {
            polyphonic_us += span;
        }
        last = time;
        active = (active + step).max(0);
    }
    let monophony = if sounding_us == 0 {
        // Every note is zero-length, so nothing ever overlaps. Treating that as monophonic would
        // hand a strong signal to a degenerate channel, so call it unknown instead.
        0.0
    } else {
        1.0 - (polyphonic_us as f32 / sounding_us as f32)
    };

    let mut tracks: Vec<u16> = notes.iter().map(|n| n.track).collect();
    tracks.sort_unstable();
    tracks.dedup();
    let track_names = tracks
        .iter()
        .filter_map(|&track| song.track_names.get(usize::from(track)).cloned().flatten())
        .collect();

    // Notes are sorted by start, so their onsets are too.
    let onset_ms = notes.iter().map(|n| ms(n.start_us)).collect();

    Some(ChannelStats {
        channel,
        drums: notes[0].drums,
        note_count: u32::try_from(notes.len()).unwrap_or(u32::MAX),
        onset_ms,
        min_key: keys[0],
        max_key: keys[keys.len() - 1],
        median_key,
        vocal_key_fraction,
        monophony: monophony.clamp(0.0, 1.0),
        sounding_us,
        track_names,
    })
}

/// Microseconds as whole milliseconds.
pub(crate) fn ms(us: u64) -> u32 {
    u32::try_from(us / 1_000).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use pm_song::{DRUM_CHANNEL, Note};

    use super::*;

    fn note(channel: u8, start_ms: u64, end_ms: u64, key: u8) -> Note {
        Note {
            start_us: start_ms * 1_000,
            end_us: end_ms * 1_000,
            key,
            velocity: 100,
            channel,
            track: 0,
            drums: channel == DRUM_CHANNEL,
        }
    }

    #[test]
    fn a_line_of_single_notes_is_monophonic() {
        let song = Song {
            notes: (0..10)
                .map(|i| note(0, i * 500, i * 500 + 400, 60))
                .collect(),
            ..Song::default()
        };
        let stats = measure(&song);
        assert_eq!(stats.len(), 1);
        assert!((stats[0].monophony - 1.0).abs() < 1e-6);
        assert_eq!(stats[0].onset_ms[1], 500);
    }

    #[test]
    fn chords_are_not_monophonic() {
        let song = Song {
            notes: (0..10)
                .flat_map(|i| [60, 64, 67].map(|k| note(1, i * 500, i * 500 + 400, k)))
                .collect(),
            ..Song::default()
        };
        assert!(measure(&song)[0].monophony < 0.01);
    }

    #[test]
    fn a_track_name_is_carried_to_its_channel() {
        let song = Song {
            notes: vec![note(3, 0, 100, 60)],
            track_names: vec![Some("Melody".to_owned())],
            ..Song::default()
        };
        assert_eq!(measure(&song)[0].track_names, ["Melody"]);
    }
}
