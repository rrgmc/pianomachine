//! Pictures of the drums on the drum lanes' pads, so a pad says which drum it is at a glance. Each
//! is drawn from simple shapes (filled triangles), so it is sharp at any size; there are no image
//! files. The shapes come from TickTapDrum's drum pictures, one per lane. The parts list's lights
//! and check boxes are drawn with the same pen, as a [`disc`] and a [`check_box`], and so is the
//! [`note`] that marks the part playing the sung line.

use std::f32::consts::TAU;

use sdl3::pixels::FColor;
use sdl3::render::{FPoint, FRect, Vertex, VertexIndices, WindowCanvas};

use crate::color::{Rgb, shade};
use crate::view::DrumLane;

/// Draws the picture of `lane` in the largest square that fits `rect`, filled with `color` and
/// outlined with `ink`.
pub(crate) fn draw(
    canvas: &mut WindowCanvas,
    rect: FRect,
    lane: DrumLane,
    color: Rgb,
    ink: Rgb,
) -> Result<(), sdl3::Error> {
    let side = rect.w.min(rect.h);
    if side < 8.0 {
        return Ok(());
    }
    let mut pen = Pen {
        x: rect.x + (rect.w - side) / 2.0,
        y: rect.y + (rect.h - side) / 2.0,
        side,
        color: fcolor(color),
        dark: fcolor(shade(color, 0.55)),
        ink: fcolor(ink),
        ink_w: (side / 22.0).max(1.0),
        vertices: Vec::new(),
    };
    pen.draw(lane);
    canvas.render_geometry(&pen.vertices, None, VertexIndices::Sequential)
}

/// A disc centered on `(x, y)`, `r` pixels across from its center, filled with `fill` and
/// outlined with `ink`.
pub(crate) fn disc(
    canvas: &mut WindowCanvas,
    (x, y): (f32, f32),
    r: f32,
    fill: Rgb,
    ink: Rgb,
) -> Result<(), sdl3::Error> {
    let side = 2.0 * r;
    let mut pen = Pen {
        x: x - r,
        y: y - r,
        side,
        color: fcolor(fill),
        dark: fcolor(fill),
        ink: fcolor(ink),
        ink_w: (side / 8.0).max(1.0),
        vertices: Vec::new(),
    };
    let fill = pen.color;
    pen.circle(0.5, 0.5, 0.5, fill);
    canvas.render_geometry(&pen.vertices, None, VertexIndices::Sequential)
}

/// How a [`check_box`] is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    /// Off: empty.
    None,
    /// On: a check.
    Check,
    /// A cross, for a switch that is on in a stronger way (a part muted and hidden).
    Cross,
}

/// A check box in `rect`'s largest centered square, with rounded corners: filled with `fill`,
/// outlined with `edge`, and marked with `mark` in `ink`.
pub(crate) fn check_box(
    canvas: &mut WindowCanvas,
    rect: FRect,
    (fill, edge, ink): (Rgb, Rgb, Rgb),
    mark: Mark,
) -> Result<(), sdl3::Error> {
    let side = rect.w.min(rect.h);
    let mut pen = Pen {
        x: rect.x + (rect.w - side) / 2.0,
        y: rect.y + (rect.h - side) / 2.0,
        side,
        color: fcolor(fill),
        dark: fcolor(fill),
        ink: fcolor(edge),
        ink_w: (side / 14.0).max(1.0),
        vertices: Vec::new(),
    };
    // A square whose corners are quarter circles a quarter of the side across.
    let r = 0.25;
    let inset = pen.ink_w / side / 2.0;
    let corners = [
        (1.0 - r, 1.0 - r, 0.0),
        (r, 1.0 - r, 0.25),
        (r, r, 0.5),
        (1.0 - r, r, 0.75),
    ];
    let outline: Vec<(f32, f32)> = corners
        .iter()
        .flat_map(|&(cx, cy, start)| {
            (0..=4).map(move |i| {
                let a = (start + i as f32 / 16.0) * TAU;
                let reach = r - inset;
                (cx + reach * a.cos(), cy + reach * a.sin())
            })
        })
        .collect();
    let body = pen.color;
    pen.polygon(&outline, body);
    pen.ink = fcolor(ink);
    pen.ink_w = (side / 7.0).max(1.5);
    match mark {
        Mark::None => {}
        Mark::Check => pen.line(&[(0.26, 0.52), (0.43, 0.70), (0.75, 0.32)]),
        Mark::Cross => {
            pen.line(&[(0.3, 0.3), (0.7, 0.7)]);
            pen.line(&[(0.3, 0.7), (0.7, 0.3)]);
        }
    }
    canvas.render_geometry(&pen.vertices, None, VertexIndices::Sequential)
}

/// An eighth note in `rect`'s largest centered square, in `ink`: a head leaning on its stem, and a
/// flag. It marks the part that plays the sung line; text cannot, as the 8×8 debug font the text
/// falls back to has no ♪.
pub(crate) fn note(canvas: &mut WindowCanvas, rect: FRect, ink: Rgb) -> Result<(), sdl3::Error> {
    let side = rect.w.min(rect.h);
    let mut pen = Pen {
        x: rect.x + (rect.w - side) / 2.0,
        y: rect.y + (rect.h - side) / 2.0,
        side,
        color: fcolor(ink),
        dark: fcolor(ink),
        ink: fcolor(ink),
        ink_w: (side / 9.0).max(1.0),
        vertices: Vec::new(),
    };
    let fill = pen.color;
    pen.ellipse(0.38, 0.78, 0.2, 0.15, fill);
    pen.line(&[(0.56, 0.76), (0.56, 0.1)]);
    pen.line(&[(0.56, 0.1), (0.8, 0.32), (0.78, 0.5)]);
    canvas.render_geometry(&pen.vertices, None, VertexIndices::Sequential)
}

fn fcolor((r, g, b): Rgb) -> FColor {
    FColor::RGB(
        f32::from(r) / 255.0,
        f32::from(g) / 255.0,
        f32::from(b) / 255.0,
    )
}

/// Draws in a unit square: (0, 0) is the top left and (1, 1) the bottom right. Shapes become
/// triangles, gathered to be drawn at once in the order they were added.
struct Pen {
    x: f32,
    y: f32,
    side: f32,
    color: FColor,
    /// A darker shade of the color, for sides and shadows.
    dark: FColor,
    ink: FColor,
    /// The outlines' width, in pixels.
    ink_w: f32,
    vertices: Vec<Vertex>,
}

impl Pen {
    fn p(&self, (x, y): (f32, f32)) -> FPoint {
        FPoint::new(self.x + x * self.side, self.y + y * self.side)
    }

    fn triangle(&mut self, points: [FPoint; 3], color: FColor) {
        for position in points {
            self.vertices.push(Vertex {
                position,
                color,
                tex_coord: FPoint::new(0.0, 0.0),
            });
        }
    }

    /// A convex polygon, filled and outlined.
    fn polygon(&mut self, points: &[(f32, f32)], fill: FColor) {
        let points: Vec<FPoint> = points.iter().map(|&p| self.p(p)).collect();
        for pair in points.windows(2).skip(1) {
            self.triangle([points[0], pair[0], pair[1]], fill);
        }
        self.stroke(&points, true);
    }

    /// Lines through `points`, in pixels, `ink_w` wide; back to the first when `closed`.
    fn stroke(&mut self, points: &[FPoint], closed: bool) {
        let ends = points.iter().zip(points.iter().skip(1));
        let back = closed.then(|| (&points[points.len() - 1], &points[0]));
        let segments: Vec<(FPoint, FPoint)> = ends.chain(back).map(|(a, b)| (*a, *b)).collect();
        let half = self.ink_w / 2.0;
        for (a, b) in segments {
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let len = dx.hypot(dy);
            if len == 0.0 {
                continue;
            }
            // Across the segment, and a little along it so the corners close.
            let (nx, ny) = (-dy / len * half, dx / len * half);
            let (ex, ey) = (dx / len * half, dy / len * half);
            let a = FPoint::new(a.x - ex, a.y - ey);
            let b = FPoint::new(b.x + ex, b.y + ey);
            let corners = [
                FPoint::new(a.x + nx, a.y + ny),
                FPoint::new(b.x + nx, b.y + ny),
                FPoint::new(b.x - nx, b.y - ny),
                FPoint::new(a.x - nx, a.y - ny),
            ];
            self.triangle([corners[0], corners[1], corners[2]], self.ink);
            self.triangle([corners[0], corners[2], corners[3]], self.ink);
        }
    }

    fn line(&mut self, points: &[(f32, f32)]) {
        let points: Vec<FPoint> = points.iter().map(|&p| self.p(p)).collect();
        self.stroke(&points, false);
    }

    fn ellipse(&mut self, x: f32, y: f32, rx: f32, ry: f32, fill: FColor) {
        let points: Vec<(f32, f32)> = (0..32)
            .map(|i| {
                let a = i as f32 / 32.0 * TAU;
                (x + rx * a.cos(), y + ry * a.sin())
            })
            .collect();
        self.polygon(&points, fill);
    }

    fn circle(&mut self, x: f32, y: f32, r: f32, fill: FColor) {
        self.ellipse(x, y, r, r, fill);
    }

    /// A drum seen from the front and a little above: a body with an oval head on top. `x` is the
    /// center, `top` and `bottom` the head's and the body's lowest edge, `rx` the half width and
    /// `ry` the head's half height.
    fn drum(&mut self, x: f32, top: f32, bottom: f32, rx: f32, ry: f32) {
        self.ellipse(x, bottom, rx, ry, self.dark);
        self.polygon(
            &[
                (x - rx, top),
                (x + rx, top),
                (x + rx, bottom),
                (x - rx, bottom),
            ],
            self.dark,
        );
        self.ellipse(x, top, rx, ry, self.color);
    }

    /// A cymbal: a thin oval, tilted by `tilt` (rise from left to right, in unit lengths).
    fn cymbal(&mut self, x: f32, y: f32, rx: f32, tilt: f32) {
        let points: Vec<(f32, f32)> = (0..24)
            .map(|i| {
                let a = i as f32 / 24.0 * TAU;
                let (dx, dy) = (rx * a.cos(), 0.07 * a.sin());
                (x + dx, y + dy - tilt * dx / rx)
            })
            .collect();
        self.polygon(&points, self.color);
    }

    fn draw(&mut self, lane: DrumLane) {
        match lane {
            DrumLane::Kick => {
                // The front head of a bass drum, with its logo ring and two short feet.
                self.line(&[(0.22, 0.86), (0.12, 0.97)]);
                self.line(&[(0.78, 0.86), (0.88, 0.97)]);
                self.circle(0.5, 0.52, 0.42, self.color);
                self.circle(0.5, 0.52, 0.2, self.dark);
            }
            DrumLane::Snare => {
                self.drum(0.5, 0.42, 0.72, 0.4, 0.13);
                // Tension rods round the side.
                for x in [0.24, 0.42, 0.58, 0.76] {
                    self.line(&[(x, 0.5), (x, 0.74)]);
                }
            }
            DrumLane::HiHat => {
                // A closed hi-hat: two cymbals together on a stand.
                self.line(&[(0.5, 0.3), (0.5, 0.96)]);
                self.line(&[(0.3, 0.96), (0.7, 0.96)]);
                self.cymbal(0.5, 0.28, 0.44, 0.0);
                self.cymbal(0.5, 0.36, 0.44, 0.0);
            }
            DrumLane::Toms => {
                // A high tom beside a lower, wider one.
                self.drum(0.3, 0.36, 0.66, 0.24, 0.09);
                self.drum(0.7, 0.5, 0.86, 0.28, 0.1);
            }
            DrumLane::Cymbals => {
                // A crash, tilted on its stand.
                self.line(&[(0.5, 0.4), (0.5, 0.96)]);
                self.line(&[(0.3, 0.96), (0.7, 0.96)]);
                self.cymbal(0.5, 0.38, 0.46, 0.14);
            }
            DrumLane::Other => {
                // A cowbell, for the rest of the percussion.
                self.polygon(
                    &[(0.36, 0.2), (0.64, 0.2), (0.82, 0.84), (0.18, 0.84)],
                    self.color,
                );
                self.ellipse(0.5, 0.84, 0.32, 0.06, self.dark);
                // The handle on top.
                self.line(&[(0.44, 0.2), (0.44, 0.08), (0.56, 0.08), (0.56, 0.2)]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pen() -> Pen {
        Pen {
            x: 10.0,
            y: 20.0,
            side: 100.0,
            color: fcolor((200, 100, 50)),
            dark: fcolor((100, 50, 25)),
            ink: fcolor((0, 0, 0)),
            ink_w: 4.0,
            vertices: Vec::new(),
        }
    }

    #[test]
    fn every_lane_has_a_picture_inside_its_square() {
        for lane in DrumLane::ALL {
            let mut pen = pen();
            pen.draw(lane);
            assert!(!pen.vertices.is_empty(), "{lane:?}");
            assert_eq!(pen.vertices.len() % 3, 0, "{lane:?}: whole triangles");
            // Outlines may reach half their width past the square.
            let slack = pen.ink_w;
            for v in &pen.vertices {
                let FPoint { x, y } = v.position;
                assert!(
                    (10.0 - slack..=110.0 + slack).contains(&x)
                        && (20.0 - slack..=120.0 + slack).contains(&y),
                    "{lane:?}: ({x}, {y})"
                );
            }
        }
    }
}
