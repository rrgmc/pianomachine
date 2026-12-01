//! The Builder's icon, drawn in code: three note bars falling onto five piano keys, on a dark
//! rounded square.
//!
//! **Drawn rather than painted** so there is one drawing at every size, and no image file to keep
//! in step with it. `examples/icon.rs` renders it into the committed `icon/pm-package-builder.ico` (which
//! `build.rs` puts in the Windows executable) and `icon/pm-package-builder-256.png`; the window falls back
//! to drawing it at run time when the executable carries no icon.
//!
//! Every shape is a rounded rectangle in a unit square, sampled 4×4 times a pixel, so the small
//! sizes come out smoothed rather than jagged.

/// The sizes the `.ico` carries: an exact frame for each size Windows draws at, so none is a
/// resample of another.
pub const ICO_SIZES: &[u32] = &[16, 24, 32, 48, 64, 128, 256];

/// A rounded rectangle in the unit square, and its colour.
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

/// The white keys' left edges, width and the gap between them.
const KEY_LEFT: f32 = 0.11;
const KEY_WIDTH: f32 = 0.148;
const KEY_GAP: f32 = 0.0175;
const KEYS_TOP: f32 = 0.64;
const KEYS_BOTTOM: f32 = 0.89;

const fn key_x(i: usize) -> f32 {
    KEY_LEFT + i as f32 * (KEY_WIDTH + KEY_GAP)
}

/// A falling note over white key `i`, from `top` to `bottom`.
const fn bar(i: usize, top: f32, bottom: f32, rgb: [u8; 3]) -> Shape {
    let centre = key_x(i) + KEY_WIDTH / 2.0;
    shape(centre - 0.06, top, centre + 0.06, bottom, 0.035, rgb)
}

/// A black key between white keys `i` and `i + 1`.
const fn black(i: usize) -> Shape {
    let edge = key_x(i + 1) - KEY_GAP / 2.0;
    shape(
        edge - 0.05,
        KEYS_TOP - 0.01,
        edge + 0.05,
        0.79,
        0.015,
        [0x1b, 0x1f, 0x2a],
    )
}

/// Back to front.
const SHAPES: &[Shape] = &[
    shape(0.02, 0.02, 0.98, 0.98, 0.2, [0x26, 0x2d, 0x40]),
    bar(0, 0.36, 0.60, [0xff, 0xa0, 0x3c]),
    bar(2, 0.12, 0.46, [0x2e, 0xd3, 0xb7]),
    bar(4, 0.26, 0.60, [0xa7, 0x8b, 0xfa]),
    shape(
        key_x(0),
        KEYS_TOP,
        key_x(0) + KEY_WIDTH,
        KEYS_BOTTOM,
        0.025,
        [0xf4, 0xf4, 0xf0],
    ),
    shape(
        key_x(1),
        KEYS_TOP,
        key_x(1) + KEY_WIDTH,
        KEYS_BOTTOM,
        0.025,
        [0xf4, 0xf4, 0xf0],
    ),
    shape(
        key_x(2),
        KEYS_TOP,
        key_x(2) + KEY_WIDTH,
        KEYS_BOTTOM,
        0.025,
        [0xf4, 0xf4, 0xf0],
    ),
    shape(
        key_x(3),
        KEYS_TOP,
        key_x(3) + KEY_WIDTH,
        KEYS_BOTTOM,
        0.025,
        [0xf4, 0xf4, 0xf0],
    ),
    shape(
        key_x(4),
        KEYS_TOP,
        key_x(4) + KEY_WIDTH,
        KEYS_BOTTOM,
        0.025,
        [0xf4, 0xf4, 0xf0],
    ),
    black(0),
    black(1),
    black(3),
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

/// The icon at `size` × `size` pixels, as straight (not premultiplied) RGBA, row by row from the
/// top.
pub fn rgba(size: u32) -> Vec<u8> {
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
                    if let Some(top) = SHAPES.iter().rev().find(|s| s.contains(x, y)) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_has_a_transparent_corner_keys_and_a_bar() {
        let size = 64;
        let image = rgba(size);
        assert_eq!(image.len(), (size * size * 4) as usize);
        let at = |x: u32, y: u32| {
            let i = ((y * size + x) * 4) as usize;
            [image[i], image[i + 1], image[i + 2], image[i + 3]]
        };
        assert_eq!(at(0, 0)[3], 0, "the rounded corner is transparent");
        // The middle of the first white key, low down where no black key reaches.
        assert_eq!(at(13, 54), [0xf4, 0xf4, 0xf0, 255]);
        // The middle falling bar, over the third key.
        assert_eq!(at(32, 18), [0x2e, 0xd3, 0xb7, 255]);
    }
}
