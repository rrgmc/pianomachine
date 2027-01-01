//! How far the chords detected from a whole song can be believed.
//!
//! The detector scores every chord of its vocabulary in every window and keeps the best path
//! ([`Detector`]). The same scores also say how close the others came: read as the log-likelihoods
//! of a hidden Markov model, they give each window's probability of each chord, given the whole
//! song (the forward-backward algorithm). A window's confidence is the probability of the named
//! chord's root and triad, whatever its seventh; a chord's is the mean over its windows, and the
//! song's the mean over its chords, by time.
//!
//! [`SHARPNESS`] is the one number tuned, against 5,249 files carrying a Yamaha XF chord chart.
//! With it a confidence reads as a share of beats right; see `docs/research/chord-detection.md`.

use super::{ChordKind, ChordSpan, Detector, Reading, hear, spans, vocabulary, windows};
use crate::Song;

/// How sharply a better score makes a chord more likely: the scores' factor in the exponent.
const SHARPNESS: f32 = 12.0;

/// Under this a chord is [doubtful](RatedChord::doubtful): as likely as not to be another.
const DOUBTFUL: f32 = 0.6;

/// A detected chord and how far it can be believed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RatedChord {
    /// The chord and when it sounds.
    pub span: ChordSpan,
    /// The probability that its root and triad are right, 0 to 1.
    pub confidence: f32,
}

impl RatedChord {
    /// Whether the chord is as likely wrong as right, and should be marked as a guess.
    #[must_use]
    pub fn doubtful(&self) -> bool {
        self.confidence < DOUBTFUL
    }
}

/// How well chords can be detected in a song, in three steps, for saying it in a word.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ChordRating {
    /// Under [`ChordRating::FAIR`]: about two beats in three agree with a chart.
    Poor,
    /// About four beats in five agree.
    Fair,
    /// [`ChordRating::GOOD`] or more: about nine beats in ten agree.
    Good,
}

impl ChordRating {
    /// The least confidence, in percent, rated [`ChordRating::Good`].
    pub const GOOD: u8 = 85;
    /// The least confidence, in percent, rated [`ChordRating::Fair`].
    pub const FAIR: u8 = 75;

    /// The rating of a song whose [confidence](RatedChords::confidence) is `percent`.
    #[must_use]
    pub fn of(percent: u8) -> Self {
        match percent {
            Self::GOOD.. => ChordRating::Good,
            Self::FAIR.. => ChordRating::Fair,
            _ => ChordRating::Poor,
        }
    }

    /// Its name, for a catalog key or an API.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            ChordRating::Poor => "poor",
            ChordRating::Fair => "fair",
            ChordRating::Good => "good",
        }
    }
}

/// A song's chords, detected over its whole arrangement, and how far they can be believed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RatedChords {
    /// The chords, by time.
    pub chords: Vec<RatedChord>,
    /// The mean confidence of the chords by time, in percent; `None` with no chord.
    pub confidence: Option<u8>,
}

impl RatedChords {
    /// The song's rating; `None` with no chord.
    #[must_use]
    pub fn rating(&self) -> Option<ChordRating> {
        self.confidence.map(ChordRating::of)
    }
}

/// The chords of `song`, its drums aside, detected over the whole arrangement
/// ([`Detector::ARRANGEMENT`]), each with its confidence. A few milliseconds a song: run it once,
/// at load, never in the audio callback.
#[must_use]
pub fn rate_chords(song: &Song) -> RatedChords {
    let detector = Detector::ARRANGEMENT;
    let wins = windows(song, detector.windows);
    let notes = hear(song, &wins, 1, |_, _| Some(0))
        .pop()
        .unwrap_or_default();
    let vocab = vocabulary(detector.major_minor_only);
    let Reading {
        scores,
        path,
        labels,
    } = detector.read(&notes, &wins, &vocab);
    let likely = likelihoods(&scores, vocab.len(), detector.change_cost.unwrap_or(0.0));
    let triad = |state: usize| -> (u8, ChordKind) { (vocab[state].0, vocab[state].1.triad()) };
    let sure: Vec<Option<f32>> = likely
        .iter()
        .zip(&path)
        .map(|(p, state)| {
            let (p, named) = (p.as_ref()?, triad((*state)?));
            Some(
                (0..p.len())
                    .filter(|&s| triad(s) == named)
                    .map(|s| p[s])
                    .sum(),
            )
        })
        .collect();

    let (mut total, mut weight) = (0.0f64, 0.0f64);
    let chords = spans(&wins, &labels)
        .into_iter()
        .map(|span| {
            let first = wins.partition_point(|w| w.0 < span.start_us);
            let (mut sum, mut long) = (0.0f64, 0.0f64);
            for (win, sure) in wins[first..].iter().zip(&sure[first..]) {
                if win.0 >= span.end_us {
                    break;
                }
                let len = (win.1 - win.0) as f64;
                sum += f64::from(sure.unwrap_or(0.0)) * len;
                long += len;
            }
            total += sum;
            weight += long;
            RatedChord {
                span,
                confidence: if long > 0.0 { (sum / long) as f32 } else { 0.0 },
            }
        })
        .collect();
    RatedChords {
        chords,
        confidence: (weight > 0.0)
            .then(|| (total * 100.0 / weight).round().clamp(0.0, 100.0) as u8),
    }
}

/// Each window's probability of each of `states`, given every window's `scores`: forward and
/// backward over the chain, `cost` taken off a change as the smoothing takes it. `None` for a
/// window with no score, across which the chord is carried.
fn likelihoods(scores: &[Option<Vec<f32>>], states: usize, cost: f32) -> Vec<Option<Vec<f32>>> {
    let change = (-cost * SHARPNESS).exp();
    // Staying weighs 1 and moving to any other state `change`.
    let step = |v: &mut [f32]| {
        let moved = v.iter().sum::<f32>() * change;
        v.iter_mut().for_each(|x| *x = *x * (1.0 - change) + moved);
    };
    let weigh = |v: &mut [f32], scores: &Option<Vec<f32>>| {
        let Some(scores) = scores else { return };
        for (x, s) in v.iter_mut().zip(scores) {
            *x *= (s * SHARPNESS).exp();
        }
    };
    let scale = |v: &mut [f32]| {
        let sum = v.iter().sum::<f32>().max(f32::MIN_POSITIVE);
        v.iter_mut().for_each(|x| *x /= sum);
    };

    let mut v = vec![1.0 / states.max(1) as f32; states];
    let mut out: Vec<Option<Vec<f32>>> = Vec::with_capacity(scores.len());
    for s in scores {
        step(&mut v);
        weigh(&mut v, s);
        scale(&mut v);
        out.push(s.is_some().then(|| v.clone()));
    }
    let mut after = vec![1.0f32; states];
    for (p, s) in out.iter_mut().zip(scores).rev() {
        if let Some(p) = p {
            p.iter_mut().zip(&after).for_each(|(p, a)| *p *= a);
            scale(p);
        }
        weigh(&mut after, s);
        step(&mut after);
        scale(&mut after);
    }
    out
}

/// How good a chord sheet of `song` would be, 0 to 10, for a list of songs: 10 with a chart of its
/// own, else how far its detected chords can be believed, a tenth of the percent: 9 and over is
/// [`ChordRating::Good`] and 8 [`ChordRating::Fair`]. `None` when it has no chords.
#[must_use]
pub fn chord_score(song: &Song) -> Option<u8> {
    if crate::read_chart(&song.chord_marks).is_some() {
        return Some(10);
    }
    rate_chords(song)
        .confidence
        .map(|percent| (percent + 5) / 10)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chords::chord_at;
    use crate::{Beat, Bend, Note, TempoMap};

    const BEAT_US: u64 = 500_000;

    /// A song of one window a beat, each beat's keys held through it.
    fn song(beats: &[&[u8]]) -> Song {
        let at = |i: usize| i as u64 * BEAT_US;
        Song {
            duration_us: at(beats.len()),
            tempo_map: TempoMap {
                beats: (0..beats.len())
                    .map(|i| Beat {
                        time_us: at(i),
                        bar: (i / 4) as u32,
                        beat: (i % 4) as u8,
                        beats_in_bar: 4,
                    })
                    .collect(),
                ..TempoMap::default()
            },
            notes: beats
                .iter()
                .enumerate()
                .flat_map(|(i, keys)| {
                    keys.iter().map(move |&key| Note {
                        start_us: at(i),
                        end_us: at(i + 1),
                        key,
                        velocity: 90,
                        channel: 0,
                        track: 0,
                        drums: false,
                        bend: Bend::NONE,
                    })
                })
                .collect(),
            ..Song::default()
        }
    }

    const C: &[u8] = &[36, 60, 64, 67];
    const F: &[u8] = &[41, 60, 65, 69];

    #[test]
    fn plain_chords_are_named_surely() {
        let rated = rate_chords(&song(&[C, C, C, C, F, F, F, F]));
        assert_eq!(rated.chords.len(), 2);
        assert!(rated.chords.iter().all(|c| !c.doubtful()), "{rated:?}");
        assert_eq!(rated.rating(), Some(ChordRating::Good));
    }

    #[test]
    fn the_chords_are_the_arrangements_own() {
        let song = song(&[C, C, F, F, &[38, 62], &[43, 59, 62], C]);
        let spans: Vec<ChordSpan> = rate_chords(&song).chords.iter().map(|c| c.span).collect();
        assert_eq!(spans, Detector::ARRANGEMENT.detect(&song, |_, _| true));
    }

    #[test]
    fn clusters_are_believed_less_than_chords() {
        let clusters = rate_chords(&song(&[
            &[60, 61, 62, 63, 64, 65, 66],
            &[61, 63, 66, 68, 70],
        ]));
        let chords = rate_chords(&song(&[C, C]));
        assert!(clusters.confidence < chords.confidence, "{clusters:?}");
        assert!(clusters.chords.iter().all(RatedChord::doubtful));
    }

    #[test]
    fn a_rest_is_no_chord_and_counts_for_nothing() {
        let rated = rate_chords(&song(&[C, C, C, &[], &[], C, C]));
        let spans: Vec<ChordSpan> = rated.chords.iter().map(|c| c.span).collect();
        assert_eq!(chord_at(&spans, 3 * BEAT_US), None);
        assert_eq!(
            chord_at(&spans, 5 * BEAT_US).map(|c| (c.root, c.kind)),
            Some((0, ChordKind::Maj))
        );
        assert_eq!(rated.rating(), Some(ChordRating::Good));
    }

    #[test]
    fn no_notes_have_no_rating() {
        assert_eq!(rate_chords(&song(&[])).rating(), None);
        assert_eq!(rate_chords(&song(&[&[], &[]])), RatedChords::default());
    }

    #[test]
    fn the_steps_start_where_they_say() {
        let of = ChordRating::of;
        assert_eq!(
            [of(74), of(75), of(84), of(85), of(100)],
            [
                ChordRating::Poor,
                ChordRating::Fair,
                ChordRating::Fair,
                ChordRating::Good,
                ChordRating::Good,
            ]
        );
    }

    #[test]
    fn the_score_keeps_the_ratings_apart() {
        let score = |percent: u8| (percent + 5) / 10;
        for percent in 0..=100 {
            let rated = match score(percent) {
                9.. => ChordRating::Good,
                8 => ChordRating::Fair,
                _ => ChordRating::Poor,
            };
            assert_eq!(rated, ChordRating::of(percent), "{percent}");
        }
        assert_eq!(chord_score(&Song::default()), None);
    }
}
