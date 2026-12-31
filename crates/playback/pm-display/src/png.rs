//! A PNG writer for RGBA pixels: the app's `--screenshot` and the icons example share it.
//!
//! The smallest PNG that every viewer reads: one IDAT of unfiltered rows, deflated. The output is
//! the same bytes for the same pixels on every run and machine, so a redrawn picture that did not
//! change shows up as no change in git.

use std::io::Write;

/// Encodes `rgba`, rows of `width` pixels of four bytes in memory order R, G, B, A, as a PNG.
///
/// # Panics
///
/// If `rgba` is not `width * height * 4` bytes long.
pub fn encode(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    // Color type 6 is RGBA.
    write(width, height, (6, 4), rgba)
}

/// Encodes `rgba` as [`encode`] does, but as a PNG with no alpha at all, for a picture that may
/// not have any: the alpha bytes are left out, unread.
///
/// # Panics
///
/// If `rgba` is not `width * height * 4` bytes long.
pub fn encode_opaque(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let rgb: Vec<u8> = (rgba.as_chunks::<4>().0.iter())
        .flat_map(|p| [p[0], p[1], p[2]])
        .collect();
    // Color type 2 is RGB.
    write(width, height, (2, 3), &rgb)
}

/// Writes `pixels`, of `bytes` bytes each, as a PNG of the color type `color`.
fn write(width: u32, height: u32, (color, bytes): (u8, usize), pixels: &[u8]) -> Vec<u8> {
    let row = width as usize * bytes;
    assert_eq!(
        pixels.len(),
        row * height as usize,
        "the pixels are not width by height"
    );
    let mut raw = Vec::with_capacity(pixels.len() + height as usize);
    for line in pixels.chunks_exact(row) {
        raw.push(0); // no filter
        raw.extend_from_slice(line);
    }
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    // Writing into a `Vec` cannot fail.
    z.write_all(&raw).expect("deflating into memory");
    let data = z.finish().expect("deflating into memory");

    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    header.extend_from_slice(&[8, color, 0, 0, 0]); // 8 bits, deflate, no filter set, no interlace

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
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pixel_round_trips_through_the_png_chunks() {
        let png = encode(2, 1, &[255, 0, 0, 255, 0, 0, 255, 128]);
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&png[12..16], b"IHDR");
        assert_eq!(&png[16..24], &[0, 0, 0, 2, 0, 0, 0, 1]);
        assert_eq!(&png[png.len() - 8..png.len() - 4], b"IEND");

        let idat = 8 + 25; // signature, then IHDR's length, kind, 13 bytes and CRC
        let len = u32::from_be_bytes(png[idat..idat + 4].try_into().unwrap()) as usize;
        assert_eq!(&png[idat + 4..idat + 8], b"IDAT");
        let mut rows = Vec::new();
        std::io::Read::read_to_end(
            &mut flate2::read::ZlibDecoder::new(&png[idat + 8..idat + 8 + len]),
            &mut rows,
        )
        .unwrap();
        assert_eq!(rows, [0, 255, 0, 0, 255, 0, 0, 255, 128]);
    }

    #[test]
    #[should_panic(expected = "not width by height")]
    fn pixels_of_the_wrong_size_are_refused() {
        encode(2, 2, &[0; 4]);
    }

    #[test]
    fn an_opaque_picture_says_it_has_no_alpha() {
        let png = encode_opaque(2, 1, &[1, 2, 3, 0, 4, 5, 6, 255]);
        // Depth, then color type, after the width and the height.
        assert_eq!(&png[24..26], &[8, 2]);
        let length = u32::from_be_bytes(png[33..37].try_into().unwrap()) as usize;
        let mut raw = Vec::new();
        std::io::copy(
            &mut flate2::read::ZlibDecoder::new(&png[41..41 + length]),
            &mut raw,
        )
        .unwrap();
        assert_eq!(raw, [0, 1, 2, 3, 4, 5, 6]);
    }
}
