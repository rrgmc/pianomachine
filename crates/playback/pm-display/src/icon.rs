//! The application icons of the programs that have no drawing of their own, and the app window's.
//!
//! **Temporary drawings**, until the programs have designed icons: what matters now is that
//! Explorer, the taskbar and the window show *something* of each program's own rather than the
//! system's default. As KaraokeMachine's `km-display` does, this crate holds the drawing and
//! `examples/icons.rs` renders it into the committed `icon/` folder at the repository root, where
//! each program's `build.rs` finds its `.ico`. The Package Builder draws its own (`src/icon.rs`).
//!
//! Every shape is a rounded rectangle in a unit square, sampled 4×4 times a pixel, so the small
//! sizes come out smoothed rather than jagged; the same method as the two tools' drawings.

use sdl3::pixels::PixelFormat;
use sdl3::surface::Surface;
use sdl3::video::Window;

/// The sizes an `.ico` carries: an exact frame for each size Windows draws at.
pub const ICO_SIZES: &[u32] = &[16, 24, 32, 48, 64, 128, 256];

/// Which program's icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Program {
    /// The app, `pianomachine`: a note falling onto a lit key.
    App,
    /// `pm-pack`, the command line over specs: a parcel.
    Pack,
    /// `pm-library`, the song library: packages standing on a shelf.
    Library,
}

impl Program {
    /// Every program drawn here.
    pub const ALL: [Program; 3] = [Program::App, Program::Pack, Program::Library];

    /// The executable's name, which names its icon files too.
    pub fn name(self) -> &'static str {
        match self {
            Program::App => "pianomachine",
            Program::Pack => "pm-pack",
            Program::Library => "pm-library",
        }
    }

    fn shapes(self) -> &'static [Shape] {
        match self {
            Program::App => APP,
            Program::Pack => PACK,
            Program::Library => LIBRARY,
        }
    }
}

/// A rounded rectangle in the unit square, and its color.
struct Shape {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    radius: f32,
    rgb: [u8; 3],
}

const fn shape(x0: f32, y0: f32, x1: f32, y1: f32, radius: f32, rgb: [u8; 3]) -> Shape {
    Shape {
        x0,
        y0,
        x1,
        y1,
        radius,
        rgb,
    }
}

const PLATE: Shape = shape(0.02, 0.02, 0.98, 0.98, 0.2, [0x1d, 0x22, 0x38]);
const WHITE: [u8; 3] = [0xf4, 0xf4, 0xf0];
const AMBER: [u8; 3] = [0xff, 0xb0, 0x3c];
const EBONY: [u8; 3] = [0x14, 0x17, 0x22];

/// The app icon's colors, for a picture drawn beside it (the television's banner,
/// `examples/banner.rs`): its plate, its white keys and its amber note.
pub const APP_COLORS: AppColors = AppColors {
    plate: PLATE.rgb,
    white: WHITE,
    amber: AMBER,
};

/// [`APP_COLORS`]: three RGB colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppColors {
    /// The plate the keys lie on, a dark blue.
    pub plate: [u8; 3],
    /// The white keys.
    pub white: [u8; 3],
    /// The falling note and the key it lights.
    pub amber: [u8; 3],
}

/// Six white keys across the plate.
const KEY_LEFT: f32 = 0.1;
const KEY_WIDTH: f32 = 0.122;
const KEY_GAP: f32 = 0.0136;
const KEYS_TOP: f32 = 0.58;
const KEYS_BOTTOM: f32 = 0.88;

const fn key_x(i: usize) -> f32 {
    KEY_LEFT + i as f32 * (KEY_WIDTH + KEY_GAP)
}

const fn key(i: usize, rgb: [u8; 3]) -> Shape {
    shape(
        key_x(i),
        KEYS_TOP,
        key_x(i) + KEY_WIDTH,
        KEYS_BOTTOM,
        0.02,
        rgb,
    )
}

/// A black key between white keys `i` and `i + 1`.
const fn black(i: usize) -> Shape {
    let edge = key_x(i + 1) - KEY_GAP / 2.0;
    shape(
        edge - 0.04,
        KEYS_TOP - 0.01,
        edge + 0.04,
        0.76,
        0.012,
        EBONY,
    )
}

/// The app: an amber note falling onto the key it lights. Back to front.
const APP: &[Shape] = &[
    PLATE,
    shape(
        key_x(2) + 0.016,
        0.12,
        key_x(2) + KEY_WIDTH - 0.016,
        0.52,
        0.035,
        AMBER,
    ),
    key(0, WHITE),
    key(1, WHITE),
    key(2, AMBER),
    key(3, WHITE),
    key(4, WHITE),
    key(5, WHITE),
    black(0),
    black(1),
    black(3),
    black(4),
];

/// `pm-pack`: a parcel, taped, with a label. Back to front.
const PACK: &[Shape] = &[
    shape(0.02, 0.02, 0.98, 0.98, 0.2, [0x24, 0x2a, 0x3a]),
    shape(0.16, 0.36, 0.84, 0.86, 0.04, [0xc2, 0x84, 0x46]),
    shape(0.12, 0.22, 0.88, 0.40, 0.04, [0xdb, 0x9e, 0x5e]),
    shape(0.45, 0.22, 0.55, 0.86, 0.0, [0xf2, 0xe3, 0xbc]),
    shape(0.22, 0.54, 0.40, 0.74, 0.02, WHITE),
    shape(0.26, 0.60, 0.36, 0.63, 0.0, [0x2e, 0xd3, 0xb7]),
    shape(0.26, 0.66, 0.33, 0.69, 0.0, [0xa7, 0x8b, 0xfa]),
];

/// `pm-library`: four packages standing on a shelf, the app's plate and amber. Back to front.
const LIBRARY: &[Shape] = &[
    PLATE,
    shape(0.14, 0.24, 0.32, 0.78, 0.03, AMBER),
    shape(0.34, 0.16, 0.50, 0.78, 0.03, [0x2e, 0xd3, 0xb7]),
    shape(0.52, 0.30, 0.68, 0.78, 0.03, [0xa7, 0x8b, 0xfa]),
    shape(0.70, 0.20, 0.86, 0.78, 0.03, WHITE),
    // A label across each spine.
    shape(0.17, 0.34, 0.29, 0.40, 0.0, EBONY),
    shape(0.37, 0.26, 0.47, 0.32, 0.0, EBONY),
    shape(0.55, 0.40, 0.65, 0.46, 0.0, EBONY),
    shape(0.73, 0.30, 0.83, 0.36, 0.0, EBONY),
    // The shelf.
    shape(0.08, 0.78, 0.92, 0.86, 0.02, WHITE),
];

impl Shape {
    fn contains(&self, x: f32, y: f32) -> bool {
        if x < self.x0 || x > self.x1 || y < self.y0 || y > self.y1 {
            return false;
        }
        // Distance into the corner's square, if the point is in one.
        let dx = (self.x0 + self.radius - x).max(x - (self.x1 - self.radius));
        let dy = (self.y0 + self.radius - y).max(y - (self.y1 - self.radius));
        dx <= 0.0 || dy <= 0.0 || dx * dx + dy * dy <= self.radius * self.radius
    }
}

/// How many samples a pixel takes on each axis.
const SAMPLES: u32 = 4;

/// `program`'s icon at `size` × `size` pixels, as straight (not premultiplied) RGBA, row by row
/// from the top.
pub fn rgba(program: Program, size: u32) -> Vec<u8> {
    let shapes = program.shapes();
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    let step = 1.0 / (size * SAMPLES) as f32;
    for py in 0..size {
        for px in 0..size {
            // Premultiplied sums over the samples.
            let mut sum = [0.0f32; 4];
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let x = ((px * SAMPLES + sx) as f32 + 0.5) * step;
                    let y = ((py * SAMPLES + sy) as f32 + 0.5) * step;
                    if let Some(top) = shapes.iter().rev().find(|s| s.contains(x, y)) {
                        for (total, &c) in sum.iter_mut().zip(&top.rgb) {
                            *total += f32::from(c);
                        }
                        sum[3] += 255.0;
                    }
                }
            }
            let n = (SAMPLES * SAMPLES) as f32;
            let alpha = sum[3] / n;
            for &total in &sum[..3] {
                let c = if alpha > 0.0 {
                    total / n * 255.0 / alpha
                } else {
                    0.0
                };
                out.push(c.round().clamp(0.0, 255.0) as u8);
            }
            out.push(alpha.round() as u8);
        }
    }
    out
}

/// [`rgba`] over the plate's color, edge to edge, with no transparent pixel: for a system that
/// rounds the corners itself, as iOS does. The App Store refuses an icon with transparency.
pub fn square_rgba(program: Program, size: u32) -> Vec<u8> {
    let mut out = rgba(program, size);
    for pixel in out.as_chunks_mut::<4>().0 {
        let alpha = f32::from(pixel[3]) / 255.0;
        for (c, &plate) in pixel.iter_mut().zip(&PLATE.rgb) {
            *c = (f32::from(*c) * alpha + f32::from(plate) * (1.0 - alpha)).round() as u8;
        }
        pixel[3] = 255;
    }
    out
}

/// The size the window's icon is drawn at; the window system scales it for the title bar and the
/// taskbar.
const WINDOW_ICON_SIZE: u32 = 64;

/// Gives the app's window its icon: [`set_program_window_icon`] with [`Program::App`].
pub fn set_window_icon(window: &mut Window) {
    set_program_window_icon(window, Program::App);
}

/// Gives a window `program`'s icon.
///
/// Reported rather than fatal, as KaraokeMachine's `set_window_icon` is: an app with the default
/// icon is a blemish, and an app that refuses to open a window over one is a bug.
pub fn set_program_window_icon(window: &mut Window, program: Program) {
    let size = WINDOW_ICON_SIZE;
    let mut pixels = rgba(program, size);
    // `RGBA32` is the format whose *memory* order is R, G, B, A whatever the machine's endianness,
    // which is what `rgba` produces.
    let format = match PixelFormat::try_from(sdl3::sys::pixels::SDL_PIXELFORMAT_RGBA32) {
        Ok(format) => format,
        Err(error) => {
            tracing::warn!(%error, "no RGBA pixel format; leaving the default window icon");
            return;
        }
    };
    match Surface::from_data(&mut pixels, size, size, size * 4, format) {
        // SDL copies the pixels into the window, so nothing has to outlive this call.
        Ok(surface) => {
            if !window.set_icon(&surface) {
                tracing::warn!("the window system would not take an icon");
            }
        }
        Err(error) => tracing::warn!(%error, "could not wrap the window icon for SDL"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(image: &[u8], size: u32, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * size + x) * 4) as usize;
        [image[i], image[i + 1], image[i + 2], image[i + 3]]
    }

    #[test]
    fn the_app_icon_has_a_transparent_corner_a_lit_key_and_its_note() {
        let size = 64;
        let image = rgba(Program::App, size);
        assert_eq!(image.len(), (size * size * 4) as usize);
        assert_eq!(
            at(&image, size, 0, 0)[3],
            0,
            "the rounded corner is transparent"
        );
        // Low on the lit key, below the black keys.
        let lit_x = ((key_x(2) + KEY_WIDTH / 2.0) * size as f32) as u32;
        assert_eq!(at(&image, size, lit_x, 53), [0xff, 0xb0, 0x3c, 255]);
        // The note above it.
        assert_eq!(at(&image, size, lit_x, 20), [0xff, 0xb0, 0x3c, 255]);
        // A white key.
        let white_x = ((key_x(0) + KEY_WIDTH / 2.0) * size as f32) as u32;
        assert_eq!(at(&image, size, white_x, 53), [0xf4, 0xf4, 0xf0, 255]);
    }

    #[test]
    fn the_square_icon_is_the_same_picture_with_no_transparent_pixel() {
        let (round, square) = (rgba(Program::App, 64), square_rgba(Program::App, 64));
        assert!(square.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        let [r, g, b] = PLATE.rgb;
        assert_eq!(
            at(&square, 64, 0, 0),
            [r, g, b, 255],
            "the corner is the plate"
        );
        assert_eq!(at(&square, 64, 32, 45), at(&round, 64, 32, 45));
    }

    #[test]
    fn every_program_has_a_different_icon() {
        for (i, a) in Program::ALL.iter().enumerate() {
            assert_eq!(rgba(*a, 16).len(), 16 * 16 * 4);
            for b in &Program::ALL[i + 1..] {
                assert_ne!(rgba(*a, 32), rgba(*b, 32), "{a:?} and {b:?}");
                assert_ne!(a.name(), b.name());
            }
        }
    }
}
