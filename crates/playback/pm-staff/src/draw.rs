//! Vector rendering for staves, clefs, noteheads, accidentals, ledger lines and note labels
//! on top of [`sm_ui::Shapes`] and [`sm_ui::Text`].

use std::f32::consts::TAU;

use sdl3::pixels::Color;
use sdl3::render::{FPoint, FRect, WindowCanvas};
use sm_ui::{Rgb, Shapes, Text};

use crate::key::KeySignature;
use crate::layout::{Beam, ClusterLayout, Duration, GrandStaffMetrics, StaffMetrics};
use crate::pitch::{Accidental, Clef};

/// Colors used to draw a staff and its symbols.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaffStyle {
    /// Color of the five horizontal staff lines.
    pub line_color: Rgb,
    /// Color of ledger lines above and below the staff.
    pub ledger_color: Rgb,
    /// Color of the clef symbol on the left.
    pub clef_color: Rgb,
    /// Fixed color for accidentals, or `None` to draw each accidental in its notehead's color.
    pub accidental_color: Option<Rgb>,
    /// Fixed color for stems, flags and augmentation dots, or `None` to use the chord's notehead
    /// color.
    pub stem_color: Option<Rgb>,
}

/// Draws the five horizontal staff lines from `x0` to `x1`.
pub fn draw_staff_lines(pen: &mut Shapes, metrics: &StaffMetrics, x0: f32, x1: f32, color: Rgb) {
    let w = (x1 - x0).max(0.0);
    if w <= 0.0 {
        return;
    }
    let h = metrics.line_w;
    for line in 0..5 {
        let y = metrics.y_for_step(line * 2) - h * 0.5;
        pen.rect(FRect::new(x0, y, w, h), color);
    }
}

/// Draws `clef` anchored at horizontal center `cx`, scaled to `metrics`.
pub fn draw_clef(pen: &mut Shapes, metrics: &StaffMetrics, clef: Clef, cx: f32, color: Rgb) {
    match clef {
        Clef::Treble => draw_treble_clef(pen, metrics, cx, color),
        Clef::Bass => draw_bass_clef(pen, metrics, cx, color),
    }
}

/// How many steps under the bottom line the 8 of [`draw_octave_down`] reaches, for `clef`.
#[must_use]
pub const fn octave_down_step(clef: Clef) -> i32 {
    match clef {
        Clef::Treble => -6,
        Clef::Bass => -4,
    }
}

/// Draws the small 8 under `clef`, centered at `cx` as [`draw_clef`] is: the notes sound an octave
/// lower than they are written, as a guitar's and a bass's do.
pub fn draw_octave_down(pen: &mut Shapes, metrics: &StaffMetrics, clef: Clef, cx: f32, color: Rgb) {
    /// Its size, of a time signature's digit.
    const SCALE: f32 = 0.6;
    let w = metrics.time_digit_width() * SCALE;
    let top = metrics.y_for_step(octave_down_step(clef)) - metrics.line_gap * 2.0 * SCALE;
    draw_time_digit(pen, metrics, 8, (cx - w * 0.5, top), SCALE, color);
}

/// Draws a vector G (treble) clef centered around the G4 line (`step = 2`).
fn draw_treble_clef(pen: &mut Shapes, metrics: &StaffMetrics, cx: f32, color: Rgb) {
    let g = metrics.line_gap;
    let y = |step: f32| metrics.bottom_line_y - step * (g * 0.5);
    let w = (g * 0.19).clamp(1.1, 3.8);

    // Classic G-clef curve: spiral around G4 (step 2), down to E4 (step 0), up the left side
    // to the teardrop apex above the top line (step 10.6), then down the spine to the bottom
    // hook at step -2.2.
    let spiral: [FPoint; 16] = [
        FPoint::new(cx + g * 0.04, y(1.6)),
        FPoint::new(cx - g * 0.22, y(2.2)),
        FPoint::new(cx - g * 0.04, y(3.3)),
        FPoint::new(cx + g * 0.36, y(3.0)),
        FPoint::new(cx + g * 0.50, y(1.6)),
        FPoint::new(cx + g * 0.30, y(0.2)),
        FPoint::new(cx - g * 0.16, y(0.0)),
        FPoint::new(cx - g * 0.52, y(1.2)),
        FPoint::new(cx - g * 0.46, y(3.0)),
        FPoint::new(cx - g * 0.06, y(4.8)),
        FPoint::new(cx + g * 0.28, y(6.8)),
        FPoint::new(cx + g * 0.32, y(8.8)),
        FPoint::new(cx + g * 0.14, y(10.5)),
        FPoint::new(cx - g * 0.06, y(9.8)),
        FPoint::new(cx - g * 0.10, y(7.6)),
        FPoint::new(cx + g * 0.04, y(-1.8)),
    ];
    pen.stroke(&spiral, false, w, color);

    // Bottom curl and terminal dot.
    let hook: [FPoint; 4] = [
        FPoint::new(cx + g * 0.04, y(-1.8)),
        FPoint::new(cx - g * 0.14, y(-2.4)),
        FPoint::new(cx - g * 0.34, y(-2.0)),
        FPoint::new(cx - g * 0.34, y(-1.2)),
    ];
    pen.stroke(&hook, false, w, color);
    pen.circle((cx - g * 0.30, y(-1.2)), w * 0.85, color);
}

/// Draws a vector F (bass) clef anchored on the F3 line (`step = 6`).
fn draw_bass_clef(pen: &mut Shapes, metrics: &StaffMetrics, cx: f32, color: Rgb) {
    let g = metrics.line_gap;
    let y = |step: f32| metrics.bottom_line_y - step * (g * 0.5);
    let w = (g * 0.22).clamp(1.2, 4.2);

    // Bulb on the F3 line (step 6).
    let bulb_x = cx - g * 0.44;
    pen.circle((bulb_x, y(6.0)), (g * 0.30).max(1.6), color);

    // Arch up to A3 (step 8) and sweep down around to A2 (step 1).
    let curve: [FPoint; 9] = [
        FPoint::new(bulb_x, y(6.0)),
        FPoint::new(cx - g * 0.42, y(7.4)),
        FPoint::new(cx - g * 0.12, y(8.1)),
        FPoint::new(cx + g * 0.24, y(7.6)),
        FPoint::new(cx + g * 0.40, y(6.2)),
        FPoint::new(cx + g * 0.34, y(4.4)),
        FPoint::new(cx + g * 0.08, y(2.6)),
        FPoint::new(cx - g * 0.24, y(1.3)),
        FPoint::new(cx - g * 0.52, y(0.5)),
    ];
    pen.stroke(&curve, false, w, color);

    // The two F-clef dots straddling the F3 line (spaces 7 and 5).
    let dot_x = cx + g * 0.72;
    let dot_r = (g * 0.19).clamp(1.2, 3.2);
    pen.circle((dot_x, y(7.0)), dot_r, color);
    pen.circle((dot_x, y(5.0)), dot_r, color);
}

/// Draws a tilted oval notehead centered at `(cx, cy)`.
pub fn draw_notehead(
    pen: &mut Shapes,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    hollow: bool,
    color: Rgb,
) {
    const N: usize = 20;
    // Slight counterclockwise tilt (~-20 degrees), as engraved noteheads lean.
    let angle = -0.35_f32;
    let (sin_a, cos_a) = angle.sin_cos();
    let points: [FPoint; N] = std::array::from_fn(|i| {
        let t = i as f32 / N as f32 * TAU;
        let ex = rx * t.cos();
        let ey = ry * t.sin();
        FPoint::new(cx + ex * cos_a - ey * sin_a, cy + ex * sin_a + ey * cos_a)
    });
    if hollow {
        pen.stroke(&points, true, (ry * 0.45).clamp(1.2, 3.0), color);
    } else {
        pen.convex(&points, color);
    }
}

/// How thick the ring round a head being played is, in pixels: as thick as the edge of a falling
/// note being played.
const RING_W: f32 = 2.0;

/// Draws a ring in `color` round the head centered at `(cx, cy)`: an oval of the head's tilt, just
/// outside it, so the head keeps its own color inside.
fn draw_head_ring(pen: &mut Shapes, cx: f32, cy: f32, metrics: &StaffMetrics, color: Rgb) {
    const N: usize = 24;
    let angle = -0.35_f32;
    let (sin_a, cos_a) = angle.sin_cos();
    let (rx, ry) = (
        metrics.note_rx + RING_W * 0.5 + 0.5,
        metrics.note_ry + RING_W * 0.5 + 0.5,
    );
    let points: [FPoint; N] = std::array::from_fn(|i| {
        let t = i as f32 / N as f32 * TAU;
        let ex = rx * t.cos();
        let ey = ry * t.sin();
        FPoint::new(cx + ex * cos_a - ey * sin_a, cy + ex * sin_a + ey * cos_a)
    });
    pen.stroke(&points, true, RING_W, color);
}

/// Draws an accidental symbol centered at `(cx, cy)`, scaled to `metrics`.
pub fn draw_accidental(
    pen: &mut Shapes,
    acc: Accidental,
    cx: f32,
    cy: f32,
    metrics: &StaffMetrics,
    color: Rgb,
) {
    let g = metrics.line_gap;
    let thin = (g * 0.13).clamp(1.0, 2.4);
    let thick = (g * 0.22).clamp(1.3, 3.6);
    match acc {
        Accidental::Natural => {
            let dx = g * 0.20;
            pen.stroke(
                &[
                    FPoint::new(cx - dx, cy - g * 0.95),
                    FPoint::new(cx - dx, cy + g * 0.45),
                ],
                false,
                thin,
                color,
            );
            pen.stroke(
                &[
                    FPoint::new(cx + dx, cy - g * 0.45),
                    FPoint::new(cx + dx, cy + g * 0.95),
                ],
                false,
                thin,
                color,
            );
            pen.stroke(
                &[
                    FPoint::new(cx - dx, cy - g * 0.25),
                    FPoint::new(cx + dx, cy - g * 0.40),
                ],
                false,
                thick,
                color,
            );
            pen.stroke(
                &[
                    FPoint::new(cx - dx, cy + g * 0.40),
                    FPoint::new(cx + dx, cy + g * 0.25),
                ],
                false,
                thick,
                color,
            );
        }
        Accidental::Sharp => {
            let dx = g * 0.20;
            let bar_x = g * 0.42;
            let slant = g * 0.10;
            pen.stroke(
                &[
                    FPoint::new(cx - dx, cy - g * 0.85),
                    FPoint::new(cx - dx, cy + g * 0.90),
                ],
                false,
                thin,
                color,
            );
            pen.stroke(
                &[
                    FPoint::new(cx + dx, cy - g * 0.90),
                    FPoint::new(cx + dx, cy + g * 0.85),
                ],
                false,
                thin,
                color,
            );
            pen.stroke(
                &[
                    FPoint::new(cx - bar_x, cy - g * 0.22 + slant),
                    FPoint::new(cx + bar_x, cy - g * 0.22 - slant),
                ],
                false,
                thick,
                color,
            );
            pen.stroke(
                &[
                    FPoint::new(cx - bar_x, cy + g * 0.28 + slant),
                    FPoint::new(cx + bar_x, cy + g * 0.28 - slant),
                ],
                false,
                thick,
                color,
            );
        }
        Accidental::Flat => {
            draw_flat_at(pen, cx, cy, g, thin, color);
        }
        Accidental::DoubleFlat => {
            draw_flat_at(pen, cx - g * 0.24, cy, g, thin, color);
            draw_flat_at(pen, cx + g * 0.24, cy, g, thin, color);
        }
        Accidental::DoubleSharp => {
            let r = g * 0.34;
            pen.stroke(
                &[FPoint::new(cx - r, cy - r), FPoint::new(cx + r, cy + r)],
                false,
                thick,
                color,
            );
            pen.stroke(
                &[FPoint::new(cx - r, cy + r), FPoint::new(cx + r, cy - r)],
                false,
                thick,
                color,
            );
        }
    }
}

/// Draws `key`'s sharps or flats on `clef`'s staff, the first centered half a glyph right of `x0`
/// (where the clef ends), in the standard order and places ([`KeySignature::glyphs`]). It takes
/// [`StaffMetrics::key_signature_width`] from `x0`.
pub fn draw_key_signature(
    pen: &mut Shapes,
    metrics: &StaffMetrics,
    clef: Clef,
    key: KeySignature,
    x0: f32,
    color: Rgb,
) {
    let w = metrics.key_glyph_width();
    for (i, (acc, step)) in key.glyphs(clef).enumerate() {
        let cx = x0 + w * (i as f32 + 0.5);
        draw_accidental(pen, acc, cx, metrics.y_for_step(step), metrics, color);
    }
}

/// Draws a time signature, `numerator` over `denominator`, on `metrics`' staff from `x0`, at
/// `scale` of its full size ([`StaffMetrics::MIN_TIME_SCALE`] to 1): the upper number centered
/// between the top and middle lines, the lower between the middle and bottom lines, each
/// centered on the wider; at full size each fills its two spaces. It takes
/// [`StaffMetrics::time_signature_width`] from `x0`.
pub fn draw_time_signature(
    pen: &mut Shapes,
    metrics: &StaffMetrics,
    (numerator, denominator): (u8, u8),
    x0: f32,
    scale: f32,
    color: Rgb,
) {
    let s = scale.clamp(StaffMetrics::MIN_TIME_SCALE, 1.0);
    let (upper, lower) = (numerator.to_string(), denominator.to_string());
    let wide = metrics.time_number_width(upper.len().max(lower.len())) * s;
    for (number, middle_step) in [(upper, 6), (lower, 2)] {
        let left = x0 + (wide - metrics.time_number_width(number.len()) * s) * 0.5;
        let top = metrics.y_for_step(middle_step) - metrics.line_gap * s;
        for (i, digit) in number.bytes().enumerate() {
            let dx = i as f32 * (metrics.time_digit_width() + metrics.line_gap * 0.15) * s;
            draw_time_digit(pen, metrics, digit - b'0', (left + dx, top), s, color);
        }
    }
}

/// Draws `digit`, 0 to 9, as a time signature has it: bold, two line gaps tall and a
/// [`StaffMetrics::time_digit_width`] wide at `scale` 1, its top left at `(x, y)`.
pub(crate) fn draw_time_digit(
    pen: &mut Shapes,
    metrics: &StaffMetrics,
    digit: u8,
    (x, y): (f32, f32),
    scale: f32,
    color: Rgb,
) {
    let g = metrics.line_gap * scale;
    let thick = (g * 0.34).max(1.5);
    // The strokes' middles stay inside the box by half their thickness.
    let (w, h) = (metrics.time_digit_width() * scale - thick, g * 2.0 - thick);
    let (x, y) = (x + thick * 0.5, y + thick * 0.5);
    let at = |(u, v): (f32, f32)| FPoint::new(x + u * w, y + v * h);
    for (points, closed) in time_digit_strokes(digit) {
        let points: Vec<FPoint> = points.into_iter().map(at).collect();
        pen.stroke(&points, closed, thick, color);
    }
}

/// An arc of the ellipse centered at `(cx, cy)` with radii `rx` and `ry`, from `a0` to `a1`
/// degrees counterclockwise from the right as the eye sees it (up the screen is up), in a box
/// from 0 to 1 either way, down the screen for the second.
fn arc((cx, cy): (f32, f32), (rx, ry): (f32, f32), (a0, a1): (f32, f32)) -> Vec<(f32, f32)> {
    const N: usize = 20;
    (0..=N)
        .map(|i| {
            let a = (a0 + (a1 - a0) * i as f32 / N as f32).to_radians();
            (cx + rx * a.cos(), cy - ry * a.sin())
        })
        .collect()
}

/// The strokes of a time signature's `digit` in a box from 0 to 1 either way, each with whether
/// it closes on itself.
fn time_digit_strokes(digit: u8) -> Vec<(Vec<(f32, f32)>, bool)> {
    let open = |p: Vec<(f32, f32)>| (p, false);
    let ring = |c, r| (arc(c, r, (0.0, 360.0)), true);
    match digit {
        0 => vec![ring((0.5, 0.5), (0.44, 0.5))],
        1 => vec![
            open(vec![(0.18, 0.22), (0.55, 0.0), (0.55, 1.0)]),
            open(vec![(0.22, 1.0), (0.88, 1.0)]),
        ],
        2 => {
            let mut p = arc((0.5, 0.28), (0.42, 0.28), (160.0, -35.0));
            p.extend([(0.04, 1.0), (0.96, 1.0)]);
            vec![open(p)]
        }
        3 => {
            let mut p = arc((0.5, 0.25), (0.38, 0.25), (155.0, -90.0));
            p.extend(arc((0.5, 0.74), (0.44, 0.26), (90.0, -155.0)));
            vec![open(p)]
        }
        4 => vec![open(vec![
            (0.72, 1.0),
            (0.72, 0.0),
            (0.02, 0.68),
            (0.98, 0.68),
        ])],
        5 => {
            let mut p = vec![(0.9, 0.0), (0.2, 0.0), (0.14, 0.45)];
            p.extend(arc((0.5, 0.68), (0.44, 0.32), (140.0, -145.0)));
            vec![open(p)]
        }
        6 => vec![
            open(arc((0.52, 0.55), (0.44, 0.55), (60.0, 190.0))),
            ring((0.5, 0.72), (0.44, 0.28)),
        ],
        7 => vec![open(vec![(0.02, 0.0), (0.98, 0.0), (0.4, 1.0)])],
        8 => vec![
            ring((0.5, 0.25), (0.36, 0.25)),
            ring((0.5, 0.74), (0.44, 0.26)),
        ],
        _ => vec![
            ring((0.5, 0.28), (0.44, 0.28)),
            open(arc((0.48, 0.45), (0.44, 0.55), (10.0, -120.0))),
        ],
    }
}

/// Draws a grand staff's brace, from the treble's top line to the bass's bottom line, in the
/// [`GrandStaffMetrics::brace_width`] left of `x1` (where the staves start).
pub fn draw_brace(pen: &mut Shapes, grand: &GrandStaffMetrics, x1: f32, color: Rgb) {
    const N: usize = 48;
    let top = grand.top_y();
    let bottom = grand.bottom_y();
    let h = bottom - top;
    if h <= 0.0 {
        return;
    }
    let bw = grand.brace_width() * 0.8;
    let x_left = x1 - grand.brace_width();
    let thick = bw * 0.42;
    let thin = (grand.treble.line_w * 0.8).max(1.0);
    // Along the brace, `s` runs from 0 at its middle point to 1 at either tip: the curve leaves
    // the point quickly, runs straight, and turns right at the tips; it is thickest between.
    let edge = |i: usize| {
        let t = i as f32 / N as f32;
        let s = (2.0 * t - 1.0).abs();
        let reach = (s / 0.2).min(1.0) * std::f32::consts::FRAC_PI_2;
        let x = x_left + bw * (0.55 * reach.sin() + 0.45 * ((s - 0.6).max(0.0) / 0.4).powi(2));
        let w = thin + (thick - thin) * (std::f32::consts::PI * s).sin().max(0.0).powf(0.6);
        (x, top + h * t, w * 0.5)
    };
    let mut prev = edge(0);
    for i in 1..=N {
        let next = edge(i);
        let quad = [
            FPoint::new(prev.0 - prev.2, prev.1),
            FPoint::new(prev.0 + prev.2, prev.1),
            FPoint::new(next.0 + next.2, next.1),
            FPoint::new(next.0 - next.2, next.1),
        ];
        pen.convex(&quad, color);
        prev = next;
    }
}

fn draw_flat_at(pen: &mut Shapes, cx: f32, cy: f32, g: f32, thin: f32, color: Rgb) {
    let sx = cx - g * 0.18;
    // Vertical stem rising above the notehead.
    pen.stroke(
        &[
            FPoint::new(sx, cy - g * 1.15),
            FPoint::new(sx, cy + g * 0.42),
        ],
        false,
        thin,
        color,
    );
    // Rounded belly centered on `cy`.
    let belly: [FPoint; 6] = [
        FPoint::new(sx, cy - g * 0.10),
        FPoint::new(sx + g * 0.26, cy - g * 0.32),
        FPoint::new(sx + g * 0.46, cy - g * 0.14),
        FPoint::new(sx + g * 0.42, cy + g * 0.12),
        FPoint::new(sx + g * 0.20, cy + g * 0.34),
        FPoint::new(sx, cy + g * 0.42),
    ];
    pen.stroke(&belly, false, (thin * 1.15).max(1.2), color);
}

/// Draws a laid-out [`ClusterLayout`]: ledger lines, stem/flag, noteheads, augmentation dots, and
/// accidentals.
pub fn draw_cluster(
    pen: &mut Shapes,
    metrics: &StaffMetrics,
    layout: &ClusterLayout,
    style: &StaffStyle,
) {
    let lh = metrics.line_w;
    for ledger in &layout.ledgers {
        pen.rect(
            FRect::new(ledger.x0, ledger.y - lh * 0.5, ledger.x1 - ledger.x0, lh),
            style.ledger_color,
        );
    }
    let stem_color = style
        .stem_color
        .or_else(|| layout.notes.first().map(|n| n.color))
        .unwrap_or(style.clef_color);
    if let Some(stem) = layout.stem {
        let sw = (metrics.line_gap * 0.14).clamp(1.2, 2.6);
        pen.stroke(
            &[
                FPoint::new(stem.x, stem.base_y),
                FPoint::new(stem.x, stem.tip_y),
            ],
            false,
            sw,
            stem_color,
        );
        // Each flag hangs from the tip, the next half a gap further toward the heads.
        let g = metrics.line_gap;
        let dir = if stem.up { 1.0 } else { -1.0 };
        for i in 0..stem.flags {
            let y = stem.tip_y + dir * g * 0.5 * f32::from(i);
            let flag: [FPoint; 4] = [
                FPoint::new(stem.x, y),
                FPoint::new(stem.x + g * 0.55, y + dir * g * 0.55),
                FPoint::new(stem.x + g * 0.72, y + dir * g * 1.15),
                FPoint::new(stem.x + g * 0.42, y + dir * g * 1.65),
            ];
            pen.stroke(&flag, false, (sw * 1.15).max(1.5), stem_color);
        }
    }
    for note in &layout.notes {
        draw_notehead(
            pen,
            note.x,
            note.y,
            metrics.note_rx,
            metrics.note_ry,
            note.hollow,
            note.color,
        );
        if let Some(ring) = note.ring {
            draw_head_ring(pen, note.x, note.y, metrics, ring);
        }
        if let Some((acc, ax)) = note.accidental {
            let color = style.accidental_color.unwrap_or(note.color);
            draw_accidental(pen, acc, ax, note.y, metrics, color);
        }
    }
    if !layout.dots.is_empty() {
        let dot_r = (metrics.line_gap * 0.19).clamp(1.3, 3.0);
        for &(dx, dy) in &layout.dots {
            pen.circle((dx, dy), dot_r, stem_color);
        }
    }
}

/// A piece of a rest's shape, in line gaps from the rest's middle on the staff's middle line,
/// down the screen positive.
#[derive(Debug, Clone, PartialEq)]
enum RestPart {
    /// A filled box, its left, top, right and bottom.
    Block(f32, f32, f32, f32),
    /// A line through these points, this thick.
    Line(Vec<(f32, f32)>, f32),
    /// A filled round, its middle and radius.
    Blob((f32, f32), f32),
}

/// How far the slanted stem of an eighth rest and shorter moves left for each line gap down.
const REST_SLANT: f32 = 0.25;

/// The shape of a rest of `value`, as printed music draws it: a whole rest a block hanging from
/// the fourth line, a half rest a block sitting on the middle line, a quarter rest a zigzag over
/// the middle of the staff, and an eighth rest and shorter a slanted stem with a hook for each
/// flag the note value has. A dotted value has its dot in the space over the middle line.
fn rest_parts(value: Duration) -> Vec<RestPart> {
    let mut parts = match value {
        Duration::Whole => vec![RestPart::Block(-0.6, -1.0, 0.6, -0.5)],
        Duration::DottedHalf | Duration::Half => vec![RestPart::Block(-0.6, -0.5, 0.6, 0.0)],
        Duration::DottedQuarter | Duration::Quarter => vec![
            RestPart::Line(vec![(-0.22, -1.5), (0.22, -0.85)], 0.2),
            RestPart::Line(vec![(0.22, -0.85), (-0.18, -0.2)], 0.4),
            RestPart::Line(
                vec![
                    (-0.18, -0.2),
                    (0.24, 0.4),
                    (-0.06, 0.34),
                    (-0.26, 0.58),
                    (-0.14, 0.86),
                    (0.06, 1.0),
                ],
                0.2,
            ),
        ],
        _ => {
            let n = value.flags().max(1);
            let extra = f32::from(n - 1);
            let (tx, ty) = (0.3 + 0.12 * extra, -0.6 - 0.5 * extra);
            let by = ty + 1.6 + extra;
            let mut parts = vec![RestPart::Line(
                vec![(tx, ty), (tx - REST_SLANT * (by - ty), by)],
                0.16,
            )];
            for i in 0..n {
                let y = ty + f32::from(i);
                let x = tx - REST_SLANT * (y - ty);
                parts.push(RestPart::Blob((x - 0.62, y + 0.08), 0.18));
                parts.push(RestPart::Line(
                    vec![(x - 0.66, y + 0.2), (x - 0.32, y + 0.26), (x, y)],
                    0.14,
                ));
            }
            parts
        }
    };
    if value.is_dotted() {
        let right = rest_reach(&parts).1;
        parts.push(RestPart::Blob((right + 0.4, -0.5), 0.17));
    }
    parts
}

/// How far `parts` reach left and right of the rest's middle, in line gaps, their thickness in.
fn rest_reach(parts: &[RestPart]) -> (f32, f32) {
    parts.iter().fold((0.0_f32, 0.0_f32), |(lo, hi), part| {
        let (a, b) = match part {
            RestPart::Block(x0, _, x1, _) => (*x0, *x1),
            RestPart::Line(points, w) => points.iter().fold((f32::MAX, f32::MIN), |(a, b), p| {
                (a.min(p.0 - w * 0.5), b.max(p.0 + w * 0.5))
            }),
            RestPart::Blob((x, _), r) => (x - r, x + r),
        };
        (lo.min(a), hi.max(b))
    })
}

/// How far a rest of `value` reaches left and right of the x it is drawn at, in pixels on
/// `metrics`' staff: its room, so nothing else is drawn over it.
#[must_use]
pub fn rest_extent(metrics: &StaffMetrics, value: Duration) -> (f32, f32) {
    let (lo, hi) = rest_reach(&rest_parts(value));
    (lo * metrics.line_gap, hi * metrics.line_gap)
}

/// How far a rest of `value` reaches above and below the staff step it stands on, in pixels on
/// `metrics`' staff, down the screen positive: the first negative.
#[must_use]
pub fn rest_height(metrics: &StaffMetrics, value: Duration) -> (f32, f32) {
    let (top, bottom) = rest_parts(value)
        .iter()
        .fold((0.0_f32, 0.0_f32), |(top, bottom), part| {
            let (a, b) = match part {
                RestPart::Block(_, y0, _, y1) => (*y0, *y1),
                RestPart::Line(points, w) => {
                    points.iter().fold((f32::MAX, f32::MIN), |(a, b), p| {
                        (a.min(p.1 - w * 0.5), b.max(p.1 + w * 0.5))
                    })
                }
                RestPart::Blob((_, y), r) => (y - r, y + r),
            };
            (top.min(a), bottom.max(b))
        });
    (top * metrics.line_gap, bottom * metrics.line_gap)
}

/// Draws a rest of `value` ([`rest_parts`]) centered at `cx` on `metrics`' staff, its middle on
/// `step`: the middle line, 4, where it stands unless something there moves it.
pub fn draw_rest(
    pen: &mut Shapes,
    metrics: &StaffMetrics,
    value: Duration,
    (cx, step): (f32, i32),
    color: Rgb,
) {
    let g = metrics.line_gap;
    let mid = metrics.y_for_step(step);
    let at = |(x, y): (f32, f32)| FPoint::new(cx + x * g, mid + y * g);
    for part in rest_parts(value) {
        match part {
            RestPart::Block(x0, y0, x1, y1) => {
                let (a, b) = (at((x0, y0)), at((x1, y1)));
                pen.rect(FRect::new(a.x, a.y, b.x - a.x, b.y - a.y), color);
            }
            RestPart::Line(points, w) => {
                let points: Vec<FPoint> = points.into_iter().map(at).collect();
                pen.stroke(&points, false, (w * g).max(1.2), color);
            }
            RestPart::Blob(c, r) => {
                let c = at(c);
                pen.circle((c.x, c.y), (r * g).max(1.3), color);
            }
        }
    }
}

/// Draws `beams` ([`crate::beam`]), each a bar as thick as it says measured upright, in its
/// color or the style's stem color.
pub fn draw_beams(pen: &mut Shapes, beams: &[Beam], style: &StaffStyle) {
    for beam in beams {
        let color = style.stem_color.unwrap_or(beam.color);
        let h = beam.thickness * 0.5;
        let ((x0, y0), (x1, y1)) = (beam.from, beam.to);
        pen.convex(
            &[
                FPoint::new(x0, y0 - h),
                FPoint::new(x1, y1 - h),
                FPoint::new(x1, y1 + h),
                FPoint::new(x0, y0 + h),
            ],
            color,
        );
    }
}

/// Draws each labeled note's name to the right of `layout`, staggering close neighbors into
/// columns so every chord tone stays readable without overlapping, and skipping any label that
/// falls outside `bounds`.
pub fn draw_cluster_labels(
    canvas: &mut WindowCanvas,
    font: &Text,
    metrics: &StaffMetrics,
    layout: &ClusterLayout,
    bounds: FRect,
) -> Result<(), sdl3::Error> {
    let line_h = font.line_height();
    let base_x = layout.max_x + metrics.line_gap * 0.45;
    // Each column tracks `(right_edge_x, vec_of_drawn_ys)` so labels within `line_h * 0.85`
    // vertically step into the next column right rather than vanishing.
    let mut cols: Vec<(f32, Vec<f32>)> = Vec::new();
    for note in &layout.notes {
        let Some(label) = note.label.as_deref() else {
            continue;
        };
        let w = font.width(label);
        let y =
            (note.y - line_h * 0.5).clamp(bounds.y, (bounds.y + bounds.h - line_h).max(bounds.y));
        if y < bounds.y || y + line_h > bounds.y + bounds.h {
            continue;
        }
        let col = cols
            .iter()
            .position(|(_, ys)| ys.iter().all(|&py| (py - y).abs() >= line_h * 0.85));
        let (x, idx) = match col {
            Some(i) => {
                let x = if i == 0 { base_x } else { cols[i - 1].0 + 4.0 };
                (x, i)
            }
            None => {
                let x = cols.last().map_or(base_x, |(rx, _)| *rx + 4.0);
                cols.push((x + w, Vec::new()));
                (x, cols.len() - 1)
            }
        };
        if x + w > bounds.x + bounds.w {
            continue;
        }
        cols[idx].0 = cols[idx].0.max(x + w);
        cols[idx].1.push(y);
        let (r, g, b) = note.color;
        font.draw(canvas, label, x, y, Color::RGB(r, g, b))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_time_digit_stays_in_its_box() {
        for digit in 0..=9 {
            let strokes = time_digit_strokes(digit);
            assert!(!strokes.is_empty(), "{digit} has strokes");
            for (u, v) in strokes.into_iter().flat_map(|(p, _)| p) {
                assert!(
                    (-0.001..=1.001).contains(&u) && (-0.001..=1.001).contains(&v),
                    "{digit} reaches ({u}, {v})"
                );
            }
        }
    }

    #[test]
    fn every_rest_stays_on_the_staff_and_in_its_room() {
        for value in Duration::ALL {
            let parts = rest_parts(value);
            assert!(!parts.is_empty(), "{value:?} has a shape");
            // Points, in line gaps from the middle line: the staff runs from -2 to 2.
            let points: Vec<(f32, f32)> = parts
                .iter()
                .flat_map(|p| match p {
                    RestPart::Block(x0, y0, x1, y1) => vec![(*x0, *y0), (*x1, *y1)],
                    RestPart::Line(points, _) => points.clone(),
                    RestPart::Blob(c, _) => vec![*c],
                })
                .collect();
            let (lo, hi) = rest_reach(&parts);
            for (x, y) in points {
                assert!((-2.5..=2.5).contains(&y), "{value:?} reaches {y}");
                assert!((lo..=hi).contains(&x), "{value:?} at {x} is in its room");
            }
            // No rest is wider than two line gaps, nor narrower than half of one.
            assert!(
                hi - lo <= 2.2 && hi - lo >= 0.5,
                "{value:?} is {} wide",
                hi - lo
            );
        }
        // A whole rest hangs under the fourth line, a half rest sits on the middle one.
        assert_eq!(
            rest_parts(Duration::Whole),
            vec![RestPart::Block(-0.6, -1.0, 0.6, -0.5)]
        );
        assert_eq!(
            rest_parts(Duration::Half),
            vec![RestPart::Block(-0.6, -0.5, 0.6, 0.0)]
        );
        // A dotted rest is wider by its dot, which stands to its right.
        let m = StaffMetrics::with_line_gap(100.0, 10.0);
        let (_, plain) = rest_extent(&m, Duration::Half);
        let (_, dotted) = rest_extent(&m, Duration::DottedHalf);
        assert!(dotted > plain + 3.0);
        // A hook for each flag: the shorter the value, the taller the rest.
        let tall = |v| rest_parts(v).len();
        assert!(tall(Duration::Eighth) < tall(Duration::Sixteenth));
        assert!(tall(Duration::Sixteenth) < tall(Duration::ThirtySecond));
    }

    #[test]
    fn a_time_signature_is_as_wide_as_its_wider_number() {
        let m = StaffMetrics::with_line_gap(100.0, 10.0);
        assert_eq!(
            m.time_signature_width(4, 4, 1.0),
            m.time_signature_width(6, 8, 1.0)
        );
        assert!(m.time_signature_width(12, 8, 1.0) > m.time_signature_width(6, 8, 1.0));
        assert_eq!(
            m.time_signature_width(3, 16, 1.0),
            m.time_signature_width(12, 8, 1.0)
        );
    }

    #[test]
    fn a_smaller_time_signature_takes_less_room_down_to_its_least() {
        let m = StaffMetrics::with_line_gap(100.0, 10.0);
        let full = m.time_signature_width(4, 4, 1.0);
        assert!((m.time_signature_width(4, 4, 0.75) - full * 0.75).abs() < 0.01);
        let least = m.time_signature_width(4, 4, StaffMetrics::MIN_TIME_SCALE);
        assert_eq!(m.time_signature_width(4, 4, 0.1), least);
        assert_eq!(m.time_signature_width(4, 4, 2.0), full);
    }
}
