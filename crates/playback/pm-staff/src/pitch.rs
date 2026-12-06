//! Clefs, diatonic letters, accidentals and spelled pitches on a five-line staff.

use std::fmt;

/// A staff clef: sets which pitch sits on the bottom line of a five-line staff.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Clef {
    /// Treble (G) clef: lines are E4, G4, B4, D5, F5; middle C sits on one ledger line below.
    #[default]
    Treble,
    /// Bass (F) clef: lines are G2, B2, D3, F3, A3; middle C sits on one ledger line above.
    Bass,
}

impl Clef {
    /// Every clef supported by the library.
    pub const ALL: [Clef; 2] = [Clef::Treble, Clef::Bass];

    /// The clef's lowercase name (`"treble"`, `"bass"`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Clef::Treble => "treble",
            Clef::Bass => "bass",
        }
    }

    /// Parses a clef from its [`Clef::name`].
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.name() == name)
    }

    /// The diatonic step of the bottom staff line (where `C4` = 28).
    #[must_use]
    pub const fn bottom_line_step(self) -> i32 {
        match self {
            // E4 = 4 * 7 + 2 = 30
            Clef::Treble => 30,
            // G2 = 2 * 7 + 4 = 18
            Clef::Bass => 18,
        }
    }

    /// The diatonic step of the top staff line (`bottom_line_step + 8`).
    #[must_use]
    pub const fn top_line_step(self) -> i32 {
        self.bottom_line_step() + 8
    }
}

/// A diatonic note letter, from C to B.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Letter {
    /// C (0 semitones).
    C,
    /// D (2 semitones).
    D,
    /// E (4 semitones).
    E,
    /// F (5 semitones).
    F,
    /// G (7 semitones).
    G,
    /// A (9 semitones).
    A,
    /// B (11 semitones).
    B,
}

impl Letter {
    /// All seven letters in ascending order from C.
    pub const ALL: [Letter; 7] = [
        Letter::C,
        Letter::D,
        Letter::E,
        Letter::F,
        Letter::G,
        Letter::A,
        Letter::B,
    ];

    /// Index within the octave, `0..=6` (`C = 0`, `B = 6`).
    #[must_use]
    pub const fn index(self) -> u8 {
        match self {
            Letter::C => 0,
            Letter::D => 1,
            Letter::E => 2,
            Letter::F => 3,
            Letter::G => 4,
            Letter::A => 5,
            Letter::B => 6,
        }
    }

    /// Letter at `index` modulo 7.
    #[must_use]
    pub const fn from_index(index: u8) -> Self {
        Self::ALL[(index % 7) as usize]
    }

    /// Natural pitch class in semitones above C (`0..=11`).
    #[must_use]
    pub const fn semitone(self) -> u8 {
        match self {
            Letter::C => 0,
            Letter::D => 2,
            Letter::E => 4,
            Letter::F => 5,
            Letter::G => 7,
            Letter::A => 9,
            Letter::B => 11,
        }
    }

    /// Single-character English name (`"C"`..`"B"`).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Letter::C => "C",
            Letter::D => "D",
            Letter::E => "E",
            Letter::F => "F",
            Letter::G => "G",
            Letter::A => "A",
            Letter::B => "B",
        }
    }

    /// Advances by `steps` diatonic degrees (wrapping within `C..=B`).
    #[must_use]
    pub const fn add_steps(self, steps: u8) -> Self {
        Self::from_index(self.index() + steps)
    }
}

/// An accidental modifying a diatonic [`Letter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Accidental {
    /// Two semitones lower (`bb`).
    DoubleFlat,
    /// One semitone lower (`b`).
    Flat,
    /// Unaltered.
    #[default]
    Natural,
    /// One semitone higher (`#`).
    Sharp,
    /// Two semitones higher (`x`).
    DoubleSharp,
}

impl Accidental {
    /// Semitone offset from the natural letter (`-2..=2`).
    #[must_use]
    pub const fn semitones(self) -> i8 {
        match self {
            Accidental::DoubleFlat => -2,
            Accidental::Flat => -1,
            Accidental::Natural => 0,
            Accidental::Sharp => 1,
            Accidental::DoubleSharp => 2,
        }
    }

    /// Accidental for a semitone offset in `-2..=2`, or `None` outside that range.
    #[must_use]
    pub const fn from_semitones(offset: i8) -> Option<Self> {
        match offset {
            -2 => Some(Accidental::DoubleFlat),
            -1 => Some(Accidental::Flat),
            0 => Some(Accidental::Natural),
            1 => Some(Accidental::Sharp),
            2 => Some(Accidental::DoubleSharp),
            _ => None,
        }
    }

    /// Short ASCII suffix for note names (`""` for natural, `"#"`, `"b"`, `"x"`, `"bb"`).
    #[must_use]
    pub const fn suffix(self) -> &'static str {
        match self {
            Accidental::DoubleFlat => "bb",
            Accidental::Flat => "b",
            Accidental::Natural => "",
            Accidental::Sharp => "#",
            Accidental::DoubleSharp => "x",
        }
    }

    /// Whether this accidental is drawn next to a notehead in standalone (keyless) notation.
    #[must_use]
    pub const fn is_altered(self) -> bool {
        !matches!(self, Accidental::Natural)
    }
}

/// A pitch spelled with its diatonic letter, accidental, and scientific octave (`C4` = MIDI 60).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SpelledPitch {
    /// The diatonic letter (determines the vertical staff position).
    pub letter: Letter,
    /// The accidental altering that letter.
    pub accidental: Accidental,
    /// Scientific pitch octave (`C4` = middle C = MIDI 60, `C-1` = MIDI 0).
    pub octave: i8,
}

impl SpelledPitch {
    /// Creates a spelled pitch.
    #[must_use]
    pub const fn new(letter: Letter, accidental: Accidental, octave: i8) -> Self {
        Self {
            letter,
            accidental,
            octave,
        }
    }

    /// Absolute diatonic step (`C0 = 0`, `C4 = 28`).
    #[must_use]
    pub const fn diatonic_step(self) -> i32 {
        self.octave as i32 * 7 + self.letter.index() as i32
    }

    /// Staff position relative to `clef`'s bottom line (`0` = bottom line, `8` = top line;
    /// even values are lines, odd values are spaces).
    #[must_use]
    pub const fn staff_step(self, clef: Clef) -> i32 {
        self.diatonic_step() - clef.bottom_line_step()
    }

    /// The MIDI note number (`0..=127`), or `None` if out of MIDI range.
    #[must_use]
    pub const fn midi(self) -> Option<u8> {
        let m = (self.octave as i32 + 1) * 12
            + self.letter.semitone() as i32
            + self.accidental.semitones() as i32;
        if m >= 0 && m <= 127 {
            Some(m as u8)
        } else {
            None
        }
    }

    /// Short note label without octave, e.g. `"C"`, `"F#"`, `"Bb"`.
    #[must_use]
    pub fn label(self) -> String {
        format!("{}{}", self.letter.name(), self.accidental.suffix())
    }

    /// Spells `midi` using sharps for black keys (`C, C#, D, D#, E, F, F#, G, G#, A, A#, B`).
    #[must_use]
    pub const fn from_midi_sharps(midi: u8) -> Self {
        let octave = (midi / 12) as i8 - 1;
        let (letter, accidental) = match midi % 12 {
            0 => (Letter::C, Accidental::Natural),
            1 => (Letter::C, Accidental::Sharp),
            2 => (Letter::D, Accidental::Natural),
            3 => (Letter::D, Accidental::Sharp),
            4 => (Letter::E, Accidental::Natural),
            5 => (Letter::F, Accidental::Natural),
            6 => (Letter::F, Accidental::Sharp),
            7 => (Letter::G, Accidental::Natural),
            8 => (Letter::G, Accidental::Sharp),
            9 => (Letter::A, Accidental::Natural),
            10 => (Letter::A, Accidental::Sharp),
            _ => (Letter::B, Accidental::Natural),
        };
        Self::new(letter, accidental, octave)
    }

    /// Spells `midi` using flats for black keys (`C, Db, D, Eb, E, F, Gb, G, Ab, A, Bb, B`).
    #[must_use]
    pub const fn from_midi_flats(midi: u8) -> Self {
        let octave = (midi / 12) as i8 - 1;
        let (letter, accidental) = match midi % 12 {
            0 => (Letter::C, Accidental::Natural),
            1 => (Letter::D, Accidental::Flat),
            2 => (Letter::D, Accidental::Natural),
            3 => (Letter::E, Accidental::Flat),
            4 => (Letter::E, Accidental::Natural),
            5 => (Letter::F, Accidental::Natural),
            6 => (Letter::G, Accidental::Flat),
            7 => (Letter::G, Accidental::Natural),
            8 => (Letter::A, Accidental::Flat),
            9 => (Letter::A, Accidental::Natural),
            10 => (Letter::B, Accidental::Flat),
            _ => (Letter::B, Accidental::Natural),
        };
        Self::new(letter, accidental, octave)
    }

    /// Spells `midi` on the requested diatonic `letter`, choosing the octave and accidental
    /// (`DoubleFlat..=DoubleSharp`) that produce `midi`. Returns `None` if `letter` is more
    /// than two semitones away from `midi`.
    #[must_use]
    pub fn spell_midi(midi: u8, letter: Letter) -> Option<Self> {
        let base_octave = (midi / 12) as i32 - 1;
        for octave in (base_octave - 1)..=(base_octave + 1) {
            let natural_midi = (octave + 1) * 12 + i32::from(letter.semitone());
            let diff = i32::from(midi) - natural_midi;
            if let Ok(offset) = i8::try_from(diff)
                && let Some(accidental) = Accidental::from_semitones(offset)
                && let Ok(oct) = i8::try_from(octave)
            {
                return Some(Self::new(letter, accidental, oct));
            }
        }
        None
    }
}

impl fmt::Display for SpelledPitch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}{}{}",
            self.letter.name(),
            self.accidental.suffix(),
            self.octave
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn middle_c_sits_one_ledger_line_from_each_clef() {
        let c4 = SpelledPitch::new(Letter::C, Accidental::Natural, 4);
        assert_eq!(c4.midi(), Some(60));
        assert_eq!(c4.staff_step(Clef::Treble), -2);
        assert_eq!(c4.staff_step(Clef::Bass), 10);
    }

    #[test]
    fn clef_lines_span_zero_to_eight() {
        assert_eq!(
            SpelledPitch::new(Letter::E, Accidental::Natural, 4).staff_step(Clef::Treble),
            0
        );
        assert_eq!(
            SpelledPitch::new(Letter::F, Accidental::Natural, 5).staff_step(Clef::Treble),
            8
        );
        assert_eq!(
            SpelledPitch::new(Letter::G, Accidental::Natural, 2).staff_step(Clef::Bass),
            0
        );
        assert_eq!(
            SpelledPitch::new(Letter::A, Accidental::Natural, 3).staff_step(Clef::Bass),
            8
        );
    }

    #[test]
    fn spell_midi_handles_octave_wrap_for_cb_and_b_sharp() {
        // B3 = MIDI 59 spelled as Cb4.
        let cb4 = SpelledPitch::spell_midi(59, Letter::C).unwrap();
        assert_eq!(cb4, SpelledPitch::new(Letter::C, Accidental::Flat, 4));
        assert_eq!(cb4.midi(), Some(59));

        // C4 = MIDI 60 spelled as B#3.
        let bs3 = SpelledPitch::spell_midi(60, Letter::B).unwrap();
        assert_eq!(bs3, SpelledPitch::new(Letter::B, Accidental::Sharp, 3));
        assert_eq!(bs3.midi(), Some(60));

        // Unreachable letter (more than 2 semitones away).
        assert_eq!(SpelledPitch::spell_midi(60, Letter::G), None);
    }

    #[test]
    fn midi_round_trips_for_all_128_notes() {
        for midi in 0..128u8 {
            assert_eq!(SpelledPitch::from_midi_sharps(midi).midi(), Some(midi));
            assert_eq!(SpelledPitch::from_midi_flats(midi).midi(), Some(midi));
        }
    }

    #[test]
    fn clef_names_round_trip() {
        for clef in Clef::ALL {
            assert_eq!(Clef::from_name(clef.name()), Some(clef));
        }
        assert_eq!(Clef::from_name("alto"), None);
    }
}
