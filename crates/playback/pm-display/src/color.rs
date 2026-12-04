//! Note colors, in one of the [`Scheme`]s: by pitch class (each has its own, the same in every
//! octave) or by part, where a part's color is its kind of instrument's.

use crate::screen::PartKind;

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

/// The colors a song's cover takes in the song browser, ranked: each the farthest, in perceived
/// difference (CIEDE2000), from every color before it and from their darker shades, and each far
/// enough from white to stand out against the screen's own light ink. A title picks one of them.
pub(crate) const COVER_COLORS: [Rgb; 16] = [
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

/// The color each kind of instrument takes in [`Scheme::Part`]: a part is colored by what it
/// plays, so a piano is the same yellow and a bass the same green in every song. The hues are
/// spread around the wheel, and the two near pairs (yellow and lime, orange and tan) are put on
/// the kinds a song rarely has.
pub(crate) const FAMILY_COLORS: [(PartKind, Rgb); 11] = [
    (PartKind::Keys, (240, 215, 45)),    // yellow
    (PartKind::Bass, (0, 190, 60)),      // green
    (PartKind::Guitar, (245, 150, 35)),  // orange
    (PartKind::Strings, (250, 70, 85)),  // red
    (PartKind::Brass, (240, 15, 255)),   // magenta
    (PartKind::Winds, (0, 195, 195)),    // teal
    (PartKind::Synth, (0, 150, 255)),    // blue
    (PartKind::Voice, (165, 150, 255)),  // lavender
    (PartKind::Drums, (255, 60, 150)),   // pink
    (PartKind::Mallets, (165, 225, 45)), // lime
    (PartKind::Effects, (165, 125, 80)), // tan
];

/// The color of a part of `kind` in [`Scheme::Part`], before [the ladder](FAMILY_LADDER) tells it
/// from the kind's other parts.
fn family_color(kind: PartKind) -> Rgb {
    FAMILY_COLORS
        .iter()
        .find(|(family, _)| *family == kind)
        .map_or(NO_PART_COLOR, |&(_, color)| color)
}

/// How a kind's parts are told apart: each step past the first moves the kind's color, so the
/// parts stay plainly of one family while no two are the same. Pale and deep alternate, the pale
/// step first, and the farthest steps come first, so two pianos are as far apart as the ladder
/// goes without the second reading as a part that is dimmed or off.
///
/// A step is [`shade`]'s factor where it is below 1, and [`tint`]'s amount where it is above: the
/// tints are small, since a near-white part color washes out over the keys and the note names.
const FAMILY_LADDER: [f32; 5] = [1.0, 1.32, 0.60, 1.16, 0.78];

/// `color` at step `step` of [`FAMILY_LADDER`], from 0.
fn family_step(color: Rgb, step: usize) -> Rgb {
    let factor = FAMILY_LADDER[step % FAMILY_LADDER.len()];
    if factor > 1.0 {
        tint(color, factor - 1.0)
    } else {
        shade(color, factor)
    }
}

/// Each part's color in [`Scheme::Part`], by part number, from each part's kind of instrument.
///
/// A kind's color is fixed, so the same instrument is the same color in every song; a kind's
/// second and later parts take it a step along [`FAMILY_LADDER`], deeper or paler, so a song with
/// three pianos still tells them apart.
pub fn part_colors(kinds: impl IntoIterator<Item = PartKind>) -> Vec<Rgb> {
    let mut seen: Vec<(PartKind, usize)> = Vec::new();
    kinds
        .into_iter()
        .map(|kind| {
            let step = match seen.iter_mut().find(|(family, _)| *family == kind) {
                Some((_, count)) => {
                    *count += 1;
                    *count
                }
                None => {
                    seen.push((kind, 0));
                    0
                }
            };
            family_step(family_color(kind), step)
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

/// `from` moved toward `to` by `t`, from 0 (`from`) to 1 (`to`).
#[must_use]
pub fn mix(from: Rgb, to: Rgb, t: f32) -> Rgb {
    let one = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8;
    (one(from.0, to.0), one(from.1, to.1), one(from.2, to.2))
}

/// The relative luminance of `color`, 0 (black) to 1 (white), as WCAG defines it.
fn luminance((r, g, b): Rgb) -> f32 {
    let channel = |c: u8| {
        let c = f32::from(c) / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

/// The contrast between two colors, from 1 (the same) to 21 (black on white), as WCAG defines it.
#[must_use]
pub fn contrast(a: Rgb, b: Rgb) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    let (high, low) = if x > y { (x, y) } else { (y, x) };
    (high + 0.05) / (low + 0.05)
}

/// How far `ink` has to stand out from what is drawn behind it, for [`behind_text`]: WCAG's
/// contrast bar for text at an ordinary size, which the panel's names are.
const BEHIND_TEXT_CONTRAST: f32 = 4.5;

/// `color` darkened toward `background` until text in `ink` reads over it: the most of `color`
/// that still leaves [`BEHIND_TEXT_CONTRAST`] between the two. A color already dark enough is
/// returned as it is, and `background` itself is the darkest it goes.
#[must_use]
pub fn behind_text(color: Rgb, background: Rgb, ink: Rgb) -> Rgb {
    // Mixing toward a darker background only lowers the luminance, so the first amount that
    // reads is the brightest one that does: step from all of the color to none of it.
    const STEPS: u8 = 20;
    (0..=STEPS)
        .map(|step| mix(color, background, f32::from(step) / f32::from(STEPS)))
        .find(|shade| contrast(*shade, ink) >= BEHIND_TEXT_CONTRAST)
        .unwrap_or(background)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_color_behind_text_is_dimmed_until_the_text_reads() {
        let stage = (16, 18, 24);
        let ink = (232, 234, 240);
        for (_, color) in FAMILY_COLORS {
            let behind = behind_text(color, stage, ink);
            assert!(
                contrast(behind, ink) >= BEHIND_TEXT_CONTRAST,
                "{color:?} behind text reads as {behind:?}"
            );
        }
        // A color dark enough already is kept, and a bright one is dimmed.
        let dark = (30, 30, 40);
        assert_eq!(behind_text(dark, stage, ink), dark);
        let pale = (255, 255, 180);
        assert!(luminance(behind_text(pale, stage, ink)) < luminance(pale));
    }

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
        let colors = part_colors([PartKind::Keys, PartKind::Guitar, PartKind::Bass]);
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
    fn every_kind_of_instrument_has_its_own_color() {
        let kinds: Vec<PartKind> = FAMILY_COLORS.iter().map(|&(kind, _)| kind).collect();
        let colors = part_colors(kinds.clone());
        for (i, a) in colors.iter().enumerate() {
            assert_ne!(*a, NO_PART_COLOR, "{:?} has no color", kinds[i]);
            for (j, b) in colors.iter().enumerate().skip(i + 1) {
                assert_ne!(a, b, "{:?} and {:?} share a color", kinds[i], kinds[j]);
            }
        }
        assert_eq!(
            part_colors([PartKind::Keys]),
            part_colors([PartKind::Keys]),
            "a kind is the same color in every song"
        );
    }

    #[test]
    fn a_kinds_parts_take_steps_of_its_own_color() {
        let colors = part_colors([PartKind::Keys; FAMILY_LADDER.len() + 1]);
        for (i, a) in colors[..FAMILY_LADDER.len()].iter().enumerate() {
            for b in &colors[i + 1..FAMILY_LADDER.len()] {
                assert_ne!(a, b, "two pianos share a color");
            }
        }
        assert_eq!(
            colors[FAMILY_LADDER.len()],
            colors[0],
            "past the ladder, the steps repeat"
        );
        // Every step stays far enough from white to read over the keys and the note names.
        for color in colors {
            assert!(
                contrast(color, (255, 255, 255)) >= 1.2,
                "{color:?} washes out against white"
            );
        }
    }

    #[test]
    fn a_kinds_steps_do_not_follow_the_parts_order() {
        // The second piano is a step along, whatever lies between it and the first.
        let colors = part_colors([PartKind::Keys, PartKind::Bass, PartKind::Keys]);
        assert_eq!(colors[0], family_color(PartKind::Keys));
        assert_eq!(colors[1], family_color(PartKind::Bass));
        assert_eq!(colors[2], family_step(family_color(PartKind::Keys), 1));
    }

    #[test]
    fn softer_colors_darken_every_scheme_and_leave_the_colors_apart() {
        let colors = part_colors([PartKind::Keys, PartKind::Bass]);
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
