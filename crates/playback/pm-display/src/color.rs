//! Note colors, in one of the [`Scheme`]s: by pitch class (each has its own, the same in every
//! octave), by pitch class shaded by octave, by part, or by hand.

/// An RGB color.
pub type Rgb = (u8, u8, u8);

/// The color of each white note, C D E F G A B.
const WHITE_NOTES: [Rgb; 7] = [
    (70, 200, 100),  // C green
    (235, 205, 60),  // D yellow
    (245, 140, 50),  // E orange
    (70, 130, 240),  // F blue
    (160, 100, 225), // G purple
    (230, 75, 90),   // A red
    (60, 200, 210),  // B cyan
];

/// The color of `key`'s pitch class. A sharp is a darker shade of the note below it.
pub fn pitch_class(key: u8) -> Rgb {
    let (white, sharp) = match key % 12 {
        0 => (0, false),
        1 => (0, true),
        2 => (1, false),
        3 => (1, true),
        4 => (2, false),
        5 => (3, false),
        6 => (3, true),
        7 => (4, false),
        8 => (4, true),
        9 => (5, false),
        10 => (5, true),
        _ => (6, false),
    };
    let color = WHITE_NOTES[white];
    if sharp { shade(color, 0.65) } else { color }
}

/// How notes are colored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Scheme {
    /// Each pitch class its own color, the same in every octave.
    #[default]
    PitchClass,
    /// The pitch class's color, darker in low octaves and lighter in high ones.
    Octave,
    /// A color per part.
    Part,
    /// One color for the left hand, one for the right: see [`Hand`].
    Hand,
}

impl Scheme {
    /// Every scheme, in the order the control strip shows them and F1 to F4 choose them.
    pub const ALL: [Self; 4] = [Self::PitchClass, Self::Octave, Self::Part, Self::Hand];

    /// Its button's label in the control strip.
    pub fn label(self) -> &'static str {
        match self {
            Self::PitchClass => "Pitch",
            Self::Octave => "Octave",
            Self::Part => "Part",
            Self::Hand => "Hand",
        }
    }

    /// Its name, as the screen shows it.
    pub fn name(self) -> &'static str {
        match self {
            Self::PitchClass => "by pitch class",
            Self::Octave => "by pitch class and octave",
            Self::Part => "by part",
            Self::Hand => "by hand",
        }
    }

    /// The scheme a command line names: `pitch`, `octave`, `part` or `hand`.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "pitch" => Some(Self::PitchClass),
            "octave" => Some(Self::Octave),
            "part" => Some(Self::Part),
            "hand" => Some(Self::Hand),
            _ => None,
        }
    }
}

/// Which hand plays a note, in the [`Scheme::Hand`] scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hand {
    /// Below middle C, or a part whose key range lies mostly below it.
    Left,
    /// From middle C up, or a part whose key range lies mostly there.
    Right,
}

/// Middle C: the split between the hands.
pub const MIDDLE_C: u8 = 60;

impl Hand {
    /// The hand that plays `key` with nothing else to go by.
    pub fn of_key(key: u8) -> Self {
        if key < MIDDLE_C {
            Self::Left
        } else {
            Self::Right
        }
    }

    /// The hand a part plays, when every one of its selectors names a key range, as a piano split
    /// into a left-hand and a right-hand part does: the side of middle C its range's middle is on.
    /// `None` for a part not split by keys, whose notes go by their own key.
    pub fn of_part(part: &pm_song::Part) -> Option<Self> {
        let mut ranges = part.selectors.iter().map(|s| s.keys);
        let first = ranges.next()??;
        let (lo, hi) = ranges.try_fold(first, |(lo, hi), keys| {
            keys.map(|(l, h)| (lo.min(l), hi.max(h)))
        })?;
        Some(Self::of_key(((u16::from(lo) + u16::from(hi)) / 2) as u8))
    }

    fn color(self) -> Rgb {
        match self {
            Self::Left => (80, 140, 245),
            Self::Right => (90, 205, 110),
        }
    }
}

/// The colors parts take in [`Scheme::Part`], in turn.
const PART_COLORS: [Rgb; 10] = [
    (240, 170, 60),
    (80, 160, 245),
    (110, 205, 100),
    (230, 90, 110),
    (175, 120, 235),
    (60, 200, 200),
    (235, 215, 80),
    (240, 130, 190),
    (150, 190, 90),
    (200, 140, 100),
];

/// The color of part `part`, by number, in [`Scheme::Part`].
pub fn part_color(part: usize) -> Rgb {
    PART_COLORS[part % PART_COLORS.len()]
}

/// A note in no part, in [`Scheme::Part`].
const NO_PART_COLOR: Rgb = (150, 150, 160);

/// What a part's notes are colored by: the scheme, and the part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coloring {
    /// The scheme.
    pub scheme: Scheme,
    /// The part, by number; `None` for notes in no part.
    pub part: Option<usize>,
    /// The hand the part plays, if it is split by keys.
    pub hand: Option<Hand>,
}

impl Coloring {
    /// The color of a note on `key`.
    pub fn of(&self, key: u8) -> Rgb {
        match self.scheme {
            Scheme::PitchClass => pitch_class(key),
            Scheme::Octave => by_octave(pitch_class(key), key),
            Scheme::Part => self.part.map_or(NO_PART_COLOR, part_color),
            Scheme::Hand => self.hand.unwrap_or_else(|| Hand::of_key(key)).color(),
        }
    }
}

/// `color` darker for a low `key` and lighter for a high one: from half its brightness two
/// octaves below middle C to half way to white two octaves above it.
pub fn by_octave(color: Rgb, key: u8) -> Rgb {
    let octave = (f32::from(key / 12) - 5.0).clamp(-2.0, 2.0) / 2.0;
    if octave < 0.0 {
        shade(color, 1.0 + octave * 0.5)
    } else {
        tint(color, octave * 0.5)
    }
}

/// `color` moved toward white by `amount` (0 keeps it, 1 is white).
pub fn tint((r, g, b): Rgb, amount: f32) -> Rgb {
    let lift = |c: u8| (f32::from(c) + (255.0 - f32::from(c)) * amount).clamp(0.0, 255.0) as u8;
    (lift(r), lift(g), lift(b))
}

/// `color` scaled toward black by `factor` (1.0 keeps it).
pub fn shade((r, g, b): Rgb, factor: f32) -> Rgb {
    let scale = |c: u8| (f32::from(c) * factor).clamp(0.0, 255.0) as u8;
    (scale(r), scale(g), scale(b))
}

/// The color to write on `fill` so the text reads: a dark shade of it on a light fill, a light
/// gray on a dark one.
pub fn text_on(fill: Rgb) -> Rgb {
    let (r, g, b) = fill;
    // Perceived brightness, 0-255 (ITU-R BT.601 weights).
    let luma = 0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b);
    if luma > 110.0 {
        shade(fill, 0.3)
    } else {
        (225, 225, 230)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_dark_on_light_fills_and_light_on_dark_ones() {
        let on_yellow = text_on(pitch_class(62));
        assert!(on_yellow.0 < 100, "dark on D yellow");
        let on_f_sharp = text_on(pitch_class(66));
        assert!(on_f_sharp.0 > 200, "light on F# dark blue");
        assert!(text_on((20, 20, 24)).0 > 200, "light on a black key");
        assert!(text_on((235, 235, 230)).0 < 100, "dark on a white key");
    }

    #[test]
    fn schemes_color_by_octave_part_and_hand() {
        assert_eq!(Scheme::from_name("octave"), Some(Scheme::Octave));
        let coloring = |scheme, part, hand| Coloring { scheme, part, hand };
        let octave = coloring(Scheme::Octave, None, None);
        assert_eq!(
            octave.of(60),
            pitch_class(60),
            "middle C's octave is the pitch color"
        );
        assert!(octave.of(36).1 < octave.of(60).1 && octave.of(60).0 < octave.of(84).0);
        let part = coloring(Scheme::Part, Some(1), None);
        assert_eq!(part.of(30), part.of(90), "one color for a part");
        assert_ne!(part.of(60), coloring(Scheme::Part, Some(2), None).of(60));
        let unsplit = coloring(Scheme::Hand, Some(0), None);
        assert_ne!(unsplit.of(59), unsplit.of(60), "split at middle C");
        let left = coloring(Scheme::Hand, Some(0), Some(Hand::Left));
        assert_eq!(
            left.of(72),
            unsplit.of(48),
            "a left-hand part is left all over"
        );
    }

    #[test]
    fn a_part_split_by_keys_has_a_hand() {
        use pm_song::{Part, Selector};
        let part = |keys: &[Option<(u8, u8)>]| Part {
            name: String::new(),
            program: None,
            selectors: keys
                .iter()
                .map(|&keys| Selector {
                    keys,
                    ..Selector::channel(0)
                })
                .collect(),
        };
        assert_eq!(Hand::of_part(&part(&[Some((0, 59))])), Some(Hand::Left));
        assert_eq!(
            Hand::of_part(&part(&[Some((60, 127)), Some((55, 70))])),
            Some(Hand::Right)
        );
        assert_eq!(Hand::of_part(&part(&[Some((0, 59)), None])), None);
        assert_eq!(Hand::of_part(&part(&[None])), None);
        assert_eq!(Hand::of_part(&part(&[])), None);
    }

    #[test]
    fn same_color_in_every_octave_and_sharps_darker() {
        assert_eq!(pitch_class(60), pitch_class(72));
        assert_eq!(pitch_class(60), (70, 200, 100));
        assert_eq!(pitch_class(65), (70, 130, 240));
        let (r, g, b) = pitch_class(61);
        assert!(r < 70 && g < 200 && b < 100);
    }
}
