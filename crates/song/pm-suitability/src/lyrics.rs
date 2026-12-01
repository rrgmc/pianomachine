//! How well a song's words serve someone singing along, from 0 to 10: the lyrics suitability.
//!
//! **Kept apart from the [suitability](crate::Suitability)**, which rates how well a song suits
//! playing along: PianoMachine needs no words, so a fine instrumental must not lose marks for
//! having none. The Builder shows the two side by side.
//!
//! Ported from KaraokeMachine's `km-suitability` (`suitability.rs`): its two lyric components,
//! `lyrics` and `sync`, each 0 to 3, with their warnings, thresholds and wording. Two differences,
//! both from what PianoMachine reads of a file:
//!
//! - **Sync is measured against every melodic channel.** KaraokeMachine asks it of the melody
//!   channel when its melody detection found one without the words' help; PianoMachine has no
//!   melody detection, so it always takes KaraokeMachine's fallback.
//! - **No encoding warning**: `pm-song` does not say whether its encoding was a guess.
//!
//! One warning is PianoMachine's own, `no_melody`: words timed to the music that no single channel
//! plays, which is a backing track whose tune was left to the singer. It moves no score.
//!
//! `pm-song` also drops lines that are only a publisher's notice or contact details, and banners at
//! either end, before anything here reads them; KaraokeMachine keeps them and sets them aside here
//! as credits. A line whose contact details were masked is still set aside, as KaraokeMachine does.

use pm_song::{DRUM_CHANNEL, Song};
use serde::{Deserialize, Serialize};

use crate::thresholds;

/// The revision of the lyrics rubric; raised whenever a component, a threshold or a warning changes
/// meaning.
///
/// 2: the `no_melody` warning.
pub const LYRICS_REVISION: u32 = 2;

/// The most each lyric component scores.
pub const LYRICS_COMPONENT_MAX: u8 = 3;

/// The score of each lyric component, each 0 to [`LYRICS_COMPONENT_MAX`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricsBreakdown {
    /// Are there lyrics, enough of them, and are they timed per syllable?
    pub lyrics: u8,
    /// Do the lyric timings land on the music?
    pub sync: u8,
}

impl LyricsBreakdown {
    /// The components summed, 0 to 6.
    pub fn total(&self) -> u8 {
        self.lyrics + self.sync
    }
}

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

/// How finely the words are timed, as KaraokeMachine's `LyricGranularity` reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Granularity {
    None,
    LineLevel,
    SyllableLevel,
}

fn granularity(song: &Song) -> Granularity {
    if song.lyrics.is_empty() {
        return Granularity::None;
    }
    let syllables: usize = song.lyrics.iter().map(|l| l.syllables.len()).sum();
    if syllables as f64 / song.lyrics.len() as f64 > 1.5 {
        Granularity::SyllableLevel
    } else {
        Granularity::LineLevel
    }
}

/// Scores `song`'s words: the song as loaded, its own keys and times.
pub fn assess_lyrics(song: &Song) -> LyricsSuitability {
    let mut warnings = Vec::new();
    let mut breakdown = LyricsBreakdown::default();
    let granularity = granularity(song);
    let duration_ms = song.duration_us / 1000;

    // Quantity is asked before granularity: a lyric track holding a phone number is
    // syllable-timed, perfectly synced and completely unsingable.
    let content = LyricContent::measure(song, duration_ms);
    let syllable_ms: Vec<u64> = song
        .lyrics
        .iter()
        .flat_map(|l| &l.syllables)
        .map(|s| s.start_us / 1000)
        .collect();
    let all_at_zero = !syllable_ms.is_empty() && syllable_ms.iter().all(|&t| t == 0);
    // A song always has notes in PianoMachine (`pm-song` refuses one without), so KaraokeMachine's
    // "lyrics without notes" cannot arise.
    let negligible = content.is_negligible() && !all_at_zero;
    let chord_chart = content.is_chord_chart() && !all_at_zero;
    let brief = content.is_too_brief() && !all_at_zero;

    breakdown.lyrics = match granularity {
        Granularity::None => {
            warnings.push(LyricsWarning::new(
                LyricsWarningCode::NoLyrics,
                "no lyrics found; there are no words to sing along to",
            ));
            0
        }
        _ if chord_chart => {
            warnings.push(LyricsWarning::new(
                LyricsWarningCode::ChordNamesOnly,
                format!(
                    "the lyric track holds chord names rather than words ({} of {} lines); there \
                     is nothing to sing along to",
                    content.chord_lines, content.judged_lines
                ),
            ));
            0
        }
        _ if negligible => {
            let (code, message) = content.unsingable(duration_ms);
            warnings.push(LyricsWarning::new(code, message));
            0
        }
        _ if brief => {
            warnings.push(LyricsWarning::new(
                LyricsWarningCode::BriefSinging,
                format!(
                    "only {} of singing across {}; there is too little of it to be worth choosing",
                    format_duration(content.sung_ms),
                    format_duration(duration_ms)
                ),
            ));
            0
        }
        Granularity::LineLevel => {
            warnings.push(LyricsWarning::new(
                LyricsWarningCode::LineLevelLyrics,
                "lyrics are timed a line at a time, so the highlight cannot follow the words",
            ));
            1
        }
        Granularity::SyllableLevel if content.is_sparse() => {
            warnings.push(LyricsWarning::new(
                LyricsWarningCode::SparseLyrics,
                format!(
                    "only {} syllable(s), covering {:.0}% of the song; thinner than a song usually is",
                    content.syllables,
                    content.coverage * 100.0
                ),
            ));
            2
        }
        Granularity::SyllableLevel if song.lyrics_divided => {
            warnings.push(LyricsWarning::new(
                LyricsWarningCode::NoWordBoundaries,
                "the file spaces every syllable or none of them, so nothing in it says where a \
                 word ends; the words are drawn divided rather than joined",
            ));
            2
        }
        Granularity::SyllableLevel => 3,
    };

    // Negligible lyrics, a chord chart and a file over in forty seconds score nothing here either:
    // how well they land on the music is not a question about words worth singing.
    breakdown.sync = if granularity == Granularity::None || negligible || chord_chart || brief {
        0
    } else if all_at_zero {
        warnings.push(LyricsWarning::new(
            LyricsWarningCode::LyricsAllAtZero,
            "every lyric timing point is at the start of the song; the words cannot be followed",
        ));
        0
    } else {
        let alignment = sync_alignment(song, &syllable_ms);
        let best = best_channel(song, &syllable_ms);
        if alignment < thresholds::POOR_SYNC_ALIGNMENT {
            warnings.push(LyricsWarning::new(
                LyricsWarningCode::PoorLyricSync,
                format!(
                    "only {:.0}% of syllables land near a note; the lyrics may not be timed to \
                     this arrangement",
                    alignment * 100.0
                ),
            ));
        } else if let Some((channel, share)) = best
            && share < thresholds::POOR_SYNC_ALIGNMENT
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
        (alignment * 3.0).round().clamp(0.0, 3.0) as u8
    };

    let max = u32::from(LYRICS_COMPONENT_MAX) * 2;
    let total = u32::from(breakdown.total());
    LyricsSuitability {
        value: ((total * 10 + max / 2) / max) as u8,
        breakdown,
        warnings,
        revision: LYRICS_REVISION,
    }
}

/// How much of a song is actually sung, once obvious credits are set aside.
///
/// Coverage catches a credit block over a few seconds of a long file; the syllable count, a word at
/// the start and another at the end; the span, a file sung all the way through that lasts forty
/// seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
struct LyricContent {
    /// Syllables not on a credit line.
    syllables: usize,
    /// Milliseconds between the first and last counted syllable.
    sung_ms: u64,
    /// That span as a share of the song.
    coverage: f32,
    /// Lines set aside as credits.
    credit_lines: usize,
    /// Lines with text that are not credits.
    judged_lines: usize,
    /// Of those, lines of nothing but chord names (still counted as syllables).
    chord_lines: usize,
}

impl LyricContent {
    fn measure(song: &Song, duration_ms: u64) -> Self {
        let (mut syllables, mut credit_lines, mut judged_lines, mut chord_lines) = (0, 0, 0, 0);
        let mut first: Option<u64> = None;
        let mut last = 0u64;
        for line in &song.lyrics {
            let text = line.text();
            if line.contact_redacted || is_credit_line(&text) {
                credit_lines += 1;
                continue;
            }
            if line.syllables.is_empty() {
                continue;
            }
            if !text.trim().is_empty() {
                judged_lines += 1;
                if is_chord_symbol(&text) {
                    chord_lines += 1;
                }
            }
            syllables += line.syllables.len();
            let (start, end) = (line.start_us / 1000, line.end_us / 1000);
            first = Some(first.map_or(start, |f| f.min(start)));
            last = last.max(end);
        }
        let sung_ms = match first {
            Some(first) if last > first => last - first,
            _ => 0,
        };
        let coverage = if duration_ms > 0 {
            sung_ms as f32 / duration_ms as f32
        } else {
            0.0
        };
        Self {
            syllables,
            sung_ms,
            coverage: coverage.clamp(0.0, 1.0),
            credit_lines,
            judged_lines,
            chord_lines,
        }
    }

    fn is_chord_chart(&self) -> bool {
        self.chord_lines >= thresholds::MIN_CHORD_LINES
            && self.chord_lines as f32 >= self.judged_lines as f32 * thresholds::CHORD_CHART_SHARE
    }

    fn is_negligible(&self) -> bool {
        self.syllables < thresholds::MIN_LYRIC_SYLLABLES
            || self.coverage < thresholds::MIN_LYRIC_COVERAGE
    }

    fn is_sparse(&self) -> bool {
        self.syllables < thresholds::SPARSE_LYRIC_SYLLABLES
            || self.coverage < thresholds::SPARSE_LYRIC_COVERAGE
    }

    fn is_too_brief(&self) -> bool {
        self.sung_ms < thresholds::MIN_SUNG_MS
    }

    /// Too few syllables (a business card) or words that stop early (a verse timed, then nothing).
    fn unsingable(&self, duration_ms: u64) -> (LyricsWarningCode, String) {
        let credits = match self.credit_lines {
            0 => String::new(),
            1 => " (1 line looked like credits and was not counted)".to_owned(),
            n => format!(" ({n} lines looked like credits and were not counted)"),
        };
        if self.syllables < thresholds::MIN_LYRIC_SYLLABLES {
            return (
                LyricsWarningCode::NegligibleLyrics,
                format!(
                    "only {} syllable(s) of lyrics, covering {:.0}% of the song; there is nothing \
                     to sing along to{credits}",
                    self.syllables,
                    self.coverage * 100.0
                ),
            );
        }
        (
            LyricsWarningCode::PartialLyrics,
            format!(
                "the words stop after {:.0}% of the song — {} syllable(s), ending around {}; the \
                 rest is not timed for singing{credits}",
                self.coverage * 100.0,
                self.syllables,
                format_duration((self.coverage as f64 * duration_ms as f64) as u64)
            ),
        )
    }
}

/// Whether a lyric line is somebody's contact details: an email or web address, or mostly the
/// digits of a telephone number. A name is not caught; a name can be a lyric.
fn is_credit_line(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return false;
    }
    let lower = trimmed.to_lowercase();
    if let Some((_, after)) = lower.split_once('@')
        && after.contains('.')
        && !after.chars().any(char::is_whitespace)
    {
        return true;
    }
    if lower.contains("http://") || lower.contains("https://") || lower.contains("www.") {
        return true;
    }
    let digits = trimmed.chars().filter(char::is_ascii_digit).count();
    let solid = trimmed.chars().filter(|c| !c.is_whitespace()).count();
    digits >= 7 && solid > 0 && digits * 2 >= solid
}

/// Whether a lyric line is chord names and nothing else, joined (`F#m7`, `A7/G`) or spread over
/// words (`A  min 7th    /G`); at least one word must be a root, and roots are uppercase because
/// `a` and `be` are English.
fn is_chord_symbol(text: &str) -> bool {
    let mut roots = 0usize;
    for word in text.split_whitespace() {
        if let Some(rest) = strip_root(word) {
            if !is_chord_suffix(rest) {
                return false;
            }
            roots += 1;
        } else if !is_chord_suffix(word) {
            return false;
        }
    }
    roots > 0
}

fn strip_root(word: &str) -> Option<&str> {
    let rest = word.strip_prefix(['A', 'B', 'C', 'D', 'E', 'F', 'G'])?;
    Some(rest.strip_prefix(['#', 'b']).unwrap_or(rest))
}

fn is_chord_suffix(text: &str) -> bool {
    // Longest first, so `min` is not read as `m` followed by `in`.
    const PIECES: [&str; 17] = [
        "maj", "Maj", "MAJ", "min", "Min", "MIN", "dim", "aug", "sus", "add", "th", "M", "m", "+",
        "-", "#", "b",
    ];
    let mut rest = text;
    while !rest.is_empty() {
        if let Some(bass) = rest.strip_prefix('/') {
            return strip_root(bass).is_some_and(str::is_empty);
        }
        if let Some(after) = rest.strip_prefix(|c: char| c.is_ascii_digit()) {
            rest = after;
        } else if let Some(after) = PIECES.iter().find_map(|piece| rest.strip_prefix(piece)) {
            rest = after;
        } else {
            return false;
        }
    }
    true
}

/// The share of syllables landing within [`thresholds::SYNC_WINDOW_MS`] of a note's start on a
/// melodic channel. Drums are left out: words coincide with the beat in almost every file.
fn sync_alignment(song: &Song, syllable_ms: &[u64]) -> f32 {
    alignment(
        song.notes
            .iter()
            .filter(|n| n.channel != DRUM_CHANNEL)
            .map(|n| n.start_us / 1000)
            .collect(),
        syllable_ms,
    )
}

/// The melodic channel (zero-based) whose notes land under the most syllables, and that share: the
/// channel that would carry the tune, were there one. `None` without a melodic note.
fn best_channel(song: &Song, syllable_ms: &[u64]) -> Option<(u8, f32)> {
    let mut by_channel: [Vec<u64>; 16] = Default::default();
    for note in song.notes.iter().filter(|n| n.channel != DRUM_CHANNEL) {
        by_channel[usize::from(note.channel & 15)].push(note.start_us / 1000);
    }
    by_channel
        .into_iter()
        .enumerate()
        .filter(|(_, onsets)| !onsets.is_empty())
        .map(|(channel, onsets)| (channel as u8, alignment(onsets, syllable_ms)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
}

/// The share of `syllable_ms` within [`thresholds::SYNC_WINDOW_MS`] of one of `onsets`.
fn alignment(mut onsets: Vec<u64>, syllable_ms: &[u64]) -> f32 {
    if syllable_ms.is_empty() || onsets.is_empty() {
        return 0.0;
    }
    onsets.sort_unstable();
    onsets.dedup();
    let matched = syllable_ms
        .iter()
        .filter(|&&t| nearest_distance(&onsets, t) <= thresholds::SYNC_WINDOW_MS)
        .count();
    matched as f32 / syllable_ms.len() as f32
}

fn nearest_distance(sorted: &[u64], target: u64) -> u64 {
    match sorted.binary_search(&target) {
        Ok(_) => 0,
        Err(i) => {
            let after = sorted.get(i).map(|&v| v.abs_diff(target));
            let before = i
                .checked_sub(1)
                .and_then(|i| sorted.get(i))
                .map(|&v| v.abs_diff(target));
            before.into_iter().chain(after).min().unwrap_or(u64::MAX)
        }
    }
}

fn format_duration(ms: u64) -> String {
    format!("{}:{:02}", ms / 60_000, (ms / 1_000) % 60)
}

#[cfg(test)]
mod tests {
    use pm_song::{LyricLine, Note, Syllable};

    use super::*;

    /// A song of `seconds` with a piano note on every half second, and `lines` of `words` each,
    /// one syllable a half second from `first_s`, each on a note when `synced`.
    fn sung(seconds: u64, lines: usize, words: usize, first_s: u64, synced: bool) -> Song {
        let notes: Vec<Note> = (0..seconds * 2)
            .map(|i| Note {
                start_us: i * 500_000,
                end_us: i * 500_000 + 400_000,
                key: 60,
                velocity: 100,
                channel: 0,
                track: 0,
            })
            .collect();
        let offset = if synced { 0 } else { 250_000 };
        let mut t = first_s * 1_000_000 + offset;
        let lyrics = (0..lines)
            .map(|_| {
                let syllables: Vec<Syllable> = (0..words)
                    .map(|w| {
                        let s = Syllable {
                            text: if w + 1 == words {
                                "la".into()
                            } else {
                                "la ".into()
                            },
                            start_us: t,
                            end_us: t + 400_000,
                        };
                        t += 500_000;
                        s
                    })
                    .collect();
                LyricLine {
                    start_us: syllables[0].start_us,
                    end_us: syllables[syllables.len() - 1].end_us,
                    syllables,
                    contact_redacted: false,
                }
            })
            .collect();
        Song {
            notes,
            duration_us: seconds * 1_000_000,
            lyrics,
            ..Song::default()
        }
    }

    fn codes(s: &LyricsSuitability) -> Vec<LyricsWarningCode> {
        s.warnings.iter().map(|w| w.code).collect()
    }

    #[test]
    fn well_timed_words_across_the_song_score_ten() {
        let s = assess_lyrics(&sung(180, 40, 8, 5, true));
        assert_eq!(s.breakdown, LyricsBreakdown { lyrics: 3, sync: 3 });
        assert_eq!(s.value, 10);
        assert!(s.warnings.is_empty(), "{s:?}");
    }

    #[test]
    fn no_words_score_zero() {
        let s = assess_lyrics(&sung(180, 0, 0, 0, true));
        assert_eq!(s.value, 0);
        assert_eq!(codes(&s), [LyricsWarningCode::NoLyrics]);
    }

    #[test]
    fn words_off_the_notes_lose_the_sync() {
        let s = assess_lyrics(&sung(180, 40, 8, 5, false));
        assert_eq!(s.breakdown, LyricsBreakdown { lyrics: 3, sync: 0 });
        assert_eq!(s.value, 5);
        assert_eq!(codes(&s), [LyricsWarningCode::PoorLyricSync]);
    }

    #[test]
    fn words_no_single_channel_plays_are_a_backing_track() {
        // Three accompaniment channels take turns under the words: together they carry the sync,
        // alone none plays the tune.
        let mut song = sung(180, 40, 8, 5, true);
        for (i, note) in song.notes.iter_mut().enumerate() {
            note.channel = (i % 3) as u8;
        }
        let s = assess_lyrics(&song);
        assert_eq!(s.breakdown, LyricsBreakdown { lyrics: 3, sync: 3 });
        assert_eq!(codes(&s), [LyricsWarningCode::NoMelody]);
        assert!(s.warnings[0].message.contains("only 33%"), "{s:?}");
    }

    #[test]
    fn a_verse_and_nothing_after_is_partial() {
        let s = assess_lyrics(&sung(400, 6, 8, 5, true));
        assert_eq!(s.value, 0);
        assert_eq!(codes(&s), [LyricsWarningCode::PartialLyrics]);
    }

    #[test]
    fn a_business_card_is_not_lyrics() {
        let mut song = sung(180, 3, 4, 5, true);
        for line in &mut song.lyrics {
            line.contact_redacted = true;
        }
        let s = assess_lyrics(&song);
        assert_eq!(codes(&s), [LyricsWarningCode::NegligibleLyrics]);
        assert!(
            s.warnings[0]
                .message
                .contains("3 lines looked like credits")
        );
    }

    #[test]
    fn a_line_at_a_time_scores_one_for_the_words() {
        let s = assess_lyrics(&sung(180, 120, 1, 5, true));
        assert_eq!(s.breakdown.lyrics, 1);
        assert_eq!(codes(&s), [LyricsWarningCode::LineLevelLyrics]);
    }

    #[test]
    fn divided_words_lose_a_point() {
        let mut song = sung(180, 40, 8, 5, true);
        song.lyrics_divided = true;
        let s = assess_lyrics(&song);
        assert_eq!(s.breakdown.lyrics, 2);
        assert_eq!(codes(&s), [LyricsWarningCode::NoWordBoundaries]);
    }

    #[test]
    fn a_chord_chart_is_not_words() {
        let mut song = sung(180, 40, 8, 5, true);
        for line in &mut song.lyrics {
            for (i, s) in line.syllables.iter_mut().enumerate() {
                s.text = if i % 2 == 0 {
                    "Am7 ".into()
                } else {
                    "G/B ".into()
                };
            }
        }
        let s = assess_lyrics(&song);
        assert_eq!(s.value, 0);
        assert_eq!(codes(&s), [LyricsWarningCode::ChordNamesOnly]);
    }

    #[test]
    fn chords_and_words_are_told_apart() {
        assert!(is_chord_symbol("F#m7"));
        assert!(is_chord_symbol("A  min 7th    /G"));
        assert!(!is_chord_symbol("A little love"));
        assert!(!is_chord_symbol("dim the lights"));
        assert!(is_credit_line("someone@example.com"));
        assert!(!is_credit_line("party like it is 1999"));
        assert!(is_credit_line("(0**19) 5550123"));
    }

    #[test]
    fn it_serializes_both_ways() {
        let s = assess_lyrics(&sung(180, 40, 8, 5, false));
        let json = serde_json::to_string(&s).expect("serializes");
        assert!(json.contains("\"poor_lyric_sync\""), "{json}");
        let back: LyricsSuitability = serde_json::from_str(&json).expect("reads");
        assert_eq!(back, s);
    }
}
