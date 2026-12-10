//! Note colors, in one of the [`Scheme`]s: by pitch class (each has its own, the same in every
//! octave), by part, where a part's color is its kind of instrument's, or by octave (a hue per
//! octave, lighter from C to B).

pub use pm_ui::color::*;

use crate::screen::PartKind;

/// The color of each white note, C D E F G A B. C green, D red, E yellow and F blue are the
/// colors MidiLearn gave them, drawn at this palette's own lightness and chroma; G follows it, A
/// takes a magenta rather than its pink so that A# is not a second dark red beside D#, and B takes
/// the teal that keeps it clear of A, which MidiLearn's brown would not.
const WHITE_NOTES: [Rgb; 7] = [
    (60, 195, 80),  // C green
    (225, 95, 90),  // D red
    (240, 220, 50), // E yellow
    (55, 125, 245), // F blue
    (245, 145, 40), // G orange
    (225, 85, 215), // A magenta
    (45, 185, 170), // B teal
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

/// The hue (OKLCH, degrees) of the octave starting at middle C, C4; each octave up turns the hue
/// [`OCTAVE_HUE_STEP`] further, so neighboring octaves are far apart round the wheel.
const OCTAVE_HUE_C4: f32 = 145.0;

/// How far each octave turns the hue: 135° walks eight hues 45° apart, each next to ones it is
/// 135° from, before an octave repeats one.
const OCTAVE_HUE_STEP: f32 = 135.0;

/// The perceived lightness (OKLab L) of each octave's C, its darkest note, and of its B, its
/// lightest; the notes between climb in even steps. The darkest still stands clear of the stage.
const OCTAVE_LIGHTNESS: (f32, f32) = (0.54, 0.84);

/// How colorful an octave's notes are drawn (OKLCH chroma), where the gamut allows.
const OCTAVE_CHROMA: f32 = 0.15;

/// The color of `key` by its octave: each octave its own hue, and inside it the notes climbing
/// in lightness from C, darkest, to B, lightest. C4 is middle C.
pub fn octave(key: u8) -> Rgb {
    let octave = f32::from(key / 12) - 5.0; // 0 for C4
    let hue = (OCTAVE_HUE_C4 + OCTAVE_HUE_STEP * octave).rem_euclid(360.0);
    let (dark, light) = OCTAVE_LIGHTNESS;
    let lightness = dark + (light - dark) * f32::from(key % 12) / 11.0;
    oklch_to_rgb(lightness, OCTAVE_CHROMA, hue)
}

/// The lightness (OKLab L) of [`octave_ink`]'s two shades of an octave's hue: the dark one for
/// text on a light fill, the light one for text on a dark fill.
const OCTAVE_INK_LIGHTNESS: (f32, f32) = (0.44, 0.88);

/// The color to write `key`'s octave in on a fill `on`: the octave's hue (as [`octave`] paints
/// it), dark or light, whichever stands further from `on`, so it reads on a key lit in any color.
pub fn octave_ink(key: u8, on: Rgb) -> Rgb {
    let octave = f32::from(key / 12) - 5.0;
    let hue = (OCTAVE_HUE_C4 + OCTAVE_HUE_STEP * octave).rem_euclid(360.0);
    let (dark, light) = OCTAVE_INK_LIGHTNESS;
    let [dark, light] = [dark, light].map(|l| oklch_to_rgb(l, OCTAVE_CHROMA, hue));
    if contrast(dark, on) >= contrast(light, on) {
        dark
    } else {
        light
    }
}

/// OKLCH to sRGB, lowering the chroma until the color fits in sRGB, so its lightness and hue
/// stay what was asked.
fn oklch_to_rgb(lightness: f32, chroma: f32, hue: f32) -> Rgb {
    let (sin, cos) = hue.to_radians().sin_cos();
    let mut chroma = chroma;
    loop {
        let (a, b) = (chroma * cos, chroma * sin);
        let l_ = lightness + 0.396_337_78 * a + 0.215_803_76 * b;
        let m_ = lightness - 0.105_561_346 * a - 0.063_854_17 * b;
        let s_ = lightness - 0.089_484_18 * a - 1.291_485_5 * b;
        let (l, m, s) = (l_.powi(3), m_.powi(3), s_.powi(3));
        let rgb = [
            4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
            -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
            -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
        ];
        if chroma <= 0.0 || rgb.iter().all(|c| (-0.000_1..=1.000_1).contains(c)) {
            let [r, g, b] = rgb.map(|c| {
                let c = c.clamp(0.0, 1.0);
                let srgb = if c <= 0.003_130_8 {
                    12.92 * c
                } else {
                    1.055 * c.powf(1.0 / 2.4) - 0.055
                };
                (srgb * 255.0).round() as u8
            });
            return (r, g, b);
        }
        chroma = (chroma - 0.005).max(0.0);
    }
}

/// How notes are colored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Scheme {
    /// Each pitch class its own color, the same in every octave.
    #[default]
    PitchClass,
    /// A color per part.
    Part,
    /// A hue per octave, its notes lighter from C to B.
    Octave,
}

impl Scheme {
    /// Every scheme, in the order the control strip shows them and F1, F2 and F4 choose them.
    pub const ALL: [Self; 3] = [Self::PitchClass, Self::Part, Self::Octave];

    /// Its button's label in the control strip, in `words`' language.
    pub fn label(self, words: &sm_locale::Catalog) -> String {
        words
            .msg(match self {
                Self::PitchClass => "scheme-pitch-label",
                Self::Part => "scheme-part-label",
                Self::Octave => "scheme-octave-label",
            })
            .into_owned()
    }

    /// Its name, as the screen shows it, in `words`' language.
    pub fn name(self, words: &sm_locale::Catalog) -> String {
        words
            .msg(match self {
                Self::PitchClass => "scheme-pitch-name",
                Self::Part => "scheme-part-name",
                Self::Octave => "scheme-octave-name",
            })
            .into_owned()
    }

    /// The scheme a command line names: `pitch`, `part` or `octave`.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "pitch" => Some(Self::PitchClass),
            "part" => Some(Self::Part),
            "octave" => Some(Self::Octave),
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

/// The shades each kind of instrument takes in [`Scheme::Part`]: a part is colored by what it
/// plays, so the same instrument is the same color in every song, and a kind's second and later
/// parts take the next shade of that one color.
///
/// Which kind gets which color is settled by what the color is worth to it, not by spreading the
/// hues evenly: a kind a person picks out first deserves a color they can name. The bass leads,
/// as it is in nearly every song, carries the beat and is usually the first part chosen, so it
/// takes red; the drums come last and take a dull khaki, because a drum part's notes fall
/// in the drum tracks' own colors and this color only ever reaches its name and its chip.
///
/// The bass takes the lighter of its reds first and leaves the pure one to a second bass: the
/// pure red glares over a wall of notes and leaves too little behind a note's name for it to
/// read, and a bass draws more notes, for longer, than any other part.
///
/// Inside a family the exact hue, and how many shades it has, come from a census of 1,196 songs
/// (2026-12-04): a pair of kinds is held apart in proportion to how often one song holds both,
/// and a kind has as many shades as the number of parts of it a song usually has. A family's
/// shades are its one hue at several lightnesses, each as colorful as the gamut allows there, the
/// pale step before the deep ones, so a second part never reads as a part that is off. A shade
/// may turn a few degrees off the hue where that is what buys the separation. Past a kind's
/// shades they repeat.
pub(crate) const FAMILY_SHADES: [(PartKind, &[Rgb]); 11] = [
    // In 97% of songs, the beat, and usually the first part chosen: red. The lighter red leads
    // and the pure one waits for a second bass, as the wall of notes a bass draws is read for
    // minutes at a time and each note carries its name.
    (
        PartKind::Bass,
        &[(254, 111, 106), (253, 1, 24), (182, 41, 0)],
    ),
    // Guitar runs deepest: only a third of the songs with a guitar have just one. Green affords
    // four steps that all still read as green, which yellow and orange do not.
    (
        PartKind::Guitar,
        &[(0, 255, 87), (0, 200, 104), (39, 160, 1), (5, 131, 67)],
    ),
    (
        PartKind::Keys,
        &[(5, 128, 251), (140, 153, 254), (1, 90, 219)],
    ),
    (
        PartKind::Strings,
        &[(254, 220, 0), (182, 177, 0), (184, 141, 0)],
    ),
    (
        PartKind::Synth,
        &[(4, 192, 206), (16, 145, 159), (7, 109, 112)],
    ),
    (PartKind::Winds, &[(184, 0, 253), (176, 115, 254)]),
    (PartKind::Voice, &[(254, 0, 169), (254, 126, 177)]),
    (PartKind::Brass, &[(255, 143, 0), (187, 119, 0)]),
    // The last three give up a color a person can name, as they are the ones that least need one.
    // Nine vivid families do not fit between green and blue, and the mallets are the third-rarest
    // kind, so tuned metal takes a quiet mauve rather than crowd the guitar and the synth.
    (PartKind::Mallets, &[(166, 143, 166), (119, 97, 119)]),
    (PartKind::Effects, &[(184, 119, 76), (135, 81, 49)]),
    // Last of all: a drum part's notes fall in the drum tracks' own colors, so this color only
    // ever reaches its name and its chip.
    (PartKind::Drums, &[(157, 151, 115), (110, 105, 75)]),
];

/// The shades of `kind`, in order; a kind with none (the Lyrics line, which is no part) takes the
/// color of a note in no part.
fn family_shades(kind: PartKind) -> &'static [Rgb] {
    FAMILY_SHADES
        .iter()
        .find(|(family, _)| *family == kind)
        .map_or(&[NO_PART_COLOR], |&(_, shades)| shades)
}

/// Each part's color in [`Scheme::Part`], by part number, from each part's kind of instrument.
///
/// A kind's first part takes its first shade, its second the next, and so on through
/// [`FAMILY_SHADES`], round again past the last: a song with three pianos tells them apart while
/// all three stay plainly pianos.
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
            let shades = family_shades(kind);
            shades[step % shades.len()]
        })
        .collect()
}

/// Quick-pick preset colors shown below the HSV field in the part color picker: nine vivid,
/// well-spaced hues drawn from [`FAMILY_SHADES`] for one-click selection.
pub const PART_PALETTE: [Rgb; 9] = [
    (254, 111, 106), // coral (Bass)
    (253, 1, 24),    // red (Bass 2)
    (255, 143, 0),   // orange (Brass)
    (254, 220, 0),   // yellow (Strings)
    (0, 255, 87),    // green (Guitar)
    (4, 192, 206),   // cyan (Synth)
    (5, 128, 251),   // blue (Keys)
    (184, 0, 253),   // purple (Winds)
    (254, 0, 169),   // magenta (Voice)
];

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
            Scheme::Octave => octave(key),
        })
    }

    /// `color` softened when [`Coloring::soft`] is on: for a note whose color is not the
    /// scheme's, as a drum hit's is its track's.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_color_behind_text_is_dimmed_until_the_text_reads() {
        let stage = (16, 18, 24);
        let ink = (232, 234, 240);
        for (_, shades) in FAMILY_SHADES {
            for color in shades.iter().copied() {
                let behind = behind_text(color, stage, ink);
                assert!(
                    contrast(behind, ink) >= BEHIND_TEXT_CONTRAST,
                    "{color:?} behind text reads as {behind:?}"
                );
            }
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
        assert_eq!(Scheme::from_name("octave"), Some(Scheme::Octave));
        assert_eq!(Scheme::from_name("hand"), None);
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
        let kinds: Vec<PartKind> = FAMILY_SHADES.iter().map(|&(kind, _)| kind).collect();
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
    fn a_kinds_parts_take_its_shades_in_turn() {
        for (kind, shades) in FAMILY_SHADES {
            let colors = part_colors(vec![kind; shades.len() + 1]);
            assert_eq!(&colors[..shades.len()], shades, "{kind:?} in order");
            assert_eq!(
                colors[shades.len()],
                shades[0],
                "{kind:?} repeats past its shades"
            );
            // Every shade has to be seen against the stage behind the notes. How far each is
            // from white is a question of perceived difference, which the decision records from
            // the offline measurement; contrast is the wrong measure for a vivid light color.
            for color in shades {
                assert!(
                    contrast(*color, crate::ui::theme::STAGE) >= 2.5,
                    "{color:?} sinks into the stage"
                );
            }
        }
    }

    #[test]
    fn the_bass_leads_with_a_red_its_note_names_read_on() {
        // A bass draws more notes, for longer, than any other part, and each carries its name.
        // The pure red it used to lead with leaves too little behind that name.
        let shades = family_shades(PartKind::Bass);
        let lead = shades[0];
        assert!(
            contrast(text_on(lead), lead) >= BEHIND_TEXT_CONTRAST,
            "a note name reads on the bass's lead shade {lead:?}"
        );
        assert!(
            shades.contains(&(253, 1, 24)) && lead != (253, 1, 24),
            "the pure red waits for a second bass"
        );
    }

    #[test]
    fn a_kinds_shades_do_not_follow_the_parts_order() {
        // The second piano takes the next shade, whatever lies between it and the first.
        let colors = part_colors([PartKind::Keys, PartKind::Bass, PartKind::Keys]);
        assert_eq!(colors[0], family_shades(PartKind::Keys)[0]);
        assert_eq!(colors[1], family_shades(PartKind::Bass)[0]);
        assert_eq!(colors[2], family_shades(PartKind::Keys)[1]);
    }

    #[test]
    fn a_kind_has_as_many_shades_as_its_parts_need() {
        // From the census of 1,196 songs: how many parts of a kind a song usually has.
        for (kind, least) in [
            (PartKind::Guitar, 4),
            (PartKind::Keys, 3),
            (PartKind::Strings, 3),
            (PartKind::Synth, 3),
        ] {
            assert!(
                family_shades(kind).len() >= least,
                "{kind:?} wants {least} shades"
            );
        }
        for (kind, shades) in FAMILY_SHADES {
            assert!(shades.len() >= 2, "{kind:?} has a single shade");
        }
    }

    #[test]
    fn softer_colors_darken_every_scheme_and_leave_the_colors_apart() {
        let colors = part_colors([PartKind::Keys, PartKind::Bass]);
        let coloring = |scheme, part: usize, soft| Coloring {
            scheme,
            part_color: Some(colors[part]),
            soft,
        };
        for (scheme, key) in [
            (Scheme::PitchClass, 60),
            (Scheme::Part, 60),
            (Scheme::Octave, 60),
        ] {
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
        assert_eq!(pitch_class(60), (60, 195, 80));
        assert_eq!(pitch_class(65), (55, 125, 245));
        let (r, g, b) = pitch_class(61);
        assert!(r < 60 && g < 195 && b < 80);
    }

    #[test]
    fn an_octave_number_reads_on_any_key_in_its_octave_hue() {
        for c in (0..128u8).step_by(12) {
            let unlit = octave_ink(c, (235, 235, 230));
            let apart = (rgb_to_hsv(unlit).0 - rgb_to_hsv(octave(c)).0).abs();
            assert!(apart.min(360.0 - apart) < 20.0, "{c}: hues {apart}° apart");
            for on in [
                (235, 235, 230),
                octave(c),
                octave(c + 11),
                pitch_class(c),
                (20, 20, 24),
            ] {
                let ink = octave_ink(c, on);
                assert!(contrast(ink, on) >= 2.5, "{c}: {ink:?} on {on:?}");
            }
        }
    }

    #[test]
    fn an_octave_has_one_hue_and_climbs_from_a_dark_c_to_a_light_b() {
        // Every note of a piano, A0 to C8, stands clear of the stage, the darkest Cs too.
        for key in 21..=108 {
            let color = octave(key);
            assert!(
                contrast(color, crate::ui::theme::STAGE) >= 3.0,
                "key {key} ({color:?}) sinks into the stage"
            );
        }
        for c in (24..=96).step_by(12) {
            // Each note of the octave lighter than the one below it.
            for key in c..c + 11 {
                assert!(
                    luminance(octave(key + 1)) > luminance(octave(key)),
                    "key {} is no lighter than {key}",
                    key + 1
                );
            }
            // Neighboring octaves' hues far apart, so B and the C above it are not one color.
            let hue = |key| rgb_to_hsv(octave(key)).0;
            let apart = (hue(c) - hue(c + 12)).abs();
            assert!(
                apart.min(360.0 - apart) >= 60.0,
                "octaves from {c} and {} are {apart}° apart",
                c + 12
            );
        }
        assert_ne!(octave(60), octave(72), "C4 and C5 differ");
    }

    #[test]
    fn part_palette_colors_are_unique_and_readable_on_the_stage() {
        for (i, &color) in PART_PALETTE.iter().enumerate() {
            assert!(
                contrast(color, crate::ui::theme::STAGE) >= 2.5,
                "palette color {i} ({color:?}) sinks into the stage"
            );
            for &other in &PART_PALETTE[i + 1..] {
                assert_ne!(color, other, "duplicate color {color:?} in PART_PALETTE");
            }
        }
    }

    #[test]
    fn hsv_and_rgb_round_trip() {
        let samples = [
            (0, 0, 0),
            (255, 255, 255),
            (128, 128, 128),
            (255, 0, 0),
            (0, 255, 0),
            (0, 0, 255),
            (255, 255, 0),
            (0, 255, 255),
            (255, 0, 255),
        ];
        for rgb in samples.into_iter().chain(PART_PALETTE) {
            let (h, s, v) = rgb_to_hsv(rgb);
            let back = hsv_to_rgb(h, s, v);
            assert_eq!(back, rgb, "round trip for {rgb:?} via ({h}, {s}, {v})");
        }
    }
}
