//! Note colors, in one of the [`Scheme`]s: by pitch class (each has its own, the same in every
//! octave) or by part.

/// An RGB color.
pub type Rgb = (u8, u8, u8);

/// The color of each white note, C D E F G A B: the rainbow's basic colors in order up the
/// scale, so the order is all a player has to remember.
const WHITE_NOTES: [Rgb; 7] = [
    (235, 60, 60),  // C red
    (245, 145, 40), // D orange
    (240, 220, 50), // E yellow
    (60, 195, 80),  // F green
    (55, 125, 245), // G blue
    (155, 90, 225), // A purple
    (235, 90, 185), // B pink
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
    /// A color per part.
    Part,
}

impl Scheme {
    /// Every scheme, in the order the control strip shows them and F1 and F2 choose them.
    pub const ALL: [Self; 2] = [Self::PitchClass, Self::Part];

    /// Its button's label in the control strip, in `words`' language.
    pub fn label(self, words: &pm_locale::Catalog) -> String {
        words
            .msg(match self {
                Self::PitchClass => "scheme-pitch-label",
                Self::Part => "scheme-part-label",
            })
            .into_owned()
    }

    /// Its name, as the screen shows it, in `words`' language.
    pub fn name(self, words: &pm_locale::Catalog) -> String {
        words
            .msg(match self {
                Self::PitchClass => "scheme-pitch-name",
                Self::Part => "scheme-part-name",
            })
            .into_owned()
    }

    /// The scheme a command line names: `pitch` or `part`.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "pitch" => Some(Self::PitchClass),
            "part" => Some(Self::Part),
            _ => None,
        }
    }
}

/// The colors parts take in [`Scheme::Part`], ranked: each the farthest, in perceived
/// difference (CIEDE2000), from every color before it and from their darker shades, so the
/// first few parts get the most distinct colors, and each far enough from white to stand out
/// against the keys and the screen's own light ink. Sixteen, one per MIDI channel; past them,
/// they repeat.
pub(crate) const PART_COLORS: [Rgb; 16] = [
    (245, 165, 40),  // orange
    (0, 195, 0),     // green
    (255, 75, 90),   // red
    (240, 15, 255),  // magenta
    (0, 195, 195),   // teal
    (0, 150, 255),   // blue
    (245, 245, 0),   // yellow
    (225, 150, 195), // rose
    (135, 240, 180), // mint
    (165, 150, 255), // lavender
    (255, 180, 150), // peach
    (255, 105, 15),  // vermilion
    (255, 60, 150),  // pink
    (75, 195, 240),  // sky
    (165, 225, 45),  // lime
    (165, 125, 80),  // tan
];

/// Each part's color in [`Scheme::Part`], by part number, from whether each is a drum part.
///
/// The parts on the keyboard take the ranked colors in order, so they get the most distinct ones;
/// drum parts take them from the end, as their notes fall in the drum lanes' own colors and only
/// their names show the part's.
pub fn part_colors(drums: impl IntoIterator<Item = bool>) -> Vec<Rgb> {
    let (mut keys, mut lanes) = (0, 0);
    drums
        .into_iter()
        .map(|drum| {
            let rank = if drum {
                lanes += 1;
                PART_COLORS.len() - 1 - (lanes - 1) % PART_COLORS.len()
            } else {
                keys += 1;
                (keys - 1) % PART_COLORS.len()
            };
            PART_COLORS[rank]
        })
        .collect()
}

/// A note in no part, in [`Scheme::Part`].
const NO_PART_COLOR: Rgb = (150, 150, 160);

/// What a part's notes are colored by: the scheme, and the part's color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coloring {
    /// The scheme.
    pub scheme: Scheme,
    /// The part's color in [`Scheme::Part`], from [`part_colors`]; `None` for notes in no part.
    pub part_color: Option<Rgb>,
    /// Whether the colors are softened, at [`SOFT`] of their own brightness.
    pub soft: bool,
}

impl Coloring {
    /// The color of a note on `key`, softened when [`Coloring::soft`] is on.
    pub fn of(&self, key: u8) -> Rgb {
        self.soften(match self.scheme {
            Scheme::PitchClass => pitch_class(key),
            // Every note of a part, black keys too, in its one color: the color says whose note
            // it is, and a black-key note already stands apart by its narrower width.
            Scheme::Part => self.part_color.unwrap_or(NO_PART_COLOR),
        })
    }

    /// `color` softened when [`Coloring::soft`] is on: for a note whose color is not the
    /// scheme's, as a drum hit's is its lane's.
    pub fn soften(&self, color: Rgb) -> Rgb {
        soften(color, self.soft)
    }
}

/// How bright a note color is drawn with softer colors on: under half its own brightness, enough
/// to take the glare off a wall of notes while each color stays itself.
pub const SOFT: f32 = 0.45;

/// `color` as softer colors draws it: itself while `soft` is off, [`SOFT`] of its own brightness
/// while on.
pub fn soften(color: Rgb, soft: bool) -> Rgb {
    if soft { shade(color, SOFT) } else { color }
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
        let on_yellow = text_on(pitch_class(64));
        assert!(on_yellow.0 < 100, "dark on E yellow");
        let on_g_sharp = text_on(pitch_class(68));
        assert!(on_g_sharp.0 > 200, "light on G# dark blue");
        assert!(text_on((20, 20, 24)).0 > 200, "light on a black key");
        assert!(text_on((235, 235, 230)).0 < 100, "dark on a white key");
    }

    #[test]
    fn a_part_has_one_color() {
        assert_eq!(Scheme::from_name("part"), Some(Scheme::Part));
        assert_eq!(Scheme::from_name("octave"), None);
        let colors = part_colors([false; 3]);
        let coloring = |part: Option<usize>| Coloring {
            scheme: Scheme::Part,
            part_color: part.map(|p| colors[p]),
            soft: false,
        };
        for key in [61, 72, 73] {
            assert_eq!(
                coloring(Some(1)).of(60),
                coloring(Some(1)).of(key),
                "one color for every note of a part, black keys too: {key}"
            );
        }
        assert_ne!(coloring(Some(1)).of(60), coloring(Some(2)).of(60));
        assert_eq!(coloring(None).of(60), NO_PART_COLOR);
        assert_eq!(coloring(None).of(61), NO_PART_COLOR);
    }

    #[test]
    fn sixteen_parts_have_sixteen_colors() {
        let colors = part_colors([false; 17]);
        for (i, a) in colors[..16].iter().enumerate() {
            assert_ne!(*a, NO_PART_COLOR);
            for b in &colors[i + 1..16] {
                assert_ne!(a, b, "two parts share a color");
            }
        }
        assert_eq!(colors[16], colors[0], "past sixteen, they repeat");
    }

    #[test]
    fn the_keyboards_parts_take_the_first_colors_and_drums_the_last() {
        let colors = part_colors([true, false, false, true, false]);
        assert_eq!(
            colors,
            [
                PART_COLORS[15],
                PART_COLORS[0],
                PART_COLORS[1],
                PART_COLORS[14],
                PART_COLORS[2]
            ]
        );
    }

    #[test]
    fn softer_colors_darken_every_scheme_and_leave_the_colors_apart() {
        let colors = part_colors([false; 2]);
        let coloring = |scheme, part: usize, soft| Coloring {
            scheme,
            part_color: Some(colors[part]),
            soft,
        };
        for (scheme, key) in [(Scheme::PitchClass, 60), (Scheme::Part, 60)] {
            let (plain, soft) = (
                coloring(scheme, 0, false).of(key),
                coloring(scheme, 0, true).of(key),
            );
            assert_eq!(soft, shade(plain, SOFT), "{scheme:?} softened");
            assert!(soft.0 < plain.0 || plain.0 == 0, "{scheme:?} darker");
        }
        assert_ne!(
            coloring(Scheme::Part, 0, true).of(60),
            coloring(Scheme::Part, 1, true).of(60),
            "two parts stay apart when softened"
        );
        assert_eq!(
            soften((200, 100, 50), false),
            (200, 100, 50),
            "off keeps it"
        );
    }

    #[test]
    fn same_color_in_every_octave_and_sharps_darker() {
        assert_eq!(pitch_class(60), pitch_class(72));
        assert_eq!(pitch_class(60), (235, 60, 60));
        assert_eq!(pitch_class(65), (60, 195, 80));
        let (r, g, b) = pitch_class(61);
        assert!(r < 235 && g < 60 && b < 60);
    }
}
