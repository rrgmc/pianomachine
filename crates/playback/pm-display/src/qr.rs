//! A QR code: encoded once into a grid of modules, and drawn as dark runs on a light square.
//!
//! Copied from KaraokeMachine's `km-display` (`QrMatrix` in `connect.rs`, `draw_qr` in `draw.rs`):
//! see `docs/architecture/from-karaokemachine.md` for what changed.

use sdl3::pixels::Color;
use sdl3::render::{FRect, WindowCanvas};

/// A QR code as a grid of dark and light modules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrMatrix {
    /// Modules per side.
    pub size: usize,
    /// Row-major, `true` where the module is dark.
    pub modules: Vec<bool>,
}

/// Modules of light around the code. Four is what the standard asks for; two is enough for a
/// camera reading a screen and leaves the code larger in the same room.
const QUIET: usize = 2;

impl QrMatrix {
    /// Encodes `data`, or `None` if it will not fit in a QR code.
    ///
    /// **At the lowest error correction, L**: a code on a screen is not scuffed or torn as a
    /// printed one is, and L holds the most for its size, so a long code keeps larger modules,
    /// which is what a camera across a desk needs.
    pub fn encode(data: &str) -> Option<Self> {
        let code = qrcode::QrCode::with_error_correction_level(data.as_bytes(), qrcode::EcLevel::L)
            .ok()?;
        let size = code.width();
        let modules = code
            .to_colors()
            .into_iter()
            .map(|color| color == qrcode::Color::Dark)
            .collect();
        Some(Self { size, modules })
    }

    /// Each horizontal run of dark modules, as `(row, first column, length)`.
    ///
    /// A run draws as one rectangle, which is a third of the rectangles one per module costs.
    pub fn dark_runs(&self) -> impl Iterator<Item = (usize, usize, usize)> + '_ {
        (0..self.size).flat_map(move |row| {
            let line = &self.modules[row * self.size..(row + 1) * self.size];
            let mut column = 0;
            std::iter::from_fn(move || {
                while column < line.len() && !line[column] {
                    column += 1;
                }
                let start = column;
                while column < line.len() && line[column] {
                    column += 1;
                }
                (column > start).then_some((row, start, column - start))
            })
        })
    }

    /// Whether the module at `(x, y)` is dark. A position outside the code reads as light.
    pub fn is_dark(&self, x: usize, y: usize) -> bool {
        if x >= self.size || y >= self.size {
            return false;
        }
        self.modules
            .get(y * self.size + x)
            .copied()
            .unwrap_or(false)
    }

    /// How many pixels a module takes in a square `side` pixels wide, quiet zone included: whole
    /// pixels, so every module is the same size, and at least one.
    pub fn cell(&self, side: f32) -> f32 {
        (side / (self.size + 2 * QUIET) as f32).floor().max(1.0)
    }

    /// The side of the square the code is drawn in when given `side` pixels: [`QrMatrix::cell`]
    /// times the modules, so it may be a little less than `side`.
    pub fn drawn_side(&self, side: f32) -> f32 {
        self.cell(side) * (self.size + 2 * QUIET) as f32
    }

    /// Draws the code in the square at `(x, y)`, [`QrMatrix::drawn_side`] of `side` wide: black on
    /// white whatever the theme, as a camera expects, with the quiet zone inside the square.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        x: f32,
        y: f32,
        side: f32,
    ) -> Result<(), sdl3::Error> {
        let cell = self.cell(side);
        let (x, y) = (x.round(), y.round());
        canvas.set_draw_color(Color::RGB(0xFF, 0xFF, 0xFF));
        canvas.fill_rect(FRect::new(
            x,
            y,
            self.drawn_side(side),
            self.drawn_side(side),
        ))?;
        canvas.set_draw_color(Color::RGB(0, 0, 0));
        let runs: Vec<FRect> = self
            .dark_runs()
            .map(|(row, start, length)| {
                FRect::new(
                    x + (start + QUIET) as f32 * cell,
                    y + (row + QUIET) as f32 * cell,
                    length as f32 * cell,
                    cell,
                )
            })
            .collect();
        canvas.fill_rects(&runs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dark_runs_cover_exactly_the_dark_modules() {
        let qr = QrMatrix::encode("pianomachine://f/0123456789").expect("a short link fits");
        let mut painted = vec![false; qr.modules.len()];
        for (row, start, length) in qr.dark_runs() {
            assert!(length > 0, "a run is never empty");
            for column in start..start + length {
                let at = row * qr.size + column;
                assert!(!painted[at], "runs never overlap");
                painted[at] = true;
            }
        }
        assert_eq!(painted, qr.modules);
        assert!(qr.dark_runs().count() < qr.modules.iter().filter(|dark| **dark).count());
    }

    #[test]
    fn a_link_encodes_and_its_corner_is_dark() {
        let qr = QrMatrix::encode("pianomachine://v/42").expect("should encode");
        assert!(qr.size >= 21, "the smallest QR version is 21 modules");
        assert_eq!(qr.modules.len(), qr.size * qr.size);
        assert!(qr.is_dark(0, 0), "the top-left finder pattern");
        assert!(!qr.is_dark(qr.size, 0));
        assert!(!qr.is_dark(usize::MAX, usize::MAX));
    }

    #[test]
    fn too_much_returns_none_rather_than_panicking() {
        assert_eq!(QrMatrix::encode(&"x".repeat(10_000)), None);
    }

    #[test]
    fn a_module_is_whole_pixels() {
        let qr = QrMatrix::encode("pianomachine://f/1").unwrap();
        let modules = (qr.size + 2 * QUIET) as f32;
        assert_eq!(qr.cell(modules * 3.0 + 2.0), 3.0);
        assert_eq!(qr.drawn_side(modules * 3.0 + 2.0), modules * 3.0);
        assert_eq!(qr.cell(1.0), 1.0, "never nothing");
    }
}
