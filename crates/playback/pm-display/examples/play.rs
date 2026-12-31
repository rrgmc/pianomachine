//! Draws the two pictures that Google Play's store listing asks for beside the screenshots, into
//! the Android project's `play` folder: `icon-512.png`, 512 × 512 pixels with 32 bits each, and
//! `feature-graphic.png`, 1024 × 500 pixels with no transparency.
//!
//! ```text
//! cargo run -p pm-display --example play -- ports/machine/android/play FONT.ttf
//! ```
//!
//! (`task icon`, which hands it the DejaVu Sans the apps carry, from `tools/port/font.sh`.) The
//! icon is the app's own ([`pm_display::icon`]) with its plate filling the square, since Google Play
//! rounds the corners itself. The feature graphic is the app's name over notes falling onto a
//! keyboard, in the icon's colors. Nothing is drawn by hand and there is no third-party art but the
//! font. The output is the same on every run with the same font.

use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use pm_display::icon::{self, APP_COLORS, Program};
use pm_display::png;
use sdl3::pixels::{Color, PixelFormat};

/// The store icon's side.
const ICON: u32 = 512;

/// The feature graphic's size.
const WIDTH: u32 = 1024;
const HEIGHT: u32 = 500;

/// The keyboard: its white keys across the whole width, and where they start.
const KEYS: u32 = 16;
const KEY_W: f32 = WIDTH as f32 / KEYS as f32;
const KEYS_TOP: f32 = 372.0;
const BLACK_BOTTOM: f32 = 448.0;
/// The black keys' color, the icon's.
const EBONY: [u8; 3] = [0x14, 0x17, 0x22];

/// The notes falling: the white key each falls onto, its top and its bottom. A note that reaches
/// the keys lights its key. They stand at the sides, clear of the name.
const NOTES: [(u32, f32, f32); 8] = [
    (0, 60.0, 190.0),
    (1, 230.0, KEYS_TOP),
    (2, 110.0, 200.0),
    (3, 300.0, 350.0),
    (12, 290.0, KEYS_TOP),
    (13, 40.0, 140.0),
    (14, 180.0, 340.0),
    (15, 90.0, 150.0),
];

/// The name's height in pixels, its two halves, and its middle.
const NAME_PX: f32 = 84.0;
const HALVES: [&str; 2] = ["Piano", "Machine"];
const NAME_MIDDLE: u32 = 190;

/// A picture of opaque pixels, as RGBA.
struct Picture {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl Picture {
    fn new(width: u32, height: u32, [r, g, b]: [u8; 3]) -> Self {
        let rgba = [r, g, b, 0xff].repeat((width * height) as usize);
        Self {
            width,
            height,
            rgba,
        }
    }

    /// Mixes `rgb` into the pixel at `(x, y)`, `alpha` of 255.
    fn mix(&mut self, x: u32, y: u32, rgb: [u8; 3], alpha: u32) {
        if x >= self.width || y >= self.height {
            return;
        }
        let at = ((y * self.width + x) * 4) as usize;
        for (pixel, new) in self.rgba[at..at + 3].iter_mut().zip(rgb) {
            *pixel = ((u32::from(new) * alpha + u32::from(*pixel) * (255 - alpha)) / 255) as u8;
        }
    }

    /// Lays straight-RGBA `top`, `w` pixels wide, over the picture at `(x, y)`.
    fn over(&mut self, top: &[u8], w: u32, (x, y): (u32, u32)) {
        for (n, p) in top.as_chunks::<4>().0.iter().enumerate() {
            let n = n as u32;
            self.mix(x + n % w, y + n / w, [p[0], p[1], p[2]], u32::from(p[3]));
        }
    }

    /// Fills the rectangle from `(x0, y0)` to `(x1, y1)`, its corners rounded, its edges smoothed.
    fn rect(&mut self, (x0, y0, x1, y1): (f32, f32, f32, f32), radius: f32, rgb: [u8; 3]) {
        for y in y0.floor() as u32..y1.ceil() as u32 {
            for x in x0.floor() as u32..x1.ceil() as u32 {
                let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
                // How far the pixel's middle is outside the rounded rectangle.
                let dx = (x0 + radius - cx).max(cx - (x1 - radius)).max(0.0);
                let dy = (y0 + radius - cy).max(cy - (y1 - radius)).max(0.0);
                let covered = (radius - dx.hypot(dy) + 0.5).clamp(0.0, 1.0);
                self.mix(x, y, rgb, (covered * 255.0) as u32);
            }
        }
    }
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let usage = "usage: play OUT_FOLDER FONT.ttf";
    let out = PathBuf::from(args.next().context(usage)?);
    let font_path = PathBuf::from(args.next().context(usage)?);
    std::fs::create_dir_all(&out).with_context(|| out.display().to_string())?;

    let mut square = Picture::new(ICON, ICON, APP_COLORS.plate);
    square.over(&icon::rgba(Program::App, ICON), ICON, (0, 0));
    std::fs::write(
        out.join("icon-512.png"),
        png::encode(ICON, ICON, &square.rgba),
    )?;

    let graphic = feature_graphic(&font_path)?;
    std::fs::write(
        out.join("feature-graphic.png"),
        png::encode_opaque(WIDTH, HEIGHT, &graphic.rgba),
    )?;
    println!(
        "wrote icon-512.png and feature-graphic.png in {}",
        out.display()
    );
    Ok(())
}

fn feature_graphic(font_path: &std::path::Path) -> Result<Picture> {
    let mut picture = Picture::new(WIDTH, HEIGHT, APP_COLORS.plate);
    let left = |key: u32| key as f32 * KEY_W;
    for (key, top, bottom) in NOTES {
        picture.rect(
            (left(key) + 9.0, top, left(key) + KEY_W - 9.0, bottom - 8.0),
            14.0,
            APP_COLORS.amber,
        );
    }
    for key in 0..KEYS {
        let lit = NOTES.iter().any(|&(k, _, b)| k == key && b >= KEYS_TOP);
        let rgb = if lit {
            APP_COLORS.amber
        } else {
            APP_COLORS.white
        };
        // Past the foot of the picture, so only the top corners show rounded.
        picture.rect(
            (
                left(key) + 2.0,
                KEYS_TOP,
                left(key) + KEY_W - 2.0,
                HEIGHT as f32 + 10.0,
            ),
            6.0,
            rgb,
        );
    }
    // A black key after each white one but E and B, the first white key being a C.
    for key in (0..KEYS - 1).filter(|key| !matches!(key % 7, 2 | 6)) {
        let edge = left(key + 1);
        picture.rect(
            (edge - 18.0, KEYS_TOP - 2.0, edge + 18.0, BLACK_BOTTOM),
            5.0,
            EBONY,
        );
    }

    let ttf = sdl3::ttf::init().context("starting SDL_ttf")?;
    let font = ttf.load_font(font_path, NAME_PX)?;
    let (whole, line) = font.size_of(&HALVES.concat())?;
    let (first, _) = font.size_of(HALVES[0])?;
    let (x, y) = ((WIDTH - whole) / 2, NAME_MIDDLE - line / 2);
    let colors = [APP_COLORS.white, APP_COLORS.amber];
    for ((half, rgb), at) in HALVES.iter().zip(colors).zip([x, x + first]) {
        let (pixels, w) = rendered(&font, half, rgb)?;
        picture.over(&pixels, w, (at, y));
    }
    Ok(picture)
}

/// `text` drawn in `rgb` with `font`, as straight RGBA, with its width.
fn rendered(font: &sdl3::ttf::Font<'_>, text: &str, [r, g, b]: [u8; 3]) -> Result<(Vec<u8>, u32)> {
    let surface = font.render(text).blended(Color::RGB(r, g, b))?;
    // `RGBA32` is R, G, B, A in memory whatever the machine's byte order.
    let format = PixelFormat::try_from(sdl3::sys::pixels::SDL_PIXELFORMAT_RGBA32)?;
    let surface = surface.convert_format(format)?;
    let (w, h, pitch) = (surface.width(), surface.height(), surface.pitch() as usize);
    let rows = surface.with_lock(|bytes| {
        (bytes.chunks(pitch).take(h as usize))
            .flat_map(|row| row[..w as usize * 4].iter().copied())
            .collect::<Vec<u8>>()
    });
    if rows.len() != (w * h * 4) as usize {
        bail!("the text {text:?} came out the wrong size");
    }
    Ok((rows, w))
}
