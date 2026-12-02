//! Pictures of the drums on the drum lanes' pads, so a pad says which drum it is at a glance. Each
//! is drawn from simple shapes (filled triangles), so it is sharp at any size; there are no image
//! files. The shapes come from TickTapDrum's drum pictures, one per lane. The parts list's lights
//! and check boxes are drawn with the same pen, as a [`disc`] and a [`check_box`], and so is the
//! [`note`] that marks the part playing the sung line, each part's [`kind`], and the [`heading`]
//! over each column of boxes.

use std::f32::consts::TAU;

use sdl3::pixels::FColor;
use sdl3::render::{FPoint, FRect, Vertex, VertexIndices, WindowCanvas};

use crate::color::{Rgb, shade};
use crate::screen::PartKind;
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

/// The picture of a part's `kind` in `rect`'s largest centered square, in `ink`: a few bold
/// strokes each, to read at the size of a line of small text.
pub(crate) fn kind(
    canvas: &mut WindowCanvas,
    rect: FRect,
    kind: PartKind,
    ink: Rgb,
) -> Result<(), sdl3::Error> {
    let side = rect.w.min(rect.h);
    let mut pen = Pen {
        x: rect.x + (rect.w - side) / 2.0,
        y: rect.y + (rect.h - side) / 2.0,
        side,
        color: fcolor(ink),
        dark: fcolor(shade(ink, 0.55)),
        ink: fcolor(ink),
        ink_w: (side / 8.0).max(1.2),
        vertices: Vec::new(),
    };
    pen.kind(kind);
    canvas.render_geometry(&pen.vertices, None, VertexIndices::Sequential)
}

/// What the heading over one of the parts list's columns of boxes shows: a picture in place of a
/// word, so the columns are as narrow as their boxes in every language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Heading {
    /// The parts played: the play triangle.
    Play,
    /// The parts silenced: a speaker, crossed out.
    Mute,
    /// The parts heard alone: headphones.
    Solo,
    /// The roll a part falls on: notes falling onto a line.
    Roll,
}

impl Heading {
    /// The headings, left to right.
    pub(crate) const ALL: [Self; 4] = [Self::Play, Self::Mute, Self::Solo, Self::Roll];
}

/// The picture of a column's `heading` in `rect`'s largest centered square, in `ink`.
pub(crate) fn heading(
    canvas: &mut WindowCanvas,
    rect: FRect,
    heading: Heading,
    ink: Rgb,
) -> Result<(), sdl3::Error> {
    let side = rect.w.min(rect.h);
    let mut pen = Pen {
        x: rect.x + (rect.w - side) / 2.0,
        y: rect.y + (rect.h - side) / 2.0,
        side,
        color: fcolor(ink),
        dark: fcolor(ink),
        ink: fcolor(ink),
        ink_w: (side / 9.0).max(1.2),
        vertices: Vec::new(),
    };
    pen.heading(heading);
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

    /// A convex polygon, filled with no outline.
    fn solid(&mut self, points: &[(f32, f32)], fill: FColor) {
        let points: Vec<FPoint> = points.iter().map(|&p| self.p(p)).collect();
        for pair in points.windows(2).skip(1) {
            self.triangle([points[0], pair[0], pair[1]], fill);
        }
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

    /// A part's kind, in the unit square; see [`kind`].
    fn kind(&mut self, kind: PartKind) {
        let fill = self.color;
        match kind {
            PartKind::Keys => {
                // Three white keys, and two black ones cut into them, near black so they show
                // at the size of a line of text: filled only, as an outline would cover them.
                let black = FColor {
                    r: fill.r * 0.15,
                    g: fill.g * 0.15,
                    b: fill.b * 0.15,
                    a: fill.a,
                };
                self.polygon(
                    &[(0.06, 0.18), (0.94, 0.18), (0.94, 0.86), (0.06, 0.86)],
                    fill,
                );
                for x in [0.36, 0.64] {
                    let (l, r) = (x - 0.1, x + 0.1);
                    self.solid(&[(l, 0.18), (r, 0.18), (r, 0.6), (l, 0.6)], black);
                }
            }
            PartKind::Mallets => {
                // Two crossed mallets.
                self.line(&[(0.18, 0.9), (0.62, 0.32)]);
                self.line(&[(0.82, 0.9), (0.38, 0.32)]);
                self.circle(0.68, 0.24, 0.13, fill);
                self.circle(0.32, 0.24, 0.13, fill);
            }
            PartKind::Guitar => {
                // A body of two bouts, leaning, and its neck.
                self.line(&[(0.5, 0.52), (0.9, 0.1)]);
                self.circle(0.34, 0.7, 0.22, fill);
                self.circle(0.5, 0.5, 0.15, fill);
            }
            PartKind::Bass => {
                // A bass clef: a curl from its dot, and two dots after it.
                self.circle(0.24, 0.32, 0.1, fill);
                self.line(&[
                    (0.2, 0.3),
                    (0.28, 0.16),
                    (0.44, 0.1),
                    (0.6, 0.17),
                    (0.66, 0.36),
                    (0.58, 0.58),
                    (0.42, 0.76),
                    (0.2, 0.9),
                ]);
                self.circle(0.84, 0.24, 0.07, fill);
                self.circle(0.84, 0.5, 0.07, fill);
            }
            PartKind::Strings => {
                // A violin standing, and its bow beside it.
                self.line(&[(0.32, 0.4), (0.32, 0.04)]);
                self.ellipse(0.32, 0.74, 0.2, 0.18, fill);
                self.ellipse(0.32, 0.46, 0.14, 0.13, fill);
                self.line(&[(0.94, 0.06), (0.74, 0.96)]);
            }
            PartKind::Voice => {
                // A microphone on its stand.
                self.ellipse(0.5, 0.28, 0.13, 0.24, fill);
                self.line(&[
                    (0.16, 0.34),
                    (0.22, 0.58),
                    (0.5, 0.68),
                    (0.78, 0.58),
                    (0.84, 0.34),
                ]);
                self.line(&[(0.5, 0.66), (0.5, 0.88)]);
                self.line(&[(0.3, 0.9), (0.7, 0.9)]);
            }
            PartKind::Brass => {
                // A trumpet: mouthpiece, valves and bell.
                self.line(&[(0.06, 0.58), (0.62, 0.58)]);
                for x in [0.28, 0.4, 0.52] {
                    self.line(&[(x, 0.58), (x, 0.34)]);
                }
                self.polygon(&[(0.6, 0.52), (0.94, 0.3), (0.94, 0.86), (0.6, 0.64)], fill);
            }
            PartKind::Winds => {
                // A clarinet, leaning, its bell at the foot.
                self.line(&[(0.14, 0.1), (0.74, 0.7)]);
                self.polygon(
                    &[(0.69, 0.75), (0.75, 0.69), (0.98, 0.8), (0.8, 0.98)],
                    fill,
                );
                self.line(&[(0.08, 0.04), (0.2, 0.16)]);
            }
            PartKind::Synth => {
                // A square wave.
                self.line(&[
                    (0.06, 0.68),
                    (0.06, 0.32),
                    (0.3, 0.32),
                    (0.3, 0.68),
                    (0.52, 0.68),
                    (0.52, 0.32),
                    (0.74, 0.32),
                    (0.74, 0.68),
                    (0.94, 0.68),
                ]);
            }
            PartKind::Drums => {
                // A drum seen a little from above.
                self.drum(0.5, 0.3, 0.76, 0.44, 0.18);
            }
            PartKind::Effects => {
                // A four-pointed spark.
                self.polygon(&[(0.5, 0.04), (0.62, 0.5), (0.5, 0.96), (0.38, 0.5)], fill);
                self.polygon(&[(0.04, 0.5), (0.5, 0.38), (0.96, 0.5), (0.5, 0.62)], fill);
            }
        }
    }

    /// A column's heading, in the unit square; see [`heading`].
    fn heading(&mut self, heading: Heading) {
        let fill = self.color;
        match heading {
            Heading::Play => {
                // The play triangle.
                self.solid(&[(0.18, 0.08), (0.9, 0.5), (0.18, 0.92)], fill);
            }
            Heading::Mute => {
                // A speaker: its box and its cone, then a cross where the sound would be.
                self.solid(
                    &[(0.06, 0.36), (0.3, 0.36), (0.3, 0.64), (0.06, 0.64)],
                    fill,
                );
                self.solid(
                    &[(0.26, 0.36), (0.54, 0.12), (0.54, 0.88), (0.26, 0.64)],
                    fill,
                );
                self.line(&[(0.66, 0.34), (0.94, 0.66)]);
                self.line(&[(0.66, 0.66), (0.94, 0.34)]);
            }
            Heading::Solo => {
                // Headphones: the band over the top, and the two ear cups.
                let band: Vec<(f32, f32)> = (0..=12)
                    .map(|i| {
                        let a = (0.5 + i as f32 / 24.0) * TAU;
                        (0.5 + 0.36 * a.cos(), 0.56 + 0.42 * a.sin())
                    })
                    .collect();
                self.line(&band);
                for (l, r) in [(0.06, 0.3), (0.7, 0.94)] {
                    self.polygon(&[(l, 0.5), (r, 0.5), (r, 0.92), (l, 0.92)], fill);
                }
            }
            Heading::Roll => {
                // Three notes falling, at different heights, onto the line they are played at.
                for (x, top, bottom) in [(0.2, 0.06, 0.4), (0.5, 0.3, 0.68), (0.8, 0.12, 0.5)] {
                    let (l, r) = (x - 0.09, x + 0.09);
                    self.solid(&[(l, top), (r, top), (r, bottom), (l, bottom)], fill);
                }
                self.line(&[(0.04, 0.86), (0.96, 0.86)]);
            }
        }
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

    #[test]
    fn every_heading_has_a_picture_inside_its_square() {
        for heading in Heading::ALL {
            let mut pen = pen();
            pen.heading(heading);
            assert!(!pen.vertices.is_empty(), "{heading:?}");
            assert_eq!(pen.vertices.len() % 3, 0, "{heading:?}: whole triangles");
            // Outlines may reach half their width past the square.
            let slack = pen.ink_w;
            for v in &pen.vertices {
                let FPoint { x, y } = v.position;
                assert!(
                    (10.0 - slack..=110.0 + slack).contains(&x)
                        && (20.0 - slack..=120.0 + slack).contains(&y),
                    "{heading:?}: ({x}, {y})"
                );
            }
        }
    }
}
