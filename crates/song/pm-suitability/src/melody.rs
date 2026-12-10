//! Finding the melody channel, or declining to, delegating to `sm-melody`.

use pm_song::Song;
pub use sm_melody::{Abstention, MelodyChannel, MelodyEvidence, MelodyOutcome, MelodySignal};
use sm_melody::{MelodyLyrics, MelodyThresholds};

use crate::channel::{ChannelStats, ms};

fn lyrics_view(song: &Song, thresholds: &MelodyThresholds) -> (Vec<u32>, Vec<u32>, bool) {
    let syllable_ms: Vec<u32> = song
        .lyrics
        .iter()
        .flat_map(|line| &line.syllables)
        .map(|s| ms(s.start_us))
        .collect();
    let line_start_ms: Vec<u32> = song.lyrics.iter().map(|line| ms(line.start_us)).collect();
    let letter_typed = sm_melody::is_letter_typed(
        song.lyrics_marked,
        song.lyrics.len(),
        song.lyrics
            .iter()
            .flat_map(|line| &line.syllables)
            .map(|s| s.text.as_str()),
        thresholds,
    );
    (syllable_ms, line_start_ms, letter_typed)
}

/// Attempts to identify the melody channel.
pub fn detect(song: &Song, channels: &[ChannelStats]) -> MelodyOutcome {
    let thresholds = MelodyThresholds::default();
    let (syllable_ms, line_start_ms, letter_typed) = lyrics_view(song, &thresholds);
    let lyrics = MelodyLyrics {
        syllable_ms: &syllable_ms,
        line_start_ms: &line_start_ms,
        letter_typed,
    };
    sm_melody::detect(channels, &lyrics, &thresholds)
}

/// Every non-drum channel that sounds, weighed as a melody candidate, strongest first.
pub fn rank(song: &Song, channels: &[ChannelStats]) -> Vec<MelodyEvidence> {
    let thresholds = MelodyThresholds::default();
    let (syllable_ms, line_start_ms, letter_typed) = lyrics_view(song, &thresholds);
    let lyrics = MelodyLyrics {
        syllable_ms: &syllable_ms,
        line_start_ms: &line_start_ms,
        letter_typed,
    };
    sm_melody::rank(channels, &lyrics, &thresholds)
}

/// Fraction of a channel's notes, among those played while the words run, that start on a syllable.
pub fn notes_on_the_words(song: &Song, stats: &ChannelStats) -> f32 {
    let thresholds = MelodyThresholds::default();
    let (syllable_ms, line_start_ms, letter_typed) = lyrics_view(song, &thresholds);
    let lyrics = MelodyLyrics {
        syllable_ms: &syllable_ms,
        line_start_ms: &line_start_ms,
        letter_typed,
    };
    sm_melody::notes_on_the_words(&lyrics, stats, &thresholds)
}
