//! Key signatures: how a key spells a MIDI key, which accidental a note needs against it, and
//! where its sharps or flats stand on each clef.

use crate::pitch::{Accidental, Clef, Letter, SpelledPitch};

/// The letters a key signature sharpens, in the order they are written.
const SHARP_ORDER: [Letter; 7] = [
    Letter::F,
    Letter::C,
    Letter::G,
    Letter::D,
    Letter::A,
    Letter::E,
    Letter::B,
];

/// The letters a key signature flattens, in the order they are written.
const FLAT_ORDER: [Letter; 7] = [
    Letter::B,
    Letter::E,
    Letter::A,
    Letter::D,
    Letter::G,
    Letter::C,
    Letter::F,
];

/// Where each sharp of [`SHARP_ORDER`] stands on the treble staff (`0` = bottom line):
/// F5, C5, G5, D5, A4, E5, B4. The bass clef writes them two steps lower.
const TREBLE_SHARP_STEPS: [i32; 7] = [8, 5, 9, 6, 3, 7, 4];

/// Where each flat of [`FLAT_ORDER`] stands on the treble staff: B4, E5, A4, D5, G4, C5, F4.
/// The bass clef writes them two steps lower.
const TREBLE_FLAT_STEPS: [i32; 7] = [4, 7, 3, 6, 2, 5, 1];

/// A key signature: how many sharps (above 0) or flats (below 0) it has, from −7 to 7.
///
/// The key's notes are spelled by its scale's letters. The others are its raised first, fourth and
/// fifth and its lowered third and seventh, which is what they mostly are in a major key and in
/// the minor one it shares its signature with: in C, C♯, F♯, G♯, E♭ and B♭; in F (or D minor), F♯,
/// B, C♯, A♭ and E♭.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct KeySignature {
    fifths: i8,
}

impl KeySignature {
    /// C major (or A minor): no sharps or flats.
    pub const C: KeySignature = KeySignature { fifths: 0 };

    /// The key with `fifths` sharps (above 0) or flats (below 0), held to −7..=7.
    #[must_use]
    pub const fn new(fifths: i8) -> Self {
        let fifths = if fifths < -7 {
            -7
        } else if fifths > 7 {
            7
        } else {
            fifths
        };
        Self { fifths }
    }

    /// Its sharps (above 0) or flats (below 0), −7..=7.
    #[must_use]
    pub const fn fifths(self) -> i8 {
        self.fifths
    }

    /// How many sharps or flats it writes.
    #[must_use]
    pub const fn count(self) -> usize {
        self.fifths.unsigned_abs() as usize
    }

    /// What the key does to `letter`: sharp, flat or natural.
    #[must_use]
    pub fn letter_accidental(self, letter: Letter) -> Accidental {
        let n = self.count();
        if self.fifths > 0 && SHARP_ORDER[..n].contains(&letter) {
            Accidental::Sharp
        } else if self.fifths < 0 && FLAT_ORDER[..n].contains(&letter) {
            Accidental::Flat
        } else {
            Accidental::Natural
        }
    }

    /// Spells `midi` in this key: on a letter of the key's scale when it is one of the key's
    /// notes, else on the letter a key's altered notes usually take ([`KeySignature`]), but never
    /// with a double sharp or flat, which is written as the natural it sounds as.
    #[must_use]
    pub fn spell(self, midi: u8) -> SpelledPitch {
        // Along the line of fifths (F C G D A E B, then the same letters sharp; flat before it),
        // F at 0: the key's scale is the seven from `fifths`, its altered notes two before them
        // and three after, twelve in all, one for each key of the octave.
        let from = i32::from(self.fifths) - 2;
        let place = (from..from + 12).find(|p| (p * 7 + 5).rem_euclid(12) == i32::from(midi % 12));
        place
            .filter(|p| (-7..14).contains(p))
            .and_then(|p| {
                let letter = SHARP_ORDER[p.rem_euclid(7) as usize];
                SpelledPitch::spell_midi(midi, letter)
            })
            .unwrap_or_else(|| SpelledPitch::from_midi_sharps(midi))
    }

    /// The accidental `pitch` needs written before it against this key, or `None` when the key
    /// already gives it: a natural on a letter the key alters, a sharp or flat on one it does
    /// not. Each note is judged by itself; nothing carries through the bar.
    #[must_use]
    pub fn accidental_for(self, pitch: SpelledPitch) -> Option<Accidental> {
        (pitch.accidental != self.letter_accidental(pitch.letter)).then_some(pitch.accidental)
    }

    /// The signature's sharps or flats on `clef`, in the order they are written, each with the
    /// staff step it stands on (`0` = bottom line).
    pub fn glyphs(self, clef: Clef) -> impl Iterator<Item = (Accidental, i32)> {
        let shift = match clef {
            Clef::Treble => 0,
            Clef::Bass => -2,
        };
        let (accidental, steps) = if self.fifths >= 0 {
            (Accidental::Sharp, TREBLE_SHARP_STEPS)
        } else {
            (Accidental::Flat, TREBLE_FLAT_STEPS)
        };
        steps
            .into_iter()
            .take(self.count())
            .map(move |step| (accidental, step + shift))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The labels of the twelve keys of the octave from middle C, spelled in `key`.
    fn octave(key: KeySignature) -> Vec<String> {
        (60..72).map(|m| key.spell(m).label()).collect()
    }

    #[test]
    fn every_key_spells_its_scale_and_its_chromatic_notes() {
        let cases: [(i8, [&str; 12]); 15] = [
            (
                -7,
                [
                    "C", "Db", "D", "Eb", "Fb", "F", "Gb", "G", "Ab", "A", "Bb", "Cb",
                ],
            ),
            (
                -6,
                [
                    "C", "Db", "D", "Eb", "Fb", "F", "Gb", "G", "Ab", "A", "Bb", "Cb",
                ],
            ),
            (
                -5,
                [
                    "C", "Db", "D", "Eb", "Fb", "F", "Gb", "G", "Ab", "A", "Bb", "Cb",
                ],
            ),
            (
                -4,
                [
                    "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "Cb",
                ],
            ),
            (
                -3,
                [
                    "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
                ],
            ),
            (
                -2,
                [
                    "C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
                ],
            ),
            (
                -1,
                [
                    "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
                ],
            ),
            (
                0,
                [
                    "C", "C#", "D", "Eb", "E", "F", "F#", "G", "G#", "A", "Bb", "B",
                ],
            ),
            (
                1,
                [
                    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "Bb", "B",
                ],
            ),
            (
                2,
                [
                    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
                ],
            ),
            (
                3,
                [
                    "C", "C#", "D", "D#", "E", "E#", "F#", "G", "G#", "A", "A#", "B",
                ],
            ),
            (
                4,
                [
                    "B#", "C#", "D", "D#", "E", "E#", "F#", "G", "G#", "A", "A#", "B",
                ],
            ),
            (
                5,
                [
                    "B#", "C#", "D", "D#", "E", "E#", "F#", "G", "G#", "A", "A#", "B",
                ],
            ),
            (
                6,
                [
                    "B#", "C#", "D", "D#", "E", "E#", "F#", "G", "G#", "A", "A#", "B",
                ],
            ),
            (
                7,
                [
                    "B#", "C#", "D", "D#", "E", "E#", "F#", "G", "G#", "A", "A#", "B",
                ],
            ),
        ];
        for (fifths, labels) in cases {
            assert_eq!(octave(KeySignature::new(fifths)), labels, "fifths {fifths}");
        }
    }

    #[test]
    fn spelling_keeps_the_sounding_key_across_octave_edges() {
        // B#3 is middle C, and Cb5 is the B above it.
        let c_sharp_major = KeySignature::new(7);
        let b_sharp = c_sharp_major.spell(60);
        assert_eq!(b_sharp, SpelledPitch::new(Letter::B, Accidental::Sharp, 3));
        let c_flat_major = KeySignature::new(-7);
        assert_eq!(
            c_flat_major.spell(71),
            SpelledPitch::new(Letter::C, Accidental::Flat, 5)
        );
        for fifths in -7..=7 {
            let key = KeySignature::new(fifths);
            for midi in 0..128u8 {
                assert_eq!(key.spell(midi).midi(), Some(midi), "{fifths} {midi}");
            }
        }
    }

    #[test]
    fn accidentals_are_judged_against_the_key() {
        let g = KeySignature::new(1);
        let f = KeySignature::new(-1);
        let note = |letter, acc| SpelledPitch::new(letter, acc, 4);
        // F natural in G major needs a natural; F sharp needs none.
        assert_eq!(
            g.accidental_for(g.spell(65)),
            Some(Accidental::Natural),
            "F in G"
        );
        assert_eq!(g.accidental_for(g.spell(66)), None, "F# in G");
        // B flat in F major needs none; B natural needs a natural.
        assert_eq!(f.accidental_for(f.spell(70)), None, "Bb in F");
        assert_eq!(f.accidental_for(f.spell(71)), Some(Accidental::Natural));
        // A sharp or flat the key does not give is written.
        assert_eq!(
            f.accidental_for(f.spell(61)),
            Some(Accidental::Sharp),
            "C# in F, D minor's leading note"
        );
        assert_eq!(
            KeySignature::C.accidental_for(note(Letter::C, Accidental::Sharp)),
            Some(Accidental::Sharp)
        );
        assert_eq!(
            KeySignature::C.accidental_for(note(Letter::E, Accidental::Natural)),
            None
        );
        // A double sharp in a sharp key is written as one.
        assert_eq!(
            g.accidental_for(note(Letter::F, Accidental::DoubleSharp)),
            Some(Accidental::DoubleSharp)
        );
    }

    #[test]
    fn signatures_hold_to_seven() {
        assert_eq!(KeySignature::new(9).fifths(), 7);
        assert_eq!(KeySignature::new(-12).fifths(), -7);
        assert_eq!(KeySignature::default(), KeySignature::C);
    }

    #[test]
    fn glyphs_stand_in_the_standard_places() {
        let sharps: Vec<_> = KeySignature::new(7).glyphs(Clef::Treble).collect();
        assert!(sharps.iter().all(|&(a, _)| a == Accidental::Sharp));
        let steps: Vec<i32> = sharps.iter().map(|&(_, s)| s).collect();
        assert_eq!(steps, [8, 5, 9, 6, 3, 7, 4]);
        let bass: Vec<i32> = KeySignature::new(7)
            .glyphs(Clef::Bass)
            .map(|(_, s)| s)
            .collect();
        assert_eq!(bass, [6, 3, 7, 4, 1, 5, 2]);

        // Each glyph stands on the line or space of the letter it alters: F# on F5 and F3.
        let f5 = SpelledPitch::new(Letter::F, Accidental::Natural, 5);
        let f3 = SpelledPitch::new(Letter::F, Accidental::Natural, 3);
        assert_eq!(steps[0], f5.staff_step(Clef::Treble));
        assert_eq!(bass[0], f3.staff_step(Clef::Bass));

        let flats: Vec<_> = KeySignature::new(-3).glyphs(Clef::Treble).collect();
        assert_eq!(
            flats,
            [
                (Accidental::Flat, 4),
                (Accidental::Flat, 7),
                (Accidental::Flat, 3)
            ]
        );
        let bass_flats: Vec<i32> = KeySignature::new(-7)
            .glyphs(Clef::Bass)
            .map(|(_, s)| s)
            .collect();
        assert_eq!(bass_flats, [2, 5, 1, 4, 0, 3, -1]);
        let b2 = SpelledPitch::new(Letter::B, Accidental::Natural, 2);
        assert_eq!(bass_flats[0], b2.staff_step(Clef::Bass));

        assert_eq!(KeySignature::C.glyphs(Clef::Treble).count(), 0);
    }
}
