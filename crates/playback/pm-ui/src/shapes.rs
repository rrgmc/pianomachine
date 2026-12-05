//! Triangles gathered and drawn in one `render_geometry` call: rounded rectangles, outlines,
//! lines, discs and gradients, which the widgets and the pictures are made of.

use std::f32::consts::TAU;

use sdl3::pixels::FColor;
use sdl3::render::{FPoint, FRect, Vertex, VertexIndices, WindowCanvas};

use crate::color::Rgb;

/// Triangles to draw in one call, in pixels.
#[derive(Debug, Default)]
pub struct Shapes {
    vertices: Vec<Vertex>,
}

/// `color` as SDL's floating-point color, opaque.
pub(crate) fn fcolor((r, g, b): Rgb) -> FColor {
    FColor {
        r: f32::from(r) / 255.0,
        g: f32::from(g) / 255.0,
        b: f32::from(b) / 255.0,
        a: 1.0,
    }
}

impl Shapes {
    /// Whether nothing has been added since the last draw.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.vertices.is_empty()
    }

    /// Draws what was added, and forgets it.
    pub fn draw(&mut self, canvas: &mut WindowCanvas) -> Result<(), sdl3::Error> {
        if self.vertices.is_empty() {
            return Ok(());
        }
        let drawn = canvas.render_geometry(&self.vertices, None, VertexIndices::Sequential);
        self.vertices.clear();
        drawn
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

    /// A quad with per-corner colors `[top_left, top_right, bottom_right, bottom_left]`.
    pub(crate) fn quad_gradient(&mut self, points: [FPoint; 4], colors: [FColor; 4]) {
        for i in [0, 1, 2, 0, 2, 3] {
            self.vertices.push(Vertex {
                position: points[i],
                color: colors[i],
                tex_coord: FPoint::new(0.0, 0.0),
            });
        }
    }

    /// A convex polygon, filled.
    pub fn convex(&mut self, points: &[FPoint], color: Rgb) {
        let color = fcolor(color);
        for pair in points.windows(2).skip(1) {
            self.triangle([points[0], pair[0], pair[1]], color);
        }
    }

    /// The polygon round `points`, filled as a fan from `center`: for a shape that is not convex
    /// but that every point of sees `center`, as a star.
    pub fn fan(&mut self, center: FPoint, points: &[FPoint], color: Rgb) {
        let color = fcolor(color);
        for i in 0..points.len() {
            self.triangle([center, points[i], points[(i + 1) % points.len()]], color);
        }
    }

    /// The outline of `r` with corners `radius` round, as points going round.
    fn rounded_points(r: FRect, radius: f32) -> Vec<FPoint> {
        let radius = radius.min(r.w / 2.0).min(r.h / 2.0).max(0.0);
        let steps = 6;
        let corners = [
            (r.x + r.w - radius, r.y + r.h - radius, 0.0),
            (r.x + radius, r.y + r.h - radius, 0.25),
            (r.x + radius, r.y + radius, 0.5),
            (r.x + r.w - radius, r.y + radius, 0.75),
        ];
        corners
            .iter()
            .flat_map(|&(cx, cy, start)| {
                (0..=steps).map(move |i| {
                    let a = (start + 0.25 * i as f32 / steps as f32) * TAU;
                    FPoint::new(cx + radius * a.cos(), cy + radius * a.sin())
                })
            })
            .collect()
    }

    /// `r` filled, with corners `radius` round.
    pub fn rounded(&mut self, r: FRect, radius: f32, color: Rgb) {
        if r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let points = Self::rounded_points(r, radius);
        self.convex(&points, color);
    }

    /// `r`'s outline, `width` thick, just inside it, with corners `radius` round.
    pub fn rounded_outline(&mut self, r: FRect, radius: f32, width: f32, color: Rgb) {
        let half = width / 2.0;
        let inner = FRect::new(r.x + half, r.y + half, r.w - width, r.h - width);
        if inner.w <= 0.0 || inner.h <= 0.0 {
            return;
        }
        let points = Self::rounded_points(inner, (radius - half).max(0.0));
        self.stroke(&points, true, width, color);
    }

    /// Lines through `points`, `width` thick; back to the first when `closed`.
    pub fn stroke(&mut self, points: &[FPoint], closed: bool, width: f32, color: Rgb) {
        let color = fcolor(color);
        let half = width / 2.0;
        let n = points.len();
        let segments = if closed { n } else { n.saturating_sub(1) };
        for i in 0..segments {
            let (a, b) = (points[i], points[(i + 1) % n]);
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
            self.triangle([corners[0], corners[1], corners[2]], color);
            self.triangle([corners[0], corners[2], corners[3]], color);
        }
    }

    /// A disc.
    pub fn circle(&mut self, (x, y): (f32, f32), r: f32, color: Rgb) {
        let points: Vec<FPoint> = (0..32)
            .map(|i| {
                let a = i as f32 / 32.0 * TAU;
                FPoint::new(x + r * a.cos(), y + r * a.sin())
            })
            .collect();
        self.convex(&points, color);
    }
}
