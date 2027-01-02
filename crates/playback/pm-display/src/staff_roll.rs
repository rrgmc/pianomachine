//! A lane of notes drawn on a staff that scrolls sideways: every note of the lane's parts placed
//! on the staff by pitch and along it by time, moving right to left past a play line, short notes
//! of one beat or half bar beamed ([`beat_of`]), a staff's silences written as rests ([`rests`]),
//! its triplets with their 3 ([`crate::staff_triplets`]), with no ties; see [the
//! decision](../../../docs/decisions/display.md#a-lane-of-notes-can-be-drawn-on-a-staff-that-scrolls-sideways).
//!
//! **What is fixed for the song** is worked out once from the lane's notes ([`Reach::of`]): the
//! staff Auto picks ([`Staves`]), how far the notes reach on it, and the key a song with no key
//! signature is written in ([`unwritten_key`]). **What moves** is laid out each frame by
//! [`lay_out`], a pure function of the notes in view, the moment, the lane's rect and its scale,
//! tested without a window; [`draw`] puts it on the screen.
//!
//! A note's head stands at the moment it starts, [`Roll::play_x`] at the moment shown, and moves
//! left as many pixels a second as the falling notes fall ([`Roll::px_per_us`]), so every lane
//! moves at one speed. Its length is written as a note value ([`Roll::durations`]: its head,
//! stem, flags and dot, the value nearest its sounded length in beats), or drawn as a tail along
//! its line or space; notes starting within [`CLUSTER_US`] of each other on one staff stack as
//! one cluster, so a played-in chord does not smear, its notes of one value sharing a stem. Accidentals are written against the key ([`pm_staff::ClusterLayout::layout_in_key`]),
//! on every note that differs from it, as nothing carries through a bar.

use std::ops::{Range, RangeInclusive};

use pm_song::{Song, TempoMap};
use pm_staff::{
    Beam, Clef, ClusterLayout, Duration, GrandStaffMetrics, KeySignature, NoteHead, SpelledPitch,
    StaffMetrics, StaffStyle, Tuplet,
};
use sdl3::render::{FPoint, FRect, WindowCanvas};

use crate::color::{Rgb, shade};
use crate::screen::LOOP_MARK;
use crate::staff_lane::LaneClef;
use crate::staff_triplets::{Triplets, Value, third_value};
use crate::text::Text;
use crate::ui::Shapes;

/// How close two notes' starts are, in microseconds, to stack as one cluster on a staff: a chord
/// played in by hand starts its notes a little apart.
pub const CLUSTER_US: u64 = 40_000;

/// How much of a lane's notes one staff must take for Auto to pick it: nine in ten.
const FITTING_SHARE: f64 = 0.9;

/// The lowest key a treble staff takes for Auto: F3, three ledger lines under it.
const TREBLE_LOWEST: u8 = 53;

/// The highest key a bass staff takes for Auto: G4, three ledger lines over it.
const BASS_HIGHEST: u8 = 67;

/// The middle line of each staff, as a MIDI key: B4 on the treble, D3 on the bass. Auto, with
/// both staves fitting, picks the one whose middle the lane's median note is nearer.
const MIDDLE_LINE: [(Clef, u8); 2] = [(Clef::Treble, 71), (Clef::Bass, 50)];

/// Where the play line stands on a staff lane: a share of the lane's width from its left. Right
/// of it is what is coming, left of it what was just played.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum StaffLine {
    /// A quarter of the way in.
    #[default]
    Quarter,
    /// A third of the way in.
    Third,
    /// Half way.
    Half,
}

impl StaffLine {
    /// Every place, in the order the View panel offers them.
    pub const ALL: [StaffLine; 3] = [StaffLine::Quarter, StaffLine::Third, StaffLine::Half];

    /// The place's name in `settings.json` and for `--staff-line`: its share in percent.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            StaffLine::Quarter => "25",
            StaffLine::Third => "33",
            StaffLine::Half => "50",
        }
    }

    /// The place named `name`, as [`StaffLine::name`] gives it.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.name() == name)
    }

    /// The share of the lane's width it stands at, from its left.
    #[must_use]
    pub fn share(self) -> f32 {
        match self {
            StaffLine::Quarter => 0.25,
            StaffLine::Third => 1.0 / 3.0,
            StaffLine::Half => 0.5,
        }
    }

    /// The key of the words for the place, in the View panel.
    pub(crate) fn key(self) -> &'static str {
        match self {
            StaffLine::Quarter => "panel-staff-line-quarter",
            StaffLine::Third => "panel-staff-line-third",
            StaffLine::Half => "panel-staff-line-half",
        }
    }
}

/// Which staves a staff lane of notes draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Staves {
    /// One staff in this clef.
    One(Clef),
    /// The grand staff: treble over bass, split at middle C, joined by a brace.
    Grand,
}

impl Staves {
    /// The staves `clef` asks for, `auto` being what [`LaneClef::Auto`] picks.
    #[must_use]
    pub fn of(clef: LaneClef, auto: Staves) -> Self {
        match clef {
            LaneClef::Auto => auto,
            LaneClef::Treble => Staves::One(Clef::Treble),
            LaneClef::Bass => Staves::One(Clef::Bass),
            LaneClef::Grand => Staves::Grand,
        }
    }
}

/// The clef the notes of parts that play `programs` are written in an octave above where they
/// sound, as their printed music is: the treble for guitars alone, the bass for basses alone.
/// `None` for any other parts, guitars and basses together as well: they share a staff, which is
/// written as it sounds.
#[must_use]
pub fn octave_clef(programs: impl IntoIterator<Item = Option<u8>>) -> Option<Clef> {
    let of = |program: Option<u8>| match program {
        Some(24..=31) => Some(Clef::Treble),
        Some(32..=39) => Some(Clef::Bass),
        _ => None,
    };
    let mut programs = programs.into_iter();
    let clef = of(programs.next()?)?;
    programs.all(|p| of(p) == Some(clef)).then_some(clef)
}

/// `key` written an octave above where it sounds.
#[must_use]
pub fn octave_up(key: u8) -> u8 {
    key.saturating_add(12).min(127)
}

/// A lane's notes over the whole song, worked out once: what Auto picks, how far they reach,
/// and the key to write them in where the song sets none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reach {
    /// The staves [`LaneClef::Auto`] picks ([`auto_staves`]).
    pub auto: Staves,
    /// The lowest and highest key, of every note; `None` with none.
    pub all: Option<(u8, u8)>,
    /// The lowest and highest key at or above middle C, the grand staff's treble.
    pub treble: Option<(u8, u8)>,
    /// The lowest and highest key below middle C, the grand staff's bass.
    pub bass: Option<(u8, u8)>,
    /// The key the notes are written in where the song sets none ([`unwritten_key`]).
    pub unwritten: KeySignature,
    /// Whether the notes are written an octave above where they sound ([`Reach::octave_up`]).
    pub octave: bool,
}

impl Reach {
    /// The reach of `notes`, `(start_us, end_us, key)` each, transposed.
    #[must_use]
    pub fn of(notes: &[(u64, u64, u8)]) -> Self {
        let span = |keys: &mut dyn Iterator<Item = u8>| {
            keys.fold(None, |span: Option<(u8, u8)>, k| {
                Some(span.map_or((k, k), |(lo, hi)| (lo.min(k), hi.max(k))))
            })
        };
        let keys = || notes.iter().map(|&(_, _, k)| k);
        let middle_c = GrandStaffMetrics::MIDDLE_C;
        Self {
            auto: auto_staves(keys().collect()),
            all: span(&mut keys()),
            treble: span(&mut keys().filter(|&k| k >= middle_c)),
            bass: span(&mut keys().filter(|&k| k < middle_c)),
            unwritten: unwritten_key(notes),
            octave: false,
        }
    }

    /// The reach of `notes` written an octave above where they sound, on `clef`'s staff
    /// ([`octave_clef`]).
    #[must_use]
    pub fn octave_up(mut notes: Vec<(u64, u64, u8)>, clef: Clef) -> Self {
        for (_, _, key) in &mut notes {
            *key = octave_up(*key);
        }
        Self {
            auto: Staves::One(clef),
            octave: true,
            ..Self::of(&notes)
        }
    }

    /// The steps `clef`'s staff reaches from its bottom line over `span` keys, wide enough for
    /// either spelling of its outermost notes; the five lines alone with none.
    fn steps(span: Option<(u8, u8)>, clef: Clef) -> RangeInclusive<i32> {
        span.map_or(0..=8, |(lo, hi)| {
            SpelledPitch::from_midi_sharps(lo).staff_step(clef)
                ..=SpelledPitch::from_midi_flats(hi).staff_step(clef)
        })
    }
}

/// The staves [`LaneClef::Auto`] picks for a lane whose notes are `keys`, transposed: the treble
/// when nine in ten are at or above F3 (three ledger lines under it), the bass when nine in ten
/// are at or below G4 (three over it), the one whose middle line the median is nearer when both
/// hold, and the grand staff when neither does. Treble with no note.
#[must_use]
pub fn auto_staves(mut keys: Vec<u8>) -> Staves {
    if keys.is_empty() {
        return Staves::One(Clef::Treble);
    }
    let fits = |n: usize| n as f64 >= keys.len() as f64 * FITTING_SHARE;
    let treble = fits(keys.iter().filter(|&&k| k >= TREBLE_LOWEST).count());
    let bass = fits(keys.iter().filter(|&&k| k <= BASS_HIGHEST).count());
    match (treble, bass) {
        (true, false) => Staves::One(Clef::Treble),
        (false, true) => Staves::One(Clef::Bass),
        (false, false) => Staves::Grand,
        (true, true) => {
            let mid = keys.len() / 2;
            let (_, &mut median, _) = keys.select_nth_unstable(mid);
            let off = |line: u8| median.abs_diff(line);
            MIDDLE_LINE
                .into_iter()
                .min_by_key(|&(_, line)| off(line))
                .map_or(Staves::One(Clef::Treble), |(clef, _)| Staves::One(clef))
        }
    }
}

/// The key a lane's notes are written in where the song sets no key signature: the key estimated
/// from them ([`pm_song::estimate_key`], each weighted by how long it sounds), its relative
/// major's signature for a minor key; C when they name none. `notes` are `(start_us, end_us,
/// key)` each, the whole song's, transposed, so the estimate follows the transposition.
#[must_use]
pub fn unwritten_key(notes: &[(u64, u64, u8)]) -> KeySignature {
    pm_song::estimate_key(
        notes
            .iter()
            .map(|&(start, end, key)| (key, end.saturating_sub(start))),
    )
    .map_or(KeySignature::C, |k| KeySignature::new(k.fifths))
}

/// Whether `signatures`, a song's, say the key it is written in: not with none, and not when
/// every one is C major, the key a sequencer writes when nobody chose one. Over the corpus two
/// written signatures in three are C major and the estimate agrees with only a quarter of them;
/// where another key is written it agrees three times in four. C major beside another signature,
/// or minor-flagged (A minor), was chosen, and stands.
#[must_use]
pub fn key_written(signatures: &[pm_song::KeySignature]) -> bool {
    signatures.iter().any(|k| k.fifths != 0 || k.minor)
}

/// The key a lane is written in at `time_us`: the song's key signature there ([`Song::key_at`]),
/// moved by `transpose` as the notes are, or `unwritten` where the song sets none, or only C
/// major ([`key_written`]).
#[must_use]
pub fn key_at(song: &Song, transpose: i8, unwritten: KeySignature, time_us: u64) -> KeySignature {
    if !key_written(&song.tempo_map.key_signatures) {
        return unwritten;
    }
    song.key_at(time_us).map_or(unwritten, |k| {
        KeySignature::new(k.transposed(transpose).fifths)
    })
}

/// The staff or staves laid out in a lane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Geometry {
    /// One staff, in its clef.
    One(Clef, StaffMetrics),
    /// The grand staff.
    Grand(GrandStaffMetrics),
}

impl Geometry {
    /// Fits `staves` in `rect` with room for the notes `reach` gives, the line gap held to
    /// `gaps` ([`StaffMetrics::fit`]).
    #[must_use]
    pub fn fit(rect: FRect, staves: Staves, reach: &Reach, gaps: RangeInclusive<f32>) -> Self {
        match staves {
            Staves::One(clef) => {
                let steps = Reach::steps(reach.all, clef);
                // With room under the clef for its 8.
                let lowest = if reach.octave {
                    pm_staff::octave_down_step(clef).min(*steps.start())
                } else {
                    *steps.start()
                };
                let metrics = StaffMetrics::fit(rect, lowest, *steps.end(), gaps);
                Geometry::One(clef, metrics)
            }
            Staves::Grand => Geometry::Grand(GrandStaffMetrics::fit(
                rect,
                Reach::steps(reach.treble, Clef::Treble),
                Reach::steps(reach.bass, Clef::Bass),
                gaps,
            )),
        }
    }

    /// The staff `key` goes on, with its clef.
    #[must_use]
    pub fn staff_for_key(&self, key: u8) -> (Clef, &StaffMetrics) {
        match self {
            Geometry::One(clef, metrics) => (*clef, metrics),
            Geometry::Grand(grand) => grand.staff_for_key(key),
        }
    }

    /// Each staff, top to bottom, with its clef.
    pub fn staves(&self) -> impl Iterator<Item = (Clef, &StaffMetrics)> {
        let (first, second) = match self {
            Geometry::One(clef, metrics) => ((*clef, metrics), None),
            Geometry::Grand(grand) => (
                (Clef::Treble, &grand.treble),
                Some((Clef::Bass, &grand.bass)),
            ),
        };
        std::iter::once(first).chain(second)
    }

    /// The line gap, the same on both staves of the grand staff.
    #[must_use]
    pub fn line_gap(&self) -> f32 {
        match self {
            Geometry::One(_, metrics) => metrics.line_gap,
            Geometry::Grand(grand) => grand.treble.line_gap,
        }
    }

    /// The top line of the highest staff and the bottom line of the lowest, where bar lines run.
    #[must_use]
    pub fn span_y(&self) -> (f32, f32) {
        match self {
            Geometry::One(_, metrics) => (metrics.top_line_y, metrics.bottom_line_y),
            Geometry::Grand(grand) => (grand.top_y(), grand.bottom_y()),
        }
    }

    /// How wide the fixed start of the lane is in `key` and `meter` (a time signature's upper
    /// and lower numbers, if any), the time signature drawn at `meter_scale` of its full size:
    /// the brace on the grand staff, the clef, the key signature and the time signature, with
    /// room either side.
    #[must_use]
    pub fn start_width(&self, key: KeySignature, meter: Option<(u8, u8)>, meter_scale: f32) -> f32 {
        let gap = self.line_gap();
        let (_, metrics) = self.staves().next().expect("a staff");
        let brace = match self {
            Geometry::One(..) => 0.0,
            Geometry::Grand(grand) => grand.brace_width(),
        };
        let time = meter.map_or(0.0, |(n, d)| {
            metrics.time_signature_width(n, d, meter_scale)
        });
        gap * 0.6
            + brace
            + metrics.clef_width()
            + metrics.key_signature_width(key)
            + time
            + gap * 0.4
    }

    /// The size to draw `meter` at, of its full size, so the fixed start fits in `room`: full
    /// where it fits, else as small as it must be, down to [`StaffMetrics::MIN_TIME_SCALE`].
    #[must_use]
    pub fn meter_scale(&self, key: KeySignature, meter: Option<(u8, u8)>, room: f32) -> f32 {
        let without = self.start_width(key, None, 1.0);
        let full = self.start_width(key, meter, 1.0) - without;
        if full <= 0.0 {
            return 1.0;
        }
        ((room - without) / full).clamp(StaffMetrics::MIN_TIME_SCALE, 1.0)
    }
}

/// A note of a staff lane to lay out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RollNote {
    /// When it starts, in microseconds.
    pub start_us: u64,
    /// When it ends.
    pub end_us: u64,
    /// Its key as written: transposed, and an octave up with [`Roll::octave`].
    pub key: u8,
    /// Its head's color, before it darkens.
    pub color: Rgb,
    /// The part it is in, which a click on it picks.
    pub part: usize,
    /// Whether its part is heard: a note of a silent part is never marked as played.
    pub sounds: bool,
}

/// A moment of a staff lane: where it is, how fast it moves, and how its notes are written.
#[derive(Clone, Copy)]
pub struct Roll<'a> {
    /// The moment shown, in microseconds: at [`Roll::play_x`].
    pub now_us: u64,
    /// The lane's left and right edges.
    pub edges: (f32, f32),
    /// The play line's x.
    pub play_x: f32,
    /// The size the time signature at the start is drawn at, of its full size
    /// ([`Geometry::meter_scale`]): smaller where the play line stands near the start.
    pub meter_scale: f32,
    /// How many pixels a microsecond moves a note left.
    pub px_per_us: f64,
    /// The staves.
    pub geometry: &'a Geometry,
    /// Whether the notes, and the keys held, are written an octave above where they sound, which a
    /// small 8 under the clef says.
    pub octave: bool,
    /// The key at a moment ([`key_at`]).
    pub key: &'a dyn Fn(u64) -> KeySignature,
    /// The song's beats and key changes.
    pub tempo_map: &'a TempoMap,
    /// Whether every beat has its line, the bars' stronger; off, the bars' alone.
    pub beat_lines: bool,
    /// Which heads go dark once their notes have started.
    pub darken: crate::view::Darken,
    /// Whether each head carries its note's letter.
    pub names: bool,
    /// Whether a note's length is written as a note value (its head, stem, flags and dot);
    /// off, a tail along its line or space as long as it lasts.
    pub durations: bool,
    /// The keys held on the player's MIDI instrument, one bit per key: what the player plays,
    /// beside the notes as transposed, an octave up with [`Roll::octave`]. Hollow heads at the play
    /// line.
    pub held: u128,
    /// The held heads' color.
    pub held_color: Rgb,
    /// The loop's A and B, in microseconds.
    pub loop_marks: [Option<u64>; 2],
}

impl Roll<'_> {
    /// The x of the moment `time_us`.
    #[must_use]
    pub fn x_of(&self, time_us: u64) -> f32 {
        let ahead = time_us as f64 - self.now_us as f64;
        (f64::from(self.play_x) + ahead * self.px_per_us) as f32
    }

    /// The moments at the lane's left and right edges, the first no earlier than 0.
    #[must_use]
    pub fn in_view(&self) -> (u64, u64) {
        let us = |px: f32| (f64::from(px.max(0.0)) / self.px_per_us.max(1e-12)) as u64;
        let (left, right) = self.edges;
        (
            self.now_us.saturating_sub(us(self.play_x - left)),
            self.now_us.saturating_add(us(right - self.play_x)),
        )
    }

    /// The moments [`lay_out`] is to be given the notes between: those in view, and with
    /// [`Roll::durations`] more either side. After, as far again past the right edge and two
    /// whole notes at least, as a note's written length can end where the next note starts and a
    /// rest lasts until it. Before, from the bar a whole note before the left edge, so a rest in
    /// view knows where the silence it is in began: no note before that can still be written as
    /// sounding, a whole note being the longest value.
    #[must_use]
    pub fn notes_wanted(&self) -> (u64, u64) {
        let (from, until) = self.in_view();
        if !self.durations {
            return (from, until);
        }
        let whole = |at: u64| 4 * u64::from(self.tempo_map.tempo_at(at).us_per_quarter.max(1));
        let ahead = until.saturating_sub(from).max(2 * whole(until));
        (
            bar_at(self.tempo_map, from.saturating_sub(whole(from))),
            until.saturating_add(ahead),
        )
    }
}

/// The start of the bar holding `time_us`: its downbeat, or `time_us` itself before the first
/// one or with no beats.
fn bar_at(map: &TempoMap, time_us: u64) -> u64 {
    let past = map.beats.partition_point(|b| b.time_us <= time_us);
    map.beats[..past]
        .iter()
        .rev()
        .find(|b| b.is_downbeat())
        .map_or(time_us, |b| b.time_us)
}

/// A note's tail: a bar along its line or space as long as it lasts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tail {
    /// Where it is drawn.
    pub rect: FRect,
    /// Its color.
    pub color: Rgb,
    /// The edge it is drawn with while its note is played ([`lit`]); none otherwise.
    pub edge: Option<Rgb>,
}

/// A staff lane laid out at a moment: what [`draw`] draws, back to front.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RollLayout {
    /// Each beat line's x, and whether it starts a bar.
    pub beats: Vec<(f32, bool)>,
    /// Where the key changes, a thin double bar.
    pub key_changes: Vec<f32>,
    /// The notes' tails, none with [`Roll::durations`].
    pub tails: Vec<Tail>,
    /// The clusters of heads, each on its staff, with their accidentals and ledger lines.
    pub clusters: Vec<(Clef, ClusterLayout)>,
    /// The beams joining short notes in one beat ([`beat_of`]).
    pub beams: Vec<Beam>,
    /// The rests in the staves' silences ([`rests`]), none without [`Roll::durations`].
    pub rests: Vec<Rest>,
    /// The triplets' marks, each on its staff, none without [`Roll::durations`].
    pub tuplets: Vec<(Clef, Tuplet)>,
    /// The loop's marks in the lane: each one's x and letter.
    pub loop_marks: Vec<(f32, &'static str)>,
    /// The keys held on the player's instrument, hollow heads just left of the play line, one
    /// cluster on each staff they reach.
    pub held: Vec<(Clef, ClusterLayout)>,
    /// Where each note is, head and tail (its head alone with [`Roll::durations`]), with its
    /// part, in the order drawn: a click picks it.
    pub spots: Vec<(FRect, usize)>,
}

/// A rest on a staff: the value it is written as, and the x of the moment it starts, which it is
/// centered on as a head is on its note's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rest {
    /// The staff it is on.
    pub clef: Clef,
    /// Its value.
    pub value: Duration,
    /// When it starts, in microseconds.
    pub start_us: u64,
    /// Its middle.
    pub x: f32,
    /// The staff step its middle stands on: the middle line, 4, unless a beam over the gap it is
    /// in moves it out of the way, a line gap at a time ([`clear_of_beams`]).
    pub step: i32,
}

/// Lays out `notes` (by start, transposed, those in [`Roll::notes_wanted`] or more) at `roll`'s
/// moment: the beat lines, key changes and loop marks in view, each note's tail (or, with
/// [`Roll::durations`], its value), and its head in a cluster with those starting within
/// [`CLUSTER_US`] of it on its staff, spelled in the key at the cluster's start and darkened once
/// started as [`Roll::darken`] says; and the keys held ([`held`]).
#[must_use]
pub fn lay_out(roll: &Roll, notes: &[RollNote]) -> RollLayout {
    let (from, until) = roll.in_view();
    let (left, right) = roll.edges;
    let map = roll.tempo_map;
    let first = map.beats.partition_point(|b| b.time_us < from);
    let beats: Vec<(f32, bool)> = map.beats[first..]
        .iter()
        .take_while(|b| b.time_us <= until)
        .filter(|b| b.is_downbeat() || roll.beat_lines && map.is_counted(b))
        .map(|b| (roll.x_of(b.time_us), b.is_downbeat()))
        .collect();
    let key_changes: Vec<f32> = map
        .key_signatures
        .windows(2)
        .filter(|w| w[0].fifths != w[1].fifths && (from..=until).contains(&w[1].time_us))
        .map(|w| roll.x_of(w[1].time_us))
        .collect();
    let loop_marks = roll
        .loop_marks
        .into_iter()
        .zip(["A", "B"])
        .filter_map(|(at, letter)| {
            let x = roll.x_of(at?);
            (left..=right).contains(&x).then_some((x, letter))
        })
        .collect();

    let mut tails = Vec::new();
    let mut spots = Vec::new();
    let triplets = if roll.durations {
        Triplets::of(roll.geometry, map, notes)
    } else {
        Triplets::default()
    };
    let mut written_out = Written::new(&triplets);
    // The cluster open on each staff: its start, and its notes.
    let mut open: Vec<(Clef, u64, Vec<RollNote>)> = Vec::new();
    for (at, note) in notes.iter().enumerate() {
        let (end_x, start_x) = (roll.x_of(note.end_us), roll.x_of(note.start_us));
        let in_lane = end_x >= left && start_x <= right;
        // With durations, the notes past the edges too, as far as they are given: a beam
        // reaching past an edge leans as it does when it is all in view.
        if !in_lane && !roll.durations {
            continue;
        }
        // Written as long as it is read, with durations.
        let note = &RollNote {
            end_us: if roll.durations {
                written_end(roll.geometry, map, notes, at)
            } else {
                note.end_us
            },
            ..*note
        };
        let (clef, metrics) = roll.geometry.staff_for_key(note.key);
        let color = tone(roll, note);
        let lit = lit(roll, note);
        // Along its line or space, from its head to its end.
        let key = (roll.key)(note.start_us);
        let y = metrics.y_for_step(key.spell(note.key).staff_step(clef));
        let h = (metrics.line_gap * 0.5).max(2.0);
        if !roll.durations {
            tails.push(Tail {
                rect: FRect::new(start_x, y - h * 0.5, (end_x - start_x).max(0.0), h),
                color: shade(color, 0.55),
                edge: lit,
            });
        }
        let (rx, ry) = (metrics.note_rx, metrics.note_ry);
        let end_x = if roll.durations { start_x } else { end_x };
        let (x0, x1) = (
            (start_x - rx).max(left),
            (end_x.max(start_x + rx)).min(right),
        );
        if in_lane {
            spots.push((
                FRect::new(x0, y - ry, (x1 - x0).max(0.0), ry * 2.0),
                note.part,
            ));
        }
        match open.iter().position(|(c, ..)| *c == clef) {
            Some(at) if note.start_us <= open[at].1 + CLUSTER_US => open[at].2.push(*note),
            Some(at) => {
                let done = std::mem::replace(&mut open[at], (clef, note.start_us, vec![*note]));
                written_out.close(roll, done);
            }
            None => open.push((clef, note.start_us, vec![*note])),
        }
    }
    for done in open {
        written_out.close(roll, done);
    }
    let Written {
        mut clusters,
        starts,
        mut beams,
        ..
    } = written_out.finish(roll);
    let rests = if roll.durations {
        clear_of_beams(roll.geometry, rests(roll, notes, &triplets), &beams)
    } else {
        Vec::new()
    };
    let tuplets = tuplets(roll, &triplets, (&clusters, &starts), &rests, &beams);
    // What has left the lane was laid out for the beams reaching into it.
    clusters.retain(|(_, c)| c.max_x >= left || !roll.durations);
    beams.retain(|(_, b)| b.to.0 >= left);
    let beams: Vec<Beam> = beams.into_iter().map(|(_, b)| b).collect();
    // What a line keeps clear of: each cluster and rest, where it stands and how far it reaches.
    let mut taken: Vec<(f32, f32, f32)> = clusters.iter().filter_map(|(_, c)| room_of(c)).collect();
    taken.extend(rests.iter().map(|rest| {
        let (lo, hi) = pm_staff::rest_extent(metrics_of(roll.geometry, rest.clef), rest.value);
        (rest.x, rest.x + lo, rest.x + hi)
    }));
    // Bar, beat and key-change lines in the gap between the notes either side, clear of both.
    let early_px = (BEAT_EARLY_US as f64 * roll.px_per_us) as f32;
    let gap = roll.geometry.line_gap();
    let clear = |x: f32, half: f32| clear_of(x, &taken, early_px, gap * LINE_CLEARANCE_GAPS + half);
    let beats = beats
        .into_iter()
        .map(|(x, bar)| (clear(x, 1.0), bar))
        .collect();
    // A key change's double bar is two thin lines a fifth of a gap either side of it.
    let key_changes = key_changes
        .into_iter()
        .map(|x| clear(x, gap * 0.3))
        .collect();
    RollLayout {
        beats,
        key_changes,
        tails,
        clusters,
        beams,
        rests,
        tuplets,
        loop_marks,
        held: held(roll),
        spots,
    }
}

/// How much room, in line gaps, a bar or beat line keeps from the notes either side of it.
const LINE_CLEARANCE_GAPS: f32 = 0.5;

/// Where `cluster` stands, the x of its lowest head (never moved aside for a second), and how far
/// it reaches left and right, ledger lines in; none with no head.
fn room_of(cluster: &ClusterLayout) -> Option<(f32, f32, f32)> {
    let anchor = cluster.notes.first()?.x;
    let (x0, x1) = cluster
        .ledgers
        .iter()
        .fold((cluster.min_x, cluster.max_x), |(a, b), l| {
            (a.min(l.x0), b.max(l.x1))
        });
    Some((anchor, x0, x1))
}

/// Where a bar, beat or key-change line meant for `x` is drawn, its middle `half_room` from any
/// note or rest (half its width and the room it keeps): at `x` when that is clear of them, else
/// moved into the gap between the last before it and the first after it, as engraving has it (a
/// note never sits on a bar line); in the middle of the gap when the gap is too narrow for the
/// room. `taken` is each one's anchor, where it stands, and its left and right; those after the
/// line are those standing no more than `early_px` before it, so a note played a little early
/// stays in its bar. Every note keeps its place, so the timing read off it holds.
#[must_use]
fn clear_of(x: f32, taken: &[(f32, f32, f32)], early_px: f32, half_room: f32) -> f32 {
    let (mut before, mut after) = (f32::NEG_INFINITY, f32::INFINITY);
    for &(anchor, x0, x1) in taken {
        if anchor < x - early_px {
            before = before.max(x1);
        } else {
            after = after.min(x0);
        }
    }
    let (lo, hi) = (before + half_room, after - half_room);
    if lo <= hi {
        x.clamp(lo, hi)
    } else {
        (before + after) * 0.5
    }
}

/// How far after a beat a note may start and still be counted in the beat before it, in
/// microseconds: a note played a little early is not split from the notes it belongs with.
const BEAT_EARLY_US: u64 = 20_000;

/// The beat a note starting at `start_us` is in, to beam it with the notes in the same one: the
/// last beat a player counts ([`TempoMap::is_counted`], so a dotted beat in a compound meter) at
/// or before it, by index; with no beats in the map, the quarter note it is in by the tempo.
#[must_use]
pub fn beat_of(map: &TempoMap, start_us: u64) -> u64 {
    if map.beats.is_empty() {
        let us_per_q = u64::from(map.tempo_at(start_us).us_per_quarter.max(1));
        return (start_us + BEAT_EARLY_US) / us_per_q;
    }
    let past = map
        .beats
        .partition_point(|b| b.time_us <= start_us + BEAT_EARLY_US);
    map.beats[..past]
        .iter()
        .rposition(|b| map.is_counted(b))
        .map_or(u64::MAX, |i| i as u64)
}

/// How the short notes starting at a moment are grouped for beaming when all of the group are
/// plain eighths, as printed music beams them: by the half bar in 4/4, the whole bar in 3/4 and
/// the half note in 2/2. The group's first beat, by index; none in another meter, where every
/// short note is beamed by the beat ([`beat_of`]), or with no beats in `map`.
fn eighths_group(map: &TempoMap, start_us: u64) -> Option<u64> {
    let at = map
        .beats
        .partition_point(|b| b.time_us <= start_us + BEAT_EARLY_US)
        .checked_sub(1)?;
    let beat = map.beats[at];
    let unit = map
        .time_signature_at(beat.time_us)
        .map_or(4, |s| s.denominator);
    let into = match (beat.beats_in_bar, unit) {
        (4, 4) => beat.beat % 2,
        (3, 4) => beat.beat,
        (_, 2) => 0,
        _ => return None,
    };
    Some((at as u64).saturating_sub(u64::from(into)))
}

/// The clusters of a lane laid out so far, and the beams across them once it is all given
/// ([`Written::finish`]).
struct Written<'a> {
    /// The beats played in triplets.
    triplets: &'a Triplets,
    /// The clusters, each on its staff.
    clusters: Vec<(Clef, ClusterLayout)>,
    /// When each of [`Written::clusters`] starts, in microseconds.
    starts: Vec<u64>,
    /// What starts at each moment on each staff, by time.
    moments: Vec<Moment>,
    /// The beams, each on its staff.
    beams: Vec<(Clef, Beam)>,
}

/// The notes starting together on one staff, as they are written: a cluster a value.
struct Moment {
    /// The staff.
    clef: Clef,
    /// When they start, in microseconds.
    start_us: u64,
    /// When the longest of them ends as written, in microseconds.
    end_us: u64,
    /// Their clusters, in [`Written::clusters`].
    clusters: Range<usize>,
    /// The one of them that can be beamed: the only one with a flag.
    short: Option<usize>,
    /// Whether every one with a flag is a plain eighth, neither dotted nor in a triplet.
    eighths: bool,
}

/// What a run of beamed notes is in: a triplet beat by its start, so the notes beamed are those
/// its mark takes in; a group of eighths ([`eighths_group`]) or a beat ([`beat_of`]) by index; or
/// a half of a beat that is a half note, by index and which.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RunBeat {
    Triplet(u64),
    Eighths(u64),
    Beat(u64),
    HalfBeat(u64, bool),
}

impl RunBeat {
    /// What the short notes starting at `start_us` on `clef`'s staff are beamed in, were they
    /// not all eighths.
    fn of(map: &TempoMap, triplets: &Triplets, clef: Clef, start_us: u64) -> Self {
        if let Some(beat) = triplets.at(clef, start_us) {
            return Self::Triplet(beat.from_us);
        }
        let index = beat_of(map, start_us);
        let beat = usize::try_from(index).ok().and_then(|i| map.beats.get(i));
        match beat {
            Some(beat)
                if map
                    .time_signature_at(beat.time_us)
                    .is_some_and(|s| s.denominator == 2) =>
            {
                let quarter = u64::from(map.tempo_at(beat.time_us).us_per_quarter);
                let second = start_us + BEAT_EARLY_US >= beat.time_us + quarter;
                Self::HalfBeat(index, second)
            }
            _ => Self::Beat(index),
        }
    }
}

impl<'a> Written<'a> {
    /// Nothing laid out yet, of a lane whose triplet beats are `triplets`.
    fn new(triplets: &'a Triplets) -> Self {
        Self {
            triplets,
            clusters: Vec::new(),
            starts: Vec::new(),
            moments: Vec::new(),
            beams: Vec::new(),
        }
    }

    /// Lays out the cluster `notes` on `clef`'s staff starting at `start`: written as note
    /// values with [`Roll::durations`], to be beamed by [`Written::finish`].
    fn close(&mut self, roll: &Roll, (clef, start, notes): (Clef, u64, Vec<RollNote>)) {
        let first = self.clusters.len();
        if roll.durations {
            let laid = written(roll, self.triplets, (clef, start), &notes);
            let flagged = || {
                laid.iter()
                    .enumerate()
                    .filter(|(_, (v, _))| v.duration.has_flag())
            };
            let short = flagged().next().filter(|_| flagged().count() == 1);
            let us_per_q = f64::from(roll.tempo_map.tempo_at(start).us_per_quarter.max(1));
            let beats = laid.iter().map(|(v, _)| v.beats()).fold(0.0, f64::max);
            self.moments.push(Moment {
                clef,
                start_us: start,
                end_us: start + (beats * us_per_q) as u64,
                clusters: first..first + laid.len(),
                short: short.map(|(i, _)| first + i),
                eighths: flagged().all(|(_, (v, _))| !v.triplet && v.duration == Duration::Eighth),
            });
            self.clusters
                .extend(laid.into_iter().map(|(_, c)| (clef, c)));
        } else {
            self.clusters
                .push((clef, cluster(roll, clef, start, &notes)));
        }
        self.starts.resize(self.clusters.len(), start);
    }

    /// Beams the short notes: on each staff, those one after another in one group of eighths
    /// ([`eighths_group`]), or in one beat where the group has any shorter ([`RunBeat::of`]). A
    /// moment with no short note ends the run, and so does a rest between two beats. A longer note
    /// starting with a short one does not: it is another voice, held under or over the run.
    fn finish(mut self, roll: &Roll) -> Self {
        let map = roll.tempo_map;
        let moments = std::mem::take(&mut self.moments);
        for (clef, _) in roll.geometry.staves() {
            let on = || moments.iter().filter(|m| m.clef == clef);
            // The groups with something shorter than an eighth in them, or a triplet.
            let mixed: Vec<u64> = on()
                .filter(|m| !m.eighths)
                .filter_map(|m| eighths_group(map, m.start_us))
                .collect();
            let mut run: Vec<&Moment> = Vec::new();
            let mut run_beat = None;
            // The beat of the moment before, and until when the notes so far are written.
            let mut before = None;
            let mut sounding_until = 0;
            for moment in on() {
                let start = moment.start_us;
                let beat = RunBeat::of(map, self.triplets, clef, start);
                let group = eighths_group(map, start).filter(|g| !mixed.contains(g));
                let within = moment.short.map(|_| group.map_or(beat, RunBeat::Eighths));
                let us_per_q = f64::from(map.tempo_at(start).us_per_quarter.max(1));
                let rest =
                    start.saturating_sub(sounding_until) as f64 >= SHORTEST_REST_BEATS * us_per_q;
                if within.is_none() || within != run_beat || rest && before != Some(beat) {
                    self.beam(roll, clef, &std::mem::take(&mut run));
                }
                if within.is_some() {
                    run.push(moment);
                }
                run_beat = within;
                before = Some(beat);
                sounding_until = sounding_until.max(moment.end_us);
            }
            self.beam(roll, clef, &run);
        }
        self
    }

    /// Beams `run` on `clef`'s staff ([`pm_staff::beam`]), two moments or more. Where longer
    /// notes start with some of them, the run's stems point the way most of those short notes'
    /// already do, and the longer ones' the other.
    fn beam(&mut self, roll: &Roll, clef: Clef, run: &[&Moment]) {
        if run.len() < 2 {
            return;
        }
        let shorts: Vec<usize> = run.iter().filter_map(|m| m.short).collect();
        // Which way the short note's stem points at each moment it is beside a longer one.
        let beside: Vec<bool> = run
            .iter()
            .filter(|m| m.clusters.len() > 1)
            .filter_map(|m| self.clusters[m.short?].1.stem.map(|s| s.up))
            .collect();
        let ups = beside.iter().filter(|&&up| up).count();
        let up = (!beside.is_empty()).then_some(ups * 2 >= beside.len());
        let mut laid: Vec<ClusterLayout> =
            shorts.iter().map(|&i| self.clusters[i].1.clone()).collect();
        let beams = pm_staff::beam(metrics_of(roll.geometry, clef), &mut laid, up);
        for (&i, cluster) in shorts.iter().zip(laid) {
            self.clusters[i].1 = cluster;
        }
        if let Some(up) = up {
            for moment in run {
                for i in moment.clusters.clone().filter(|&i| Some(i) != moment.short) {
                    self.clusters[i].1.point_stem(!up);
                }
            }
        }
        self.beams.extend(beams.into_iter().map(|b| (clef, b)));
    }
}

/// How wide a loop mark's letter is, drawn at twice the debug font's eight pixels.
const LOOP_LETTER_W: f32 = 16.0;

/// How far left of the play line the held heads stand, in head radii: a head's width and a
/// little, so a held key and the note to play on one step stand side by side.
const HELD_SHIFT: f32 = 2.4;

/// The keys held on the player's instrument ([`Roll::held`]) at `roll`'s moment: hollow heads in
/// [`Roll::held_color`], spelled in the key there with accidentals against it, on the staff each
/// key goes on, one cluster a staff, just left of the play line.
fn held(roll: &Roll) -> Vec<(Clef, ClusterLayout)> {
    if roll.held == 0 {
        return Vec::new();
    }
    let key = (roll.key)(roll.now_us);
    let mut staves: Vec<(Clef, Vec<NoteHead>)> = Vec::new();
    for k in (0..128u8).filter(|&k| roll.held & (1u128 << k) != 0) {
        let (clef, _) = roll.geometry.staff_for_key(k);
        let head = NoteHead {
            pitch: key.spell(k),
            color: roll.held_color,
            hollow: true,
            label: None,
            ring: None,
        };
        match staves.iter_mut().find(|(c, _)| *c == clef) {
            Some((_, heads)) => heads.push(head),
            None => staves.push((clef, vec![head])),
        }
    }
    staves
        .into_iter()
        .map(|(clef, heads)| {
            let metrics = metrics_of(roll.geometry, clef);
            let x = roll.play_x - metrics.note_rx * HELD_SHIFT;
            (
                clef,
                ClusterLayout::layout_in_key(metrics, clef, x, &heads, key),
            )
        })
        .collect()
}

/// The edge `note` is marked with at `roll`'s moment while it is played, as a falling note being
/// played is edged in white: its part heard and the moment between its start and its end. None
/// with [`Roll::darken`], which darkens a note once started so it does not draw the eye.
fn lit(roll: &Roll, note: &RollNote) -> Option<Rgb> {
    let span = (note.start_us, note.end_us);
    crate::view::is_lit(span, roll.now_us, !note.sounds, roll.darken).then_some(crate::view::LIT)
}

/// `note`'s head color at `roll`'s moment: lightened as it is struck ([`crate::view::with_light`]), or
/// darker once it has started, as [`Roll::darken`] says.
fn tone(roll: &Roll, note: &RollNote) -> Rgb {
    if roll.darken.darkens(note.start_us, roll.now_us) {
        shade(note.color, 0.5)
    } else {
        let light =
            crate::view::struck_light(note.start_us, roll.now_us, !note.sounds, roll.darken);
        crate::view::with_light(note.color, light)
    }
}

/// The cluster of `notes` on `clef`'s staff starting at `start_us`, at its x, in the key there;
/// a key twice is one head.
fn cluster(roll: &Roll, clef: Clef, start_us: u64, notes: &[RollNote]) -> ClusterLayout {
    let key = (roll.key)(start_us);
    let mut heads: Vec<NoteHead> = Vec::with_capacity(notes.len());
    let mut keys: Vec<u8> = Vec::with_capacity(notes.len());
    for note in notes {
        if keys.contains(&note.key) {
            continue;
        }
        keys.push(note.key);
        let pitch = key.spell(note.key);
        heads.push(NoteHead {
            pitch,
            color: tone(roll, note),
            hollow: false,
            label: roll.names.then(|| pitch.label()),
            ring: lit(roll, note),
        });
    }
    let metrics = metrics_of(roll.geometry, clef);
    ClusterLayout::layout_in_key(metrics, clef, roll.x_of(start_us), &heads, key)
}

/// How far past the next note's start a note may sound and still be written as ending there, as a
/// share of a beat (a quarter note), and of the time from its own start to that one: the longer
/// of the two. Farther, it is held over the next.
const LEGATO_SHARE: u64 = 4;

/// When `notes[at]` ends as written: where the next note on its staff starts, when it sounds
/// from three quarters of the way there to a little past it, a [`LEGATO_SHARE`] (a note let go a
/// little early, or held into the next as a legato player does, is written as long as the beat it
/// takes); else where it stops sounding (a note held over others, or a gap that is a rest).
/// `notes` are by start.
#[must_use]
pub fn written_end(geometry: &Geometry, map: &TempoMap, notes: &[RollNote], at: usize) -> u64 {
    let note = &notes[at];
    let (clef, _) = geometry.staff_for_key(note.key);
    let next = notes[at + 1..]
        .iter()
        .find(|n| {
            n.start_us > note.start_us + CLUSTER_US && geometry.staff_for_key(n.key).0 == clef
        })
        .map(|n| n.start_us);
    let sounded = note.end_us.saturating_sub(note.start_us);
    match next {
        Some(next) => {
            let gap = next - note.start_us;
            let quarter = u64::from(map.tempo_at(note.start_us).us_per_quarter);
            let legato = gap.max(quarter) / LEGATO_SHARE;
            if sounded * 4 >= gap * 3 && sounded <= gap + legato {
                next
            } else {
                note.end_us
            }
        }
        None => note.end_us,
    }
}

/// How short a silence on a staff may be and still be written as a rest, in quarter-note beats:
/// three quarters of a sixteenth, so a note let go a little early leaves none.
const SHORTEST_REST_BEATS: f64 = 0.1875;

/// The rest values, longest first, each in sixteenths.
const REST_VALUES: [(u32, Duration); 8] = [
    (16, Duration::Whole),
    (12, Duration::DottedHalf),
    (8, Duration::Half),
    (6, Duration::DottedQuarter),
    (4, Duration::Quarter),
    (3, Duration::DottedEighth),
    (2, Duration::Eighth),
    (1, Duration::Sixteenth),
];

/// The rest values in a triplet beat, longest first, each in thirds of it.
const THIRD_RESTS: [(u32, Duration); 3] = [
    (3, Duration::Quarter),
    (2, third_value(2).duration),
    (1, third_value(1).duration),
];

/// Where a bar's beats are, in sixteenths: what [`Meter::rests`] splits a silence by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Meter {
    /// How long the bar is.
    bar: u32,
    /// How long the beat a player counts is, dotted in a compound meter.
    beat: u32,
    /// Whether the beat is dotted, in three parts.
    compound: bool,
}

impl Meter {
    /// The bar holding `time_us` in `map`, and how far into it that is, in sixteenths. None with
    /// no beats, or with beats shorter than a sixteenth.
    fn at(map: &TempoMap, time_us: u64) -> Option<(Self, f64)> {
        let past = map
            .beats
            .partition_point(|b| b.time_us <= time_us + BEAT_EARLY_US);
        let beat = map.beats.get(past.checked_sub(1)?)?;
        let signature = map.time_signature_at(beat.time_us);
        let written = 16 / signature.map_or(4, |s| u32::from(s.denominator.max(1)));
        if written == 0 {
            return None;
        }
        let compound = signature.is_some_and(|s| s.is_compound());
        let us_per_q = f64::from(map.tempo_at(time_us).us_per_quarter.max(1));
        let into = (time_us as f64 - beat.time_us as f64) * 4.0 / us_per_q;
        let meter = Self {
            bar: u32::from(beat.beats_in_bar) * written,
            beat: written * if compound { 3 } else { 1 },
            compound,
        };
        Some((meter, f64::from(u32::from(beat.beat) * written) + into))
    }

    /// The longest step of the meter that starts `at` sixteenths into the bar: half the bar of
    /// four beats, a beat, or a part of one.
    fn step(self, at: u32) -> u32 {
        if at.is_multiple_of(self.beat) {
            let halves = self.bar == self.beat * 4 && at.is_multiple_of(self.beat * 2);
            return self.beat * if halves { 2 } else { 1 };
        }
        let mut step = self.beat / if self.compound { 3 } else { 2 };
        while step > 1 && !at.is_multiple_of(step) {
            step /= 2;
        }
        step.max(1)
    }

    /// The rests a silence of `long` sixteenths from `at` into the bar is written as, each no
    /// longer than the step of the meter it starts on ([`Meter::step`]), so every beat shows. A
    /// dotted one is a dotted beat or two, or a dotted eighth from the start of a quarter. A whole
    /// bar is one rest, of the bar's length where a value has it, else a whole.
    fn rests(self, at: u32, long: u32) -> Vec<(u32, Duration)> {
        if at == 0 && long == self.bar {
            let value = REST_VALUES.into_iter().find(|&(size, _)| size == long);
            return vec![(long, value.map_or(Duration::Whole, |(_, v)| v))];
        }
        let mut out = Vec::new();
        let (mut at, end) = (at, at + long);
        while at < end {
            let most = self.step(at).min(end - at);
            let fits = |&(size, value): &(u32, Duration)| {
                let dotted = if self.compound {
                    size.is_multiple_of(self.beat)
                } else {
                    size == 3 && at.is_multiple_of(4)
                };
                size <= most && (!value.is_dotted() || dotted)
            };
            // A step is a sixteenth at least, and so is the shortest value.
            let Some(rest) = REST_VALUES.into_iter().find(fits) else {
                break;
            };
            out.push(rest);
            at += rest.0;
        }
        out
    }
}

/// The values a silence of `parts` is written as, whatever the meter: the longest of `values`
/// that fit, one after another.
fn longest(values: &[(u32, Duration)], parts: u32) -> Vec<(u32, Duration)> {
    let mut left = parts;
    let mut out = Vec::new();
    for &(size, value) in values {
        while left >= size {
            out.push((size, value));
            left -= size;
        }
    }
    out
}

/// The rests of `notes` (by start, transposed, from [`Roll::notes_wanted`]) on each staff, in
/// view: where no note on it is written as sounding, from where the last one's value ends
/// ([`value_of`], of its [`written_end`]) to where the next starts. A silence is split at every
/// bar line, as printed music never carries a rest over one, and each piece at the steps of the
/// meter, to the nearest sixteenth ([`Meter::rests`]), each rest standing at the moment it
/// starts. With no beats, each is the longest values that fit. A piece shorter than [`SHORTEST_REST_BEATS`] is none. What of it is in
/// a beat of `triplets` is a piece of its own, written to the nearest third of the beat, none
/// under three quarters of one, and laid out past the lane's edges too, as its mark takes it in.
///
/// A silence runs from the first bar the notes were given from, or the first beat, to the last
/// beat, the song's end: the bars before a part comes in, and after it stops, have their rests.
/// With no beats it runs only between notes.
#[must_use]
pub fn rests(roll: &Roll, notes: &[RollNote], triplets: &Triplets) -> Vec<Rest> {
    let map = roll.tempo_map;
    let (wanted_from, wanted_until) = roll.notes_wanted();
    let (left, right) = roll.edges;
    let mut out = Vec::new();
    for (clef, metrics) in roll.geometry.staves() {
        // Where each note on the staff is written as sounding, by start.
        let spans: Vec<(u64, u64)> = (0..notes.len())
            .filter(|&at| roll.geometry.staff_for_key(notes[at].key).0 == clef)
            .map(|at| {
                let note = RollNote {
                    end_us: written_end(roll.geometry, map, notes, at),
                    ..notes[at]
                };
                let us_per_q = f64::from(map.tempo_at(note.start_us).us_per_quarter.max(1));
                let length = (value_of(roll, triplets, clef, &note).beats() * us_per_q) as u64;
                (note.start_us, note.start_us + length)
            })
            .collect();
        let first_beat = map.beats.first().map(|b| b.time_us);
        let song_end = map.beats.last().map(|b| b.time_us);
        // The silences: from where the notes so far end to where the next starts.
        let mut silences: Vec<(u64, u64)> = Vec::new();
        let mut sounding_until = first_beat.map(|t| t.max(wanted_from));
        for &(start, end) in &spans {
            if let Some(quiet) = sounding_until
                && start > quiet
            {
                silences.push((quiet, start));
            }
            sounding_until = Some(sounding_until.map_or(end, |s| s.max(end)));
        }
        if let (Some(quiet), Some(end)) = (sounding_until, song_end) {
            // Past what was given, the silence is not known to end: no further.
            let end = end.min(wanted_until);
            if end > quiet {
                silences.push((quiet, end));
            }
        }
        let pieces = silences
            .into_iter()
            .flat_map(|(from, until)| split_at_bars(map, from, until))
            .flat_map(|(from, until)| triplets.cut(clef, from, until));
        for (start, end, triplet) in pieces {
            let us_per_q = f64::from(map.tempo_at(start).us_per_quarter.max(1));
            let beats = (end - start) as f64 / us_per_q;
            let parts = beats * if triplet { 3.0 } else { 4.0 };
            // As short a share of a third as of a sixteenth.
            if parts < SHORTEST_REST_BEATS * 4.0 {
                continue;
            }
            let nearest = |parts: f64| (parts.round() as u32).max(1);
            let values = if triplet {
                longest(&THIRD_RESTS, nearest(parts))
            } else if let Some((meter, into)) = Meter::at(map, start) {
                // To the sixteenths of the bar, not of the silence.
                let from = into.round().max(0.0);
                meter.rests(from as u32, nearest(into + parts - from))
            } else {
                longest(&REST_VALUES, nearest(parts))
            };
            let parts: u32 = values.iter().map(|(size, _)| size).sum();
            let mut done = 0;
            for (size, value) in values {
                // Spread over the piece as it is, so the last ends where it does.
                let at = start + ((end - start) as f64 * f64::from(done) / f64::from(parts)) as u64;
                let x = roll.x_of(at);
                let (lo, hi) = pm_staff::rest_extent(metrics, value);
                if triplet || x + hi >= left && x + lo <= right {
                    out.push(Rest {
                        clef,
                        value,
                        start_us: at,
                        x,
                        step: 4,
                    });
                }
                done += size;
            }
        }
    }
    out
}

/// The marks of `triplets` on what is laid out of them, `clusters`, `rests` and `beams`, each
/// with its staff, the clusters with when each starts: a 3 for each group of beats ([`Triplets::groups`]) with a note in it.
fn tuplets(
    roll: &Roll,
    triplets: &Triplets,
    (clusters, starts): (&[(Clef, ClusterLayout)], &[u64]),
    rests: &[Rest],
    beams: &[(Clef, Beam)],
) -> Vec<(Clef, Tuplet)> {
    let mut out = Vec::new();
    for (clef, first, last) in triplets.groups() {
        let within = first.reach().0..last.reach().1;
        let metrics = metrics_of(roll.geometry, clef);
        let notes: Vec<&ClusterLayout> = clusters
            .iter()
            .zip(starts)
            .filter(|((c, _), at)| *c == clef && within.contains(at))
            .map(|((_, l), _)| l)
            .collect();
        if notes.is_empty() {
            continue;
        }
        let quiet: Vec<[f32; 4]> = rests
            .iter()
            .filter(|r| r.clef == clef && within.contains(&r.start_us))
            .map(|r| {
                let (lo, hi) = pm_staff::rest_extent(metrics, r.value);
                let (top, bottom) = pm_staff::rest_height(metrics, r.value);
                let y = metrics.y_for_step(r.step);
                [r.x + lo, y + top, r.x + hi, y + bottom]
            })
            .collect();
        let beams: Vec<Beam> = beams
            .iter()
            .filter(|(c, _)| *c == clef)
            .map(|(_, b)| *b)
            .collect();
        out.extend(Tuplet::place(metrics, 3, &notes, &quiet, &beams).map(|t| (clef, t)));
    }
    out
}

/// How much room a rest keeps from a beam passing over or under it, in line gaps.
const REST_BEAM_CLEARANCE_GAPS: f32 = 0.3;

/// `rests` moved clear of the `beams` on their staves, as engraving moves a rest in a beamed
/// group: a line gap at a time, up from a beam under it or down from one over it, until it
/// keeps [`REST_BEAM_CLEARANCE_GAPS`] from each beam across it. Four gaps at most.
fn clear_of_beams(geometry: &Geometry, mut rests: Vec<Rest>, beams: &[(Clef, Beam)]) -> Vec<Rest> {
    for rest in &mut rests {
        let metrics = metrics_of(geometry, rest.clef);
        let (lo, hi) = pm_staff::rest_extent(metrics, rest.value);
        let (top, bottom) = pm_staff::rest_height(metrics, rest.value);
        let room = metrics.line_gap * REST_BEAM_CLEARANCE_GAPS;
        // Where each beam across the rest is, its middle at the rest's x, and how thick.
        let across: Vec<(f32, f32)> = beams
            .iter()
            .filter(|(clef, _)| *clef == rest.clef)
            .filter_map(|(_, beam)| {
                let ((x0, y0), (x1, y1)) = (beam.from, beam.to);
                if x1 < rest.x + lo || x0 > rest.x + hi {
                    return None;
                }
                let t = if x1 > x0 {
                    ((rest.x - x0) / (x1 - x0)).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                Some((y0 + (y1 - y0) * t, beam.thickness * 0.5))
            })
            .collect();
        let middle = metrics.y_for_step(4);
        for _ in 0..4 {
            let mid = metrics.y_for_step(rest.step);
            let hit = across
                .iter()
                .find(|&&(y, half)| y + half + room > mid + top && y - half - room < mid + bottom);
            let Some(&(y, _)) = hit else {
                break;
            };
            // Away from the beam: up from one under the middle line, down from one over it.
            rest.step += if y > middle { 2 } else { -2 };
        }
    }
    rests
}

/// The pieces of the silence from `from` to `until` between the bar lines in it.
fn split_at_bars(map: &TempoMap, from: u64, until: u64) -> Vec<(u64, u64)> {
    let first = map.beats.partition_point(|b| b.time_us <= from);
    let mut pieces = Vec::new();
    let mut start = from;
    for bar in map.beats[first..]
        .iter()
        .take_while(|b| b.time_us < until)
        .filter(|b| b.is_downbeat())
    {
        pieces.push((start, bar.time_us));
        start = bar.time_us;
    }
    if until > start {
        pieces.push((start, until));
    }
    pieces
}

/// The value `note` on `clef`'s staff is written as, from its written length ([`written_end`]),
/// in beats of the tempo where it starts ([`Triplets::value`]).
fn value_of(roll: &Roll, triplets: &Triplets, clef: Clef, note: &RollNote) -> Value {
    let us_per_q = f64::from(roll.tempo_map.tempo_at(note.start_us).us_per_quarter.max(1));
    let length = note.end_us.saturating_sub(note.start_us);
    triplets.value(clef, note.start_us, length, us_per_q)
}

/// The cluster of `notes` on `clef`'s staff starting at `start_us`, written as note values
/// ([`Roll::durations`]): one stack a value, sharing its stem, all at the cluster's x. A key
/// twice is one head, of its longer value. Where the notes take more than one value they are
/// voices, as engraving writes them: the stack reaching highest stems up, the others down. Each
/// stack comes with its value.
fn written(
    roll: &Roll,
    triplets: &Triplets,
    (clef, start_us): (Clef, u64),
    notes: &[RollNote],
) -> Vec<(Value, ClusterLayout)> {
    let key = (roll.key)(start_us);
    let mut valued: Vec<(Value, &RollNote)> = notes
        .iter()
        .map(|n| (value_of(roll, triplets, clef, n), n))
        .collect();
    // Longest first, so a key twice keeps its longer value.
    valued.sort_by(|a, b| b.0.beats().total_cmp(&a.0.beats()));
    let mut keys: Vec<u8> = Vec::with_capacity(notes.len());
    // Each value's notes, and the highest key among them.
    let mut voices: Vec<(Value, u8, Vec<NoteHead>)> = Vec::new();
    for (value, note) in valued {
        if keys.contains(&note.key) {
            continue;
        }
        keys.push(note.key);
        let pitch = key.spell(note.key);
        let head = NoteHead {
            pitch,
            color: tone(roll, note),
            hollow: false,
            label: roll.names.then(|| pitch.label()),
            ring: lit(roll, note),
        };
        match voices.iter_mut().find(|(v, ..)| *v == value) {
            Some((_, top, heads)) => {
                *top = (*top).max(note.key);
                heads.push(head);
            }
            None => voices.push((value, note.key, vec![head])),
        }
    }
    let highest = voices.iter().map(|&(_, top, _)| top).max();
    let apart = voices.len() > 1;
    let metrics = metrics_of(roll.geometry, clef);
    let x = roll.x_of(start_us);
    voices
        .into_iter()
        .map(|(value, top, heads)| {
            let up = apart.then_some(Some(top) == highest);
            let laid = ClusterLayout::layout_in_key_with_duration(
                metrics,
                clef,
                x,
                &heads,
                key,
                (value.duration, up),
            );
            (value, laid)
        })
        .collect()
}

/// The colors a staff lane is drawn in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RollStyle {
    /// Behind it all, and behind the fixed start.
    pub back: Rgb,
    /// The staff lines.
    pub lines: Rgb,
    /// A bar line.
    pub bar: Rgb,
    /// A beat line.
    pub beat: Rgb,
    /// The clef, brace, key signature and key changes.
    pub ink: Rgb,
    /// The rests, quieter than the notes as they say when not to play, and the triplets' marks.
    pub rest: Rgb,
    /// The loop's marks, as the falling lanes draw them.
    pub loop_mark: Rgb,
}

impl RollStyle {
    /// The staff lane's look on `back`, the stage's color.
    #[must_use]
    pub fn on(back: Rgb) -> Self {
        Self {
            back,
            lines: (105, 112, 130),
            bar: (92, 98, 118),
            beat: (44, 47, 60),
            ink: (205, 210, 224),
            rest: (150, 158, 182),
            loop_mark: LOOP_MARK,
        }
    }
}

/// Draws `layout` of `roll` in `rect`, the lane, clipped to it: the beat and bar lines, the
/// staff lines, the key changes, the tails, the clusters, the loop marks, and the clusters' and
/// marks' letters; then the fixed start over the notes that have passed, on the back color: the
/// brace, the clef or clefs and the key signature of `roll`'s moment; then the keys held. The
/// play line is left to the caller, drawn as the hit line is.
pub fn draw(
    canvas: &mut WindowCanvas,
    text: &Text,
    rect: FRect,
    (roll, layout): (&Roll, &RollLayout),
    style: RollStyle,
) -> Result<(), sdl3::Error> {
    let previous = canvas.clip_rect();
    canvas.set_clip_rect(sdl3::rect::Rect::new(
        rect.x.floor() as i32,
        rect.y.floor() as i32,
        rect.w.ceil().max(1.0) as u32,
        rect.h.ceil().max(1.0) as u32,
    ));
    let drawn = draw_clipped(canvas, text, rect, (roll, layout), style);
    canvas.set_clip_rect(previous);
    drawn
}

/// [`draw`], its clip set.
fn draw_clipped(
    canvas: &mut WindowCanvas,
    text: &Text,
    rect: FRect,
    (roll, layout): (&Roll, &RollLayout),
    style: RollStyle,
) -> Result<(), sdl3::Error> {
    let geometry = roll.geometry;
    let (left, right) = (rect.x, rect.x + rect.w);
    let (top_y, bottom_y) = geometry.span_y();
    let mut pen = Shapes::default();
    pen.rect(rect, style.back);
    for &(x, bar) in &layout.beats {
        let (color, w) = if bar {
            (style.bar, 2.0)
        } else {
            (style.beat, 1.0)
        };
        pen.rect(FRect::new(x - w * 0.5, top_y, w, bottom_y - top_y), color);
    }
    for (_, metrics) in geometry.staves() {
        pm_staff::draw_staff_lines(&mut pen, metrics, left, right, style.lines);
    }
    let gap = geometry.line_gap();
    for &x in &layout.key_changes {
        let w = (gap * 0.12).max(1.0);
        for dx in [-gap * 0.2, gap * 0.2] {
            pen.rect(
                FRect::new(x + dx - w * 0.5, top_y, w, bottom_y - top_y),
                style.ink,
            );
        }
    }
    for tail in &layout.tails {
        match tail.edge {
            Some(edge) => pen.framed(tail.rect, tail.color, edge, 1.0),
            None => pen.rect(tail.rect, tail.color),
        }
    }
    let staff_style = StaffStyle {
        line_color: style.lines,
        ledger_color: style.lines,
        clef_color: style.ink,
        accidental_color: None,
        stem_color: None,
    };
    for (clef, cluster) in &layout.clusters {
        pm_staff::draw_cluster(&mut pen, metrics_of(geometry, *clef), cluster, &staff_style);
    }
    pm_staff::draw_beams(&mut pen, &layout.beams, &staff_style);
    for rest in &layout.rests {
        let metrics = metrics_of(geometry, rest.clef);
        let at = (rest.x, rest.step);
        pm_staff::draw_rest(&mut pen, metrics, rest.value, at, style.rest);
    }
    for (clef, tuplet) in &layout.tuplets {
        pm_staff::draw_tuplet(&mut pen, metrics_of(geometry, *clef), tuplet, style.rest);
    }
    for &(x, _) in &layout.loop_marks {
        pen.rect(FRect::new(x - 1.0, rect.y, 2.0, rect.h), style.loop_mark);
    }
    pen.draw(canvas)?;
    // Right of its line, or left of it at the lane's right edge.
    let (r, g, b) = style.loop_mark;
    canvas.set_draw_color(sdl3::pixels::Color::RGB(r, g, b));
    for &(x, letter) in &layout.loop_marks {
        let x = if x + LOOP_LETTER_W + 4.0 > right {
            x - LOOP_LETTER_W - 4.0
        } else {
            x + 4.0
        };
        crate::ui::draw_debug_text_scaled(canvas, letter, x, rect.y + 4.0, 2.0)?;
    }
    if roll.names {
        let tiny = text.tiny();
        for (clef, cluster) in &layout.clusters {
            pm_staff::draw_cluster_labels(
                canvas,
                tiny,
                metrics_of(geometry, *clef),
                cluster,
                rect,
            )?;
        }
    }

    // The start of the staff stays, the notes sliding under it.
    let key = (roll.key)(roll.now_us);
    let meter = meter_at(roll.tempo_map, roll.now_us);
    let width = geometry.start_width(key, meter, roll.meter_scale);
    let mut start = Shapes::default();
    start.rect(FRect::new(left, rect.y, width, rect.h), style.back);
    let mut x = left + gap * 0.6;
    if let Geometry::Grand(grand) = geometry {
        x += grand.brace_width();
        pm_staff::draw_brace(&mut start, grand, x, style.ink);
        // A system's line joins its staves at their start.
        let w = (gap * 0.12).max(1.0);
        start.rect(FRect::new(x, top_y, w, bottom_y - top_y), style.ink);
    }
    for (clef, metrics) in geometry.staves() {
        pm_staff::draw_staff_lines(&mut start, metrics, x, left + width, style.lines);
        let clef_w = metrics.clef_width();
        pm_staff::draw_clef(&mut start, metrics, clef, x + clef_w * 0.52, style.ink);
        if roll.octave {
            pm_staff::draw_octave_down(&mut start, metrics, clef, x + clef_w * 0.52, style.ink);
        }
        pm_staff::draw_key_signature(&mut start, metrics, clef, key, x + clef_w, style.ink);
        if let Some(meter) = meter {
            let x0 = x + clef_w + metrics.key_signature_width(key) + gap * 0.2;
            let scale = roll.meter_scale;
            pm_staff::draw_time_signature(&mut start, metrics, meter, x0, scale, style.ink);
        }
    }
    // A faint edge, where the notes slide under.
    start.stroke(
        &[
            FPoint::new(left + width, top_y),
            FPoint::new(left + width, bottom_y),
        ],
        false,
        1.0,
        style.beat,
    );
    // The keys held, over it all: in a narrow lane their accidentals can reach the start.
    for (clef, cluster) in &layout.held {
        pm_staff::draw_cluster(
            &mut start,
            metrics_of(geometry, *clef),
            cluster,
            &staff_style,
        );
    }
    start.draw(canvas)
}

/// The time signature at `time_us` in `map`, as its upper and lower numbers: what the lane's
/// fixed start shows after the key signature. `None` with none set.
#[must_use]
pub fn meter_at(map: &TempoMap, time_us: u64) -> Option<(u8, u8)> {
    map.time_signature_at(time_us)
        .map(|s| (s.numerator, s.denominator))
}

/// The metrics of `clef`'s staff in `geometry`.
fn metrics_of(geometry: &Geometry, clef: Clef) -> &StaffMetrics {
    match geometry {
        Geometry::One(_, metrics) => metrics,
        Geometry::Grand(grand) => grand.staff(clef),
    }
}

#[cfg(test)]
mod tests {
    use pm_song::{Beat, KeySignature as SongKey};
    use pm_staff::Accidental;

    use super::*;

    const BLUE: Rgb = (100, 170, 240);
    const WHITE: Rgb = (250, 250, 250);

    fn note(start_ms: u64, end_ms: u64, key: u8) -> RollNote {
        RollNote {
            start_us: start_ms * 1000,
            end_us: end_ms * 1000,
            key,
            color: BLUE,
            part: 0,
            sounds: true,
        }
    }

    fn treble() -> Geometry {
        Geometry::One(Clef::Treble, StaffMetrics::with_line_gap(200.0, 10.0))
    }

    /// A lane from 0 to 1000 pixels, its line at 250, a pixel a millisecond, at `now_ms`.
    fn roll<'a>(
        now_ms: u64,
        geometry: &'a Geometry,
        key: &'a dyn Fn(u64) -> KeySignature,
        map: &'a TempoMap,
    ) -> Roll<'a> {
        Roll {
            now_us: now_ms * 1000,
            edges: (0.0, 1000.0),
            play_x: 250.0,
            meter_scale: 1.0,
            px_per_us: 0.001,
            geometry,
            octave: false,
            key,
            tempo_map: map,
            beat_lines: true,
            darken: crate::view::Darken::Never,
            names: false,
            durations: false,
            held: 0,
            held_color: WHITE,
            loop_marks: [None; 2],
        }
    }

    #[test]
    fn auto_picks_the_staff_nine_notes_in_ten_fit() {
        // A tune around middle C and up: treble.
        assert_eq!(
            auto_staves(vec![60, 64, 67, 72, 76]),
            Staves::One(Clef::Treble)
        );
        // A bass line: bass.
        assert_eq!(
            auto_staves(vec![36, 40, 43, 48, 52]),
            Staves::One(Clef::Bass)
        );
        // Both fit (C4 to G4): the median is nearer the treble's middle line.
        assert_eq!(
            auto_staves(vec![60, 62, 64, 65, 67]),
            Staves::One(Clef::Treble)
        );
        // Both fit (F3 to C4): nearer the bass's middle.
        assert_eq!(
            auto_staves(vec![53, 55, 57, 59, 60]),
            Staves::One(Clef::Bass)
        );
        // A piano part over both: the grand staff.
        assert_eq!(auto_staves(vec![36, 43, 48, 72, 76, 79]), Staves::Grand);
        // One stray note in ten is let through.
        let mut tune = vec![72; 9];
        tune.push(40);
        assert_eq!(auto_staves(tune), Staves::One(Clef::Treble));
        assert_eq!(auto_staves(Vec::new()), Staves::One(Clef::Treble));
    }

    #[test]
    fn the_setting_overrides_auto() {
        let auto = Staves::One(Clef::Bass);
        assert_eq!(Staves::of(LaneClef::Auto, auto), auto);
        assert_eq!(
            Staves::of(LaneClef::Treble, auto),
            Staves::One(Clef::Treble)
        );
        assert_eq!(Staves::of(LaneClef::Grand, auto), Staves::Grand);
    }

    #[test]
    fn the_unwritten_key_is_estimated_from_the_notes() {
        // A D major scale, the tonic held: two sharps.
        let mut notes: Vec<(u64, u64, u8)> = [62, 64, 66, 67, 69, 71, 73, 74]
            .iter()
            .enumerate()
            .map(|(i, &k)| (i as u64 * 500, i as u64 * 500 + 400, k))
            .collect();
        notes.push((4_000, 6_000, 62));
        assert_eq!(unwritten_key(&notes), KeySignature::new(2));
        assert_eq!(Reach::of(&notes).unwritten, KeySignature::new(2));
        // Transposed up a tone, in E: four sharps.
        let up: Vec<_> = notes.iter().map(|&(s, e, k)| (s, e, k + 2)).collect();
        assert_eq!(unwritten_key(&up), KeySignature::new(4));
        // No notes name no key: C.
        assert_eq!(unwritten_key(&[]), KeySignature::C);
    }

    #[test]
    fn the_reach_splits_at_middle_c() {
        let reach = Reach::of(&[(0, 1, 40), (0, 1, 59), (0, 1, 60), (0, 1, 84)]);
        assert_eq!(reach.all, Some((40, 84)));
        assert_eq!(reach.bass, Some((40, 59)));
        assert_eq!(reach.treble, Some((60, 84)));
        // The staff is fitted over those notes: C6 is two ledger lines over the treble.
        let rect = FRect::new(0.0, 0.0, 400.0, 400.0);
        let g = Geometry::fit(rect, Staves::One(Clef::Treble), &reach, 4.0..=12.0);
        let (_, m) = g.staff_for_key(84);
        assert!(m.y_for_step(12) >= rect.y);
    }

    #[test]
    fn the_time_signature_shrinks_to_fit_the_room_before_the_line() {
        let g = treble();
        let key = KeySignature::new(-1);
        let meter = Some((4, 4));
        let full = g.start_width(key, meter, 1.0);
        // Room enough: full size.
        assert_eq!(g.meter_scale(key, meter, full + 10.0), 1.0);
        // A little short: just small enough to fit.
        let scale = g.meter_scale(key, meter, full - 5.0);
        assert!(scale < 1.0);
        assert!((g.start_width(key, meter, scale) - (full - 5.0)).abs() < 0.01);
        // No room at all: no smaller than its least.
        assert_eq!(g.meter_scale(key, meter, 0.0), StaffMetrics::MIN_TIME_SCALE);
        // No time signature, nothing to shrink.
        assert_eq!(g.meter_scale(key, None, 0.0), 1.0);
    }

    #[test]
    fn a_note_moves_left_at_the_falling_speed() {
        let g = treble();
        let map = TempoMap::default();
        let key = |_| KeySignature::C;
        let notes = [note(1000, 1500, 72)];
        // A second ahead: a thousand pixels right of the line, out of view.
        let at = |now| lay_out(&roll(now, &g, &key, &map), &notes);
        assert!(at(0).clusters.is_empty());
        // Half a second ahead: 500 pixels right of the line.
        let layout = at(500);
        assert_eq!(layout.clusters.len(), 1);
        let head = &layout.clusters[0].1.notes[0];
        assert!((head.x - 750.0).abs() < 0.01);
        // On the line as it sounds, its tail 500 pixels long behind it.
        let layout = at(1000);
        assert!((layout.clusters[0].1.notes[0].x - 250.0).abs() < 0.01);
        assert!((layout.tails[0].rect.w - 500.0).abs() < 0.01);
        // Past: left of the line, until its tail has left the lane.
        assert_eq!(at(1200).clusters.len(), 1);
        assert!(at(1800).clusters.is_empty());
    }

    #[test]
    fn a_note_being_played_is_ringed_and_its_tail_edged_in_white() {
        let g = treble();
        let map = TempoMap::default();
        let key = |_| KeySignature::C;
        let lit = Some(crate::view::LIT);
        let mark = |roll: &Roll, notes: &[RollNote]| {
            let layout = lay_out(roll, notes);
            (layout.clusters[0].1.notes[0].ring, layout.tails[0].edge)
        };
        let notes = [note(1000, 1500, 72)];
        // Still to come, then played, then over.
        assert_eq!(mark(&roll(900, &g, &key, &map), &notes), (None, None));
        assert_eq!(mark(&roll(1200, &g, &key, &map), &notes), (lit, lit));
        assert_eq!(mark(&roll(1600, &g, &key, &map), &notes), (None, None));
        // Not in a silent part, nor once started notes are darkened.
        let quiet = [RollNote {
            sounds: false,
            ..notes[0]
        }];
        assert_eq!(mark(&roll(1200, &g, &key, &map), &quiet), (None, None));
        let dim = Roll {
            darken: crate::view::Darken::Started,
            ..roll(1200, &g, &key, &map)
        };
        assert_eq!(mark(&dim, &notes), (None, None));
    }

    #[test]
    fn a_struck_head_is_lightened_and_goes_back_to_its_color() {
        let g = treble();
        let map = TempoMap::default();
        let key = |_| KeySignature::C;
        let head = |now_ms: u64| {
            let layout = lay_out(&roll(now_ms, &g, &key, &map), &[note(1000, 3000, 72)]);
            layout.clusters[0].1.notes[0].color
        };
        assert_eq!(head(999), BLUE);
        assert!(head(1000).0 > head(1300).0 && head(1300).0 > BLUE.0);
        assert_eq!(head(2000), BLUE, "while it still sounds");
    }

    #[test]
    fn guitars_or_basses_alone_are_written_an_octave_up() {
        let clef = |programs: &[Option<u8>]| octave_clef(programs.iter().copied());
        assert_eq!(clef(&[Some(25), Some(30)]), Some(Clef::Treble));
        assert_eq!(clef(&[Some(33)]), Some(Clef::Bass));
        assert_eq!(clef(&[Some(25), Some(33)]), None, "one staff for both");
        assert_eq!(clef(&[Some(25), Some(0)]), None, "with a piano");
        assert_eq!(clef(&[Some(40)]), None);
        assert_eq!(clef(&[]), None);
        // A guitar's open strings, E2 to E4, stand on the treble staff as its music has them: E3
        // three ledger lines under it to E5 in its top space.
        let open = [40, 45, 50, 55, 59, 64].map(|k| (0, 1, k)).to_vec();
        let reach = Reach::octave_up(open.clone(), Clef::Treble);
        assert_eq!(reach.auto, Staves::One(Clef::Treble));
        assert_eq!(reach.all, Some((52, 76)));
        assert!(reach.octave);
        assert_eq!(Reach::of(&open).all, Some((40, 64)));
        // The staff leaves room under its clef for the 8.
        let high = Reach::octave_up(vec![(0, 1, 64)], Clef::Treble);
        let rect = FRect::new(0.0, 0.0, 400.0, 200.0);
        let (clef, gaps) = (Clef::Treble, 4.0..=40.0);
        let fitted = Geometry::fit(rect, high.auto, &high, gaps);
        let (_, metrics) = fitted.staff_for_key(76);
        let foot = metrics.y_for_step(pm_staff::octave_down_step(clef));
        assert!(foot <= rect.h, "{foot}");
    }

    #[test]
    fn notes_close_together_on_a_staff_stack_as_one_cluster() {
        let g = Geometry::Grand(GrandStaffMetrics::from_rect(
            FRect::new(0.0, 0.0, 400.0, 300.0),
            0..=8,
            0..=8,
        ));
        let map = TempoMap::default();
        let key = |_| KeySignature::C;
        // A chord played in by hand, 30 ms apart, with a bass note under it and a note after.
        let notes = [
            note(1000, 1400, 48),
            note(1000, 1400, 60),
            note(1030, 1400, 64),
            note(1030, 1400, 64),
            note(1200, 1400, 67),
        ];
        let layout = lay_out(&roll(900, &g, &key, &map), &notes);
        let sizes: Vec<(Clef, usize)> = layout
            .clusters
            .iter()
            .map(|(clef, c)| (*clef, c.notes.len()))
            .collect();
        assert_eq!(
            sizes,
            [(Clef::Treble, 2), (Clef::Bass, 1), (Clef::Treble, 1)]
        );
        assert_eq!(layout.tails.len(), 5);
    }

    #[test]
    fn accidentals_are_written_against_the_key_at_the_note() {
        let g = treble();
        let map = TempoMap::default();
        // D major from the second second, C before it.
        let key = |t: u64| {
            if t >= 2_000_000 {
                KeySignature::new(2)
            } else {
                KeySignature::C
            }
        };
        let notes = [
            note(1000, 1100, 66),
            note(2000, 2100, 66),
            note(2300, 2400, 65),
        ];
        // A fifth of a pixel a millisecond, so all three are in view.
        let mut r = roll(1000, &g, &key, &map);
        r.px_per_us = 0.0002;
        let layout = lay_out(&r, &notes);
        let written: Vec<Option<Accidental>> = layout
            .clusters
            .iter()
            .map(|(_, c)| c.notes[0].accidental.map(|(a, _)| a))
            .collect();
        // F#4 in C needs a sharp; in D none; F4 in D a natural.
        assert_eq!(
            written,
            [Some(Accidental::Sharp), None, Some(Accidental::Natural)]
        );
    }

    #[test]
    fn a_head_darkens_once_it_sounds() {
        let g = treble();
        let map = TempoMap::default();
        let key = |_| KeySignature::C;
        let notes = [note(1000, 1500, 72), note(1300, 1500, 76)];
        let mut r = roll(1100, &g, &key, &map);
        r.darken = crate::view::Darken::Started;
        let layout = lay_out(&r, &notes);
        let colors: Vec<Rgb> = layout
            .clusters
            .iter()
            .map(|(_, c)| c.notes[0].color)
            .collect();
        assert_eq!(colors, [shade(BLUE, 0.5), BLUE]);
    }

    #[test]
    fn bars_beats_and_key_changes_stand_where_they_fall() {
        let g = treble();
        let key = |_| KeySignature::C;
        let beat = |ms: u64, beat: u8| Beat {
            time_us: ms * 1000,
            bar: 0,
            beat,
            beats_in_bar: 4,
        };
        let map = TempoMap {
            beats: vec![beat(500, 0), beat(1000, 1), beat(1500, 2), beat(3000, 0)],
            key_signatures: vec![
                SongKey {
                    time_us: 0,
                    fifths: 0,
                    minor: false,
                },
                SongKey {
                    time_us: 1_200_000,
                    fifths: 2,
                    minor: false,
                },
            ],
            ..TempoMap::default()
        };
        let mut r = roll(1000, &g, &key, &map);
        // From 0.75 s at the left to 1.75 s at the right.
        let layout = lay_out(&r, &[]);
        assert_eq!(layout.beats, [(250.0, false), (750.0, false)]);
        assert_eq!(layout.key_changes, [450.0]);
        r.beat_lines = false;
        assert!(lay_out(&r, &[]).beats.is_empty());
    }

    #[test]
    fn a_bar_line_stands_in_the_gap_never_on_a_note() {
        let g = treble();
        let key = |_| KeySignature::C;
        let map = TempoMap {
            beats: vec![Beat {
                time_us: 1_000_000,
                bar: 1,
                beat: 0,
                beats_in_bar: 4,
            }],
            ..TempoMap::default()
        };
        let r = roll(1000, &g, &key, &map);
        let edges = |layout: &RollLayout| -> Vec<(f32, f32)> {
            layout
                .clusters
                .iter()
                .map(|(_, c)| (c.min_x, c.max_x))
                .collect()
        };
        // A note on the downbeat, at 250, and one a tenth of a second before: the bar moves
        // left of the downbeat's head, still right of the note before.
        let layout = lay_out(&r, &[note(900, 1000, 64), note(1000, 1400, 64)]);
        let [(_, before), (after, _)] = edges(&layout)[..] else {
            panic!("two clusters");
        };
        let (bar, true) = layout.beats[0] else {
            panic!("a bar line");
        };
        assert!(
            bar < 250.0 && bar - 1.0 > before && bar + 1.0 < after,
            "{bar}"
        );
        // Clear of every note already, it stays where it falls.
        let layout = lay_out(&r, &[note(500, 900, 64), note(1300, 1400, 64)]);
        assert_eq!(layout.beats[0], (250.0, true));
        // A downbeat played a little early is still the bar's: the line goes before it.
        let layout = lay_out(&r, &[note(990, 1400, 64)]);
        let (bar, _) = layout.beats[0];
        assert!(bar + 1.0 < layout.clusters[0].1.min_x, "{bar}");
    }

    #[test]
    fn a_gap_too_narrow_for_the_room_takes_the_line_in_its_middle() {
        let m = StaffMetrics::with_line_gap(200.0, 10.0);
        let head = |x: f32| {
            let heads = [NoteHead::filled(KeySignature::C.spell(64), BLUE)];
            (
                Clef::Treble,
                ClusterLayout::layout(&m, Clef::Treble, x, &heads),
            )
        };
        let clusters = [head(100.0), head(130.0)];
        let (before, after) = (clusters[0].1.max_x, clusters[1].1.min_x);
        // Ten pixels of room either side do not fit in the gap: its middle, touching neither.
        let taken: Vec<_> = clusters.iter().filter_map(|(_, c)| room_of(c)).collect();
        let x = clear_of(130.0, &taken, 0.0, 10.0);
        assert!((x - (before + after) * 0.5).abs() < 0.01, "{x}");
        assert!(x > before && x < after);
    }

    #[test]
    fn a_lone_c_major_is_not_a_written_key() {
        let sig = |fifths, minor| SongKey {
            time_us: 0,
            fifths,
            minor,
        };
        assert!(!key_written(&[]), "none");
        assert!(!key_written(&[sig(0, false)]), "C major alone, a default");
        assert!(
            !key_written(&[sig(0, false), sig(0, false)]),
            "C major written twice"
        );
        assert!(key_written(&[sig(0, true)]), "A minor was chosen");
        assert!(key_written(&[sig(2, false)]), "D major");
        assert!(
            key_written(&[sig(0, false), sig(-1, false)]),
            "C major beside another key"
        );
        // The song's C major gives way to the estimate; its D major stands.
        let mut song = Song::default();
        song.tempo_map.key_signatures = vec![sig(0, false)];
        let d = KeySignature::new(2);
        assert_eq!(key_at(&song, 0, d, 0), d);
        song.tempo_map.key_signatures = vec![sig(2, false)];
        assert_eq!(key_at(&song, 0, KeySignature::C, 0), d);
        song.tempo_map.key_signatures = vec![sig(0, true)];
        assert_eq!(key_at(&song, 0, d, 0), KeySignature::C);
    }

    #[test]
    fn held_keys_stand_hollow_left_of_the_play_line() {
        let g = Geometry::Grand(GrandStaffMetrics::from_rect(
            FRect::new(0.0, 0.0, 400.0, 300.0),
            0..=8,
            0..=8,
        ));
        let map = TempoMap::default();
        // In D major: F# needs no sharp, F a natural.
        let key = |_| KeySignature::new(2);
        let mut r = roll(1000, &g, &key, &map);
        assert!(lay_out(&r, &[]).held.is_empty(), "nothing held");
        r.held = (1u128 << 66) | (1u128 << 77) | (1u128 << 43);
        let layout = lay_out(&r, &[]);
        let staves: Vec<(Clef, usize)> = layout
            .held
            .iter()
            .map(|(clef, c)| (*clef, c.notes.len()))
            .collect();
        // G2 on the bass; F#4 and F5 on the treble, as `staff_for_key` says.
        assert_eq!(staves, [(Clef::Bass, 1), (Clef::Treble, 2)]);
        let treble = &layout.held[1].1;
        let rx = g.staff_for_key(66).1.note_rx;
        for head in &treble.notes {
            assert!(head.hollow);
            assert_eq!(head.color, WHITE);
            assert!(
                (head.x - (250.0 - rx * HELD_SHIFT)).abs() < 0.01,
                "a head's width left of the line, clear of the note to play"
            );
        }
        let written: Vec<Option<Accidental>> = treble
            .notes
            .iter()
            .map(|n| n.accidental.map(|(a, _)| a))
            .collect();
        assert_eq!(written, [None, Some(Accidental::Natural)]);
        // F5 is the treble's top line; a held C6 brings two ledger lines.
        r.held = 1u128 << 84;
        assert_eq!(lay_out(&r, &[]).held[0].1.ledgers.len(), 2);
    }

    #[test]
    fn the_loop_marks_stand_at_their_moment_in_the_lane() {
        let g = treble();
        let map = TempoMap::default();
        let key = |_| KeySignature::C;
        let mut r = roll(1000, &g, &key, &map);
        // A in the past, B ahead; the lane shows 0.75 s to 1.75 s.
        r.loop_marks = [Some(900_000), Some(1_500_000)];
        assert_eq!(lay_out(&r, &[]).loop_marks, [(150.0, "A"), (750.0, "B")]);
        // Off the lane: gone.
        r.loop_marks = [Some(100_000), Some(5_000_000)];
        assert!(lay_out(&r, &[]).loop_marks.is_empty());
        r.loop_marks = [None, Some(1_000_000)];
        assert_eq!(lay_out(&r, &[]).loop_marks, [(250.0, "B")]);
    }

    #[test]
    fn a_note_s_spot_covers_its_head_and_tail_with_its_part() {
        let g = treble();
        let map = TempoMap::default();
        let key = |_| KeySignature::C;
        let mut notes = [note(1100, 1300, 72), note(1500, 1600, 76)];
        notes[1].part = 3;
        let layout = lay_out(&roll(1000, &g, &key, &map), &notes);
        let rx = g.staff_for_key(72).1.note_rx;
        let spots: Vec<usize> = layout.spots.iter().map(|&(_, part)| part).collect();
        assert_eq!(spots, [0, 3]);
        let (spot, _) = layout.spots[0];
        assert!((spot.x - (350.0 - rx)).abs() < 0.01);
        assert!((spot.x + spot.w - 550.0).abs() < 0.01);
    }

    #[test]
    fn with_durations_a_note_is_written_as_its_value_with_no_tail() {
        let g = treble();
        // A quarter note a half second long: 120 beats a minute.
        let map = TempoMap {
            tempos: vec![pm_song::Tempo {
                time_us: 0,
                us_per_quarter: 500_000,
            }],
            ..TempoMap::default()
        };
        let key = |_| KeySignature::C;
        // A half note, a quarter let go a little early, a dotted eighth and a sixteenth.
        let notes = [
            note(1000, 2000, 72),
            note(2000, 2450, 72),
            note(2500, 2875, 72),
            note(2875, 3000, 72),
        ];
        let mut r = roll(2000, &g, &key, &map);
        r.px_per_us = 0.0002;
        r.durations = true;
        let layout = lay_out(&r, &notes);
        assert!(layout.tails.is_empty(), "no tails");
        let written: Vec<(bool, u8, usize)> = layout
            .clusters
            .iter()
            .map(|(_, c)| {
                (
                    c.notes[0].hollow,
                    c.stem.map_or(0, |s| s.flags),
                    c.dots.len(),
                )
            })
            .collect();
        // The dotted eighth and the sixteenth share a beat: beamed, their flags a beam and a stub.
        assert_eq!(
            written,
            [(true, 0, 0), (false, 0, 0), (false, 0, 1), (false, 0, 0)]
        );
        assert_eq!(layout.beams.len(), 2);
        assert!(layout.clusters.iter().all(|(_, c)| c.stem.is_some()));
        // A spot is the head alone.
        let rx = g.staff_for_key(72).1.note_rx;
        assert!((layout.spots[0].0.w - rx * 2.0).abs() < 0.01);
        // Off, the same notes have tails and no stems.
        r.durations = false;
        let layout = lay_out(&r, &notes);
        assert_eq!(layout.tails.len(), 4);
        assert!(layout.clusters.iter().all(|(_, c)| c.stem.is_none()));
    }

    #[test]
    fn a_note_is_written_as_long_as_the_beat_it_takes() {
        let g = Geometry::Grand(GrandStaffMetrics::from_rect(
            FRect::new(0.0, 0.0, 400.0, 300.0),
            0..=8,
            0..=8,
        ));
        // 120 beats a minute: a beat is 500 ms, and a quarter of it 125.
        let map = TempoMap::default();
        let notes = [
            // Held into the next, legato: as long as the beat.
            note(0, 620, 72),
            // Let go a little early: the same.
            note(500, 900, 74),
            // A gap of half its length: a rest after it, its own length.
            note(1000, 1250, 76),
            // On the bass staff, which the treble's notes do not end.
            note(1000, 3000, 48),
            // Held over the next for a quarter of the gap, half a beat of a long one: legato.
            note(1500, 4000, 79),
            // Held over the next, a whole note under one on beat four: its own length.
            note(3500, 5500, 77),
            note(5000, 5500, 76),
            // A short note held a quarter of a beat into the next: legato. Longer: held.
            note(5500, 5740, 76),
            note(5625, 6000, 77),
            note(5750, 6000, 79),
        ];
        let ends: Vec<u64> = (0..notes.len())
            .map(|at| written_end(&g, &map, &notes, at) / 1000)
            .collect();
        assert_eq!(
            ends,
            [500, 1000, 1250, 3000, 3500, 5500, 5500, 5625, 6000, 6000]
        );
    }

    #[test]
    fn notes_of_two_values_starting_together_stem_apart() {
        let g = treble();
        let map = TempoMap::default();
        let key = |_| KeySignature::C;
        // A held E5 over a quick C5 and A4, with E5 played twice: one stack a value.
        let notes = [
            note(1000, 2000, 76),
            note(1000, 1125, 72),
            note(1000, 1125, 69),
            note(1010, 1100, 76),
        ];
        let mut r = roll(900, &g, &key, &map);
        r.durations = true;
        let layout = lay_out(&r, &notes);
        let stacks: Vec<(usize, bool)> = layout
            .clusters
            .iter()
            .map(|(_, c)| (c.notes.len(), c.stem.expect("stemmed").up))
            .collect();
        // E5 alone, of its longer value, stems up; C5 and A4 down.
        assert_eq!(stacks, [(1, true), (2, false)]);
        assert!(layout.clusters[0].1.notes[0].hollow);
        // One value alone stems as engraving has it: high notes down.
        let layout = lay_out(&r, &notes[1..3]);
        assert_eq!(layout.clusters.len(), 1);
        assert!(!layout.clusters[0].1.stem.expect("stemmed").up);
    }

    /// Three bars of 4/4 at 120 beats a minute, a beat every half second.
    fn three_bars() -> TempoMap {
        TempoMap {
            tempos: vec![pm_song::Tempo {
                time_us: 0,
                us_per_quarter: 500_000,
            }],
            beats: (0..12)
                .map(|i: u64| Beat {
                    time_us: i * 500_000,
                    bar: (i / 4) as u32,
                    beat: (i % 4) as u8,
                    beats_in_bar: 4,
                })
                .collect(),
            ..TempoMap::default()
        }
    }

    #[test]
    fn a_staff_s_silences_are_written_as_rests_split_at_the_bars() {
        let g = treble();
        let map = three_bars();
        let key = |_| KeySignature::C;
        // A quarter, two beats' silence, a quarter to the bar; in the second bar a beat and a
        // half's silence, an eighth, and then nothing to the song's end.
        let notes = [note(0, 500, 72), note(1500, 2000, 72), note(2750, 3000, 74)];
        // The whole song in view: a fifth of a pixel a millisecond, 0 at the left edge.
        let mut r = roll(1250, &g, &key, &map);
        r.px_per_us = 0.0002;
        r.durations = true;
        let layout = lay_out(&r, &notes);
        let rests: Vec<(Duration, f32)> = layout.rests.iter().map(|r| (r.value, r.x)).collect();
        // Each at the moment it starts: the first silence split at the half bar, and the silence
        // after the eighth at the bar: a half to it, then the third bar's three beats to the
        // song's last beat, split at its half.
        assert_eq!(
            rests,
            [
                (Duration::Quarter, r.x_of(500_000)),
                (Duration::Quarter, r.x_of(1_000_000)),
                (Duration::Quarter, r.x_of(2_000_000)),
                (Duration::Eighth, r.x_of(2_500_000)),
                (Duration::Half, r.x_of(3_000_000)),
                (Duration::Half, r.x_of(4_000_000)),
                (Duration::Quarter, r.x_of(5_000_000)),
            ]
        );
        // The second bar's line stands before the rest that starts it, not through it.
        let bar = layout
            .beats
            .iter()
            .find(|&&(x, bar)| bar && (x - r.x_of(2_000_000)).abs() < 20.0)
            .expect("the second bar's line");
        let (lo, _) = pm_staff::rest_extent(g.staff_for_key(72).1, Duration::Quarter);
        assert!(bar.0 < r.x_of(2_000_000) + lo);
        // With a tail for a note's length, none: the gap says it.
        r.durations = false;
        assert!(lay_out(&r, &notes).rests.is_empty());
    }

    #[test]
    fn a_rest_fills_the_steps_of_the_meter_and_a_short_gap_is_none() {
        let g = treble();
        let map = three_bars();
        let key = |_| KeySignature::C;
        let mut r = roll(1250, &g, &key, &map);
        r.px_per_us = 0.0002;
        r.durations = true;
        let values = |notes: &[RollNote]| -> Vec<Duration> {
            lay_out(&r, notes)
                .rests
                .iter()
                .filter(|rest| rest.x < r.x_of(2_000_000))
                .map(|rest| rest.value)
                .collect()
        };
        // Let go a little early, a twentieth of a beat before the next: no rest.
        assert_eq!(values(&[note(0, 450, 72), note(500, 2000, 72)]), []);
        // Two and a half beats from beat two: a quarter to the half bar, then a quarter and an
        // eighth, so the beats show.
        assert_eq!(
            values(&[note(0, 500, 72), note(1750, 2000, 72)]),
            [Duration::Quarter, Duration::Quarter, Duration::Eighth]
        );
        // Before the part comes in, the bar is a whole rest.
        assert_eq!(values(&[note(2000, 2500, 72)]), [Duration::Whole]);
    }

    #[test]
    fn a_silence_is_split_at_the_steps_of_its_meter() {
        use Duration::{DottedEighth, DottedHalf, DottedQuarter, Eighth, Half, Quarter, Whole};
        let rests = |numerator, denominator, at: u32, long| -> Vec<Duration> {
            let map = metered(numerator, denominator);
            let (meter, into) = Meter::at(&map, u64::from(at) * 125_000).expect("a bar");
            assert!((into - f64::from(at)).abs() < 1e-6);
            let rests = meter.rests(into as u32, long);
            assert_eq!(rests.iter().map(|r| r.0).sum::<u32>(), long, "it is filled");
            rests.into_iter().map(|r| r.1).collect()
        };
        // 4/4: halves only on beats one and three, quarters on a beat.
        assert_eq!(rests(4, 4, 0, 16), [Whole]);
        assert_eq!(rests(4, 4, 8, 8), [Half]);
        assert_eq!(rests(4, 4, 4, 8), [Quarter, Quarter]);
        assert_eq!(rests(4, 4, 2, 6), [Eighth, Quarter]);
        // A dotted eighth starts a quarter; it never ends one.
        assert_eq!(rests(4, 4, 4, 3), [DottedEighth]);
        assert_eq!(rests(4, 4, 1, 3), [Duration::Sixteenth, Eighth]);
        // 3/4 has no half; its whole bar is one rest, as every meter's is.
        assert_eq!(rests(3, 4, 0, 8), [Quarter, Quarter]);
        assert_eq!(rests(3, 4, 0, 12), [DottedHalf]);
        assert_eq!(rests(5, 4, 0, 20), [Whole]);
        // 6/8 and 12/8: dotted beats, and eighths inside one.
        assert_eq!(rests(6, 8, 6, 6), [DottedQuarter]);
        assert_eq!(rests(6, 8, 2, 4), [Eighth, Eighth]);
        assert_eq!(rests(12, 8, 0, 18), [DottedHalf, DottedQuarter]);
        // 2/2: a half a beat.
        assert_eq!(rests(2, 2, 0, 12), [Half, Quarter]);
    }

    #[test]
    fn a_triplet_is_beamed_under_a_3_and_its_rests_are_thirds() {
        let g = treble();
        let map = three_bars();
        let key = |_| KeySignature::C;
        let mut r = roll(1250, &g, &key, &map);
        r.px_per_us = 0.0002;
        r.durations = true;
        // Beat 1: three eighths of a triplet. Beat 2: two eighths. Beat 3: a third's rest between
        // two notes. Beat 4: a quarter.
        let notes = [
            note(0, 166, 64),
            note(166, 333, 65),
            note(333, 500, 67),
            note(500, 750, 64),
            note(750, 1000, 65),
            note(1000, 1166, 64),
            note(1333, 1500, 65),
            note(1500, 2000, 64),
        ];
        let layout = lay_out(&r, &notes);
        // A beat of three, one of two, and one of two around the rest.
        assert_eq!(layout.beams.len(), 4);
        let marks: Vec<(u8, bool)> = layout
            .tuplets
            .iter()
            .map(|(_, t)| (t.number, t.bracket))
            .collect();
        assert_eq!(marks, [(3, false), (3, true)]);
        // The bracket runs from the first head to the last, the rest between them.
        let rx = g.staff_for_key(64).1.note_rx;
        let mark = layout.tuplets[1].1;
        assert!((mark.x0 - (r.x_of(1_000_000) - rx)).abs() < 0.1);
        assert!((mark.x1 - (r.x_of(1_333_000) + rx)).abs() < 0.1);
        let rests: Vec<(Duration, f32)> = layout
            .rests
            .iter()
            .filter(|rest| rest.x < r.x_of(1_900_000))
            .map(|rest| (rest.value, rest.x))
            .collect();
        assert_eq!(rests.len(), 1);
        assert_eq!(rests[0].0, Duration::Eighth);
        assert!((rests[0].1 - r.x_of(1_166_000)).abs() < 0.2);
        // Off, no marks.
        r.durations = false;
        assert!(lay_out(&r, &notes).tuplets.is_empty());
    }

    #[test]
    fn a_rest_in_a_beamed_group_moves_out_of_the_beam_s_way() {
        let g = treble();
        let map = three_bars();
        let key = |_| KeySignature::C;
        let mut r = roll(250, &g, &key, &map);
        r.durations = true;
        // An eighth, a sixteenth's silence and a sixteenth, beamed in one beat, high and low.
        for k in [79, 64] {
            let notes = [note(0, 250, k), note(375, 500, k), note(500, 1000, k)];
            let layout = lay_out(&r, &notes);
            assert_eq!(layout.beams.len(), 2, "beamed");
            let rest = layout
                .rests
                .iter()
                .find(|rest| rest.value == Duration::Sixteenth)
                .expect("a sixteenth's rest");
            let (_, m) = g.staff_for_key(k);
            let (top, bottom) = pm_staff::rest_height(m, rest.value);
            let mid = m.y_for_step(rest.step);
            for beam in &layout.beams {
                let ((x0, y0), (x1, y1)) = (beam.from, beam.to);
                if rest.x < x0 || rest.x > x1 {
                    continue;
                }
                let y = y0 + (y1 - y0) * (rest.x - x0) / (x1 - x0);
                let half = beam.thickness * 0.5;
                assert!(
                    y + half <= mid + top || y - half >= mid + bottom,
                    "key {k}: the beam at {y} crosses the rest from {} to {}",
                    mid + top,
                    mid + bottom
                );
            }
        }
    }

    #[test]
    fn short_notes_in_one_beat_are_beamed() {
        let g = treble();
        // 120 beats a minute, a beat every half second.
        let beat = |i: u64| Beat {
            time_us: i * 500_000,
            bar: (i / 4) as u32,
            beat: (i % 4) as u8,
            beats_in_bar: 4,
        };
        let map = TempoMap {
            tempos: vec![pm_song::Tempo {
                time_us: 0,
                us_per_quarter: 500_000,
            }],
            beats: (0..8).map(beat).collect(),
            ..TempoMap::default()
        };
        let key = |_| KeySignature::C;
        let mut notes: Vec<RollNote> = Vec::new();
        // Beat 2: four sixteenths. Beat 3: two eighths, the first a little early.
        for i in 0..4 {
            notes.push(note(1000 + i * 125, 1000 + (i + 1) * 125, 69));
        }
        notes.push(note(1490, 1750, 71));
        notes.push(note(1750, 2000, 72));
        // Beat 4: a quarter, then beat 5 an eighth alone and one more in beat 6.
        notes.push(note(2000, 2500, 72));
        notes.push(note(2500, 2750, 74));
        notes.push(note(3000, 3250, 76));
        notes.push(note(3250, 4000, 76));
        let mut r = roll(900, &g, &key, &map);
        r.px_per_us = 0.0002;
        r.durations = true;
        let layout = lay_out(&r, &notes);
        let flags: Vec<u8> = layout
            .clusters
            .iter()
            .map(|(_, c)| c.stem.map_or(0, |s| s.flags))
            .collect();
        // The beamed ones lose their flags; the eighth alone keeps its own.
        assert_eq!(flags, [0, 0, 0, 0, 0, 0, 0, 1, 1, 0]);
        // Two beams across four sixteenths, three pieces each, and one across the eighths.
        assert_eq!(layout.beams.len(), 7);
        // Off, no values, no beams.
        r.durations = false;
        assert!(lay_out(&r, &notes).beams.is_empty());
    }

    /// Two bars of `numerator`/`denominator` at 120 quarter notes a minute.
    fn metered(numerator: u8, denominator: u8) -> TempoMap {
        TempoMap {
            tempos: vec![pm_song::Tempo {
                time_us: 0,
                us_per_quarter: 500_000,
            }],
            time_signatures: vec![pm_song::TimeSignature {
                time_us: 0,
                bar: 0,
                numerator,
                denominator,
            }],
            beats: (0..numerator * 2)
                .map(|i| Beat {
                    time_us: u64::from(i) * 2_000_000 / u64::from(denominator),
                    bar: u32::from(i / numerator),
                    beat: i % numerator,
                    beats_in_bar: numerator,
                })
                .collect(),
            ..TempoMap::default()
        }
    }

    /// How many notes each beam joins, of notes on one line lasting `sixteenths` one after
    /// another from the start of the song, those below 0 rests.
    fn joined(map: &TempoMap, sixteenths: &[i64]) -> Vec<usize> {
        let g = treble();
        let key = |_| KeySignature::C;
        let mut r = roll(250, &g, &key, map);
        r.edges = (0.0, 10_000.0);
        r.durations = true;
        let mut at = 0;
        let mut notes = Vec::new();
        for &long in sixteenths {
            let until = at + long.unsigned_abs() * 125;
            if long > 0 {
                notes.push(note(at, until, 64));
            }
            at = until;
        }
        let layout = lay_out(&r, &notes);
        let mut joined: Vec<usize> = Vec::new();
        let mut end = f32::NEG_INFINITY;
        let stem = |i: usize| layout.clusters[i].1.stem.map_or(0.0, |s| s.x);
        for i in 1..layout.clusters.len() {
            let to = |b: &Beam| b.from.0 == stem(i - 1) && b.to.0 == stem(i);
            if layout.beams.iter().any(to) {
                match joined.last_mut() {
                    Some(n) if end == stem(i - 1) => *n += 1,
                    _ => joined.push(2),
                }
                end = stem(i);
            }
        }
        joined
    }

    #[test]
    fn eighths_alone_are_beamed_by_the_half_bar() {
        // 4/4: eight eighths are two groups of four; a sixteenth in a half leaves it the beat.
        assert_eq!(joined(&metered(4, 4), &[2; 8]), [4, 4]);
        assert_eq!(
            joined(&metered(4, 4), &[2, 2, 2, 1, 1, 2, 2, 2, 2]),
            [2, 3, 4]
        );
        // A quarter between them ends the run, and so does a rest between two beats.
        assert_eq!(joined(&metered(4, 4), &[2, 4, 2, 2, 2, 2, 2]), [4]);
        assert_eq!(joined(&metered(4, 4), &[2, -2, 2, 2, 2, 2, 2, 2]), [2, 4]);
        // 3/4: the whole bar. 2/4: the beat. 6/8: the dotted beat.
        assert_eq!(joined(&metered(3, 4), &[2; 6]), [6]);
        assert_eq!(joined(&metered(2, 4), &[2; 4]), [2, 2]);
        assert_eq!(joined(&metered(6, 8), &[2; 6]), [3, 3]);
        // 2/2: eighths by the half note, anything shorter by the quarter.
        assert_eq!(joined(&metered(2, 2), &[2; 8]), [4, 4]);
        assert_eq!(joined(&metered(2, 2), &[1; 8]), [4, 4]);
    }

    #[test]
    fn a_note_held_beside_short_ones_does_not_end_their_beam() {
        let g = treble();
        let map = metered(4, 4);
        let key = |_| KeySignature::C;
        let mut r = roll(250, &g, &key, &map);
        r.edges = (0.0, 2_500.0);
        r.durations = true;
        // A half note with four eighths, over them and then under them.
        for (held, moving) in [(79, 64), (60, 76)] {
            let mut notes = vec![note(0, 1000, held)];
            notes.extend((0..4).map(|i| note(i * 250, (i + 1) * 250, moving)));
            let layout = lay_out(&r, &notes);
            assert_eq!(layout.beams.len(), 3, "four notes beamed");
            let stems: Vec<(bool, bool)> = layout
                .clusters
                .iter()
                .map(|(_, c)| (c.notes[0].hollow, c.stem.expect("stemmed").up))
                .collect();
            // The held note's stem points away from the others'.
            let over = held > moving;
            for (hollow, up) in stems {
                assert_eq!(up, hollow == over, "held {held}, hollow {hollow}");
            }
        }
    }

    #[test]
    fn a_beam_leaving_the_lane_keeps_its_place() {
        let g = treble();
        let map = metered(4, 4);
        let key = |_| KeySignature::C;
        let notes: Vec<RollNote> = [60, 64, 67, 72]
            .iter()
            .zip(0..)
            .map(|(&k, i)| note(i * 250, (i + 1) * 250, k))
            .collect();
        let last_tip = |now| {
            let mut r = roll(now, &g, &key, &map);
            r.durations = true;
            let layout = lay_out(&r, &notes);
            let (_, last) = layout.clusters.last().expect("the last note");
            (layout.clusters.len(), last.stem.expect("stemmed").tip_y)
        };
        // All in view, then with the first two notes left of the lane.
        let (all, tip) = last_tip(250);
        let (some, later) = last_tip(700);
        assert_eq!((all, some), (4, 2));
        assert!((tip - later).abs() < 0.01);
    }

    #[test]
    fn a_compound_meter_beams_by_the_dotted_beat() {
        let mut map = TempoMap::default();
        map.time_signatures = vec![pm_song::TimeSignature {
            time_us: 0,
            bar: 0,
            numerator: 6,
            denominator: 8,
        }];
        map.beats = (0..6)
            .map(|i| Beat {
                time_us: i * 250_000,
                bar: 0,
                beat: i as u8,
                beats_in_bar: 6,
            })
            .collect();
        // Six eighths in 6/8: the first three one group, the next three another.
        let beats: Vec<u64> = (0..6).map(|i| beat_of(&map, i * 250_000)).collect();
        assert_eq!(beats, [0, 0, 0, 3, 3, 3]);
        // With no beats, the quarter note by the tempo.
        let none = TempoMap::default();
        assert_eq!(beat_of(&none, 0), beat_of(&none, 400_000));
        assert_ne!(beat_of(&none, 0), beat_of(&none, 600_000));
    }

    #[test]
    fn the_staff_line_s_places_round_trip() {
        for line in StaffLine::ALL {
            assert_eq!(StaffLine::from_name(line.name()), Some(line));
        }
        assert_eq!(StaffLine::default().share(), 0.25);
        assert_eq!(StaffLine::from_name("40"), None);
    }
}
