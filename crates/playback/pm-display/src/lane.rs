//! What names a lane and what it shows: its [`Letter`], A to F, and [`LaneShows`], with the
//! source of a lane of chords, [`ChordsFrom`].
//!
//! A lane is named by its letter for as long as it exists, and its color is the letter's
//! ([`Letter::color`]), the same in every song; see [the
//! decision](../../../docs/decisions/display.md#the-lanes-are-lettered-a-to-f-and-a-lane-keeps-its-letter).
//! Which lanes there are, and which parts are on them, is the app's; this module only names them.

use crate::chord_lane::LaneType;
use crate::color::Rgb;

/// A lane's letter, A to F: its name for as long as it exists, and its color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Letter(u8);

impl Letter {
    /// How many letters, and so lanes, there can be: six.
    pub const COUNT: usize = 6;
    /// Lane A, the first.
    pub const A: Letter = Letter(0);

    /// Every letter, A to F.
    pub const ALL: [Letter; Self::COUNT] = [
        Letter(0),
        Letter(1),
        Letter(2),
        Letter(3),
        Letter(4),
        Letter(5),
    ];

    /// Each letter's color, A to F: the first six of the lane colors before the letters, so lane
    /// A keeps lane 1's green. Every one is light enough for [`Letter::INK`] to read on it.
    const COLORS: [Rgb; Self::COUNT] = [
        (130, 210, 140),
        (110, 170, 240),
        (240, 150, 90),
        (200, 140, 235),
        (235, 210, 90),
        (90, 205, 205),
    ];

    /// The letter's ink on its badge: near black, which reads on every one of the six colors
    /// (a contrast of 7 or more against each).
    pub const INK: Rgb = (22, 22, 28);

    /// The letter `index` from 0 (A), if there is one.
    #[must_use]
    pub fn from_index(index: usize) -> Option<Self> {
        (index < Self::COUNT).then_some(Self(index as u8))
    }

    /// Its place from 0 (A) to 5 (F): what the screen and the app's arrays index lanes by.
    #[must_use]
    pub fn index(self) -> usize {
        usize::from(self.0)
    }

    /// The letter as written, `'A'` to `'F'`.
    #[must_use]
    pub fn char(self) -> char {
        char::from(b'A' + self.0)
    }

    /// The letter written as `s`, upper or lower case (`"B"`, `"b"`); `None` for anything else,
    /// a lane's old number included.
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        let mut chars = s.trim().chars();
        let c = chars.next()?.to_ascii_uppercase();
        if chars.next().is_some() || !('A'..='F').contains(&c) {
            return None;
        }
        Some(Self(c as u8 - b'A'))
    }

    /// The letter's color, filling its badge, its lane's stripe and every chip naming it.
    #[must_use]
    pub fn color(self) -> Rgb {
        Self::COLORS[self.index()]
    }
}

impl std::fmt::Display for Letter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.char())
    }
}

/// What a lane shows: its parts' notes, chords, or the lyrics.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum LaneShows {
    /// The notes of the parts on it.
    #[default]
    Notes,
    /// Chords, drawn as [its instrument](crate::LaneInstrument) says: the chords of the notes of
    /// the parts on it, or with no part on it the song's, from [a source](ChordsFrom).
    Chords,
    /// The lyrics, two lines at a time; holds no parts.
    Lyrics,
}

impl LaneShows {
    /// Every kind, in the order a lane's settings list them.
    pub const ALL: [LaneShows; 3] = [LaneShows::Notes, LaneShows::Chords, LaneShows::Lyrics];

    /// The kind's name in the song's views and for `--lane-type`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            LaneShows::Notes => "notes",
            LaneShows::Chords => "chords",
            LaneShows::Lyrics => "lyrics",
        }
    }

    /// The kind named `name`, as [`LaneShows::name`] gives it.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.name() == name)
    }

    /// Whether parts go on a lane of this kind, and it sounds: a lane of notes or of chords.
    #[must_use]
    pub fn holds_parts(self) -> bool {
        self != LaneShows::Lyrics
    }

    /// Whether a lane of this kind, `with_parts` on it or none, takes a part: a lane of notes, and
    /// a lane of chords drawing the chords of the parts on it. A lane of chords with no part is the
    /// song's chords and the lane of lyrics the words: [dedicated](LaneShows::dedicated), they
    /// take none.
    #[must_use]
    pub fn takes_parts(self, with_parts: bool) -> bool {
        match self {
            LaneShows::Notes => true,
            LaneShows::Chords => with_parts,
            LaneShows::Lyrics => false,
        }
    }

    /// Whether a lane of this kind, `with_parts` on it or none, is a dedicated one: the song's
    /// chords (a lane of chords with no part) or the lyrics. It holds no parts, and what it shows
    /// never changes; see [the
    /// decision](../../../docs/decisions/display.md#a-lane-shows-notes-chords-or-lyrics).
    #[must_use]
    pub fn dedicated(self, with_parts: bool) -> bool {
        !self.takes_parts(with_parts)
    }
}

/// Where a lane of chords with no part on it takes its chords from: the song's chords, rather
/// than its parts'.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum ChordsFrom {
    /// The song's own chord chart.
    #[default]
    Chart,
    /// The chords detected from the song's melodic parts' notes, all of them together.
    Detected,
    /// The chords detected from [the song's chord part](crate::Shown::chord_part).
    ChordPart,
}

impl ChordsFrom {
    /// Every source, in the order a lane's settings list them.
    pub const ALL: [ChordsFrom; 3] = [
        ChordsFrom::Chart,
        ChordsFrom::Detected,
        ChordsFrom::ChordPart,
    ];

    /// The source's name in the song's views and for `--lane-type`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            ChordsFrom::Chart => "chart",
            ChordsFrom::Detected => "detected",
            ChordsFrom::ChordPart => "chord-part",
        }
    }

    /// The source named `name`, as [`ChordsFrom::name`] gives it.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.name() == name)
    }

    /// The screen's [`LaneType`] for a lane of chords from this source.
    #[must_use]
    pub fn lane_type(self) -> LaneType {
        match self {
            ChordsFrom::Chart => LaneType::Chart,
            ChordsFrom::Detected => LaneType::Detected,
            ChordsFrom::ChordPart => LaneType::ChordPart,
        }
    }
}

/// Where a part is put from a list naming lanes: the Parts screen's and the Lanes panel's lane
/// chip, and a lane's *Add a part*.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PutOn {
    /// On this lane, with whatever parts are on it already.
    Lane(Letter),
    /// On no lane: its notes fall nowhere, and whether it is heard is its own Mute's.
    None,
    /// Alone on a new lane of notes, taking the lowest free letter.
    New,
}

/// A lane as a list of lanes names it, for a panel that shows lanes without laying them out:
/// the Parts screen's lane chips.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaneChoice {
    /// Its letter, drawn as its badge.
    pub letter: Letter,
    /// The name the player gave it; empty when unnamed.
    pub name: String,
    /// What it shows.
    pub shows: LaneShows,
    /// Whether it takes parts ([`LaneShows::takes_parts`]): a dedicated lane, of the song's
    /// chords or of the lyrics, is left out of the lists.
    pub takes_parts: bool,
    /// What the list says after the badge: its name, or what it shows when unnamed.
    pub label: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_are_written_and_read_a_to_f() {
        let written: String = Letter::ALL.iter().map(|l| l.char()).collect();
        assert_eq!(written, "ABCDEF");
        assert_eq!(Letter::parse("c"), Letter::from_index(2));
        assert_eq!(Letter::parse(" D "), Letter::from_index(3));
        for refused in ["", "G", "1", "AB", "3"] {
            assert_eq!(Letter::parse(refused), None, "{refused:?}");
        }
        assert_eq!(Letter::from_index(6), None);
    }

    #[test]
    fn the_ink_reads_on_every_letter() {
        fn luminance((r, g, b): Rgb) -> f32 {
            let lin = |c: u8| {
                let c = f32::from(c) / 255.0;
                if c <= 0.039_28 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126f32.mul_add(lin(r), 0.7152f32.mul_add(lin(g), 0.0722 * lin(b)))
        }
        let ink = luminance(Letter::INK);
        for letter in Letter::ALL {
            let contrast = (luminance(letter.color()) + 0.05) / (ink + 0.05);
            assert!(contrast >= 7.0, "{letter}: {contrast}");
        }
    }

    #[test]
    fn only_lanes_of_notes_and_of_their_parts_chords_take_parts() {
        assert!(LaneShows::Notes.takes_parts(false));
        assert!(LaneShows::Notes.takes_parts(true));
        assert!(LaneShows::Chords.takes_parts(true));
        assert!(LaneShows::Chords.dedicated(false), "the song's chords");
        assert!(LaneShows::Lyrics.dedicated(false));
        assert!(LaneShows::Lyrics.dedicated(true));
    }

    #[test]
    fn names_round_trip() {
        for kind in LaneShows::ALL {
            assert_eq!(LaneShows::from_name(kind.name()), Some(kind));
        }
        for from in ChordsFrom::ALL {
            assert_eq!(ChordsFrom::from_name(from.name()), Some(from));
        }
    }
}
