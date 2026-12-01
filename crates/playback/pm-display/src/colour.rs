//! Note colours: each pitch class has its own, the same in every octave.

/// An RGB colour.
pub type Rgb = (u8, u8, u8);

/// The colour of each white note, C D E F G A B.
const WHITE_NOTES: [Rgb; 7] = [
    (70, 200, 100),  // C green
    (235, 205, 60),  // D yellow
    (245, 140, 50),  // E orange
    (70, 130, 240),  // F blue
    (160, 100, 225), // G purple
    (230, 75, 90),   // A red
    (60, 200, 210),  // B cyan
];

/// The colour of `key`'s pitch class. A sharp is a darker shade of the note below it.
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
    let colour = WHITE_NOTES[white];
    if sharp { shade(colour, 0.65) } else { colour }
}

/// `colour` scaled toward black by `factor` (1.0 keeps it).
pub fn shade((r, g, b): Rgb, factor: f32) -> Rgb {
    let scale = |c: u8| (f32::from(c) * factor).clamp(0.0, 255.0) as u8;
    (scale(r), scale(g), scale(b))
}

/// The colour to write on `fill` so the text reads: a dark shade of it on a light fill, a light
/// grey on a dark one.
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
    fn same_colour_in_every_octave_and_sharps_darker() {
        assert_eq!(pitch_class(60), pitch_class(72));
        assert_eq!(pitch_class(60), (70, 200, 100));
        assert_eq!(pitch_class(65), (70, 130, 240));
        let (r, g, b) = pitch_class(61);
        assert!(r < 70 && g < 200 && b < 100);
    }
}
