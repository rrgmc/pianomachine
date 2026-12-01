//! Finding the melody channel, or declining to.
//!
//! A guide-melody toggle is only useful if it mutes the right channel. Muting the wrong one ruins
//! the song, which makes a false positive strictly worse than no detection at all. So this module
//! is built to **abstain**: several independent signals must agree, and the winner must beat the
//! runner-up clearly, or nothing is claimed and the feature stays hidden for that song.
//!
//! KaraokeMachine's `km-suitability` `melody` module, measured in the song's own milliseconds. The
//! Package Builder runs it as it scans, to show which channel carries the sung line; nothing plays
//! differently for it.

use pm_song::Song;
use serde::Serialize;

use crate::channel::{ChannelStats, ms};
use crate::thresholds as t;

/// A signal that supported a channel being the melody.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MelodySignal {
    /// A track putting notes on this channel is named for the melody or the voice.
    TrackName,
    /// Note onsets line up with the lyric syllables.
    LyricAlignment,
    /// Each syllable has a note of its own nearby, where the words are timed too loosely to align.
    NotePerSyllable,
    /// The channel plays one note at a time.
    Monophonic,
    /// The notes sit in a range a person could sing.
    VocalRange,
    /// Channel 4 (1-based), the common karaoke convention.
    ConventionalChannel,
}

/// A confidently detected melody channel.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MelodyChannel {
    /// The channel, 0-based.
    pub channel: u8,
    /// How strongly the evidence favored it, 0.0 to 1.0.
    pub confidence: f32,
    /// Which signals fired, so a borderline call can be audited.
    pub signals: Vec<MelodySignal>,
    /// Fraction of syllables with a note onset on this channel, or of line starts where the words
    /// are typed one letter to an event.
    pub lyric_alignment: f32,
    /// Fraction of sounding time with at most one note.
    pub monophony: f32,
}

/// How strongly one channel's own evidence favors it being the melody.
///
/// **Evidence is not [`MelodyChannel::confidence`], and the two must not be read as the same
/// number.** Confidence folds in how far the winner stands clear of the field, which is a property
/// of the song and not of the channel; evidence is the channel's own signals alone, so every channel
/// has one and they can be put in a column beside each other.
///
/// A channel the gates rule out still carries its evidence, with [`Self::eligible`] saying so: a
/// person looking at a song that abstained is asking which channel came closest, and a blank row
/// does not answer that.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MelodyEvidence {
    /// The channel, 0-based.
    pub channel: u8,
    /// The strength of this channel's own signals, 0.0 to 1.0.
    pub evidence: f32,
    /// Which signals fired.
    pub signals: Vec<MelodySignal>,
    /// Fraction of syllables with a note onset on this channel, or of line starts where the words
    /// are typed one letter to an event.
    pub lyric_alignment: f32,
    /// Fraction of sounding time with at most one note.
    pub monophony: f32,
    /// Whether the channel passed the gates [`detect`] applies before it weighs anything: one
    /// line, inside singing range, sounding while the words are sung, and something beyond
    /// monophony tying it to the singing.
    pub eligible: bool,
}

/// Why no melody channel was claimed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Abstention {
    /// The song has no notes on any non-drum channel.
    NoCandidates,
    /// No channel plays one note at a time.
    NothingMonophonic,
    /// The monophonic channels are all outside singing range -- a bass or a bell part, not a tune.
    OutsideVocalRange,
    /// The channels left are silent while the words are sung -- an intro riff or a fill between
    /// verses, whatever its track is called.
    SilentUnderTheWords,
    /// A monophonic channel exists, but nothing ties it to the singing.
    NoSupportingEvidence,
    /// Two or more channels are equally plausible, so picking one would be a guess.
    Ambiguous,
}

/// The outcome of melody detection.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum MelodyOutcome {
    /// A channel was identified.
    Found(MelodyChannel),
    /// Nothing was claimed, with the reason.
    Abstained {
        /// Why detection declined.
        abstained: Abstention,
    },
}

impl MelodyOutcome {
    /// The detected channel, if any.
    pub fn channel(&self) -> Option<&MelodyChannel> {
        match self {
            Self::Found(melody) => Some(melody),
            Self::Abstained { .. } => None,
        }
    }

    /// Whether a channel was claimed.
    pub fn is_found(&self) -> bool {
        matches!(self, Self::Found(_))
    }
}

/// Track names that indicate the melody or the sung line, across the languages the corpus uses.
///
/// `tema` earns its place from real files: Brazilian sequencers routinely name the guide-melody
/// track "Tema", and without it the detector abstained on songs whose melody was clearly labeled.
const MELODY_NAMES: [&str; 15] = [
    "melody",
    "melodia",
    "melodie",
    "vocal",
    "voice",
    "voz",
    "lead",
    "sing",
    "guide",
    "tune",
    "canto",
    "cantor",
    "gesang",
    "tema",
    "principal",
];

/// A candidate channel with its score and evidence.
struct Candidate {
    channel: u8,
    score: f32,
    signals: Vec<MelodySignal>,
    lyric_alignment: f32,
    monophony: f32,
}

/// Attempts to identify the melody channel.
///
/// A line doubled on its own channel is weighed first, and it is claimed only when it wins
/// outright. Where it merely ties a single-voice line, the field without it decides, so admitting
/// a doubled line takes no channel away from a song.
pub fn detect(song: &Song, channels: &[ChannelStats]) -> MelodyOutcome {
    let with_doubled = decide(song, channels, Voices::Doubled);
    if with_doubled.is_found() {
        return with_doubled;
    }
    decide(song, channels, Voices::Single)
}

/// How many voices a candidate channel may carry.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Voices {
    /// One note at a time, to [`t::MELODY_MIN_MONOPHONY`].
    Single,
    /// The same, or a line the words land on down to
    /// [`t::MELODY_MIN_MONOPHONY_ALIGNED`].
    Doubled,
}

/// Applies the gates and the margin to the channels `voices` admits.
fn decide(song: &Song, channels: &[ChannelStats], voices: Voices) -> MelodyOutcome {
    let eligible: Vec<&ChannelStats> = channels
        .iter()
        .filter(|stats| !stats.is_drums() && stats.note_count > 0)
        .collect();

    if eligible.is_empty() {
        return MelodyOutcome::Abstained {
            abstained: Abstention::NoCandidates,
        };
    }

    // Syllable positions in wall-clock time. The alignment window is a perceptual quantity, so it
    // has to be compared in milliseconds rather than ticks, which vary with tempo.
    let syllable_ms: Vec<u32> = syllables_ms(song);
    let sung_ms = sung_points_ms(song);

    let monophonic: Vec<&ChannelStats> = eligible
        .iter()
        .copied()
        .filter(|stats| match voices {
            Voices::Single => stats.monophony >= t::MELODY_MIN_MONOPHONY,
            Voices::Doubled => plays_one_line(song, stats, &sung_ms),
        })
        .collect();

    if monophonic.is_empty() {
        return MelodyOutcome::Abstained {
            abstained: Abstention::NothingMonophonic,
        };
    }

    // Singable range is a gate, not a bonus. A bass line is monophonic, and its notes land on most
    // syllables because it follows the rhythm, so alignment alone cannot separate it from the tune.
    // Register can: nobody sings a line whose notes sit two octaves below the voice.
    let singable: Vec<&ChannelStats> = monophonic
        .iter()
        .copied()
        .filter(|stats| t::is_vocal_range(stats.median_key, stats.vocal_key_fraction))
        .collect();

    if singable.is_empty() {
        return MelodyOutcome::Abstained {
            abstained: Abstention::OutsideVocalRange,
        };
    }

    // A sung line plays while the words are sung. This is the gate a track name cannot pass on its
    // own: a part called `Melody` that sounds only in the intro and between the verses is not the
    // line being sung, and a toggle muting it would leave the singer the same song with a riff
    // missing.
    let present: Vec<&ChannelStats> = singable
        .iter()
        .copied()
        .filter(|stats| plays_under_the_words(stats, &syllable_ms))
        .collect();

    if present.is_empty() {
        return MelodyOutcome::Abstained {
            abstained: Abstention::SilentUnderTheWords,
        };
    }

    let mut candidates: Vec<Candidate> = present
        .iter()
        .map(|stats| score(song, stats, &sung_ms))
        .collect();

    // Anything with no supporting evidence beyond being monophonic is not a candidate. A bass line
    // is monophonic too.
    candidates.retain(is_tied_to_the_singing);

    if candidates.is_empty() {
        return MelodyOutcome::Abstained {
            abstained: Abstention::NoSupportingEvidence,
        };
    }

    candidates.sort_by(|a, b| b.score.total_cmp(&a.score));
    let best = &candidates[0];

    if let Some(runner_up) = candidates.get(1) {
        // A clear margin is required. Two plausible channels mean the file does not tell us which
        // one carries the tune, and guessing is what this module exists to avoid.
        let beaten = runner_up.score <= 0.0 || best.score >= runner_up.score * t::MELODY_MARGIN;
        if !beaten {
            return MelodyOutcome::Abstained {
                abstained: Abstention::Ambiguous,
            };
        }
    }

    MelodyOutcome::Found(MelodyChannel {
        channel: best.channel,
        confidence: confidence(best, &candidates),
        signals: best.signals.clone(),
        lyric_alignment: best.lyric_alignment,
        monophony: best.monophony,
    })
}

/// Every non-drum channel that sounds, weighed as a melody candidate, strongest first.
///
/// **What [`detect`] weighed, without the choosing.** Detection answers one channel or none, which
/// is what a machine needs and what a person auditing a song does not: a song that abstained as
/// ambiguous has two channels a curator may want to tell apart, and one that found nothing has a
/// runner-up worth seeing. This reports the field.
///
/// The gates are reported rather than applied, so the ordering is by evidence alone and a channel
/// that failed one still appears.
pub fn rank(song: &Song, channels: &[ChannelStats]) -> Vec<MelodyEvidence> {
    let syllable_ms: Vec<u32> = syllables_ms(song);
    let sung_ms = sung_points_ms(song);

    let mut ranked: Vec<MelodyEvidence> = channels
        .iter()
        .filter(|stats| !stats.is_drums() && stats.note_count > 0)
        .map(|stats| {
            let candidate = score(song, stats, &sung_ms);
            let gated = plays_one_line(song, stats, &sung_ms)
                && t::is_vocal_range(stats.median_key, stats.vocal_key_fraction)
                && plays_under_the_words(stats, &syllable_ms)
                && is_tied_to_the_singing(&candidate);
            MelodyEvidence {
                channel: candidate.channel,
                evidence: evidence_of(candidate.score),
                signals: candidate.signals,
                lyric_alignment: candidate.lyric_alignment,
                monophony: candidate.monophony,
                eligible: gated,
            }
        })
        .collect();
    ranked.sort_by(|a, b| {
        b.evidence
            .total_cmp(&a.evidence)
            .then(a.channel.cmp(&b.channel))
    });
    ranked
}

/// Weighs one channel's evidence.
///
/// The weights are relative, not absolute: only their ordering and the margin between candidates
/// matter. Lyric alignment dominates because it is the only signal that actually ties a channel to
/// the singing; the channel-number convention is a tiebreaker and never enough on its own.
fn score(song: &Song, stats: &ChannelStats, sung_ms: &[u32]) -> Candidate {
    let mut signals = Vec::new();
    let mut score = 0.0f32;

    let alignment = lyric_alignment(stats, sung_ms);
    if alignment > 0.0 {
        score += 4.0 * alignment;
        if alignment >= t::MELODY_MIN_LYRIC_ALIGNMENT {
            signals.push(MelodySignal::LyricAlignment);
        }
    }

    // Asked only where alignment did not answer. A channel the words land on closely also pairs
    // with them loosely, and counting that twice would move every margin already measured.
    if alignment < t::MELODY_MIN_LYRIC_ALIGNMENT && has_a_note_for_each_syllable(song, stats) {
        score += 2.0;
        signals.push(MelodySignal::NotePerSyllable);
    }

    if stats.track_names.iter().any(|name| is_melody_name(name)) {
        score += 3.0;
        signals.push(MelodySignal::TrackName);
    }

    score += stats.monophony;
    signals.push(MelodySignal::Monophonic);

    // Required to be a candidate at all, so it carries no weight here; reported so the record
    // shows it was checked.
    signals.push(MelodySignal::VocalRange);

    if stats.channel == t::CONVENTIONAL_MELODY_CHANNEL {
        score += 0.5;
        signals.push(MelodySignal::ConventionalChannel);
    }

    Candidate {
        channel: stats.channel,
        score,
        signals,
        lyric_alignment: alignment,
        monophony: stats.monophony,
    }
}

/// Whether anything beyond monophony ties a candidate to the singing.
fn is_tied_to_the_singing(candidate: &Candidate) -> bool {
    candidate.signals.iter().any(|signal| {
        matches!(
            signal,
            MelodySignal::LyricAlignment | MelodySignal::TrackName | MelodySignal::NotePerSyllable
        )
    })
}

/// Whether a channel has one note for each syllable, however loosely the two are timed.
///
/// Words timed by hand run ahead of the notes or behind them by more than the alignment window
/// allows, and each syllable still has its own note. Both halves are asked at
/// [`t::NOTE_PAIRING_WINDOW_MS`]: nearly every syllable has a note, and nearly every note
/// played while the words run has a syllable. A wide window alone matches any busy part, and the
/// second half is what fails one.
///
/// Words typed one letter to an event are left out. Their letters come at a constant rate, so
/// they sit near the notes of any part.
fn has_a_note_for_each_syllable(song: &Song, stats: &ChannelStats) -> bool {
    if is_letter_typed(song) {
        return false;
    }
    let syllable_ms: Vec<u32> = syllables_ms(song);
    let window = t::NOTE_PAIRING_WINDOW_MS;
    syllables_within(stats, &syllable_ms, window) >= t::MELODY_MIN_NOTE_PAIRING
        && notes_within(stats, &syllable_ms, window) >= t::MELODY_MIN_NOTE_PAIRING
}

/// Whether a channel plays one line, which a melody does.
///
/// A channel that pairs with the words answers to a lower floor, because a sung line is often
/// doubled a third below on its own channel. Pairing is asked both ways. The syllables must land
/// on its notes, and its notes must start on syllables, which a busy guitar part under the singing
/// does not. A track name does not lower the floor: a part named `Lead` that plays chords is still
/// chords.
fn plays_one_line(song: &Song, stats: &ChannelStats, sung_ms: &[u32]) -> bool {
    stats.monophony >= t::MELODY_MIN_MONOPHONY
        || (stats.monophony >= t::MELODY_MIN_MONOPHONY_ALIGNED
            && lyric_alignment(stats, sung_ms) >= t::MELODY_MIN_LYRIC_ALIGNMENT
            && notes_on_the_words(song, stats) >= t::MELODY_MIN_NOTES_ON_WORDS)
}

/// Fraction of sung points that have a note onset on this channel close enough to be the sung note.
fn lyric_alignment(stats: &ChannelStats, sung_ms: &[u32]) -> f32 {
    syllables_within(stats, sung_ms, t::NOTE_ALIGN_WINDOW_MS)
}

/// The lyric timing points a sung note is expected on, in milliseconds.
///
/// Every syllable start, except in a file typed one letter to an event. Such a file spaces its
/// letters at a constant rate, so only the start of each line was timed against the music, and a
/// melody that lands on every line start lands on a third of the letters.
fn sung_points_ms(song: &Song) -> Vec<u32> {
    if is_letter_typed(song) {
        song.lyrics.iter().map(|line| ms(line.start_us)).collect()
    } else {
        syllables_ms(song)
    }
}

/// Every syllable's start, in milliseconds.
fn syllables_ms(song: &Song) -> Vec<u32> {
    song.lyrics
        .iter()
        .flat_map(|line| &line.syllables)
        .map(|syllable| ms(syllable.start_us))
        .collect()
}

/// Whether the words are typed one letter to an event, with line starts the file placed itself.
///
/// A line start somebody inferred is no timing point, and a handful of lines is too few to tell a
/// melody from a part that happens to start with them, so both fall back to the syllables.
fn is_letter_typed(song: &Song) -> bool {
    if !song.lyrics_marked || song.lyrics.len() < t::LETTER_TYPED_MIN_LINES {
        return false;
    }
    let (mut judged, mut letters) = (0usize, 0usize);
    for syllable in song.lyrics.iter().flat_map(|line| &line.syllables) {
        let mut chars = syllable.text.trim().chars();
        let Some(first) = chars.next() else {
            continue;
        };
        judged += 1;
        // Latin only. One Han character or one kana to an event is a syllable sung on its own note.
        if chars.next().is_none() && u32::from(first) < 0x0250 {
            letters += 1;
        }
    }
    judged >= t::LETTER_TYPED_MIN_SYLLABLES
        && letters as f32 >= judged as f32 * t::LETTER_TYPED_SHARE
}

/// Whether a channel sounds while the words are sung, which a melody must.
///
/// A song with no syllables has no words to play under, so the question does not arise and the
/// channel passes.
fn plays_under_the_words(stats: &ChannelStats, syllable_ms: &[u32]) -> bool {
    syllable_ms.is_empty()
        || syllables_within(stats, syllable_ms, t::MELODY_PRESENCE_WINDOW_MS)
            >= t::MELODY_MIN_LYRIC_PRESENCE
}

/// Fraction of a channel's notes, among those played while the words run, that start on a syllable.
///
/// The other half of lyric alignment. A busy part puts a note near every syllable by playing
/// everywhere, and most of its notes then start on no syllable. A sung line starts most of its
/// notes on one. Notes before the first syllable and after the last are left out, because a melody
/// that also plays the introduction is still the melody.
pub fn notes_on_the_words(song: &Song, stats: &ChannelStats) -> f32 {
    let syllable_ms: Vec<u32> = syllables_ms(song);
    notes_within(stats, &syllable_ms, t::NOTE_ALIGN_WINDOW_MS)
}

/// Fraction of the onsets between the first and last of `points_ms` with a point within `window`.
fn notes_within(stats: &ChannelStats, points_ms: &[u32], window: u32) -> f32 {
    let (Some(&first), Some(&last)) = (points_ms.iter().min(), points_ms.iter().max()) else {
        return 0.0;
    };
    let mut sorted = points_ms.to_vec();
    sorted.sort_unstable();
    let (mut played, mut matched) = (0usize, 0usize);
    for &onset in &stats.onset_ms {
        if onset.saturating_add(window) < first || onset > last.saturating_add(window) {
            continue;
        }
        played += 1;
        if nearest_distance(&sorted, onset) <= window {
            matched += 1;
        }
    }
    if played == 0 {
        0.0
    } else {
        matched as f32 / played as f32
    }
}

/// Fraction of syllables with a note onset on this channel within `window` milliseconds.
fn syllables_within(stats: &ChannelStats, syllable_ms: &[u32], window: u32) -> f32 {
    if syllable_ms.is_empty() || stats.onset_ms.is_empty() {
        return 0.0;
    }
    let onsets_ms = &stats.onset_ms;

    let matched = syllable_ms
        .iter()
        .filter(|&&target| nearest_distance(onsets_ms, target) <= window)
        .count();
    matched as f32 / syllable_ms.len() as f32
}

/// Distance from `target` to the closest value in a sorted slice.
fn nearest_distance(sorted: &[u32], target: u32) -> u32 {
    match sorted.binary_search(&target) {
        Ok(_) => 0,
        Err(index) => {
            let after = sorted.get(index).map(|&v| v.abs_diff(target));
            let before = index
                .checked_sub(1)
                .and_then(|i| sorted.get(i))
                .map(|&v| v.abs_diff(target));
            match (before, after) {
                (Some(a), Some(b)) => a.min(b),
                (Some(a), None) => a,
                (None, Some(b)) => b,
                (None, None) => u32::MAX,
            }
        }
    }
}

fn is_melody_name(name: &str) -> bool {
    let lower = name.trim().to_lowercase();
    MELODY_NAMES
        .iter()
        .any(|candidate| lower.contains(candidate))
}

/// How much to trust the winner: how far clear of the field it is, tempered by its own evidence.
fn confidence(best: &Candidate, all: &[Candidate]) -> f32 {
    let runner_up = all.get(1).map_or(0.0, |c| c.score);
    let separation = if best.score > 0.0 {
        (best.score - runner_up) / best.score
    } else {
        0.0
    };
    // Half from standing clear of the alternatives, half from the strength of its own evidence.
    ((separation * 0.5) + (evidence_of(best.score) * 0.5)).clamp(0.0, 1.0)
}

/// A raw score as a fraction of the strongest case a channel can make for itself.
///
/// 8.0 is the practical maximum: full lyric alignment (4.0), a name match (3.0), monophony (1.0).
/// The conventional-channel bonus can carry it past that, which is what the clamp is for.
fn evidence_of(score: f32) -> f32 {
    (score / 8.0).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use pm_song::{DRUM_CHANNEL, LyricLine, Note, Syllable};

    use super::*;
    use crate::{detect_melody, rank_melody};

    /// A beat, in milliseconds.
    const BEAT: u64 = 500;
    /// Syllables sung, one a beat.
    const SYLLABLES: u64 = 64;

    fn note(channel: u8, start_ms: u64, length_ms: u64, key: u8, track: u16) -> Note {
        Note {
            start_us: start_ms * 1_000,
            end_us: (start_ms + length_ms) * 1_000,
            key,
            velocity: 100,
            channel,
            track,
            drums: channel == pm_song::DRUM_CHANNEL,
        }
    }

    /// Words one syllable a beat, eight to a line.
    fn words() -> Vec<LyricLine> {
        (0..SYLLABLES / 8)
            .map(|line| {
                let syllables: Vec<Syllable> = (0..8)
                    .map(|i| {
                        let start = ((line * 8 + i) * BEAT) * 1_000;
                        Syllable {
                            text: "la ".to_owned(),
                            start_us: start,
                            end_us: start + BEAT * 1_000,
                        }
                    })
                    .collect();
                LyricLine {
                    start_us: syllables[0].start_us,
                    end_us: syllables[7].end_us,
                    syllables,
                    contact_redacted: false,
                }
            })
            .collect()
    }

    /// One note a beat on `channel`, on the syllables, around `key`.
    fn line(channel: u8, key: u8, track: u16) -> Vec<Note> {
        (0..SYLLABLES)
            .map(|i| note(channel, i * BEAT, BEAT - 50, key + (i % 5) as u8, track))
            .collect()
    }

    /// Three-note chords every two beats on `channel`.
    fn chords(channel: u8) -> Vec<Note> {
        (0..SYLLABLES / 2)
            .flat_map(|i| [48, 52, 55].map(|k| note(channel, i * BEAT * 2, BEAT * 2 - 50, k, 2)))
            .collect()
    }

    fn song(notes: Vec<Vec<Note>>, names: &[&str]) -> Song {
        let mut notes: Vec<Note> = notes.into_iter().flatten().collect();
        notes.sort_by_key(|n| n.start_us);
        Song {
            notes,
            duration_us: SYLLABLES * BEAT * 1_000,
            lyrics: words(),
            track_names: names.iter().map(|n| Some((*n).to_owned())).collect(),
            ..Song::default()
        }
    }

    fn abstention(outcome: &MelodyOutcome) -> Option<Abstention> {
        match outcome {
            MelodyOutcome::Abstained { abstained } => Some(*abstained),
            MelodyOutcome::Found(_) => None,
        }
    }

    #[test]
    fn a_named_monophonic_channel_aligned_with_the_lyrics_is_found() {
        let song = song(vec![line(3, 64, 0), chords(1)], &["Melody", "", "Piano"]);
        let outcome = detect_melody(&song);
        let melody = outcome
            .channel()
            .expect("the melody channel should be found");
        assert_eq!(melody.channel, 3);
        assert!(melody.signals.contains(&MelodySignal::TrackName));
        assert!(melody.signals.contains(&MelodySignal::LyricAlignment));
        assert!(melody.signals.contains(&MelodySignal::ConventionalChannel));
        assert!(melody.lyric_alignment > 0.9);
        assert!(melody.confidence > 0.6, "{melody:?}");
    }

    #[test]
    fn a_bass_line_is_not_mistaken_for_a_melody() {
        let only_bass = song(vec![line(2, 36, 1), chords(1)], &["", "Bass", "Piano"]);
        assert_eq!(
            abstention(&detect_melody(&only_bass)),
            Some(Abstention::OutsideVocalRange)
        );
        let both = song(vec![line(2, 36, 1), line(5, 64, 0)], &["Voice", "Bass"]);
        assert_eq!(detect_melody(&both).channel().map(|m| m.channel), Some(5));
    }

    #[test]
    fn two_equally_plausible_channels_abstain_as_ambiguous() {
        let song = song(vec![line(1, 64, 0), line(2, 65, 1)], &[]);
        assert_eq!(
            abstention(&detect_melody(&song)),
            Some(Abstention::Ambiguous)
        );
    }

    #[test]
    fn a_chords_only_song_abstains_because_nothing_is_monophonic() {
        let song = song(vec![chords(1), chords(2)], &[]);
        assert_eq!(
            abstention(&detect_melody(&song)),
            Some(Abstention::NothingMonophonic)
        );
    }

    #[test]
    fn an_instrumental_with_no_words_abstains() {
        let mut song = song(vec![line(1, 64, 0), chords(2)], &[]);
        song.lyrics.clear();
        assert!(!detect_melody(&song).is_found());
    }

    #[test]
    fn a_channel_named_melody_that_rests_under_the_words_is_not_the_melody() {
        // A riff before the words start, named for the melody, and nothing while they are sung.
        let riff: Vec<Note> = (0..16).map(|i| note(4, i * 100, 90, 70, 0)).collect();
        let mut song = song(vec![riff, chords(1)], &["Melody"]);
        for line in &mut song.lyrics {
            for syllable in &mut line.syllables {
                syllable.start_us += 10_000_000;
            }
        }
        assert_eq!(
            abstention(&detect_melody(&song)),
            Some(Abstention::SilentUnderTheWords)
        );
    }

    #[test]
    fn the_drum_channel_is_never_a_candidate() {
        let song = song(vec![line(DRUM_CHANNEL, 64, 0)], &["Melody"]);
        assert_eq!(
            abstention(&detect_melody(&song)),
            Some(Abstention::NoCandidates)
        );
        assert!(rank_melody(&song).is_empty());
    }

    #[test]
    fn the_ranking_leads_with_the_channel_detection_chose() {
        let song = song(vec![line(3, 64, 0), line(2, 36, 1), chords(1)], &["Lead"]);
        let found = detect_melody(&song).channel().expect("found").channel;
        let ranked = rank_melody(&song);
        assert_eq!(ranked[0].channel, found);
        assert!(ranked[0].eligible);
        assert!(ranked.iter().any(|row| !row.eligible));
        assert!(ranked.windows(2).all(|p| p[0].evidence >= p[1].evidence));
    }

    #[test]
    fn nearest_distance_handles_the_edges() {
        assert_eq!(nearest_distance(&[], 5), u32::MAX);
        assert_eq!(nearest_distance(&[10], 5), 5);
        assert_eq!(nearest_distance(&[10, 20], 14), 4);
        assert_eq!(nearest_distance(&[10, 20], 25), 5);
    }

    #[test]
    fn melody_name_matching_is_case_and_language_tolerant() {
        for name in ["MELODY", "Melodia", "Voz", "Tema", " lead vocal "] {
            assert!(is_melody_name(name), "{name}");
        }
        assert!(!is_melody_name("Bass"));
    }
}
