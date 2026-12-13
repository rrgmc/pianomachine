//! Draws the Android app's television banner, the tile on a Google TV's home row:
//! `main/res/drawable-xhdpi/banner.png` under the Android project's `app/src`, 320 × 180 pixels
//! (Android's 320 × 180 dp at xhdpi), with the name in it, since the television's launcher writes
//! no label of its own.
//!
//! ```text
//! cargo run -p pm-display --example banner -- ports/machine/android/app/src FONT.ttf
//! ```
//!
//! (`task icon`, which hands it the DejaVu Sans the apps carry, from `tools/port/font.sh`.) As
//! KaraokeMachine's `km-display` example `banner`: the app's own icon on the left, drawn here at
//! the banner's size from [`pm_display::icon`] rather than scaled from a file, and the name beside
//! it, fitted by measuring, in the icon's white and amber on the icon's plate. Nothing is drawn by
//! hand and there is no third-party art. The output is the same on every run with the same font.

use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use pm_display::icon::{self, APP_COLORS, Program};
use pm_display::png;
use sdl3::pixels::{Color, PixelFormat};

/// The banner's size at xhdpi, Android's 320 × 180 dp.
const WIDTH: u32 = 320;
const HEIGHT: u32 = 180;

/// The icon's side, and its left edge, in pixels.
const ICON: u32 = 128;
const ICON_LEFT: u32 = 14;

/// Clear air between the name and the right edge.
const EDGE_PAD: u32 = 12;

/// The name's largest and least sizes, in pixels: under the least it is a smudge from a sofa.
const TEXT_MOST: u16 = 48;
const TEXT_LEAST: u16 = 14;

/// The name, in two halves, as two colors.
const HALVES: [&str; 2] = ["Piano", "Machine"];

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let usage = "usage: banner ANDROID_SRC_FOLDER FONT.ttf";
    let src = PathBuf::from(args.next().context(usage)?);
    let font_path = PathBuf::from(args.next().context(usage)?);

    // The ground: the icon's plate, so the icon's keys and note stand on it with no seam.
    let mut rgba = Vec::with_capacity((WIDTH * HEIGHT * 4) as usize);
    for _ in 0..WIDTH * HEIGHT {
        rgba.extend_from_slice(&APP_COLORS.plate);
        rgba.push(0xff);
    }

    // The icon, at its own size, centered down the left.
    let picture = icon::rgba(Program::App, ICON);
    over(
        &mut rgba,
        &picture,
        ICON,
        ICON,
        (ICON_LEFT, (HEIGHT - ICON) / 2),
    );

    // The name, one line beside the icon: the largest size that fits the room left.
    let ttf = sdl3::ttf::init().context("starting SDL_ttf")?;
    let left = ICON_LEFT + ICON + 6;
    let room = WIDTH - left - EDGE_PAD;
    let whole: String = HALVES.concat();
    let font = (TEXT_LEAST..=TEXT_MOST)
        .rev()
        .find_map(|px| {
            let font = ttf.load_font(&font_path, f32::from(px)).ok()?;
            let (w, _) = font.size_of(&whole).ok()?;
            (w <= room).then_some(font)
        })
        .with_context(|| format!("the name does not fit {room} pixels at any readable size"))?;
    let (whole_w, line_h) = font.size_of(&whole)?;
    // Where the second half starts, with the kerning between the halves.
    let (first_w, _) = font.size_of(HALVES[0])?;
    let x = left + (room - whole_w) / 2;
    let y = (HEIGHT - line_h) / 2;
    let colors = [APP_COLORS.white, APP_COLORS.amber];
    for ((half, rgb), at) in HALVES.iter().zip(colors).zip([x, x + first_w]) {
        let (pixels, w, h) = rendered(&font, half, rgb)?;
        over(&mut rgba, &pixels, w, h, (at, y));
    }

    let folder = src.join("main").join("res").join("drawable-xhdpi");
    std::fs::create_dir_all(&folder).with_context(|| folder.display().to_string())?;
    let out = folder.join("banner.png");
    std::fs::write(&out, png::encode(WIDTH, HEIGHT, &rgba))
        .with_context(|| out.display().to_string())?;
    println!("wrote {} ({WIDTH}x{HEIGHT})", out.display());
    Ok(())
}

/// `text` drawn in `rgb` with `font`, as straight RGBA, with its width and height.
fn rendered(
    font: &sdl3::ttf::Font<'_>,
    text: &str,
    [r, g, b]: [u8; 3],
) -> Result<(Vec<u8>, u32, u32)> {
    let surface = font.render(text).blended(Color::RGB(r, g, b))?;
    // `RGBA32` is R, G, B, A in memory whatever the machine's byte order.
    let format = PixelFormat::try_from(sdl3::sys::pixels::SDL_PIXELFORMAT_RGBA32)?;
    let surface = surface.convert_format(format)?;
    let (w, h, pitch) = (surface.width(), surface.height(), surface.pitch() as usize);
    let rows = surface.with_lock(|bytes| {
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for row in bytes.chunks(pitch).take(h as usize) {
            out.extend_from_slice(&row[..w as usize * 4]);
        }
        out
    });
    if rows.len() != (w * h * 4) as usize {
        bail!("the text {text:?} came out the wrong size");
    }
    Ok((rows, w, h))
}

/// Lays straight-RGBA `top`, `w` × `h`, over the banner's opaque pixels at `(x, y)`, clipped to
/// the banner.
fn over(ground: &mut [u8], top: &[u8], w: u32, h: u32, (x, y): (u32, u32)) {
    for row in 0..h {
        let gy = y + row;
        if gy >= HEIGHT {
            break;
        }
        for col in 0..w {
            let gx = x + col;
            if gx >= WIDTH {
                break;
            }
            let t = ((row * w + col) * 4) as usize;
            let g = ((gy * WIDTH + gx) * 4) as usize;
            let alpha = u32::from(top[t + 3]);
            for c in 0..3 {
                let mixed = (u32::from(top[t + c]) * alpha
                    + u32::from(ground[g + c]) * (255 - alpha))
                    / 255;
                ground[g + c] = mixed as u8;
            }
        }
    }
}
