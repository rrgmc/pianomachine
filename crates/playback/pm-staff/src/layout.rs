//! Pure-math layout for five-line staves, note clusters, second-interval offsets, accidental
//! staggering, and ledger lines. No SDL window is required, so layout is unit-tested directly.

use std::ops::RangeInclusive;

use sdl3::render::FRect;
use sm_ui::Rgb;

use crate::key::KeySignature;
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
    /// An edge drawn around the head in this color, as a note being played is marked.
    pub ring: Option<Rgb>,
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
            ring: None,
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
    /// The smallest a time signature is drawn, of its full size: each digit a line gap tall.
    pub const MIN_TIME_SCALE: f32 = 0.5;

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
        Self::fit(
            rect,
            step_min,
            step_max,
            Self::MIN_LINE_GAP..=Self::MAX_LINE_GAP,
        )
    }

    /// As [`StaffMetrics::from_rect`], its line gap held to `gaps`: a staff over a narrow range
    /// in a tall `rect` stays no larger than `gaps`' end, and one over a wide range keeps at
    /// least its start, centered on `rect`, its outermost notes then past `rect`'s edges.
    #[must_use]
    pub fn fit(rect: FRect, step_min: i32, step_max: i32, gaps: RangeInclusive<f32>) -> Self {
        let lo = step_min.min(0);
        let hi = step_max.max(8);
        // Reserve ~1.45 line gaps above and below for clef curls, ledger lines and notehead radii.
        let pad_gaps = 1.45;
        let span_gaps = (hi - lo) as f32 * 0.5 + 2.0 * pad_gaps;
        let line_gap = (rect.h / span_gaps).clamp(*gaps.start(), gaps.end().max(*gaps.start()));
        let center_y = rect.y + rect.h * 0.5;
        // Midpoint of [lo..=hi] sits at `center_y`:
        // y(step) = bottom_line_y - step * (line_gap / 2)
        // => bottom_line_y = center_y + ((lo + hi) / 2) * (line_gap / 2)
        let mid_step = (lo + hi) as f32 * 0.5;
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

    /// Horizontal room between two sharps or flats of a key signature.
    #[must_use]
    pub fn key_glyph_width(&self) -> f32 {
        self.line_gap * 0.9
    }

    /// Horizontal width `key`'s signature takes after the clef, with a little room after it;
    /// `0` for C.
    #[must_use]
    pub fn key_signature_width(&self, key: KeySignature) -> f32 {
        match key.count() {
            0 => 0.0,
            n => n as f32 * self.key_glyph_width() + self.line_gap * 0.5,
        }
    }

    /// How wide one digit of a time signature is: two line gaps tall, this wide.
    #[must_use]
    pub fn time_digit_width(&self) -> f32 {
        self.line_gap * 1.4
    }

    /// How wide `digits` digits of a time signature are, side by side.
    #[must_use]
    pub fn time_number_width(&self, digits: usize) -> f32 {
        match digits {
            0 => 0.0,
            n => n as f32 * self.time_digit_width() + (n - 1) as f32 * self.line_gap * 0.15,
        }
    }

    /// Horizontal room a time signature of `numerator` over `denominator` takes after the key
    /// signature, drawn at `scale` of its full size ([`Self::MIN_TIME_SCALE`] to 1): its wider
    /// number and room after it.
    #[must_use]
    pub fn time_signature_width(&self, numerator: u8, denominator: u8, scale: f32) -> f32 {
        let digits = |n: u8| n.to_string().len();
        let full = self.time_number_width(digits(numerator).max(digits(denominator)))
            + self.line_gap * 0.6;
        full * scale.clamp(Self::MIN_TIME_SCALE, 1.0)
    }
}

/// A grand staff: a treble staff over a bass staff at one line gap, a staff's height or more
/// apart, joined by a brace.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GrandStaffMetrics {
    /// The upper staff, in the treble clef.
    pub treble: StaffMetrics,
    /// The lower staff, in the bass clef.
    pub bass: StaffMetrics,
}

impl GrandStaffMetrics {
    /// The lowest MIDI key the treble staff takes: middle C.
    pub const MIDDLE_C: u8 = 60;

    /// The clef of the staff `key` goes on: the treble at or above middle C, the bass below.
    #[must_use]
    pub const fn clef_for_key(key: u8) -> Clef {
        if key >= Self::MIDDLE_C {
            Clef::Treble
        } else {
            Clef::Bass
        }
    }

    /// Fits both staves inside `rect` with room for notes on `treble` and `bass` steps (each from
    /// its own bottom line). The gap between them is one staff (four line gaps), or more when the
    /// notes below the treble and above the bass need it.
    #[must_use]
    pub fn from_rect(rect: FRect, treble: RangeInclusive<i32>, bass: RangeInclusive<i32>) -> Self {
        Self::fit(
            rect,
            treble,
            bass,
            StaffMetrics::MIN_LINE_GAP..=StaffMetrics::MAX_LINE_GAP,
        )
    }

    /// As [`GrandStaffMetrics::from_rect`], the line gap held to `gaps`, as
    /// [`StaffMetrics::fit`] holds it.
    #[must_use]
    pub fn fit(
        rect: FRect,
        treble: RangeInclusive<i32>,
        bass: RangeInclusive<i32>,
        gaps: RangeInclusive<f32>,
    ) -> Self {
        let treble_hi = (*treble.end()).max(8);
        let treble_lo = (*treble.start()).min(0);
        let bass_hi = (*bass.end()).max(8);
        let bass_lo = (*bass.start()).min(0);
        // Steps from the treble's bottom line down to the bass's top line.
        let gap_steps = 8.max(-treble_lo + (bass_hi - 8) + 3);
        // Both staves and the gap, in steps, from the bass's lowest note to the treble's highest.
        let span_steps = treble_hi + gap_steps + 8 - bass_lo;
        let pad_gaps = 1.45;
        let line_gap = (rect.h / (span_steps as f32 * 0.5 + 2.0 * pad_gaps))
            .clamp(*gaps.start(), gaps.end().max(*gaps.start()));
        let half = line_gap * 0.5;
        // The treble's bottom line sits where the middle of the whole span meets `rect`'s middle.
        let center_y = rect.y + rect.h * 0.5;
        let mid_from_treble_bottom = (treble_hi + (bass_lo - 8 - gap_steps)) as f32 * 0.5;
        let treble_bottom = center_y + mid_from_treble_bottom * half;
        let bass_bottom = treble_bottom + (gap_steps + 8) as f32 * half;
        Self {
            treble: StaffMetrics::with_line_gap(treble_bottom, line_gap),
            bass: StaffMetrics::with_line_gap(bass_bottom, line_gap),
        }
    }

    /// The metrics of `clef`'s staff.
    #[must_use]
    pub fn staff(&self, clef: Clef) -> &StaffMetrics {
        match clef {
            Clef::Treble => &self.treble,
            Clef::Bass => &self.bass,
        }
    }

    /// The metrics of the staff `key` goes on, with its clef ([`Self::clef_for_key`]).
    #[must_use]
    pub fn staff_for_key(&self, key: u8) -> (Clef, &StaffMetrics) {
        let clef = Self::clef_for_key(key);
        (clef, self.staff(clef))
    }

    /// Y coordinate of the treble's top line, where the brace starts.
    #[must_use]
    pub fn top_y(&self) -> f32 {
        self.treble.top_line_y
    }

    /// Y coordinate of the bass's bottom line, where the brace ends.
    #[must_use]
    pub fn bottom_y(&self) -> f32 {
        self.bass.bottom_line_y
    }

    /// Horizontal width a brace takes left of the staves.
    #[must_use]
    pub fn brace_width(&self) -> f32 {
        self.treble.line_gap * 1.3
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
    /// An edge drawn around the head, in this color.
    pub ring: Option<Rgb>,
}

/// Written rhythmic duration of a note or chord stack on a staff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Duration {
    /// Whole note (4+ quarter-note beats): hollow notehead, no stem.
    Whole,
    /// Dotted half note (3 beats): hollow notehead, stem, and augmentation dot.
    DottedHalf,
    /// Half note (2 beats): hollow notehead and stem.
    Half,
    /// Dotted quarter note (1.5 beats): filled notehead, stem, and augmentation dot.
    DottedQuarter,
    /// Quarter note (1 beat): filled notehead and stem.
    Quarter,
    /// Dotted eighth note (0.75 beat): filled notehead, stem, flag, and augmentation dot.
    DottedEighth,
    /// Eighth note (0.5 beat): filled notehead, stem, and flag.
    Eighth,
    /// Sixteenth note (0.25 beat): filled notehead, stem, and two flags.
    Sixteenth,
    /// Thirty-second note (0.125 beat): filled notehead, stem, and three flags.
    ThirtySecond,
}

impl Duration {
    /// Every duration, longest first.
    pub const ALL: [Duration; 9] = [
        Self::Whole,
        Self::DottedHalf,
        Self::Half,
        Self::DottedQuarter,
        Self::Quarter,
        Self::DottedEighth,
        Self::Eighth,
        Self::Sixteenth,
        Self::ThirtySecond,
    ];

    /// Quantizes a length in quarter-note `beats` coarsely, to a whole, dotted half, half,
    /// dotted quarter, quarter or eighth note: what a chord card shows, where a chord lasts a
    /// beat or more.
    #[must_use]
    pub fn from_beats(beats: f64) -> Self {
        if beats >= 3.5 {
            Self::Whole
        } else if beats >= 2.5 {
            Self::DottedHalf
        } else if beats >= 1.75 {
            Self::Half
        } else if beats >= 1.25 {
            Self::DottedQuarter
        } else if beats >= 0.75 {
            Self::Quarter
        } else {
            Self::Eighth
        }
    }

    /// The duration nearest a length in quarter-note `beats`, every one of [`Duration::ALL`]
    /// considered, by ratio: a sounded length a little short of a value (a note let go just
    /// before the next) still reads as that value. Longer than a whole note is a whole note;
    /// none at all a thirty-second.
    #[must_use]
    pub fn nearest(beats: f64) -> Self {
        if !beats.is_finite() || beats <= 0.0 {
            return Self::ThirtySecond;
        }
        let off = |d: &Duration| (beats / d.beats()).ln().abs();
        Self::ALL
            .into_iter()
            .min_by(|a, b| off(a).total_cmp(&off(b)))
            .unwrap_or(Self::Quarter)
    }

    /// How long it is, in quarter-note beats.
    #[must_use]
    pub const fn beats(self) -> f64 {
        match self {
            Self::Whole => 4.0,
            Self::DottedHalf => 3.0,
            Self::Half => 2.0,
            Self::DottedQuarter => 1.5,
            Self::Quarter => 1.0,
            Self::DottedEighth => 0.75,
            Self::Eighth => 0.5,
            Self::Sixteenth => 0.25,
            Self::ThirtySecond => 0.125,
        }
    }

    /// Whether noteheads are drawn hollow (whole and half notes).
    #[must_use]
    pub const fn is_hollow(self) -> bool {
        matches!(self, Self::Whole | Self::DottedHalf | Self::Half)
    }

    /// Whether a vertical stem is drawn (everything shorter than a whole note).
    #[must_use]
    pub const fn has_stem(self) -> bool {
        !matches!(self, Self::Whole)
    }

    /// Whether augmentation dots are drawn beside the noteheads.
    #[must_use]
    pub const fn is_dotted(self) -> bool {
        matches!(
            self,
            Self::DottedHalf | Self::DottedQuarter | Self::DottedEighth
        )
    }

    /// How many flags hang from the stem tip: one for an eighth, two for a sixteenth, three for
    /// a thirty-second.
    #[must_use]
    pub const fn flags(self) -> u8 {
        match self {
            Self::DottedEighth | Self::Eighth => 1,
            Self::Sixteenth => 2,
            Self::ThirtySecond => 3,
            _ => 0,
        }
    }

    /// Whether a flag is drawn at the stem tip.
    #[must_use]
    pub const fn has_flag(self) -> bool {
        self.flags() > 0
    }
}

/// A vertical stem (and optional flag) attached to a [`ClusterLayout`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stem {
    /// X coordinate of the stem line.
    pub x: f32,
    /// Y coordinate where the stem joins the farthest notehead.
    pub base_y: f32,
    /// Y coordinate of the stem tip.
    pub tip_y: f32,
    /// `true` when the stem points upward (smaller Y).
    pub up: bool,
    /// How many flags hang from the stem tip ([`Duration::flags`]).
    pub flags: u8,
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
    /// Optional stem and flag when laid out with a [`Duration`].
    pub stem: Option<Stem>,
    /// Augmentation dots `(x, y)` for dotted durations.
    pub dots: Vec<(f32, f32)>,
    /// Leftmost X coordinate occupied by accidentals or noteheads.
    pub min_x: f32,
    /// Rightmost X coordinate occupied by noteheads, dots or flags.
    pub max_x: f32,
}

impl ClusterLayout {
    /// Lays out a simultaneous chord or single note centered at `center_x` on `clef` with no
    /// stem or augmentation dots.
    #[must_use]
    pub fn layout(metrics: &StaffMetrics, clef: Clef, center_x: f32, notes: &[NoteHead]) -> Self {
        Self::layout_with_duration(metrics, clef, center_x, notes, None)
    }

    /// Lays out a simultaneous chord or single note centered at `center_x` on `clef`, optionally
    /// applying a written [`Duration`] (hollow/filled noteheads, stem, augmentation dots, and
    /// eighth-note flag).
    ///
    /// Handles second-interval horizontal offsetting (alternating right on adjacent diatonic
    /// steps), accidental column staggering (keeping accidentals within five staff steps apart),
    /// and ledger lines for notes outside `0..=8`.
    #[must_use]
    pub fn layout_with_duration(
        metrics: &StaffMetrics,
        clef: Clef,
        center_x: f32,
        notes: &[NoteHead],
        duration: Option<Duration>,
    ) -> Self {
        Self::lay_out(metrics, clef, center_x, notes, (duration, None), |pitch| {
            pitch.accidental.is_altered().then_some(pitch.accidental)
        })
    }

    /// As [`ClusterLayout::layout`], on a staff in `key`: each note's accidental is the one it
    /// needs against the key ([`KeySignature::accidental_for`]), a natural on a letter the key
    /// alters included, and none where the key gives it.
    #[must_use]
    pub fn layout_in_key(
        metrics: &StaffMetrics,
        clef: Clef,
        center_x: f32,
        notes: &[NoteHead],
        key: KeySignature,
    ) -> Self {
        Self::lay_out(metrics, clef, center_x, notes, (None, None), |pitch| {
            key.accidental_for(pitch)
        })
    }

    /// As [`ClusterLayout::layout_in_key`], written as `duration`: its heads, stem, flags and
    /// dots. The stem points up with `stem_up` `Some(true)`, down with `Some(false)`, and with
    /// `None` as engraving has it (away from the middle line), so two voices starting together
    /// on one staff can stem apart.
    #[must_use]
    pub fn layout_in_key_with_duration(
        metrics: &StaffMetrics,
        clef: Clef,
        center_x: f32,
        notes: &[NoteHead],
        key: KeySignature,
        (duration, stem_up): (Duration, Option<bool>),
    ) -> Self {
        Self::lay_out(
            metrics,
            clef,
            center_x,
            notes,
            (Some(duration), stem_up),
            |pitch| key.accidental_for(pitch),
        )
    }

    /// Lays out `notes` as [`ClusterLayout::layout_with_duration`] says, its stem as
    /// `stem_up` says ([`ClusterLayout::layout_in_key_with_duration`]), `written` giving the
    /// accidental drawn before each pitch, if any.
    fn lay_out(
        metrics: &StaffMetrics,
        clef: Clef,
        center_x: f32,
        notes: &[NoteHead],
        (duration, stem_up): (Option<Duration>, Option<bool>),
        written: impl Fn(SpelledPitch) -> Option<Accidental>,
    ) -> Self {
        if notes.is_empty() {
            return Self {
                notes: Vec::new(),
                ledgers: Vec::new(),
                stem: None,
                dots: Vec::new(),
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
                hollow: duration.map_or(note.hollow, Duration::is_hollow),
                label: note.label.clone(),
                ring: note.ring,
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
        let mut sorted_accs: Vec<(i32, Accidental, Option<Accidental>)> = notes
            .iter()
            .map(|n| {
                (
                    n.pitch.staff_step(clef),
                    n.pitch.accidental,
                    written(n.pitch),
                )
            })
            .collect();
        sorted_accs.sort_by_key(|&(step, acc, _)| (step, acc));

        let mut min_x = center_x - metrics.note_rx;
        let mut max_x = center_x + metrics.note_rx;

        for (p, &(_, _, acc)) in placed.iter_mut().zip(&sorted_accs).rev() {
            max_x = max_x.max(p.x + metrics.note_rx);
            min_x = min_x.min(p.x - metrics.note_rx);
            let Some(acc) = acc else {
                continue;
            };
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

        // Stem and optional flag for durations shorter than a whole note.
        let stem = duration.filter(|d| d.has_stem()).map(|d| {
            // Standard engraving: stem points up when the chord's center lies below the middle
            // staff line (`step = 4`, so `min + max < 8`), down otherwise, unless asked. A stem
            // carrying more than one flag is lengthened to make room for them.
            let up = stem_up.unwrap_or(min_step + max_step < 8);
            let stem_len = metrics.line_gap * (2.4 + 0.5 * f32::from(d.flags().saturating_sub(1)));
            let (x, base_y, tip_y) = if up {
                let top_y = placed.last().map_or(0.0, |n| n.y);
                let bot_y = placed.first().map_or(0.0, |n| n.y);
                (center_x + metrics.note_rx * 0.88, bot_y, top_y - stem_len)
            } else {
                let top_y = placed.last().map_or(0.0, |n| n.y);
                let bot_y = placed.first().map_or(0.0, |n| n.y);
                (center_x - metrics.note_rx * 0.88, top_y, bot_y + stem_len)
            };
            if d.has_flag() && up {
                max_x = max_x.max(x + metrics.line_gap * 0.9);
            }
            Stem {
                x,
                base_y,
                tip_y,
                up,
                flags: d.flags(),
            }
        });

        // Augmentation dots for dotted durations: placed right of the rightmost notehead, nudged
        // into the space above when a note sits on a staff line (even step).
        let mut dots = Vec::new();
        if duration.is_some_and(Duration::is_dotted) {
            let dot_x = max_x + metrics.note_rx * 0.65;
            for n in &placed {
                let dot_y = if n.step % 2 == 0 {
                    n.y - metrics.line_gap * 0.25
                } else {
                    n.y
                };
                dots.push((dot_x, dot_y));
            }
            max_x = dot_x + metrics.line_gap * 0.28;
        }

        Self {
            notes: placed,
            ledgers,
            stem,
            dots,
            min_x,
            max_x,
        }
    }
}

impl ClusterLayout {
    /// Points its stem up, or down, as long as it was past the heads, on the side of the heads
    /// that way has it. No stem, or one already that way, is left alone.
    pub fn point_stem(&mut self, up: bool) {
        let (Some(stem), Some(bottom), Some(top)) =
            (self.stem.as_mut(), self.notes.first(), self.notes.last())
        else {
            return;
        };
        if stem.up == up {
            return;
        }
        // The heads' center, where a stem stands either side of; the lowest head is never moved
        // aside for a second.
        let center_x = bottom.x;
        let half = (stem.x - center_x).abs();
        let len = if stem.up {
            top.y - stem.tip_y
        } else {
            stem.tip_y - bottom.y
        };
        *stem = if up {
            Stem {
                x: center_x + half,
                base_y: bottom.y,
                tip_y: top.y - len,
                up,
                ..*stem
            }
        } else {
            Stem {
                x: center_x - half,
                base_y: top.y,
                tip_y: bottom.y + len,
                up,
                ..*stem
            }
        };
    }
}

/// A beam: a thick bar joining the stems of short notes in place of their flags, one for each
/// flag the notes it joins share; a short stub on a note with more flags than its neighbors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beam {
    /// Its left end, on its middle line.
    pub from: (f32, f32),
    /// Its right end, on its middle line.
    pub to: (f32, f32),
    /// How thick it is, measured upright.
    pub thickness: f32,
    /// Its color: the first notehead's of the note it starts from.
    pub color: Rgb,
}

/// How far a beam rises or falls over its length at most, in line gaps: a beam over a leap
/// leans a little toward it, never as steeply as the heads.
const BEAM_RISE_GAPS: f32 = 1.0;

/// Beams `clusters`, a run of notes left to right whose stems carry a flag or more. Their stems
/// all point one way: as `up` says, or, with none, as engraving has it, away from the middle line
/// from the note farthest from it. One straight line runs across their stem tips, leaning as the first and last tips do (no
/// more than [`BEAM_RISE_GAPS`]), moved out from the heads until no stem is shorter than it was;
/// every stem is brought to it, its flags taken away, and the beams returned, outermost first.
/// Fewer than two notes, or a note with no stem or flag, leave `clusters` as they are and return
/// none.
#[must_use]
pub fn beam(metrics: &StaffMetrics, clusters: &mut [ClusterLayout], up: Option<bool>) -> Vec<Beam> {
    if clusters.len() < 2
        || clusters
            .iter()
            .any(|c| c.stem.is_none_or(|s| s.flags == 0) || c.notes.is_empty())
    {
        return Vec::new();
    }
    // The note farthest from the middle line (step 4) says which way: under it, stems up.
    let steps = clusters.iter().flat_map(|c| c.notes.iter().map(|n| n.step));
    let (low, high) = steps.fold((i32::MAX, i32::MIN), |(lo, hi), s| (lo.min(s), hi.max(s)));
    let up = up.unwrap_or(4 - low >= high - 4);
    for cluster in clusters.iter_mut() {
        cluster.point_stem(up);
    }
    let stems: Vec<Stem> = clusters.iter().filter_map(|c| c.stem).collect();
    let (first, last) = (stems[0], stems[stems.len() - 1]);
    let g = metrics.line_gap;
    let dx = last.x - first.x;
    let rise = (last.tip_y - first.tip_y).clamp(-g * BEAM_RISE_GAPS, g * BEAM_RISE_GAPS);
    let slope = if dx > 0.0 { rise / dx } else { 0.0 };
    let leaning = |x: f32| first.tip_y + slope * (x - first.x);
    // Out from the heads (up the screen for stems up) until it clears every natural tip.
    let shifts = stems.iter().map(|s| s.tip_y - leaning(s.x));
    let shift = if up {
        shifts.fold(0.0_f32, f32::min)
    } else {
        shifts.fold(0.0_f32, f32::max)
    };
    let line = |x: f32| leaning(x) + shift;

    let thickness = (g * 0.45).max(1.5);
    let spacing = (g * 0.75).max(thickness + 1.0);
    // Toward the heads: down the screen for stems up.
    let inward = if up { 1.0 } else { -1.0 };
    let at = |x: f32, level: u8| line(x) + inward * (thickness * 0.5 + spacing * f32::from(level));
    let color = |c: &ClusterLayout| c.notes.first().map_or((255, 255, 255), |n| n.color);
    let beam = |x0: f32, x1: f32, level: u8, color: Rgb| Beam {
        from: (x0, at(x0, level)),
        to: (x1, at(x1, level)),
        thickness,
        color,
    };

    let levels: Vec<u8> = stems.iter().map(|s| s.flags).collect();
    let deepest = levels.iter().copied().max().unwrap_or(1);
    let mut beams = Vec::new();
    for level in 0..deepest {
        let has = |i: usize| levels.get(i).is_some_and(|&l| l > level);
        for i in 0..stems.len() {
            if !has(i) {
                continue;
            }
            if has(i + 1) {
                beams.push(beam(stems[i].x, stems[i + 1].x, level, color(&clusters[i])));
            } else if !(i > 0 && has(i - 1)) {
                // A stub: toward the next note from the first, else toward the one before.
                let (toward, reach) = if i == 0 {
                    (1.0, stems[1].x - stems[0].x)
                } else {
                    (-1.0, stems[i].x - stems[i - 1].x)
                };
                let len = (g * 1.1).min(reach * 0.5);
                let (x0, x1) = (stems[i].x, stems[i].x + toward * len);
                beams.push(beam(x0.min(x1), x0.max(x1), level, color(&clusters[i])));
            }
        }
    }
    for (cluster, stem) in clusters.iter_mut().zip(&stems) {
        if let Some(s) = cluster.stem.as_mut() {
            s.tip_y = line(stem.x);
            s.flags = 0;
        }
    }
    beams
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::Letter;

    const BLUE: Rgb = (100, 170, 240);

    fn head(letter: Letter, acc: Accidental, octave: i8) -> NoteHead {
        NoteHead::filled(SpelledPitch::new(letter, acc, octave), BLUE)
    }

    /// One note at `x`, written as `d`, on a treble staff.
    fn short(m: &StaffMetrics, x: f32, letter: Letter, octave: i8, d: Duration) -> ClusterLayout {
        let notes = [head(letter, Accidental::Natural, octave)];
        ClusterLayout::layout_with_duration(m, Clef::Treble, x, &notes, Some(d))
    }

    #[test]
    fn beamed_notes_lose_their_flags_and_meet_one_line() {
        let m = StaffMetrics::with_line_gap(100.0, 10.0);
        // C5 and E5, high on the staff: stems down, as the higher note says.
        let mut run = [
            short(&m, 100.0, Letter::C, 5, Duration::Eighth),
            short(&m, 140.0, Letter::E, 5, Duration::Eighth),
        ];
        let beams = beam(&m, &mut run, None);
        assert_eq!(beams.len(), 1);
        let stems: Vec<Stem> = run.iter().map(|c| c.stem.expect("stemmed")).collect();
        assert!(stems.iter().all(|s| !s.up && s.flags == 0));
        // The beam runs from stem to stem, leaning no more than a gap.
        let b = beams[0];
        assert!((b.from.0 - stems[0].x).abs() < 0.01 && (b.to.0 - stems[1].x).abs() < 0.01);
        assert!((b.to.1 - b.from.1).abs() <= 10.0 + 0.01);
        // No stem got shorter than it was.
        for (c, stem) in run.iter().zip(&stems) {
            let len = stem.tip_y - c.notes[0].y;
            assert!(len >= 10.0 * 2.4 - 0.01, "a stem {len} long");
        }
    }

    #[test]
    fn a_low_run_stems_up_even_where_a_note_alone_would_not() {
        let m = StaffMetrics::with_line_gap(100.0, 10.0);
        // E4 far below the middle, C5 a little above it: up, all of them.
        let mut run = [
            short(&m, 100.0, Letter::E, 4, Duration::Eighth),
            short(&m, 130.0, Letter::C, 5, Duration::Eighth),
        ];
        assert!(!run[1].stem.expect("stemmed").up, "alone, C5 stems down");
        let _ = beam(&m, &mut run, None);
        assert!(run.iter().all(|c| c.stem.expect("stemmed").up));
        // Stems up stand right of the heads.
        let s = run[1].stem.expect("stemmed");
        assert!(s.x > run[1].notes[0].x);
    }

    #[test]
    fn sixteenths_take_a_second_beam_and_a_lone_one_a_stub() {
        let m = StaffMetrics::with_line_gap(100.0, 10.0);
        // A dotted eighth and a sixteenth: one beam across, a stub left on the sixteenth.
        let mut run = [
            short(&m, 100.0, Letter::G, 4, Duration::DottedEighth),
            short(&m, 160.0, Letter::G, 4, Duration::Sixteenth),
        ];
        let beams = beam(&m, &mut run, None);
        assert_eq!(beams.len(), 2);
        let stub = beams[1];
        let x = run[1].stem.expect("stemmed").x;
        assert!(
            (stub.to.0 - x).abs() < 0.01 && stub.from.0 < x,
            "toward the one before"
        );
        assert!(stub.to.0 - stub.from.0 <= 11.0 + 0.01);
        // Four sixteenths: two beams across all of them, three pieces each.
        let mut run: Vec<ClusterLayout> = (0..4)
            .map(|i| {
                short(
                    &m,
                    100.0 + 30.0 * i as f32,
                    Letter::A,
                    4,
                    Duration::Sixteenth,
                )
            })
            .collect();
        assert_eq!(beam(&m, &mut run, None).len(), 6);
    }

    #[test]
    fn a_note_alone_or_unflagged_is_not_beamed() {
        let m = StaffMetrics::with_line_gap(100.0, 10.0);
        let mut one = [short(&m, 100.0, Letter::A, 4, Duration::Eighth)];
        assert!(beam(&m, &mut one, None).is_empty());
        assert_eq!(one[0].stem.expect("stemmed").flags, 1);
        let mut mixed = [
            short(&m, 100.0, Letter::A, 4, Duration::Eighth),
            short(&m, 130.0, Letter::A, 4, Duration::Quarter),
        ];
        assert!(beam(&m, &mut mixed, None).is_empty());
        assert_eq!(mixed[0].stem.expect("stemmed").flags, 1);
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
    fn duration_quantizes_beats_and_places_stems_and_dots() {
        assert_eq!(Duration::from_beats(4.0), Duration::Whole);
        assert_eq!(Duration::from_beats(8.0), Duration::Whole);
        assert_eq!(Duration::from_beats(3.0), Duration::DottedHalf);
        assert_eq!(Duration::from_beats(2.0), Duration::Half);
        assert_eq!(Duration::from_beats(1.5), Duration::DottedQuarter);
        assert_eq!(Duration::from_beats(1.0), Duration::Quarter);
        assert_eq!(Duration::from_beats(0.5), Duration::Eighth);
        assert_eq!(Duration::from_beats(0.1), Duration::Eighth);

        let m = StaffMetrics::with_line_gap(100.0, 10.0);
        // Low triad in treble (C4, E4, G4 -> steps -2, 0, 2): stem points up.
        let low = [
            head(Letter::C, Accidental::Natural, 4),
            head(Letter::E, Accidental::Natural, 4),
            head(Letter::G, Accidental::Natural, 4),
        ];
        let dotted = ClusterLayout::layout_with_duration(
            &m,
            Clef::Treble,
            60.0,
            &low,
            Some(Duration::DottedHalf),
        );
        assert!(dotted.notes.iter().all(|n| n.hollow));
        let stem = dotted.stem.expect("half note has a stem");
        assert!(stem.up);
        assert!(stem.tip_y < stem.base_y);
        assert_eq!(dotted.dots.len(), 3);

        // Whole note has no stem and hollow noteheads.
        let whole = ClusterLayout::layout_with_duration(
            &m,
            Clef::Treble,
            60.0,
            &low,
            Some(Duration::Whole),
        );
        assert!(whole.stem.is_none());
        assert!(whole.notes.iter().all(|n| n.hollow));
    }

    #[test]
    fn the_nearest_duration_goes_by_ratio() {
        for d in Duration::ALL {
            assert_eq!(Duration::nearest(d.beats()), d);
        }
        // A quarter let go a little early is still a quarter, an eighth held a little long an
        // eighth.
        assert_eq!(Duration::nearest(0.9), Duration::Quarter);
        assert_eq!(Duration::nearest(0.55), Duration::Eighth);
        assert_eq!(Duration::nearest(0.3), Duration::Sixteenth);
        assert_eq!(Duration::nearest(16.0), Duration::Whole);
        assert_eq!(Duration::nearest(0.0), Duration::ThirtySecond);
        assert_eq!(Duration::Sixteenth.flags(), 2);
        assert!(Duration::DottedEighth.is_dotted() && Duration::DottedEighth.has_flag());
    }

    #[test]
    fn a_stem_can_be_asked_to_point_either_way() {
        let m = StaffMetrics::with_line_gap(100.0, 10.0);
        // C4 alone stems up as engraved; asked, it stems down.
        let c4 = [head(Letter::C, Accidental::Natural, 4)];
        let lay = |up| {
            ClusterLayout::layout_in_key_with_duration(
                &m,
                Clef::Treble,
                60.0,
                &c4,
                KeySignature::C,
                (Duration::Sixteenth, up),
            )
        };
        let auto = lay(None).stem.expect("a sixteenth has a stem");
        assert!(auto.up);
        assert_eq!(auto.flags, 2);
        let eighth = ClusterLayout::layout_in_key_with_duration(
            &m,
            Clef::Treble,
            60.0,
            &c4,
            KeySignature::C,
            (Duration::Eighth, None),
        )
        .stem
        .expect("an eighth has a stem");
        assert!(
            (auto.base_y - auto.tip_y) > (eighth.base_y - eighth.tip_y),
            "two flags take a longer stem"
        );
        let down = lay(Some(false)).stem.expect("a sixteenth has a stem");
        assert!(!down.up);
        assert!(down.tip_y > down.base_y);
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

    #[test]
    fn key_signatures_reserve_room_for_their_glyphs() {
        let m = StaffMetrics::with_line_gap(100.0, 10.0);
        assert_eq!(m.key_signature_width(KeySignature::C), 0.0);
        let one = m.key_signature_width(KeySignature::new(1));
        let seven = m.key_signature_width(KeySignature::new(-7));
        assert!(one >= m.key_glyph_width());
        assert!(seven >= 7.0 * m.key_glyph_width());
        assert_eq!(seven - one, 6.0 * m.key_glyph_width());
    }

    #[test]
    fn grand_staff_stands_treble_over_bass_a_staff_apart() {
        let rect = FRect::new(0.0, 0.0, 400.0, 200.0);
        let g = GrandStaffMetrics::from_rect(rect, -2..=8, 0..=9);
        assert_eq!(g.treble.line_gap, g.bass.line_gap);
        let gap = g.treble.line_gap;
        // The bass's top line is at least a staff (four line gaps) under the treble's bottom.
        assert!(g.bass.top_line_y - g.treble.bottom_line_y >= 4.0 * gap - 0.01);
        assert!(g.top_y() >= rect.y && g.bottom_y() <= rect.y + rect.h);
        // Middle C's ledger line under the treble sits above B3's place over the bass.
        let c4 = SpelledPitch::new(crate::pitch::Letter::C, Accidental::Natural, 4);
        let b3 = SpelledPitch::new(crate::pitch::Letter::B, Accidental::Natural, 3);
        let c4_y = g.treble.y_for_step(c4.staff_step(Clef::Treble));
        let b3_y = g.bass.y_for_step(b3.staff_step(Clef::Bass));
        assert!(c4_y < b3_y);

        // Notes far below the treble and above the bass widen the gap.
        let wide = GrandStaffMetrics::from_rect(rect, -8..=8, 0..=16);
        let wide_gap = (wide.bass.top_line_y - wide.treble.bottom_line_y) / wide.treble.line_gap;
        assert!(wide_gap > 4.0);
        assert!(wide.top_y() >= rect.y && wide.bottom_y() <= rect.y + rect.h);
    }

    #[test]
    fn middle_c_and_above_go_on_the_treble() {
        assert_eq!(GrandStaffMetrics::clef_for_key(60), Clef::Treble);
        assert_eq!(GrandStaffMetrics::clef_for_key(108), Clef::Treble);
        assert_eq!(GrandStaffMetrics::clef_for_key(59), Clef::Bass);
        assert_eq!(GrandStaffMetrics::clef_for_key(21), Clef::Bass);
        let g = GrandStaffMetrics::from_rect(FRect::new(0.0, 0.0, 100.0, 120.0), 0..=8, 0..=8);
        assert_eq!(g.staff_for_key(64), (Clef::Treble, &g.treble));
        assert_eq!(g.staff_for_key(43), (Clef::Bass, &g.bass));
    }

    #[test]
    fn fit_holds_the_line_gap_to_its_range() {
        // A narrow range in a tall rect stays as small as the range's end, centered.
        let tall = FRect::new(0.0, 0.0, 200.0, 600.0);
        let m = StaffMetrics::fit(tall, 0, 8, 4.0..=12.0);
        assert_eq!(m.line_gap, 12.0);
        let middle = m.y_for_step(4);
        assert!((middle - 300.0).abs() < 0.01);
        // A wide range in a short rect keeps the range's start, its notes past the edges.
        let short = FRect::new(0.0, 0.0, 200.0, 60.0);
        let m = StaffMetrics::fit(short, -12, 20, 6.0..=12.0);
        assert_eq!(m.line_gap, 6.0);
        assert!(m.y_for_step(20) < short.y);
        // The grand staff alike.
        let g = GrandStaffMetrics::fit(tall, 0..=8, 0..=8, 4.0..=10.0);
        assert_eq!((g.treble.line_gap, g.bass.line_gap), (10.0, 10.0));
    }

    #[test]
    fn a_cluster_in_a_key_writes_accidentals_against_it() {
        let m = StaffMetrics::with_line_gap(100.0, 10.0);
        let d = KeySignature::new(2);
        // F#4 in D needs none; F4 needs a natural; G#4 a sharp.
        let notes = [
            head(Letter::F, Accidental::Sharp, 4),
            head(Letter::F, Accidental::Natural, 5),
            head(Letter::G, Accidental::Sharp, 4),
        ];
        let c = ClusterLayout::layout_in_key(&m, Clef::Treble, 50.0, &notes, d);
        let acc: Vec<Option<Accidental>> = c
            .notes
            .iter()
            .map(|n| n.accidental.map(|(a, _)| a))
            .collect();
        assert_eq!(
            acc,
            [None, Some(Accidental::Sharp), Some(Accidental::Natural)]
        );
        // Without a key, only the altered notes are written.
        let plain = ClusterLayout::layout(&m, Clef::Treble, 50.0, &notes);
        let acc: Vec<Option<Accidental>> = plain
            .notes
            .iter()
            .map(|n| n.accidental.map(|(a, _)| a))
            .collect();
        assert_eq!(
            acc,
            [Some(Accidental::Sharp), Some(Accidental::Sharp), None]
        );
    }
}
