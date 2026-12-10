//! How well a song's words serve someone singing along, from 0 to 10: the lyrics suitability.
//!
//! Delegates the shared `lyrics` and `sync` 0–3 rubric to `sm-lyrics`, keeping PianoMachine's
//! 0–10 scaling and `no_melody` backing-track warning here.

use pm_song::Song;
use serde::{Deserialize, Serialize};
use sm_lyrics::suitability::{
    LyricsWarningCode as SmWarningCode, SuitabilityThresholds, assess, sync_alignment,
};
pub use sm_lyrics::{LYRICS_COMPONENT_MAX, LyricsBreakdown};
use sm_lyrics::{LyricTimeline, WordEnds};

/// The revision of the lyrics rubric; raised whenever a component, a threshold or a warning changes
/// meaning.
pub const LYRICS_REVISION: u32 = 2;

/// What a lyrics warning is about, stable across revisions of the wording.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LyricsWarningCode {
    /// No lyrics at all.
    NoLyrics,
    /// A handful of syllables and no more: usually the arranger's credits.
    NegligibleLyrics,
    /// Real words that stop early: a verse timed, then nothing.
    PartialLyrics,
    /// The lyric track holds chord names where the words should be.
    ChordNamesOnly,
    /// Real lyrics, but thinner than a song's.
    SparseLyrics,
    /// Real words, well timed, and too little of them to be worth choosing.
    BriefSinging,
    /// A space after every syllable or after none, so nothing says where a word ends.
    NoWordBoundaries,
    /// Lyrics arrive a line at a time.
    LineLevelLyrics,
    /// Every lyric timing point is at the start of the song.
    LyricsAllAtZero,
    /// The lyric timings mostly do not land on a note.
    PoorLyricSync,
    /// The words land on the music, but no single channel plays them: a backing track, its tune left
    /// to the singer. PianoMachine's own; it moves no score.
    NoMelody,
    /// A code from a newer rubric.
    #[serde(other)]
    Other,
}

impl From<SmWarningCode> for LyricsWarningCode {
    fn from(code: SmWarningCode) -> Self {
        match code {
            SmWarningCode::NoLyrics => Self::NoLyrics,
            SmWarningCode::NegligibleLyrics => Self::NegligibleLyrics,
            SmWarningCode::PartialLyrics => Self::PartialLyrics,
            SmWarningCode::ChordNamesOnly => Self::ChordNamesOnly,
            SmWarningCode::SparseLyrics => Self::SparseLyrics,
            SmWarningCode::BriefSinging => Self::BriefSinging,
            SmWarningCode::NoWordBoundaries => Self::NoWordBoundaries,
            SmWarningCode::LineLevelLyrics => Self::LineLevelLyrics,
            SmWarningCode::LyricsAllAtZero => Self::LyricsAllAtZero,
            SmWarningCode::PoorLyricSync => Self::PoorLyricSync,
        }
    }
}

/// A lyrics problem, in words a curator can act on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricsWarning {
    /// What it is about.
    pub code: LyricsWarningCode,
    /// What is wrong.
    pub message: String,
}

impl LyricsWarning {
    fn new(code: LyricsWarningCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// How well a song's words serve singing along.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricsSuitability {
    /// 0 to 10: the components' sum scaled from 6.
    pub value: u8,
    /// Where it came from.
    pub breakdown: LyricsBreakdown,
    /// What is wrong.
    #[serde(default)]
    pub warnings: Vec<LyricsWarning>,
    /// The [`LYRICS_REVISION`] of the rubric that scored it.
    #[serde(default)]
    pub revision: u32,
}

/// Scores `song`'s words: the song as loaded, its own keys and times.
pub fn assess_lyrics(song: &Song) -> LyricsSuitability {
    let thresholds = SuitabilityThresholds::default();
    let timeline = LyricTimeline {
        lines: song.lyrics.clone(),
        word_ends: if song.lyrics_divided {
            WordEnds::EverySyllableSpaced
        } else {
            WordEnds::AsWritten
        },
        lines_are_marked: song.lyrics_marked,
    };
    let melodic_onsets_ms: Vec<u64> = song
        .notes
        .iter()
        .filter(|n| !n.drums)
        .map(|n| n.start_us / 1_000)
        .collect();
    let duration_ms = song.duration_us / 1_000;

    let result = assess(&timeline, duration_ms, &melodic_onsets_ms, &thresholds);
    let mut warnings: Vec<LyricsWarning> = result
        .warnings
        .into_iter()
        .map(|w| LyricsWarning::new(w.code.into(), w.message))
        .collect();

    if let Some(alignment) = result.sync_alignment
        && alignment >= thresholds.poor_sync_alignment
    {
        let syllable_ms: Vec<u64> = song
            .lyrics
            .iter()
            .flat_map(|l| &l.syllables)
            .map(|s| s.start_us / 1_000)
            .collect();
        if let Some((channel, share)) = best_channel(song, &syllable_ms, thresholds.sync_window_ms)
            && share < thresholds.poor_sync_alignment
        {
            warnings.push(LyricsWarning::new(
                LyricsWarningCode::NoMelody,
                format!(
                    "no part plays the words: the closest, channel {}, has a note under only {:.0}% \
                     of the syllables; this looks like a backing track, with the tune left to the \
                     singer",
                    channel + 1,
                    share * 100.0
                ),
            ));
        }
    }

    let max = u32::from(LYRICS_COMPONENT_MAX) * 2;
    let total = u32::from(result.breakdown.total());
    LyricsSuitability {
        value: ((total * 10 + max / 2) / max) as u8,
        breakdown: result.breakdown,
        warnings,
        revision: LYRICS_REVISION,
    }
}

fn best_channel(song: &Song, syllable_ms: &[u64], window_ms: u64) -> Option<(u8, f32)> {
    let mut by_channel: [Vec<u64>; 16] = Default::default();
    for note in song.notes.iter().filter(|n| !n.drums) {
        by_channel[usize::from(note.channel & 15)].push(note.start_us / 1_000);
    }
    by_channel
        .into_iter()
        .enumerate()
        .filter(|(_, onsets)| !onsets.is_empty())
        .map(|(channel, onsets)| {
            (
                channel as u8,
                sync_alignment(&onsets, syllable_ms, window_ms),
            )
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
}
