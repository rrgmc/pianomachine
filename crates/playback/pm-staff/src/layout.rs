//! Pure-math layout for five-line staves, note clusters, second-interval offsets, accidental
//! staggering, and ledger lines. No SDL window is required, so layout is unit-tested directly.

use pm_ui::Rgb;
use sdl3::render::FRect;

use crate::pitch::{Accidental, Clef, SpelledPitch};

/// A note to place on a staff.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteHead {
    /// Spelled pitch (determines vertical staff step and accidental).
    pub pitch: SpelledPitch,
    /// Notehead fill/stroke color.
    pub color: Rgb,
    /// When `true`, drawn as a hollow oval (half/whole notehead); when `false`, filled.
    pub hollow: bool,
    /// Optional short label (such as `"C"` or `"F#"`), drawn beside the notehead when shown.
    pub label: Option<String>,
}

impl NoteHead {
    /// Creates a filled notehead with no label.
    #[must_use]
    pub const fn filled(pitch: SpelledPitch, color: Rgb) -> Self {
        Self {
            pitch,
            color,
            hollow: false,
            label: None,
        }
    }
}

/// Vertical scale and proportions of a five-line staff.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StaffMetrics {
    /// Distance in pixels between two adjacent staff lines (two diatonic steps).
    pub line_gap: f32,
    /// Y coordinate of the bottom staff line (`staff_step == 0`).
    pub bottom_line_y: f32,
    /// Y coordinate of the top staff line (`staff_step == 8`).
    pub top_line_y: f32,
    /// Horizontal radius of a notehead oval.
    pub note_rx: f32,
    /// Vertical radius of a notehead oval.
    pub note_ry: f32,
    /// Thickness of staff and ledger lines.
    pub line_w: f32,
}

impl StaffMetrics {
    /// Smallest staff line spacing used when fitting a compact card.
    pub const MIN_LINE_GAP: f32 = 3.5;
    /// Largest staff line spacing used when fitting a tall foot staff.
    pub const MAX_LINE_GAP: f32 = 24.0;

    /// Builds metrics from an explicit `bottom_line_y` and `line_gap`.
    #[must_use]
    pub fn with_line_gap(bottom_line_y: f32, line_gap: f32) -> Self {
        let line_gap = line_gap.max(1.0);
        Self {
            line_gap,
            bottom_line_y,
            top_line_y: bottom_line_y - 4.0 * line_gap,
            note_rx: line_gap * 0.62,
            note_ry: line_gap * 0.44,
            line_w: (line_gap * 0.11).clamp(1.0, 2.2),
        }
    }

    /// Fits a five-line staff vertically inside `rect` with room for notes spanning
    /// `step_min..=step_max` (always keeping at least the five lines `0..=8` plus clef margin).
    #[must_use]
    pub fn from_rect(rect: FRect, step_min: i32, step_max: i32) -> Self {
        let lo = step_min.min(0);
        let hi = step_max.max(8);
        // Reserve ~1.45 line gaps above and below for clef curls, ledger lines and notehead radii.
        let pad_gaps = 1.45;
        let span_gaps = (hi - lo) as f32 * 0.5 + 2.0 * pad_gaps;
        let line_gap = (rect.h / span_gaps).clamp(Self::MIN_LINE_GAP, Self::MAX_LINE_GAP);
        let content_h = (hi - lo) as f32 * 0.5 * line_gap;
        let center_y = rect.y + rect.h * 0.5;
        // Midpoint of [lo..=hi] sits at `center_y`:
        // y(step) = bottom_line_y - step * (line_gap / 2)
        // => bottom_line_y = center_y + ((lo + hi) / 2) * (line_gap / 2)
        let mid_step = (lo + hi) as f32 * 0.5;
        let _ = content_h;
        let bottom_line_y = center_y + mid_step * (line_gap * 0.5);
        Self::with_line_gap(bottom_line_y, line_gap)
    }

    /// Y coordinate for `step` (`0` = bottom line, `8` = top line; higher pitches have smaller Y).
    #[must_use]
    pub fn y_for_step(&self, step: i32) -> f32 {
        self.bottom_line_y - step as f32 * (self.line_gap * 0.5)
    }

    /// Horizontal width needed to draw a clef on the left of the staff.
    #[must_use]
    pub fn clef_width(&self) -> f32 {
        self.line_gap * 2.5
    }

    /// Horizontal width of one accidental column.
    #[must_use]
    pub fn accidental_width(&self) -> f32 {
        self.line_gap * 0.95
    }
}

/// A laid-out notehead inside a [`ClusterLayout`].
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedNote {
    /// Staff step relative to the clef's bottom line.
    pub step: i32,
    /// Center X of the notehead.
    pub x: f32,
    /// Center Y of the notehead.
    pub y: f32,
    /// `true` when offset to the right because of a second interval below.
    pub offset_right: bool,
    /// Accidental to draw, if altered, with its center X coordinate.
    pub accidental: Option<(Accidental, f32)>,
    /// Notehead color.
    pub color: Rgb,
    /// Hollow or filled.
    pub hollow: bool,
    /// Optional label.
    pub label: Option<String>,
}

/// A horizontal ledger line above or below the five-line staff.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LedgerLine {
    /// Even staff step (`<= -2` or `>= 10`).
    pub step: i32,
    /// Y coordinate of the ledger line.
    pub y: f32,
    /// Left X coordinate.
    pub x0: f32,
    /// Right X coordinate.
    pub x1: f32,
}

/// A simultaneous stack of notes laid out at a single horizontal anchor.
#[derive(Debug, Clone, PartialEq)]
pub struct ClusterLayout {
    /// Placed notes, ordered bottom-to-top by staff step.
    pub notes: Vec<PlacedNote>,
    /// Ledger lines needed above or below the staff.
    pub ledgers: Vec<LedgerLine>,
    /// Leftmost X coordinate occupied by accidentals or noteheads.
    pub min_x: f32,
    /// Rightmost X coordinate occupied by noteheads.
    pub max_x: f32,
}

impl ClusterLayout {
    /// Lays out a simultaneous chord or single note centered at `center_x` on `clef`.
    ///
    /// Handles second-interval horizontal offsetting (alternating right on adjacent diatonic
    /// steps), accidental column staggering (keeping accidentals within five staff steps apart),
    /// and ledger lines for notes outside `0..=8`.
    #[must_use]
    pub fn layout(metrics: &StaffMetrics, clef: Clef, center_x: f32, notes: &[NoteHead]) -> Self {
        if notes.is_empty() {
            return Self {
                notes: Vec::new(),
                ledgers: Vec::new(),
                min_x: center_x,
                max_x: center_x,
            };
        }

        // Sort bottom-to-top by staff step, preserving pitch order on ties.
        let mut sorted: Vec<(i32, &NoteHead)> = notes
            .iter()
            .map(|n| (n.pitch.staff_step(clef), n))
            .collect();
        sorted.sort_by_key(|(step, n)| (*step, n.pitch.accidental));

        let offset_dx = metrics.note_rx * 1.85;
        let mut placed: Vec<PlacedNote> = Vec::with_capacity(sorted.len());
        let mut prev_step: Option<i32> = None;
        let mut prev_offset = false;

        for (step, note) in sorted {
            let offset_right = prev_step.is_some_and(|p| step - p == 1 && !prev_offset);
            let x = if offset_right {
                center_x + offset_dx
            } else {
                center_x
            };
            let y = metrics.y_for_step(step);
            placed.push(PlacedNote {
                step,
                x,
                y,
                offset_right,
                accidental: None,
                color: note.color,
                hollow: note.hollow,
                label: note.label.clone(),
            });
            prev_step = Some(step);
            prev_offset = offset_right;
        }

        // Assign accidental columns top-to-bottom so the highest accidental sits closest to the
        // notehead, and any accidental within 5 staff steps of one already in a column moves one
        // column further left.
        let acc_step = metrics.accidental_width();
        let first_acc_x = center_x - metrics.note_rx - acc_step * 0.72;
        let mut col_steps: Vec<Vec<i32>> = Vec::new();
        // Collect accidentals aligned with `placed`.
        let mut sorted_accs: Vec<(i32, Accidental)> = notes
            .iter()
            .map(|n| (n.pitch.staff_step(clef), n.pitch.accidental))
            .collect();
        sorted_accs.sort_by_key(|&(step, acc)| (step, acc));

        let mut min_x = center_x - metrics.note_rx;
        let mut max_x = center_x + metrics.note_rx;

        for (p, &(_, acc)) in placed.iter_mut().zip(&sorted_accs).rev() {
            max_x = max_x.max(p.x + metrics.note_rx);
            min_x = min_x.min(p.x - metrics.note_rx);
            if !acc.is_altered() {
                continue;
            }
            let col = col_steps
                .iter()
                .position(|used| used.iter().all(|&s| (s - p.step).abs() >= 5))
                .unwrap_or_else(|| {
                    col_steps.push(Vec::new());
                    col_steps.len() - 1
                });
            col_steps[col].push(p.step);
            let ax = first_acc_x - col as f32 * acc_step;
            p.accidental = Some((acc, ax));
            min_x = min_x.min(ax - acc_step * 0.5);
        }

        // Ledger lines above (`>= 10`) and below (`<= -2`), spanning the noteheads in that zone.
        let mut ledgers = Vec::new();
        let overhang = metrics.note_rx * 1.55;
        let min_step = placed.first().map_or(0, |n| n.step);
        let max_step = placed.last().map_or(8, |n| n.step);

        if min_step <= -2 {
            let (mut lx0, mut lx1) = (f32::INFINITY, f32::NEG_INFINITY);
            for n in placed.iter().filter(|n| n.step <= -1) {
                lx0 = lx0.min(n.x - overhang);
                lx1 = lx1.max(n.x + overhang);
            }
            let mut s = -2;
            while s >= min_step {
                ledgers.push(LedgerLine {
                    step: s,
                    y: metrics.y_for_step(s),
                    x0: lx0,
                    x1: lx1,
                });
                s -= 2;
            }
        }
        if max_step >= 10 {
            let (mut lx0, mut lx1) = (f32::INFINITY, f32::NEG_INFINITY);
            for n in placed.iter().filter(|n| n.step >= 9) {
                lx0 = lx0.min(n.x - overhang);
                lx1 = lx1.max(n.x + overhang);
            }
            let mut s = 10;
            while s <= max_step {
                ledgers.push(LedgerLine {
                    step: s,
                    y: metrics.y_for_step(s),
                    x0: lx0,
                    x1: lx1,
                });
                s += 2;
            }
        }

        Self {
            notes: placed,
            ledgers,
            min_x,
            max_x,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::Letter;

    const BLUE: Rgb = (100, 170, 240);

    fn head(letter: Letter, acc: Accidental, octave: i8) -> NoteHead {
        NoteHead::filled(SpelledPitch::new(letter, acc, octave), BLUE)
    }

    #[test]
    fn seconds_offset_alternating_noteheads_right() {
        let m = StaffMetrics::with_line_gap(100.0, 10.0);
        // C4, D4, E4: C4 at center, D4 offset right, E4 back at center.
        let notes = [
            head(Letter::C, Accidental::Natural, 4),
            head(Letter::D, Accidental::Natural, 4),
            head(Letter::E, Accidental::Natural, 4),
        ];
        let layout = ClusterLayout::layout(&m, Clef::Treble, 50.0, &notes);
        assert_eq!(layout.notes.len(), 3);
        assert!(!layout.notes[0].offset_right);
        assert!(layout.notes[1].offset_right);
        assert!(!layout.notes[2].offset_right);
        assert!(layout.notes[1].x > layout.notes[0].x);
        assert_eq!(layout.notes[2].x, layout.notes[0].x);
    }

    #[test]
    fn close_accidentals_stagger_into_separate_columns() {
        let m = StaffMetrics::with_line_gap(100.0, 10.0);
        // F#4 and A#4 are 2 staff steps apart (< 5): must get different X positions.
        let notes = [
            head(Letter::F, Accidental::Sharp, 4),
            head(Letter::A, Accidental::Sharp, 4),
        ];
        let layout = ClusterLayout::layout(&m, Clef::Treble, 80.0, &notes);
        let (_, x_low) = layout.notes[0].accidental.unwrap();
        let (_, x_high) = layout.notes[1].accidental.unwrap();
        assert!(
            x_low < x_high,
            "lower accidental staggers left of higher one"
        );
    }

    #[test]
    fn distant_accidentals_share_a_column() {
        let m = StaffMetrics::with_line_gap(100.0, 10.0);
        // F#4 (step 1) and F#5 (step 8): 7 steps apart (>= 5), can share column 0.
        let notes = [
            head(Letter::F, Accidental::Sharp, 4),
            head(Letter::F, Accidental::Sharp, 5),
        ];
        let layout = ClusterLayout::layout(&m, Clef::Treble, 80.0, &notes);
        let (_, x_low) = layout.notes[0].accidental.unwrap();
        let (_, x_high) = layout.notes[1].accidental.unwrap();
        assert_eq!(x_low, x_high);
    }

    #[test]
    fn ledger_lines_appear_only_outside_the_staff() {
        let m = StaffMetrics::with_line_gap(100.0, 10.0);
        // C4 (step -2) and A5 (step 10) in treble clef: one ledger line below, one above.
        let notes = [
            head(Letter::C, Accidental::Natural, 4),
            head(Letter::G, Accidental::Natural, 4),
            head(Letter::A, Accidental::Natural, 5),
        ];
        let layout = ClusterLayout::layout(&m, Clef::Treble, 60.0, &notes);
        let steps: Vec<i32> = layout.ledgers.iter().map(|l| l.step).collect();
        assert_eq!(steps, vec![-2, 10]);
    }

    #[test]
    fn from_rect_keeps_five_lines_inside_bounds() {
        let rect = FRect::new(10.0, 20.0, 120.0, 48.0);
        let m = StaffMetrics::from_rect(rect, -2, 10);
        assert!(m.top_line_y >= rect.y);
        assert!(m.bottom_line_y <= rect.y + rect.h);
        assert!(m.y_for_step(10) >= rect.y);
        assert!(m.y_for_step(-2) <= rect.y + rect.h);
    }
}
