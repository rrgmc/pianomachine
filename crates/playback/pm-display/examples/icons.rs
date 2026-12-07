//! Renders the icons drawn in [`pm_display::icon`] into the files the repository carries, in the
//! folder given (the repository's `icon/`): for each program, `<program>.ico`, every size Windows
//! draws at, which its `build.rs` puts in the executable, and `<program>-256.png`; for the app and Pocket
//! also `<program>-1024.png`, their iOS apps' icons.
//!
//! Given a second folder, the Android project's `app/src`, it also draws each Android app's launcher
//! icon, `<flavor>/res/mipmap-<density>/ic_launcher.png`, at every density's own size rather than
//! scaled from the iOS picture.
//!
//! ```text
//! cargo run -p pm-display --example icons -- icon ports/machine/android/app/src
//! ```
//!
//! (`task icon`). As KaraokeMachine's `km-display` example: one place renders the icons, and the
//! output is byte for byte the same on every run, so a changed drawing shows up as changed files and
//! nothing else does. The `.ico` writer is the Package Builder's (`examples/builder-icon.rs`): 32-bit BMP
//! frames below 128 and PNG frames from 128 up.

use std::path::PathBuf;

use anyhow::{Context, Result};
use pm_display::icon::{self, Program};
use pm_display::png;

fn main() -> Result<()> {
    let dir = PathBuf::from(
        std::env::args()
            .nth(1)
            .context("usage: icon OUTPUT_FOLDER [ANDROID_SRC_FOLDER]")?,
    );
    let android = std::env::args().nth(2).map(PathBuf::from);
    std::fs::create_dir_all(&dir).with_context(|| dir.display().to_string())?;

    for program in Program::ALL {
        let name = program.name();
        let big = png::encode(256, 256, &icon::rgba(program, 256));
        std::fs::write(dir.join(format!("{name}-256.png")), &big)?;
        // The iPad's and the iPhone's home screen icons: one 1024 px picture, which iOS scales
        // down itself.
        if matches!(program, Program::App | Program::Pocket) {
            let ios = png::encode(1024, 1024, &icon::rgba(program, 1024));
            std::fs::write(dir.join(format!("{name}-1024.png")), &ios)?;
        }

        let frames: Vec<(u32, Vec<u8>)> = icon::ICO_SIZES
            .iter()
            .map(|&size| {
                let rgba = icon::rgba(program, size);
                let data = if size >= 128 {
                    png::encode(size, size, &rgba)
                } else {
                    bmp(size, &rgba)
                };
                (size, data)
            })
            .collect();
        std::fs::write(dir.join(format!("{name}.ico")), ico(&frames))?;
        println!("wrote {name}.ico and {name}-256.png in {}", dir.display());

        if let Some(src) = &android {
            write_android(src, program)?;
        }
    }
    Ok(())
}

/// The Android launcher icon's size at each density: 48 dp.
const ANDROID_DENSITIES: &[(&str, u32)] = &[
    ("mdpi", 48),
    ("hdpi", 72),
    ("xhdpi", 96),
    ("xxhdpi", 144),
    ("xxxhdpi", 192),
];

/// Writes `program`'s Android launcher icons into its flavor's resources under `src`, if it has an
/// Android app: the same picture as its iOS app's, which already has its own margin and corners.
fn write_android(src: &std::path::Path, program: Program) -> Result<()> {
    let flavor = match program {
        Program::App => "machine",
        Program::Pocket => "pocket",
        Program::Pack => return Ok(()),
    };
    for &(density, size) in ANDROID_DENSITIES {
        let folder = src
            .join(flavor)
            .join("res")
            .join(format!("mipmap-{density}"));
        std::fs::create_dir_all(&folder).with_context(|| folder.display().to_string())?;
        let png = png::encode(size, size, &icon::rgba(program, size));
        std::fs::write(folder.join("ic_launcher.png"), png)?;
    }
    println!(
        "wrote {flavor}'s launcher icons in {}",
        src.join(flavor).join("res").display()
    );
    Ok(())
}

/// An `.ico` of `frames`, each a size and its BMP or PNG data.
fn ico(frames: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // an icon
    out.extend_from_slice(&(frames.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * frames.len() as u32;
    for (size, data) in frames {
        // 0 stands for 256.
        let side = if *size >= 256 { 0 } else { *size as u8 };
        out.extend_from_slice(&[side, side, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bits a pixel
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }
    for (_, data) in frames {
        out.extend_from_slice(data);
    }
    out
}

/// A 32-bit BMP frame as an `.ico` holds it: the header with twice the height, the pixels bottom
/// row first in BGRA, then an all-clear AND mask (the alpha says what is transparent).
fn bmp(size: u32, rgba: &[u8]) -> Vec<u8> {
    let mask_row = size.div_ceil(32) * 4;
    let mut out = Vec::new();
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(size as i32).to_le_bytes());
    out.extend_from_slice(&(2 * size as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // uncompressed
    out.extend_from_slice(&(size * size * 4 + mask_row * size).to_le_bytes());
    out.extend_from_slice(&[0; 16]); // resolution and palette: unused
    for row in rgba.chunks_exact(size as usize * 4).rev() {
        for p in row.as_chunks::<4>().0 {
            out.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
        }
    }
    out.resize(out.len() + (mask_row * size) as usize, 0);
    out
}
