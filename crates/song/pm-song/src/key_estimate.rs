//! The key a song's notes are in, estimated where the file writes no key signature: the
//! Krumhansl–Schmuckler method.
//!
//! Every note's pitch class is weighted by how long it sounds, and the twelve weights are
//! correlated (Pearson) with the Krumhansl–Kessler profile of each of the 24 major and minor keys;
//! the best wins. A minor key is written with its relative major's signature, as a file's own key
//! signature is ([`KeySignature::minor`] says which it is).
//!
//! It runs once per song and set of parts, never per frame.

use crate::KeySignature;

/// How much each degree of a major key, from its tonic, is heard as belonging to it
/// (Krumhansl and Kessler, 1982).
pub const MAJOR_PROFILE: [f64; 12] = [
    6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88,
];

/// As [`MAJOR_PROFILE`], for a minor key.
pub const MINOR_PROFILE: [f64; 12] = [
    6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17,
];

/// The key `notes` are in, each `(key, duration_us)` with `key` a MIDI key: its signature at time
/// 0, written with five flats to six sharps (D♭ rather than C♯, F♯ rather than G♭), as
/// [`KeySignature::transposed`] writes one. `None` with no note of any length, or when every
/// pitch class sounds equally long, which names no key.
#[must_use]
pub fn estimate_key(notes: impl IntoIterator<Item = (u8, u64)>) -> Option<KeySignature> {
    let mut weights = [0.0_f64; 12];
    for (key, duration_us) in notes {
        weights[usize::from(key % 12)] += duration_us as f64;
    }
    let mut best: Option<(f64, u8, bool)> = None;
    for tonic in 0..12_u8 {
        for (minor, profile) in [(false, &MAJOR_PROFILE), (true, &MINOR_PROFILE)] {
            let Some(r) = correlation(&weights, profile, tonic) else {
                continue;
            };
            if best.is_none_or(|(b, _, _)| r > b) {
                best = Some((r, tonic, minor));
            }
        }
    }
    let (_, tonic, minor) = best?;
    let major_tonic = if minor { (tonic + 3) % 12 } else { tonic };
    // Seven fifths a semitone: C is 0, G (7) one sharp, F (5) one flat.
    let fifths = (i32::from(major_tonic) * 7 + 5).rem_euclid(12) - 5;
    Some(KeySignature {
        time_us: 0,
        fifths: fifths as i8,
        minor,
    })
}

/// The Pearson correlation of `weights` with `profile` turned to start on `tonic`; `None` when
/// either does not vary.
fn correlation(weights: &[f64; 12], profile: &[f64; 12], tonic: u8) -> Option<f64> {
    let mean = |v: &mut dyn Iterator<Item = f64>| v.sum::<f64>() / 12.0;
    let at = |pc: usize| profile[(pc + 12 - usize::from(tonic)) % 12];
    let wm = mean(&mut weights.iter().copied());
    let pm = mean(&mut profile.iter().copied());
    let (mut num, mut ww, mut pp) = (0.0, 0.0, 0.0);
    for (pc, &w) in weights.iter().enumerate() {
        let (dw, dp) = (w - wm, at(pc) - pm);
        num += dw * dp;
        ww += dw * dw;
        pp += dp * dp;
    }
    let den = (ww * pp).sqrt();
    (den > 0.0).then(|| num / den)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAJOR_SCALE: [u8; 7] = [0, 2, 4, 5, 7, 9, 11];
    const MINOR_SCALE: [u8; 7] = [0, 2, 3, 5, 7, 8, 10];

    /// A scale from `tonic` (a MIDI key), up and down, the tonic held longer at each end, as a
    /// melody dwells on it.
    fn scale(tonic: u8, steps: &[u8]) -> Vec<(u8, u64)> {
        let mut notes = vec![(tonic, 1_000_000)];
        notes.extend(steps.iter().map(|&s| (tonic + s, 250_000)));
        notes.extend(steps.iter().rev().map(|&s| (tonic + s, 250_000)));
        notes.push((tonic, 1_000_000));
        notes
    }

    fn key(fifths: i8, minor: bool) -> Option<KeySignature> {
        Some(KeySignature {
            time_us: 0,
            fifths,
            minor,
        })
    }

    #[test]
    fn names_the_major_scales() {
        // C, G, D, A, E, B, F#, then F, Bb, Eb, Ab, Db.
        let tonics = [
            (60, 0),
            (67, 1),
            (62, 2),
            (69, 3),
            (64, 4),
            (71, 5),
            (66, 6),
        ];
        let flats = [(65, -1), (70, -2), (63, -3), (68, -4), (61, -5)];
        for (tonic, fifths) in tonics.into_iter().chain(flats) {
            assert_eq!(
                estimate_key(scale(tonic, &MAJOR_SCALE)),
                key(fifths, false),
                "{tonic}"
            );
        }
    }

    #[test]
    fn names_minor_scales_with_their_relative_majors_signature() {
        // A minor: none; E minor: one sharp; D minor: one flat; C minor: three flats.
        for (tonic, fifths) in [(57, 0), (64, 1), (62, -1), (60, -3), (66, 3)] {
            assert_eq!(
                estimate_key(scale(tonic, &MINOR_SCALE)),
                key(fifths, true),
                "{tonic}"
            );
        }
    }

    #[test]
    fn names_a_simple_melody() {
        // Twinkle, twinkle in G: G G D D E E D, C C B B A A G.
        let tune = [67, 67, 74, 74, 76, 76, 74, 72, 72, 71, 71, 69, 69, 67];
        let notes = tune
            .iter()
            .enumerate()
            .map(|(i, &k)| (k, if i % 7 == 6 { 1_000_000 } else { 500_000 }));
        assert_eq!(estimate_key(notes), key(1, false));
        // The same a minor third down, in E: four sharps.
        let notes = tune.iter().map(|&k| (k - 3, 500_000));
        assert_eq!(estimate_key(notes), key(4, false));
    }

    #[test]
    fn octaves_do_not_matter() {
        let low: Vec<_> = scale(38, &MAJOR_SCALE);
        let high: Vec<_> = low.iter().map(|&(k, d)| (k + 36, d)).collect();
        assert_eq!(estimate_key(low), estimate_key(high));
    }

    #[test]
    fn names_nothing_with_no_notes_or_all_twelve_alike() {
        assert_eq!(estimate_key([]), None);
        assert_eq!(estimate_key([(60, 0), (64, 0)]), None);
        assert_eq!(estimate_key((60..72).map(|k| (k, 100))), None);
    }
}
