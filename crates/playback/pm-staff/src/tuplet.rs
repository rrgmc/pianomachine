//! The mark of a tuplet: its number, with a bracket where no beam says which notes it takes.

use sdl3::render::FPoint;
use sm_ui::{Rgb, Shapes};

use crate::draw::draw_time_digit;
use crate::layout::{Beam, ClusterLayout, StaffMetrics};

/// How tall a tuplet's number is, of a time signature's digit: a little over a line gap.
const NUMBER_SCALE: f32 = 0.6;

/// How much room, in line gaps, the number keeps from what it stands over.
const CLEARANCE_GAPS: f32 = 0.25;

/// A tuplet's mark, placed: its number, over or under its notes and clear of the staff's lines.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tuplet {
    /// How many notes take the room of a simpler count: 3 for a triplet.
    pub number: u8,
    /// The left end of what it takes in.
    pub x0: f32,
    /// The right end of what it takes in.
    pub x1: f32,
    /// The number's middle, and the bracket's line.
    pub y: f32,
    /// Whether it stands over its notes, on the side of upward stems, rather than under them.
    pub over: bool,
    /// Whether it has a bracket: not when one beam joins all its notes, which says the same.
    pub bracket: bool,
}

impl Tuplet {
    /// Places the mark of a tuplet of `number` on `clusters`, its notes left to right, and
    /// `rests`, each the box of a rest in it: left, top, right and bottom. It goes on the side
    /// most stems point to, past them all and outside the staff's lines. `beams` are those on its
    /// staff: a bracket is left out when they join every note and it has no rest. `None` with
    /// nothing in it.
    #[must_use]
    pub fn place(
        metrics: &StaffMetrics,
        number: u8,
        clusters: &[&ClusterLayout],
        rests: &[[f32; 4]],
        beams: &[Beam],
    ) -> Option<Self> {
        let stems = || clusters.iter().filter_map(|c| c.stem);
        let ups = stems().filter(|s| s.up).count();
        let over = ups * 2 >= stems().count();
        let ry = metrics.note_ry;
        // The box of each: left, top, right, bottom.
        let heads = clusters.iter().flat_map(|c| {
            c.notes.iter().map(move |n| {
                let tip = c.stem.map_or(n.y, |s| s.tip_y);
                [
                    n.x - metrics.note_rx,
                    tip.min(n.y - ry),
                    n.x + metrics.note_rx,
                    tip.max(n.y + ry),
                ]
            })
        });
        let [x0, top, x1, bottom] = heads.chain(rests.iter().copied()).reduce(|a, b| {
            [
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[2].max(b[2]),
                a[3].max(b[3]),
            ]
        })?;
        let g = metrics.line_gap;
        let away = g * (CLEARANCE_GAPS + NUMBER_SCALE);
        let y = if over {
            top.min(metrics.top_line_y) - away
        } else {
            bottom.max(metrics.bottom_line_y) + away
        };
        // A beam runs from stem to stem, one piece between each two neighbors.
        let joined = |a: &ClusterLayout, b: &ClusterLayout| {
            let (Some(a), Some(b)) = (a.stem, b.stem) else {
                return false;
            };
            beams
                .iter()
                .any(|m| (m.from.0 - a.x).abs() < 0.5 && (m.to.0 - b.x).abs() < 0.5)
        };
        let beamed = rests.is_empty()
            && clusters.len() > 1
            && clusters.windows(2).all(|w| joined(w[0], w[1]));
        Some(Self {
            number,
            x0,
            x1,
            y,
            over,
            bracket: !beamed,
        })
    }
}

/// Draws `tuplet`: its number in its middle and, where it has one, its bracket either side of the
/// number, its ends turned toward the notes.
pub fn draw_tuplet(pen: &mut Shapes, metrics: &StaffMetrics, tuplet: &Tuplet, color: Rgb) {
    let g = metrics.line_gap;
    let digits = tuplet.number.to_string();
    let wide = metrics.time_number_width(digits.len()) * NUMBER_SCALE;
    let left = (tuplet.x0 + tuplet.x1 - wide) * 0.5;
    for (i, digit) in digits.bytes().enumerate() {
        let dx = i as f32 * (metrics.time_digit_width() + g * 0.15) * NUMBER_SCALE;
        let at = (left + dx, tuplet.y - g * NUMBER_SCALE);
        draw_time_digit(pen, metrics, digit - b'0', at, NUMBER_SCALE, color);
    }
    if !tuplet.bracket {
        return;
    }
    let hook = g * if tuplet.over { 0.5 } else { -0.5 };
    let thick = (g * 0.12).max(1.0);
    for (end, inner) in [
        (tuplet.x0, left - g * 0.3),
        (tuplet.x1, left + wide + g * 0.3),
    ] {
        // Too narrow for a line beside the number: its end alone.
        let inner = if end == tuplet.x0 {
            inner.max(end)
        } else {
            inner.min(end)
        };
        let points = [
            FPoint::new(end, tuplet.y + hook),
            FPoint::new(end, tuplet.y),
            FPoint::new(inner, tuplet.y),
        ];
        let points = if inner == end {
            &points[..2]
        } else {
            &points[..]
        };
        pen.stroke(points, false, thick, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{Duration, NoteHead, beam};
    use crate::pitch::{Accidental, Clef, Letter, SpelledPitch};

    fn eighth(m: &StaffMetrics, x: f32, octave: i8) -> ClusterLayout {
        let pitch = SpelledPitch::new(Letter::C, Accidental::Natural, octave);
        let notes = [NoteHead::filled(pitch, (100, 170, 240))];
        ClusterLayout::layout_with_duration(m, Clef::Treble, x, &notes, Some(Duration::Eighth))
    }

    #[test]
    fn a_beamed_triplet_has_its_number_alone_and_another_a_bracket() {
        let m = StaffMetrics::with_line_gap(100.0, 10.0);
        let mut run = [0.0, 30.0, 60.0].map(|x| eighth(&m, x, 4));
        let place = |run: &[ClusterLayout], rests: &[[f32; 4]], beams: &[Beam]| {
            let run: Vec<&ClusterLayout> = run.iter().collect();
            Tuplet::place(&m, 3, &run, rests, beams).expect("a mark")
        };
        assert!(place(&run, &[], &[]).bracket, "flags alone");
        let beams = beam(&m, &mut run, None);
        assert!(!place(&run, &[], &beams).bracket);
        assert!(place(&run[..1], &[], &beams).bracket, "one note");
        // A rest after the notes is in it, so the beam does not say it all.
        let with_rest = place(&run, &[[85.0, 70.0, 95.0, 90.0]], &beams);
        assert!(with_rest.bracket);
        assert_eq!(with_rest.x1, 95.0);
        assert_eq!(Tuplet::place(&m, 3, &[], &[], &[]), None);
    }

    #[test]
    fn a_mark_stands_past_the_stems_and_outside_the_lines() {
        let m = StaffMetrics::with_line_gap(100.0, 10.0);
        // C4, under the staff: stems up, the mark over the staff. C6: stems down, under it.
        for (octave, over) in [(4, true), (6, false)] {
            let note = eighth(&m, 0.0, octave);
            let mark = Tuplet::place(&m, 3, &[&note], &[], &[]).expect("a mark");
            assert_eq!(mark.over, over);
            let tip = note.stem.expect("a stem").tip_y;
            let half = m.line_gap * NUMBER_SCALE;
            if over {
                assert!(mark.y + half < tip.min(m.top_line_y));
            } else {
                assert!(mark.y - half > tip.max(m.bottom_line_y));
            }
        }
    }
}
