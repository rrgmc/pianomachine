//! Note colors, in one of the [`Scheme`]s: by pitch class (each has its own, the same in every
//! octave) or by part.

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

/// The colors parts take in [`Scheme::Part`], in turn: sixteen, one per MIDI channel, so no
/// two parts share one unless a song has more parts than a file has channels.
const PART_COLORS: [Rgb; 16] = [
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
    (250, 105, 65),
    (130, 135, 250),
    (150, 230, 200),
    (210, 70, 200),
    (175, 215, 255),
    (255, 195, 150),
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
}

impl Coloring {
    /// The color of a note on `key`.
    pub fn of(&self, key: u8) -> Rgb {
        match self.scheme {
            Scheme::PitchClass => pitch_class(key),
            Scheme::Part => {
                let color = self.part.map_or(NO_PART_COLOR, part_color);
                if crate::keyboard::is_black(key) {
                    black_key_variant(color)
                } else {
                    color
                }
            }
        }
    }
}

/// A part's color on its black-key notes: the same color turned a little round the color wheel
/// and a little darker, so it still reads as the part's while its black-key notes stand apart.
fn black_key_variant(color: Rgb) -> Rgb {
    shade(rotate_hue(color, BLACK_KEY_HUE_DEGREES), 0.85)
}

/// How far a black-key note's color is turned from its part's, in degrees.
const BLACK_KEY_HUE_DEGREES: f32 = 22.0;

/// `color` turned `degrees` round the color wheel, keeping its brightness (the matrix of CSS's
/// `hue-rotate`).
pub fn rotate_hue((r, g, b): Rgb, degrees: f32) -> Rgb {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (r, g, b) = (f32::from(r), f32::from(g), f32::from(b));
    let channel = |kr: f32, kg: f32, kb: f32| (kr * r + kg * g + kb * b).clamp(0.0, 255.0) as u8;
    (
        channel(
            0.213 + cos * 0.787 - sin * 0.213,
            0.715 - cos * 0.715 - sin * 0.715,
            0.072 - cos * 0.072 + sin * 0.928,
        ),
        channel(
            0.213 - cos * 0.213 + sin * 0.143,
            0.715 + cos * 0.285 + sin * 0.140,
            0.072 - cos * 0.072 - sin * 0.283,
        ),
        channel(
            0.213 - cos * 0.213 - sin * 0.787,
            0.715 - cos * 0.715 + sin * 0.715,
            0.072 + cos * 0.928 + sin * 0.072,
        ),
    )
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
    fn a_part_has_one_color() {
        assert_eq!(Scheme::from_name("part"), Some(Scheme::Part));
        assert_eq!(Scheme::from_name("octave"), None);
        let coloring = |part| Coloring {
            scheme: Scheme::Part,
            part,
        };
        assert_eq!(
            coloring(Some(1)).of(60),
            coloring(Some(1)).of(72),
            "one color for a part's white keys"
        );
        assert_eq!(coloring(Some(1)).of(61), coloring(Some(1)).of(73));
        assert_ne!(coloring(Some(1)).of(60), coloring(Some(2)).of(60));
        assert_eq!(coloring(None).of(60), NO_PART_COLOR);
    }

    #[test]
    fn a_parts_black_key_notes_are_a_near_shade_of_its_color() {
        let coloring = Coloring {
            scheme: Scheme::Part,
            part: Some(0),
        };
        let (white, black) = (coloring.of(60), coloring.of(61));
        assert_ne!(white, black, "black keys set apart");
        let distance = |a: u8, b: u8| u8::abs_diff(a, b);
        assert!(
            distance(white.0, black.0) < 80
                && distance(white.1, black.1) < 80
                && distance(white.2, black.2) < 80,
            "still the part's color: {white:?} against {black:?}"
        );
        let gray = rotate_hue((128, 128, 128), 22.0);
        assert!(
            [gray.0, gray.1, gray.2]
                .iter()
                .all(|c| c.abs_diff(128) <= 1),
            "a gray has no hue to turn: {gray:?}"
        );
    }

    #[test]
    fn sixteen_parts_have_sixteen_colors() {
        let colors: Vec<Rgb> = (0..16).map(part_color).collect();
        for (i, a) in colors.iter().enumerate() {
            assert_ne!(*a, NO_PART_COLOR);
            for b in &colors[i + 1..] {
                assert_ne!(a, b, "two parts share a color");
            }
        }
        assert_eq!(part_color(16), part_color(0), "past sixteen, they repeat");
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
