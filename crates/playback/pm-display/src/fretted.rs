//! Chords on a fretted instrument, for a lane of chords drawn as a guitar's or a ukulele's
//! (a lane's [`LaneInstrument`]): which fret each string is held at, so the lane can let each
//! chord fall as a row of fret numbers across the strings and show its shape on a neck.
//!
//! **A chord's fingering is found, not looked up** ([`finger`]): every way of holding its tones
//! within four frets is tried, and the easiest wins, scored as a player reads a chord chart:
//! fewer fingers, no barre, low on the neck, every string sounding, the fifth kept. On a guitar
//! the lowest string sounding must be the chord's bass (`C/E` starts on an E), and only the low
//! strings may be left out, as chord charts write them (`x32010`). Tuned this way, the search
//! finds the open shapes every chart prints (C, A, G, E, D and their minors and sevenths) and the
//! barre shapes past them (`133211` for F), so no table of shapes has to be kept; the tests hold
//! it to those shapes.

use pm_song::{Chord, ChordKind};

/// What a lane of chords is drawn as: keys, a fretted instrument's strings, a musical staff, or
/// the chords' names alone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum LaneInstrument {
    /// Keys: each chord a strip of keys falling onto the lane's keyboard.
    #[default]
    Keys,
    /// A guitar in standard tuning: each chord a row of fret numbers falling onto a neck.
    Guitar,
    /// A ukulele in standard tuning (G C E A, the G high).
    Ukulele,
    /// A musical staff: each chord a falling mini-staff onto a stationary staff at the foot.
    Staff,
    /// Names alone: each chord's name falling down the middle of the lane, a bar up from it as
    /// long as it lasts, onto the chord sounding named large at the foot.
    Names,
    /// The lyrics as a page with the chords over them ([`crate::sheet`]): a lane of lyrics only.
    Sheet,
}

impl LaneInstrument {
    /// Every instrument of a lane of chords, in the order the Lanes panel offers them.
    pub const ALL: [LaneInstrument; 5] = [
        LaneInstrument::Keys,
        LaneInstrument::Guitar,
        LaneInstrument::Ukulele,
        LaneInstrument::Staff,
        LaneInstrument::Names,
    ];

    /// What a lane of notes can be drawn as: keys, or a staff that scrolls sideways
    /// ([`crate::staff_roll`]). A lane of notes set to anything else draws keys.
    pub const NOTES: [LaneInstrument; 2] = [LaneInstrument::Keys, LaneInstrument::Staff];

    /// What a lane of notes set to `self` is drawn as: itself on [`LaneInstrument::NOTES`], keys
    /// otherwise, as a lane of chords drawn on a guitar keeps that setting when turned to notes.
    pub fn for_notes(self) -> Self {
        if Self::NOTES.contains(&self) {
            self
        } else {
            LaneInstrument::Keys
        }
    }

    /// What a lane of lyrics can be drawn as: a karaoke screen's two rows, kept as
    /// [`LaneInstrument::Keys`], every lane's default, or a sheet.
    pub const LYRICS: [LaneInstrument; 2] = [LaneInstrument::Keys, LaneInstrument::Sheet];

    /// What a lane of chords set to `self` is drawn as: keys for a sheet, which only lyrics have.
    #[must_use]
    pub fn for_chords(self) -> Self {
        if Self::ALL.contains(&self) {
            self
        } else {
            LaneInstrument::Keys
        }
    }

    /// The instrument's name in the song's views and for `--lane-instrument`.
    pub fn name(self) -> &'static str {
        match self {
            LaneInstrument::Keys => "keys",
            LaneInstrument::Guitar => "guitar",
            LaneInstrument::Ukulele => "ukulele",
            LaneInstrument::Staff => "staff",
            LaneInstrument::Names => "names",
            LaneInstrument::Sheet => "sheet",
        }
    }

    /// The instrument named `name`, as [`LaneInstrument::name`] gives it.
    pub fn from_name(name: &str) -> Option<Self> {
        (Self::ALL.into_iter().chain(Self::LYRICS)).find(|i| i.name() == name)
    }

    /// Its strings' open notes, as the chart reads them left to right (the guitar's low E
    /// first); `None` for keys and staff.
    pub fn tuning(self) -> Option<&'static Tuning> {
        match self {
            LaneInstrument::Keys
            | LaneInstrument::Staff
            | LaneInstrument::Names
            | LaneInstrument::Sheet => None,
            LaneInstrument::Guitar => Some(&GUITAR),
            LaneInstrument::Ukulele => Some(&UKULELE),
        }
    }
}

/// Where a lane's capo is: on no fret, or on one from 1 to [`LaneCapo::MOST`]. It says which
/// shapes the player holds and never what sounds: a chord is held as the shape that many
/// semitones lower, so an F with a capo on the first fret is an E. Read on a lane of chords drawn
/// as a guitar, a ukulele or names, and on the lane of lyrics.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct LaneCapo(u8);

impl LaneCapo {
    /// The highest fret a capo goes on: past it a neck has too few frets left to hold chords on.
    pub const MOST: u8 = 7;

    /// No capo.
    pub const NONE: LaneCapo = LaneCapo(0);

    /// Every place, in the order the Lanes panel offers them: none, then each fret.
    pub const ALL: [LaneCapo; Self::MOST as usize + 1] = [
        LaneCapo(0),
        LaneCapo(1),
        LaneCapo(2),
        LaneCapo(3),
        LaneCapo(4),
        LaneCapo(5),
        LaneCapo(6),
        LaneCapo(7),
    ];

    /// The fret it is on; 0 for none.
    #[must_use]
    pub fn fret(self) -> u8 {
        self.0
    }

    /// Whether there is one.
    #[must_use]
    pub fn is_on(self) -> bool {
        self != Self::NONE
    }

    /// The semitones from what sounds to the shape held: the capo's fret, downward.
    #[must_use]
    pub fn down(self) -> i8 {
        -(self.0 as i8)
    }

    /// The shape held for `chord` to sound.
    #[must_use]
    pub fn shape(self, chord: Chord) -> Chord {
        chord.transposed(self.down())
    }

    /// Its name in the song's views and for `--lane-capo`: `none`, or the fret.
    #[must_use]
    pub fn name(self) -> &'static str {
        ["none", "1", "2", "3", "4", "5", "6", "7"][usize::from(self.0)]
    }

    /// The capo named `name`, as [`LaneCapo::name`] gives it; `0` is none too.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        if name == "0" {
            return Some(Self::NONE);
        }
        Self::ALL.into_iter().find(|c| c.name() == name)
    }
}

/// A fretted instrument's strings and how its chords are held.
#[derive(Debug, PartialEq, Eq)]
pub struct Tuning {
    /// Each string's open note, left to right as a chord chart draws them.
    pub strings: &'static [u8],
    /// Whether the lowest note sounding must be the chord's bass: on a guitar, yes; a
    /// ukulele's high G string makes its lowest note whatever the shape gives.
    pub bass_first: bool,
}

/// A guitar in standard tuning: E2 A2 D3 G3 B3 E4.
pub const GUITAR: Tuning = Tuning {
    strings: &[40, 45, 50, 55, 59, 64],
    bass_first: true,
};

/// A ukulele in standard tuning: G4 C4 E4 A4, the G above the C.
pub const UKULELE: Tuning = Tuning {
    strings: &[67, 60, 64, 69],
    bass_first: false,
};

/// How a chord is held: each string's fret, left to right, `None` for a string not played.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fingering {
    /// Each string's fret, 0 for open; `None` where the string is left out.
    pub frets: Vec<Option<u8>>,
}

impl Fingering {
    /// The lowest fret held, or `None` when every string sounding is open.
    pub fn lowest(&self) -> Option<u8> {
        self.frets
            .iter()
            .flatten()
            .copied()
            .filter(|&f| f > 0)
            .min()
    }

    /// The highest fret held, 0 when none is.
    pub fn highest(&self) -> u8 {
        self.frets.iter().flatten().copied().max().unwrap_or(0)
    }

    /// The fret a chart starts from to show this shape `frets` frets tall: 1, at the nut,
    /// when it fits there, else its lowest fret.
    pub fn first_fret(&self, frets: u8) -> u8 {
        if self.highest() <= frets {
            1
        } else {
            self.lowest().unwrap_or(1)
        }
    }

    /// The notes it sounds, string by string, with `tuning` and no capo; `None` for a string left
    /// out.
    pub fn notes<'a>(&'a self, tuning: &'a Tuning) -> impl Iterator<Item = Option<u8>> + 'a {
        self.sounding(tuning, LaneCapo::NONE)
    }

    /// The notes it sounds held behind `capo`, which its frets are counted from, as
    /// [`Fingering::notes`] gives them.
    pub fn sounding<'a>(
        &'a self,
        tuning: &'a Tuning,
        capo: LaneCapo,
    ) -> impl Iterator<Item = Option<u8>> + 'a {
        tuning
            .strings
            .iter()
            .zip(&self.frets)
            .map(move |(&open, fret)| fret.map(|f| open + capo.fret() + f))
    }

    /// As a chord chart writes it, low string first: `x32010`, a fret past 9 in brackets.
    pub fn chart(&self) -> String {
        self.frets
            .iter()
            .map(|f| match f {
                None => "x".to_owned(),
                Some(f) if *f < 10 => f.to_string(),
                Some(f) => format!("({f})"),
            })
            .collect()
    }
}

/// The highest fret a shape's lowest held fret may be: past it a chord is not looked for.
const TOP_FRET: u8 = 10;
/// How many frets a hand covers: a shape's held frets lie within this many.
const REACH: u8 = 3;
/// The highest fret a shape with an open string may hold.
const OPEN_REACH: u8 = 3;

/// The easiest way to hold `chord` on `tuning`'s strings; `None` when none is found within
/// [`TOP_FRET`] frets.
pub fn finger(chord: Chord, tuning: &Tuning) -> Option<Fingering> {
    let tones: Vec<u8> = chord
        .kind
        .tones()
        .iter()
        .map(|t| (chord.root + t) % 12)
        .collect();
    let mut best: Option<(f32, Vec<Option<u8>>)> = None;
    let mut frets = Vec::with_capacity(tuning.strings.len());
    for base in 1..=TOP_FRET {
        search(
            tuning,
            &tones,
            base,
            &mut frets,
            &mut |frets: &[Option<u8>]| {
                if let Some(cost) = cost(tuning, chord, &tones, frets)
                    && best
                        .as_ref()
                        .is_none_or(|(c, f)| cost < *c || (cost == *c && frets < f.as_slice()))
                {
                    best = Some((cost, frets.to_vec()));
                }
            },
        );
    }
    best.map(|(_, frets)| Fingering { frets })
}

/// Tries every fret on each string from `frets.len()` on that plays one of `tones`: open, left
/// out, or within [`REACH`] of `base`; calls `found` with each whole shape.
fn search(
    tuning: &Tuning,
    tones: &[u8],
    base: u8,
    frets: &mut Vec<Option<u8>>,
    found: &mut dyn FnMut(&[Option<u8>]),
) {
    let string = frets.len();
    let Some(&open) = tuning.strings.get(string) else {
        found(frets);
        return;
    };
    let choices = std::iter::once(None)
        .chain(std::iter::once(Some(0)))
        .chain((base..=base + REACH).map(Some));
    for fret in choices {
        if let Some(f) = fret
            && !tones.contains(&((open + f) % 12))
        {
            continue;
        }
        frets.push(fret);
        search(tuning, tones, base, frets, found);
        frets.pop();
    }
}

/// How hard `frets` is to hold, lower being easier; `None` when it is not a way to play `chord`
/// (`tones` its pitch classes): a tone missing (but a four-note chord's fifth), a string left out
/// between two played, too few strings, too many fingers, or the wrong note lowest.
fn cost(tuning: &Tuning, chord: Chord, tones: &[u8], frets: &[Option<u8>]) -> Option<f32> {
    let power = chord.kind == ChordKind::Power;
    let played: Vec<usize> = (0..frets.len()).filter(|&s| frets[s].is_some()).collect();
    let (&first, &last) = (played.first()?, played.last()?);
    // Strings left out only at the edges, as a strummed chord is played.
    if played.len() != last - first + 1 {
        return None;
    }
    let least = if power {
        2
    } else {
        tuning.strings.len().min(4)
    };
    if played.len() < least {
        return None;
    }
    let notes: Vec<u8> = played
        .iter()
        .map(|&s| tuning.strings[s] + frets[s].unwrap_or(0))
        .collect();
    // Every tone, but a four-note chord may leave out its fifth.
    let fifth = (chord.root + 7) % 12;
    let mut no_fifth = false;
    for &tone in tones {
        if !notes.iter().any(|n| n % 12 == tone) {
            if tones.len() >= 4 && tone == fifth {
                no_fifth = true;
            } else {
                return None;
            }
        }
    }
    let lowest = *notes.iter().min()?;
    if tuning.bass_first && lowest % 12 != chord.bass % 12 {
        return None;
    }
    // Fingers: one per fret held, or a barre across the lowest fret and one for each higher.
    let held: Vec<u8> = played
        .iter()
        .filter_map(|&s| frets[s])
        .filter(|&f| f > 0)
        .collect();
    let mut barre = false;
    let fingers = if held.len() <= 4 {
        held.len()
    } else {
        let low = *held.iter().min()?;
        // The barre lies from the first string held at its fret to the last string played, so
        // no string under it may be open.
        let from = played.iter().find(|&&s| frets[s] == Some(low))?;
        if played
            .iter()
            .filter(|&&s| s >= *from)
            .any(|&s| frets[s] == Some(0))
        {
            return None;
        }
        barre = true;
        1 + held.iter().filter(|&&f| f > low).count()
    };
    if fingers > 4 {
        return None;
    }
    let low = held.iter().min().copied().unwrap_or(0);
    let high = held.iter().max().copied().unwrap_or(0);
    // An open string rings only with a shape in the first frets, as the open chords are: high
    // up the neck the hand cannot keep clear of it.
    let open = played.iter().any(|&s| frets[s] == Some(0));
    if open && high > OPEN_REACH {
        return None;
    }
    let left_out = frets.len() - played.len();
    // Left out at the high end is rarer than at the low end: a power chord's way.
    let high_out = frets.len() - 1 - last;
    let mut cost =
        fingers as f32 * 1.5 + f32::from(low.saturating_sub(1)) * 2.0 + f32::from(high - low) * 0.5;
    if barre {
        cost += 2.0;
    }
    if !power {
        cost += left_out as f32 * 1.5 + high_out as f32 * 4.0;
    }
    // A bass note held with the string after it open: the hand reaches over a ringing string
    // for the lowest note, as `102210` for Fmaj7 would, where a chart writes `xx3210`.
    if tuning.bass_first
        && frets[first].is_some_and(|f| f > 0)
        && frets.get(first + 1) == Some(&Some(0))
    {
        cost += 3.0;
    }
    if no_fifth {
        cost += 2.0;
    }
    if !tuning.bass_first && lowest % 12 != chord.root {
        // A ukulele's lowest note need not be the root, but a shape whose is reads plainer.
        cost += 0.5;
    }
    Some(cost)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The chord named `name`, as a chart writes it.
    fn chord(name: &str) -> Chord {
        match pm_song::read_symbol(name, false) {
            Some(pm_song::ChordSymbol::Chord(chord)) => chord,
            other => panic!("{name}: {other:?}"),
        }
    }

    fn guitar(name: &str) -> String {
        finger(chord(name), &GUITAR)
            .unwrap_or_else(|| panic!("no {name}"))
            .chart()
    }

    #[test]
    fn a_capo_holds_the_shape_below_and_sounds_the_chord() {
        let first = LaneCapo::from_name("1").unwrap();
        let shape = first.shape(chord("F"));
        assert_eq!(shape.to_string(), "E");
        let held = finger(shape, &GUITAR).unwrap();
        assert_eq!(held.chart(), "022100");
        // Each string sounds a semitone over the open E: F C F A C F.
        let notes: Vec<u8> = held.sounding(&GUITAR, first).flatten().collect();
        assert_eq!(notes, [41, 48, 53, 57, 60, 65]);
        // A slash chord's bass moves with it.
        let third = LaneCapo::from_name("3").unwrap();
        assert_eq!(third.shape(chord("Bb/D")).to_string(), "G/B");
        assert_eq!(LaneCapo::NONE.shape(chord("F")), chord("F"));
    }

    #[test]
    fn a_capo_is_found_by_its_name() {
        for (capo, fret) in LaneCapo::ALL.into_iter().zip(0..) {
            assert_eq!((capo.fret(), capo.is_on()), (fret, fret > 0));
            assert_eq!(LaneCapo::from_name(capo.name()), Some(capo));
        }
        assert_eq!(LaneCapo::from_name("0"), Some(LaneCapo::NONE));
        assert_eq!(LaneCapo::from_name("8"), None);
        assert_eq!(LaneCapo::default(), LaneCapo::NONE);
    }

    #[test]
    fn the_open_shapes_every_chart_prints() {
        for (name, shape) in [
            ("C", "x32010"),
            ("A", "x02220"),
            ("G", "320003"),
            ("E", "022100"),
            ("D", "xx0232"),
            ("Am", "x02210"),
            ("Em", "022000"),
            ("Dm", "xx0231"),
            ("E7", "020100"),
            ("A7", "x02020"),
            ("D7", "xx0212"),
            ("G7", "320001"),
            ("C7", "x32310"),
            ("B7", "x21202"),
            ("Am7", "x02010"),
            ("Em7", "020000"),
            ("Dm7", "xx0211"),
            ("Cmaj7", "x32000"),
            ("Fmaj7", "xx3210"),
        ] {
            assert_eq!(guitar(name), shape, "{name}");
        }
    }

    #[test]
    fn past_the_open_shapes_a_barre() {
        assert_eq!(guitar("F"), "133211");
        assert_eq!(guitar("Bm"), "x24432");
        assert_eq!(guitar("F#m"), "244222");
    }

    #[test]
    fn a_slash_chord_starts_on_its_bass() {
        assert_eq!(guitar("C/E"), "032010");
        assert_eq!(guitar("D/F#"), "200232");
    }

    #[test]
    fn every_chord_has_a_shape_on_a_guitar() {
        for root in 0..12 {
            for kind in ChordKind::DETECTED {
                let c = Chord {
                    root,
                    kind,
                    bass: root,
                };
                let shape = finger(c, &GUITAR).unwrap_or_else(|| panic!("{c}"));
                let notes: Vec<u8> = shape.notes(&GUITAR).flatten().collect();
                assert_eq!(notes.iter().min().unwrap() % 12, root, "{c} {shape:?}");
                assert!(
                    notes
                        .iter()
                        .all(|n| kind.tones().contains(&((n + 12 - root) % 12)))
                );
            }
        }
    }

    #[test]
    fn a_ukulele_plays_its_own_shapes() {
        let uke = |name: &str| finger(chord(name), &UKULELE).unwrap().chart();
        assert_eq!(uke("C"), "0003");
        assert_eq!(uke("Am"), "2000");
        assert_eq!(uke("F"), "2010");
        assert_eq!(uke("G"), "0232");
    }

    #[test]
    fn a_chart_starts_at_the_nut_when_the_shape_fits_there() {
        let c = finger(chord("C"), &GUITAR).unwrap();
        assert_eq!(c.first_fret(4), 1);
        let shape = Fingering {
            frets: vec![None, Some(5), Some(7), Some(7), Some(6), Some(5)],
        };
        assert_eq!(shape.first_fret(4), 5);
        assert_eq!(shape.chart(), "x57765");
    }

    #[test]
    fn instruments_read_back_by_name() {
        for i in LaneInstrument::ALL {
            assert_eq!(LaneInstrument::from_name(i.name()), Some(i));
        }
        assert!(LaneInstrument::Keys.tuning().is_none());
    }
}
