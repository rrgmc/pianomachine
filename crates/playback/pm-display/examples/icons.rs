//! Renders the icons drawn in [`pm_display::icon`] into the files the repository carries, in the
//! folder given (the repository's `icon/`): for each program, `<program>.ico`, every size Windows
//! draws at, which its `build.rs` puts in the executable, and `<program>-256.png`; for the app also
//! `pianomachine-1024.png`, the iOS app's icon.
//!
//! ```text
//! cargo run -p pm-display --example icons -- icon
//! ```
//!
//! (`task icon`). As KaraokeMachine's `km-display` example: one place renders the icons, and the
//! output is byte for byte the same on every run, so a changed drawing shows up as changed files and
//! nothing else does. The `.ico` writer is the Package Builder's (`examples/builder-icon.rs`): 32-bit BMP
//! frames below 128 and PNG frames from 128 up.

use std::io::Write;
use std::path::PathBuf;

use anyhow::{Context, Result};
use pm_display::icon::{self, Program};

fn main() -> Result<()> {
    let dir = PathBuf::from(
        std::env::args()
            .nth(1)
            .context("usage: icon OUTPUT_FOLDER")?,
    );
    std::fs::create_dir_all(&dir).with_context(|| dir.display().to_string())?;

    for program in Program::ALL {
        let name = program.name();
        let big = png(256, &icon::rgba(program, 256))?;
        std::fs::write(dir.join(format!("{name}-256.png")), &big)?;
        // The iPad's home screen icon: one 1024 px picture, which iOS scales down itself.
        if program == Program::App {
            let ios = png(1024, &icon::rgba(program, 1024))?;
            std::fs::write(dir.join(format!("{name}-1024.png")), &ios)?;
        }

        let frames: Vec<(u32, Vec<u8>)> = icon::ICO_SIZES
            .iter()
            .map(|&size| {
                let rgba = icon::rgba(program, size);
                let data = if size >= 128 {
                    png(size, &rgba)
                } else {
                    Ok(bmp(size, &rgba))
                };
                data.map(|data| (size, data))
            })
            .collect::<Result<_>>()?;
        std::fs::write(dir.join(format!("{name}.ico")), ico(&frames))?;
        println!("wrote {name}.ico and {name}-256.png in {}", dir.display());
    }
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

/// A PNG of an RGBA image.
fn png(size: u32, rgba: &[u8]) -> Result<Vec<u8>> {
    let mut raw = Vec::with_capacity(rgba.len() + size as usize);
    for row in rgba.chunks_exact(size as usize * 4) {
        raw.push(0); // no filter
        raw.extend_from_slice(row);
    }
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    z.write_all(&raw)?;
    let data = z.finish()?;

    let mut header = Vec::new();
    header.extend_from_slice(&size.to_be_bytes());
    header.extend_from_slice(&size.to_be_bytes());
    header.extend_from_slice(&[8, 6, 0, 0, 0]); // 8 bits, RGBA, deflate, no filter set, no interlace

    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    for (kind, body) in [(b"IHDR", &header), (b"IDAT", &data), (b"IEND", &Vec::new())] {
        out.extend_from_slice(&(body.len() as u32).to_be_bytes());
        out.extend_from_slice(kind);
        out.extend_from_slice(body);
        let mut crc = crc32fast::Hasher::new();
        crc.update(kind);
        crc.update(body);
        out.extend_from_slice(&crc.finalize().to_be_bytes());
    }
    Ok(out)
}
