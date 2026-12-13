//! Staff chord lane helpers: per-lane clef selection ([`LaneClef`]), automatic clef choice from
//! a lane's parts, octave shifting between treble and bass clefs, and chord-aware pitch spelling
//! into [`pm_staff::SpelledPitch`]es so triads and sevenths stack cleanly in thirds.

use pm_song::{Chord, ChordKind, Parts, Song};
use pm_staff::{Clef, Letter, SpelledPitch};

/// Which clef a lane on a staff uses: chosen automatically from the lane's parts, or fixed to
/// treble, bass, or (on a lane of notes, [`crate::staff_roll`]) the grand staff.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum LaneClef {
    /// Picked from the lane's melodic parts' median pitch (below middle C: bass; at or above, or
    /// with no melodic parts: treble).
    #[default]
    Auto,
    /// Treble (G) clef, chords voiced around C4..B4.
    Treble,
    /// Bass (F) clef, chords voiced around C3..B3.
    Bass,
    /// Treble over bass, joined by a brace, split at middle C: on a lane of notes only. A lane
    /// of chords takes it as [`LaneClef::Auto`].
    Grand,
}

impl LaneClef {
    /// Every clef setting, in the order the Lanes panel offers them on a lane of notes.
    pub const ALL: [LaneClef; 4] = [
        LaneClef::Auto,
        LaneClef::Treble,
        LaneClef::Bass,
        LaneClef::Grand,
    ];

    /// The clef settings a lane of chords offers: no grand staff, as a chord card has one staff.
    pub const CHORDS: [LaneClef; 3] = [LaneClef::Auto, LaneClef::Treble, LaneClef::Bass];

    /// The setting's name in the song's views and for `--lane-clef`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            LaneClef::Auto => "auto",
            LaneClef::Treble => "treble",
            LaneClef::Bass => "bass",
            LaneClef::Grand => "grand",
        }
    }

    /// The setting named `name`, as [`LaneClef::name`] gives it.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.name() == name)
    }

    /// Resolves `self` to a concrete [`Clef`] for a lane of chords, using `auto` when `self` is
    /// [`LaneClef::Auto`] or [`LaneClef::Grand`], which a chord card cannot draw.
    #[must_use]
    pub fn resolve(self, auto: Clef) -> Clef {
        match self {
            LaneClef::Auto | LaneClef::Grand => auto,
            LaneClef::Treble => Clef::Treble,
            LaneClef::Bass => Clef::Bass,
        }
    }
}

/// Semitone shift applied to [`crate::chord_lane::Voiced`] keys (which are voiced in `C3..B3`
/// for left-hand keys) when drawing on `clef`: `+12` for treble so chords sit in `C4..B4`
/// inside the treble staff, `0` for bass.
#[must_use]
pub const fn clef_octave_shift(clef: Clef) -> i8 {
    match clef {
        Clef::Treble => 12,
        Clef::Bass => 0,
    }
}

/// Chooses a [`Clef`] for a lane's melodic `parts` in `song` (transposed by `transpose`):
/// [`Clef::Bass`] when the median melodic pitch of those parts is below middle C (`60`),
/// [`Clef::Treble`] otherwise (including when the lane has no melodic notes).
#[must_use]
pub fn auto_clef(song: &Song, parts: &Parts, on: &[usize], transpose: i8) -> Clef {
    if on.is_empty() {
        return Clef::Treble;
    }
    // Once, not for each note: `Song::drum_channels` reads every event of the song.
    let drums = song.drum_channels();
    let mut keys: Vec<u8> = song
        .notes
        .iter()
        .enumerate()
        .filter(|(i, n)| {
            !pm_song::is_drums(drums, n.channel)
                && parts
                    .note_part
                    .get(*i)
                    .copied()
                    .filter(|&p| p != pm_song::NO_PART)
                    .is_some_and(|p| on.contains(&usize::from(p)))
        })
        .map(|(_, n)| (i16::from(n.key) + i16::from(transpose)).clamp(0, 127) as u8)
        .collect();
    if keys.is_empty() {
        return Clef::Treble;
    }
    let mid = keys.len() / 2;
    let (_, &mut median, _) = keys.select_nth_unstable(mid);
    if median < 60 {
        Clef::Bass
    } else {
        Clef::Treble
    }
}

/// Preferred diatonic letter and flat-preference for `chord`'s root, chosen to minimize awkward
/// enharmonics (`E#`, `Fb`, `B#`, `Cb`) in its triad.
fn root_letter(chord: Chord) -> (Letter, bool) {
    let minorish = matches!(
        chord.kind.triad(),
        ChordKind::Min | ChordKind::Dim | ChordKind::Power
    );
    match chord.root % 12 {
        0 => (Letter::C, false),
        // Db major (Db F Ab) avoids E#; C# minor (C# E G#) avoids Fb.
        1 => {
            if minorish {
                (Letter::C, false)
            } else {
                (Letter::D, true)
            }
        }
        2 => (Letter::D, false),
        3 => (Letter::E, true),
        4 => (Letter::E, false),
        5 => (Letter::F, true),
        6 => (Letter::F, false),
        7 => (Letter::G, false),
        // Ab major (Ab C Eb) vs G# minor (G# B D#, avoids Cb).
        8 => {
            if minorish {
                (Letter::G, false)
            } else {
                (Letter::A, true)
            }
        }
        9 => (Letter::A, false),
        10 => (Letter::B, true),
        _ => (Letter::B, false),
    }
}

/// Diatonic scale-degree offsets (`0..=6`) corresponding to [`ChordKind::tones`].
fn degree_offsets(kind: ChordKind) -> &'static [u8] {
    match kind {
        ChordKind::Maj | ChordKind::Min | ChordKind::Dim | ChordKind::Aug => &[0, 2, 4],
        ChordKind::Sus2 => &[0, 1, 4],
        ChordKind::Sus4 => &[0, 3, 4],
        ChordKind::Power => &[0, 4],
        ChordKind::Dom7
        | ChordKind::Maj7
        | ChordKind::Min7
        | ChordKind::HalfDim7
        | ChordKind::Dim7
        | ChordKind::MinMaj7 => &[0, 2, 4, 6],
        ChordKind::Maj6 | ChordKind::Min6 => &[0, 2, 4, 5],
    }
}

/// Spells `keys` (MIDI note numbers, already shifted to the clef's octave) using `chord`'s
/// harmonic scale degrees so triads and sevenths stack as proper thirds on the staff.
#[must_use]
pub fn spell_chord_keys(chord: Chord, keys: &[u8]) -> Vec<SpelledPitch> {
    let (root_let, prefer_flats) = root_letter(chord);
    let tones = chord.kind.tones();
    let degrees = degree_offsets(chord.kind);

    keys.iter()
        .map(|&midi| {
            let rel = (midi + 12 - chord.root % 12) % 12;
            if let Some(pos) = tones.iter().position(|&t| t == rel) {
                let target = root_let.add_steps(degrees[pos]);
                if let Some(spelled) = SpelledPitch::spell_midi(midi, target) {
                    return spelled;
                }
            }
            if prefer_flats {
                SpelledPitch::from_midi_flats(midi)
            } else {
                SpelledPitch::from_midi_sharps(midi)
            }
        })
        .collect()
}

/// Shifts `keys` into `clef`'s staff register (clamped to `0..=127`) and spells them for `chord`:
/// treble shifts `+12` semitones (`C4..B4`), and bass shifts `-12` semitones whenever the chord's
/// highest note exceeds middle C (`60`) so high-rooted chords sit inside the five bass lines
/// instead of floating on ledger lines above them.
#[must_use]
pub fn spell_voiced(chord: Chord, keys: &[u8], clef: Clef) -> Vec<SpelledPitch> {
    let shift = match clef {
        Clef::Treble => clef_octave_shift(clef),
        Clef::Bass => {
            if keys.iter().copied().max().is_some_and(|hi| hi > 60) {
                -12
            } else {
                0
            }
        }
    };
    let shifted: Vec<u8> = keys
        .iter()
        .map(|&k| (i16::from(k) + i16::from(shift)).clamp(0, 127) as u8)
        .collect();
    spell_chord_keys(chord, &shifted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pm_staff::Accidental;

    fn chord(root: u8, kind: ChordKind) -> Chord {
        Chord {
            root,
            kind,
            bass: root,
        }
    }

    #[test]
    fn d_major_spells_with_f_sharp_not_g_flat() {
        let spelled = spell_chord_keys(chord(2, ChordKind::Maj), &[62, 66, 69]);
        assert_eq!(
            spelled,
            vec![
                SpelledPitch::new(Letter::D, Accidental::Natural, 4),
                SpelledPitch::new(Letter::F, Accidental::Sharp, 4),
                SpelledPitch::new(Letter::A, Accidental::Natural, 4),
            ]
        );
    }

    #[test]
    fn eb_major_spells_with_flats_in_thirds() {
        let spelled = spell_chord_keys(chord(3, ChordKind::Maj), &[63, 67, 70]);
        assert_eq!(
            spelled,
            vec![
                SpelledPitch::new(Letter::E, Accidental::Flat, 4),
                SpelledPitch::new(Letter::G, Accidental::Natural, 4),
                SpelledPitch::new(Letter::B, Accidental::Flat, 4),
            ]
        );
    }

    #[test]
    fn every_chord_and_root_spells_back_to_its_exact_midi_keys() {
        for root in 0..12u8 {
            for kind in ChordKind::DETECTED {
                let c = chord(root, kind);
                let keys: Vec<u8> = kind.tones().iter().map(|&t| 60 + root + t).collect();
                let spelled = spell_chord_keys(c, &keys);
                let back: Vec<u8> = spelled.iter().filter_map(|p| p.midi()).collect();
                assert_eq!(back, keys, "{c}");
                // Distinct letters for every tone so chord tones never share a staff step.
                let letters: Vec<Letter> = spelled.iter().map(|p| p.letter).collect();
                let mut uniq = letters.clone();
                uniq.sort();
                uniq.dedup();
                assert_eq!(uniq.len(), letters.len(), "{c}: {spelled:?}");
            }
        }
    }

    #[test]
    fn bass_clef_drops_high_chords_into_the_staff() {
        // C major (C3 E3 G3) already sits inside the bass staff: unchanged.
        let c = spell_voiced(chord(0, ChordKind::Maj), &[48, 52, 55], Clef::Bass);
        assert_eq!(
            c.iter().filter_map(|p| p.midi()).collect::<Vec<_>>(),
            vec![48, 52, 55]
        );
        // Bm (B3 D4 F#4) exceeds middle C: shifted down an octave to B2 D3 F#3 inside the staff.
        let bm = spell_voiced(chord(11, ChordKind::Min), &[59, 62, 66], Clef::Bass);
        assert_eq!(
            bm.iter().filter_map(|p| p.midi()).collect::<Vec<_>>(),
            vec![47, 50, 54]
        );
        assert!(
            bm.iter()
                .all(|p| (0..=8).contains(&p.staff_step(Clef::Bass)))
        );
    }

    #[test]
    fn lane_clef_names_round_trip() {
        for c in LaneClef::ALL {
            assert_eq!(LaneClef::from_name(c.name()), Some(c));
        }
        assert_eq!(LaneClef::Auto.resolve(Clef::Bass), Clef::Bass);
        assert_eq!(LaneClef::Treble.resolve(Clef::Bass), Clef::Treble);
        assert_eq!(LaneClef::Bass.resolve(Clef::Treble), Clef::Bass);
        // A lane of chords draws no grand staff: Grand is Auto there.
        assert_eq!(LaneClef::Grand.resolve(Clef::Bass), Clef::Bass);
        assert_eq!(LaneClef::from_name("grand"), Some(LaneClef::Grand));
        assert!(!LaneClef::CHORDS.contains(&LaneClef::Grand));
    }
}
