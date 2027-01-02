//! How a part's notes are drawn. A melodic part uses the [`PianoRoll`]; a part with drum notes
//! uses [`DrumTracks`], which draws them in tracks by kind of drum (kick, snare, hi-hat...) in a
//! strip beside the keyboard. Another instrument view (a fretboard) implements [`PartView`] and is
//! chosen per part.

use pm_song::Note;
use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FPoint, FRect, WindowCanvas};

use crate::color::{Coloring, Rgb, Scheme, mix, shade, text_on, tint};
use crate::keyboard::{Keyboard, note_name};
use crate::ui::{DebugTexts, Shapes, theme};

/// How strongly a part's notes are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// A part the player plays: full color.
    Bright,
    /// The drums of a part not played, shown as a guide.
    Dim,
}

/// Where a frame's notes go: the falling area over the keyboard, and the moment shown.
#[derive(Debug)]
pub struct Frame<'a> {
    /// The keyboard the notes fall onto.
    pub keyboard: &'a Keyboard,
    /// Top of the falling area, in pixels.
    pub top: f32,
    /// The top of the keys, where notes leave the falling area, in pixels.
    pub hit_y: f32,
    /// The line a note crosses as it sounds, in pixels: [`Frame::hit_y`], or with the hit line a
    /// little above it, so a note goes on falling past the moment to play until it reaches the
    /// keys.
    pub line_y: f32,
    /// The moment shown, in microseconds.
    pub now_us: u64,
    /// How far ahead the falling area reaches, in microseconds.
    pub lookahead_us: u64,
    /// Where drum notes fall, when the drum strip is shown.
    pub drums: Option<DrumStrip>,
    /// The drum tracks silent, muted or left out of a solo, in [`DrumTrack::ALL`]'s order: their
    /// notes fall dimmed and light nothing.
    pub muted_tracks: [bool; DrumTrack::ALL.len()],
    /// Whether falling notes carry their note's name.
    pub names: bool,
    /// Whether, with [`Frame::names`], a note repeating its key from the chord before it in its
    /// part is named too; off, only the first of such a run is.
    pub repeated_names: bool,
    /// Where the chords' names are drawn over this lane (`roll_chords::name_boxes`), their
    /// plates included. They are drawn after the notes, so a note whose own letter would fall
    /// under one of them is drawn without it: the chord's name is the one that must be read.
    pub chord_labels: &'a [FRect],
    /// How much of the lane's top right is kept clear, in pixels from its right edge: the lane's
    /// "⋯" button stands there, so the last chord named in the corner ends short of it.
    pub corner_clear: f32,
}

/// The strip of drum tracks beside the keyboard, in pixels: a track per [`DrumTrack`], or, when
/// [`DrumStrip::detailed`], a track per [`DrumSound`]. Its tracks are numbered left to right: the
/// track's slot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrumStrip {
    /// Left edge.
    pub x: f32,
    /// Width of a track.
    pub track_w: f32,
    /// Whether it has a track per [`DrumSound`], as when the drums are alone on the screen.
    pub detailed: bool,
}

impl DrumStrip {
    /// How many tracks it has.
    pub fn slots(&self) -> usize {
        if self.detailed {
            DrumSound::ALL.len()
        } else {
            DrumTrack::ALL.len()
        }
    }

    /// Width of the whole strip.
    pub fn width(&self) -> f32 {
        self.track_w * self.slots() as f32
    }

    /// Left edge of the track at `slot`.
    pub fn slot_x(&self, slot: usize) -> f32 {
        self.x + slot as f32 * self.track_w
    }

    /// The slot General MIDI drum key `key` falls in.
    pub fn slot_of_key(&self, key: u8) -> usize {
        if self.detailed {
            DrumSound::of_key(key) as usize
        } else {
            DrumTrack::of_key(key) as usize
        }
    }

    /// The color of the track at `slot`: its sound's shade of its drum's color where the strip
    /// is [detailed](DrumStrip::detailed), else its drum's.
    pub fn slot_color(&self, slot: usize) -> Rgb {
        if self.detailed {
            DrumSound::ALL[slot].color()
        } else {
            DrumTrack::ALL[slot].color()
        }
    }

    /// The drum the track at `slot` belongs to: its picture, and what muting it mutes.
    pub fn slot_track(&self, slot: usize) -> DrumTrack {
        if self.detailed {
            DrumSound::ALL[slot].track()
        } else {
            DrumTrack::ALL[slot]
        }
    }

    /// The label of the track at `slot`, in `words`' language.
    pub fn slot_name(&self, slot: usize, words: &sm_locale::Catalog) -> String {
        let id = if self.detailed {
            DrumSound::ALL[slot].name_id()
        } else {
            DrumTrack::ALL[slot].name_id()
        };
        words.msg(id).into_owned()
    }
}

/// How a lane of drums splits its hits: one track for each drum, or a track for every sound.
/// One for each drum by default: six tracks read at a glance, and the sounds are the player's
/// to ask for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum LaneDrums {
    /// A track per [`DrumTrack`], six: every hi-hat on one, every tom on one, and so on.
    #[default]
    Drums,
    /// A track per [`DrumSound`], thirteen: closed, pedal and open hi-hat apart, and so on.
    Sounds,
}

impl LaneDrums {
    /// Every setting, in the order the Lanes panel offers them.
    pub const ALL: [LaneDrums; 2] = [LaneDrums::Drums, LaneDrums::Sounds];

    /// The setting's name in the song's views and for `--lane-drums`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            LaneDrums::Sounds => "sounds",
            LaneDrums::Drums => "drums",
        }
    }

    /// The setting named `name`, as [`LaneDrums::name`] gives it.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|d| d.name() == name)
    }

    /// Whether the lane has a track per [`DrumSound`]: [`DrumStrip::detailed`].
    #[must_use]
    pub fn detailed(self) -> bool {
        self == LaneDrums::Sounds
    }
}

/// Whether a lane of notes draws its notes as written or simplified ([`simplified`]): a key
/// struck again and again in a strummed chord as one note, and a chord's letters in one octave.
/// As written by default; the sound is never changed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum LaneSimplify {
    /// Every note as the file has it.
    #[default]
    Off,
    /// Repeats merged and octaves folded.
    On,
}

impl LaneSimplify {
    /// Every setting, in the order the Lanes panel offers them.
    pub const ALL: [LaneSimplify; 2] = [LaneSimplify::Off, LaneSimplify::On];

    /// The setting's name in the song's views and for `--lane-simplify`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            LaneSimplify::Off => "off",
            LaneSimplify::On => "on",
        }
    }

    /// The setting named `name`, as [`LaneSimplify::name`] gives it.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.name() == name)
    }
}

/// A finer track of the drum strip, for when the drums are alone on the screen: each
/// [`DrumTrack`] split into the sounds a player tells apart, as a kit lays them out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrumSound {
    /// Closed hi-hat.
    ClosedHat,
    /// Hi-hat played with the pedal.
    PedalHat,
    /// Open hi-hat.
    OpenHat,
    /// Side stick.
    SideStick,
    /// Snares.
    Snare,
    /// Hand clap.
    Clap,
    /// Bass drums.
    Kick,
    /// The two high toms.
    HighTom,
    /// The two middle toms.
    MidTom,
    /// The two floor toms.
    LowTom,
    /// Crash, splash and China.
    Crash,
    /// Ride and ride bell.
    Ride,
    /// Every other percussion sound.
    Other,
}

impl DrumSound {
    /// The sounds, left to right: in the order of their [`DrumTrack`]s.
    pub const ALL: [Self; 13] = [
        Self::ClosedHat,
        Self::PedalHat,
        Self::OpenHat,
        Self::SideStick,
        Self::Snare,
        Self::Clap,
        Self::Kick,
        Self::HighTom,
        Self::MidTom,
        Self::LowTom,
        Self::Crash,
        Self::Ride,
        Self::Other,
    ];

    /// The sound of General MIDI drum key `key`.
    pub fn of_key(key: u8) -> Self {
        match key {
            42 => Self::ClosedHat,
            44 => Self::PedalHat,
            46 => Self::OpenHat,
            37 => Self::SideStick,
            38 | 40 => Self::Snare,
            39 => Self::Clap,
            35 | 36 => Self::Kick,
            48 | 50 => Self::HighTom,
            45 | 47 => Self::MidTom,
            41 | 43 => Self::LowTom,
            49 | 52 | 55 | 57 => Self::Crash,
            51 | 53 | 59 => Self::Ride,
            _ => Self::Other,
        }
    }

    /// The drum it belongs to.
    pub fn track(self) -> DrumTrack {
        match self {
            Self::ClosedHat | Self::PedalHat | Self::OpenHat => DrumTrack::HiHat,
            Self::SideStick | Self::Snare | Self::Clap => DrumTrack::Snare,
            Self::Kick => DrumTrack::Kick,
            Self::HighTom | Self::MidTom | Self::LowTom => DrumTrack::Toms,
            Self::Crash | Self::Ride => DrumTrack::Cymbals,
            Self::Other => DrumTrack::Other,
        }
    }

    /// Its color: a shade of [its drum's](DrumSound::track), so the sounds of one drum read as
    /// one family and still apart side by side. Left to right in its drum, the first is lighter,
    /// the middle one the drum's own color, the last darker; a drum of one sound keeps its color.
    pub fn color(self) -> Rgb {
        let base = self.track().color();
        let lighter = tint(base, 0.4);
        let darker = shade(base, 0.68);
        match self {
            Self::ClosedHat | Self::SideStick | Self::HighTom | Self::Crash => lighter,
            Self::OpenHat | Self::Clap | Self::LowTom | Self::Ride => darker,
            Self::PedalHat | Self::Snare | Self::Kick | Self::MidTom | Self::Other => base,
        }
    }

    /// Its label's message id, in the screen's catalog.
    pub fn name_id(self) -> &'static str {
        match self {
            Self::ClosedHat => "drum-hi-hat",
            Self::PedalHat => "drum-pedal-hat",
            Self::OpenHat => "drum-open-hat",
            Self::SideStick => "drum-side-stick",
            Self::Snare => "drum-snare",
            Self::Clap => "drum-clap",
            Self::Kick => "drum-kick",
            Self::HighTom => "drum-high-tom",
            Self::MidTom => "drum-mid-tom",
            Self::LowTom => "drum-floor-tom",
            Self::Crash => "drum-crash",
            Self::Ride => "drum-ride",
            Self::Other => "drum-other",
        }
    }
}

/// A track of the drum strip: the General MIDI drum sounds, grouped by the drum that makes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrumTrack {
    /// Closed, pedal and open hi-hat.
    HiHat,
    /// Snares, side stick and hand clap.
    Snare,
    /// Bass drums.
    Kick,
    /// Every tom.
    Toms,
    /// Crash, ride, splash, China and the ride bell.
    Cymbals,
    /// Every other percussion sound: cowbell, tambourine, congas, shakers and the rest.
    Other,
}

impl DrumTrack {
    /// The tracks, left to right.
    pub const ALL: [Self; 6] = [
        Self::HiHat,
        Self::Snare,
        Self::Kick,
        Self::Toms,
        Self::Cymbals,
        Self::Other,
    ];

    /// The track of General MIDI drum key `key`.
    pub fn of_key(key: u8) -> Self {
        match key {
            42 | 44 | 46 => Self::HiHat,
            37..=40 => Self::Snare,
            35 | 36 => Self::Kick,
            41 | 43 | 45 | 47 | 48 | 50 => Self::Toms,
            49 | 51 | 52 | 53 | 55 | 57 | 59 => Self::Cymbals,
            _ => Self::Other,
        }
    }

    /// Its label's message id, in the screen's catalog.
    pub fn name_id(self) -> &'static str {
        match self {
            Self::HiHat => "drum-hi-hat",
            Self::Snare => "drum-snare",
            Self::Kick => "drum-kick",
            Self::Toms => "drum-toms",
            Self::Cymbals => "drum-cymbals",
            Self::Other => "drum-other",
        }
    }

    /// Its color, in every scheme.
    pub fn color(self) -> Rgb {
        match self {
            Self::HiHat => (235, 215, 80),
            Self::Snare => (230, 90, 110),
            Self::Kick => (240, 150, 60),
            Self::Toms => (110, 205, 100),
            Self::Cymbals => (80, 160, 245),
            Self::Other => (175, 120, 235),
        }
    }
}

/// How a part's notes are drawn: how strongly, and in which colors.
#[derive(Debug, Clone, Copy)]
pub struct Paint {
    /// Full color or dimmed.
    pub look: Look,
    /// Whether the part is silent, muted or left out of a solo: its notes light nothing.
    pub silent: bool,
    /// The color of each note.
    pub coloring: Coloring,
    /// Which keys' notes this draw paints.
    pub keys: Keys,
    /// Whether a note says how hard it is struck: see [`HitLevel`]. The drum tracks always show
    /// it; on the piano roll it is the person's setting, since a note's color is its pitch.
    pub strength: bool,
    /// Which notes that have started are drawn dark, to the end of their fall: see [`Darken`]
    /// and [`DIM_SOUNDING`].
    pub darken: Darken,
    /// Whether a note its channel bends shows the key it is bent to, as a note of its own with an
    /// arrow into it, and lights that key while it sounds: see [`pm_song::Bend`].
    pub bends: bool,
    /// Whether a bend to the next key joins the two notes, for the bent stretch, in one box cut
    /// corner to corner ([`joined_halves`]) rather than an arrow.
    pub bend_join: bool,
    /// How far these notes fade back into the stage while another part is picked out on the
    /// screen, from 0 (not at all) to 1: see [`spotlight_strength`]. The part picked out keeps
    /// its own 0 and is drawn as it always is.
    pub faded: f32,
}

/// The parts a spotlight picks out: one part, when its number is clicked, or every part on a
/// lane, when the lane's letter is. Every other part fades while it lasts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Spotlit {
    /// One bit per part, by part number: room for every part a song can have, as a note's part
    /// is a byte.
    bits: [u64; 4],
}

impl Spotlit {
    /// Picks out `part` alone.
    #[must_use]
    pub fn part(part: usize) -> Self {
        Self::parts([part])
    }

    /// Picks out `parts`; none picked out fades every part.
    #[must_use]
    pub fn parts(parts: impl IntoIterator<Item = usize>) -> Self {
        let mut bits = [0; 4];
        for part in parts.into_iter().filter(|&p| p < 256) {
            bits[part / 64] |= 1 << (part % 64);
        }
        Self { bits }
    }

    /// Whether `part` is picked out, and so drawn as it always is.
    #[must_use]
    pub fn lights(&self, part: usize) -> bool {
        part < 256 && self.bits[part / 64] & (1 << (part % 64)) != 0
    }
}

/// How long a part stays picked out after its number is clicked in the Parts panel.
pub const SPOTLIGHT_FOR: std::time::Duration = std::time::Duration::from_secs(2);

/// How long the other parts take to fade back at the start. Quick: it answers the click, and a
/// slow start would read as the screen dimming by itself.
const SPOTLIGHT_IN: std::time::Duration = std::time::Duration::from_millis(120);

/// How long, at the end of [`SPOTLIGHT_FOR`], the other parts take to come back. Slower than
/// [`SPOTLIGHT_IN`], so the song returns gently once the part has been found.
const SPOTLIGHT_OUT: std::time::Duration = std::time::Duration::from_millis(400);

/// How far back the other parts are `since` a part's number was clicked: down over
/// [`SPOTLIGHT_IN`], held there, and back up over the last [`SPOTLIGHT_OUT`]; `None` once it is
/// over. It holds still in between rather than pulsing, so what the eye is given is one change
/// and then the answer.
pub fn spotlight_strength(since: std::time::Duration) -> Option<f32> {
    if since >= SPOTLIGHT_FOR {
        return None;
    }
    let left = (SPOTLIGHT_FOR - since).as_secs_f32();
    let down = since.as_secs_f32() / SPOTLIGHT_IN.as_secs_f32();
    let up = left / SPOTLIGHT_OUT.as_secs_f32();
    Some(down.min(up).min(1.0))
}

/// How far into the stage behind them the other parts' notes fade at full strength: far enough
/// that the part picked out is what is left to look at, near enough that the song is still
/// readable. The parts band's lines fade by as much.
pub(crate) const SPOTLIGHT_FADE: f32 = 0.85;

/// Fades `rects` back into the stage behind them, by `strength` of [`SPOTLIGHT_FADE`], while
/// another part is being found on the screen. Only the other parts are touched: the part picked
/// out is drawn exactly as it always is, and the screen going dark around it is the whole cue.
fn draw_faded(
    canvas: &mut WindowCanvas,
    rects: impl IntoIterator<Item = FRect>,
    strength: f32,
) -> Result<(), sdl3::Error> {
    let strength = strength.clamp(0.0, 1.0);
    if strength <= 0.0 {
        return Ok(());
    }
    let (r, g, b) = crate::ui::theme::STAGE;
    canvas.set_blend_mode(BlendMode::Blend);
    canvas.set_draw_color(Color::RGBA(
        r,
        g,
        b,
        (strength * SPOTLIGHT_FADE * 255.0) as u8,
    ));
    let drawn = rects
        .into_iter()
        .try_for_each(|rect| canvas.fill_rect(rect));
    canvas.set_blend_mode(BlendMode::None);
    drawn
}

/// Which keys' notes one draw paints. The notes are drawn in two passes over every part,
/// white-key notes first, so a black-key note, narrower, is drawn over a white-key note of any
/// part, as the black keys sit over the white ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keys {
    /// The white keys' notes, and the drum strip's hits.
    White,
    /// The black keys' notes.
    Black,
}

impl Keys {
    /// Both passes, in the order they are drawn.
    pub const PASSES: [Self; 2] = [Self::White, Self::Black];

    /// Whether this pass paints the notes of a key, black or not.
    pub fn paints(self, black: bool) -> bool {
        black == (self == Self::Black)
    }
}

impl Frame<'_> {
    /// The height of the moment `t_us`: [`Frame::line_y`] now, [`Frame::top`] a lookahead ahead,
    /// and a moment past falling on below the line, no lower than [`Frame::hit_y`].
    pub fn y_of(&self, t_us: u64) -> f32 {
        self.y_unclamped(t_us).min(self.hit_y)
    }

    /// As [`Frame::y_of`], falling on past [`Frame::hit_y`] into the keys and below: for a shape
    /// that slides behind the keys rather than stopping on them.
    pub fn y_unclamped(&self, t_us: u64) -> f32 {
        let ahead = (t_us as f64 - self.now_us as f64) / self.lookahead_us.max(1) as f64;
        let y = f64::from(self.line_y) - ahead * f64::from((self.line_y - self.top).max(1.0));
        y as f32
    }

    /// How long a note takes to fall from the line to the keys, in microseconds: none without
    /// the hit line.
    pub fn past_us(&self) -> u64 {
        let below = f64::from((self.hit_y - self.line_y).max(0.0));
        let above = f64::from((self.line_y - self.top).max(1.0));
        (below / above * self.lookahead_us as f64) as u64
    }

    /// Whether the moment `t_us` has fallen to the keys, out of the falling area.
    pub fn gone(&self, t_us: u64) -> bool {
        t_us.saturating_add(self.past_us()) <= self.now_us
    }
}

/// What is lit at this moment: the keys, by key number, and the drum tracks' pads, each in the
/// color of the note lighting it. Indexing it by a key number reaches the keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lit {
    /// The keys, by key number.
    pub keys: [Option<Rgb>; 128],
    /// The drum tracks' pads, by the strip's slot: [`DrumTrack::ALL`]'s order, or with a
    /// [detailed](DrumStrip::detailed) strip [`DrumSound::ALL`]'s.
    pub tracks: [Option<Rgb>; DrumSound::ALL.len()],
}

impl Default for Lit {
    fn default() -> Self {
        Self {
            keys: [None; 128],
            tracks: [None; DrumSound::ALL.len()],
        }
    }
}

impl std::ops::Index<usize> for Lit {
    type Output = Option<Rgb>;

    fn index(&self, key: usize) -> &Self::Output {
        &self.keys[key]
    }
}

impl std::ops::IndexMut<usize> for Lit {
    fn index_mut(&mut self, key: usize) -> &mut Self::Output {
        &mut self.keys[key]
    }
}

/// Draws the notes of one part.
pub trait PartView: std::fmt::Debug {
    /// Draws `notes`, those of one part that sound within the frame, and lights the keys of
    /// those sounding now. `starts` says of each note whether it starts a run of its key, as
    /// [`run_starts`] finds over the whole song; a note past it counts as starting one.
    fn draw(
        &self,
        canvas: &mut WindowCanvas,
        frame: &Frame,
        notes: &[Note],
        starts: &[bool],
        paint: Paint,
        lit: &mut Lit,
    ) -> Result<(), sdl3::Error>;
}

/// Falling notes over the keyboard, colored by the scheme and named at their lower end, with
/// [`Frame::names`], stacked where the name is too wide for the note; without
/// [`Frame::repeated_names`], only the first of a run of the same key is named (see
/// [`run_starts`]). Percussion is left to [`DrumTracks`]: drum keys are sounds, not pitches.
#[derive(Debug, Clone, Copy, Default)]
pub struct PianoRoll;

impl PartView for PianoRoll {
    fn draw(
        &self,
        canvas: &mut WindowCanvas,
        frame: &Frame,
        notes: &[Note],
        starts: &[bool],
        paint: Paint,
        lit: &mut Lit,
    ) -> Result<(), sdl3::Error> {
        let named = if frame.repeated_names {
            vec![true; notes.len()]
        } else {
            first_of_runs(notes, starts, |note| {
                // The whole note, not the part on screen: a run's first note keeps its name as it
                // passes the keys, rather than handing it to the next.
                frame.keyboard.span(note.key).is_some_and(|span| {
                    let h = frame.y_of(note.start_us) - frame.y_of(note.end_us);
                    label_fit(note_name(note.key), (span.w - 2.0).max(1.0), h).is_some()
                })
            })
        };
        // The names, and the fade over the notes of a part pushed back, are drawn after every
        // note, so the notes are one run of shapes for the renderer; see [`DebugTexts`].
        let mut names = DebugTexts::default();
        let mut pen = Shapes::default();
        // Only the pass's keys: the names are found over every note, so a run is named alike in
        // both passes.
        for (note, named) in notes.iter().zip(&named) {
            if note.drums {
                continue;
            }
            // A note whose end has fallen to the keys is only in the list so a short drum hit
            // stays lit.
            if frame.gone(note.end_us) {
                continue;
            }
            let Some(span) = frame.keyboard.span(note.key) else {
                continue;
            };
            if !paint.keys.paints(span.black) {
                continue;
            }
            let color = paint.coloring.of(note.key);
            let sounding =
                !paint.silent && note.start_us <= frame.now_us && frame.now_us < note.end_us;
            if sounding {
                lit[usize::from(note.key)] = Some(color);
            }
            let level = HitLevel::of_velocity(note.velocity);
            // A note that has started goes dark to the end of its fall, so the brightest notes on
            // the stage are those still to play; with no edge of its own, it reads as one dark
            // shape, and the key it lights keeps the full color.
            let dimmed = paint.darken.darkens(note.start_us, frame.now_us);
            let (fill, edge) = note_colors(&paint, color, note.velocity, sounding, dimmed);
            let rect = note_rect(frame, span, note);
            // A second line inside the first while it sounds, so the light edge reads at a
            // glance; not on a darkened note, which is not to draw the eye.
            let lines = if sounding && !dimmed && rect.w > 4.0 && rect.h > 4.0 {
                2.0
            } else {
                1.0
            };
            if paint.bends && sounding {
                light_bent_key(frame, note, |key| paint.coloring.of(key), lit);
            }
            let light = struck_light(note.start_us, frame.now_us, paint.silent, paint.darken);
            pen.framed(rect, with_light(fill, light), edge, lines);
            // A strong note is marked as a strong hit is, by a triangle across the top of the
            // box: the shape says it without touching the color, which is the note's pitch. It
            // is the white the drum tracks mark a strong hit in, on every note and whatever the
            // look, so the mark is one shape in one color wherever it is met.
            if paint.strength
                && let Some(mark) = level_mark(rect, level, if sounding { LIT_EDGE } else { 1.0 })
            {
                fill_down_triangle(&mut pen, mark, WHITE);
            }
            // The note's name at its lower end, the end that reaches the keys first; not where a
            // chord's name is drawn over it.
            if frame.names && *named && !under_chord_label(frame, note_name(note.key), rect) {
                let largest = note_letter_largest(frame.keyboard.white_width());
                queue_label_up_to(
                    &mut names,
                    note_name(note.key),
                    rect,
                    rgb(text_on(fill)),
                    largest,
                );
            }
        }
        // The keys a bend takes a note to: a box of its own on each, in that key's color, from
        // the moment the bend reaches it, with an arrow into it from the key before. Drawn in the
        // pass of the key bent to, over the notes struck; joined to the key struck, in the pass of
        // the black key of the two, so neither note's own box is drawn over it.
        let mut bent_rects: Vec<FRect> = Vec::new();
        if paint.bends {
            for note in notes.iter().filter(|n| !n.drums && !n.bend.is_none()) {
                for place in bent_places(frame, note) {
                    let joined = joined_to(&paint, frame, note, &place);
                    let black = place.span.black || joined.is_some_and(|struck| struck.black);
                    if !paint.keys.paints(black) {
                        continue;
                    }
                    draw_bent(&mut pen, &mut names, frame, note, &place, &paint);
                    bent_rects.push(match joined {
                        Some(struck) => {
                            let (_, _, [top_left, _, bottom_right, _]) = joined_halves(
                                note_rect(frame, struck, note),
                                place.rect,
                                place.key > note.key,
                            );
                            FRect::new(
                                top_left.x,
                                top_left.y,
                                bottom_right.x - top_left.x,
                                bottom_right.y - top_left.y,
                            )
                        }
                        None => place.rect,
                    });
                }
            }
        }
        pen.draw(canvas)?;
        names.draw(canvas)?;
        // Last, over the notes' names as well: a part pushed back fades whole.
        let faded = notes
            .iter()
            .filter(|note| !note.drums && !frame.gone(note.end_us))
            .filter_map(|note| {
                let span = frame.keyboard.span(note.key)?;
                paint
                    .keys
                    .paints(span.black)
                    .then(|| note_rect(frame, span, note))
            })
            .chain(bent_rects);
        draw_faded(canvas, faded, paint.faded)
    }
}

/// Whether `text` drawn in the note box `rect` would fall under one of `frame`'s chord names:
/// only the letter's own corner of the box is asked about, so a long note crossing a name keeps
/// its letter when the letter itself is clear of it.
fn under_chord_label(frame: &Frame, text: &str, rect: FRect) -> bool {
    let largest = note_letter_largest(frame.keyboard.white_width());
    let Some(label) = label_box_up_to(text, rect, largest) else {
        return false;
    };
    frame.chord_labels.iter().any(|c| {
        c.x < label.x + label.w
            && label.x < c.x + c.w
            && c.y < label.y + label.h
            && label.y < c.y + c.h
    })
}

/// How close two notes' starts are to be one chord, in microseconds: a played chord is rarely
/// struck at one instant.
const CHORD_US: u64 = 30_000;

/// Where `note`, on the key at `span`, falls in `frame`, in pixels.
/// The boxes [`PianoRoll`] draws for `notes` on `frame`'s lane in one pass, `keys`: every
/// pitched note still falling or sounding on a key the lane shows. The white keys' notes are
/// drawn first, so a black key's box is on top where they meet.
pub(crate) fn pass_boxes<'a>(
    frame: &'a Frame,
    notes: &'a [Note],
    keys: Keys,
) -> impl Iterator<Item = FRect> + 'a {
    notes
        .iter()
        .filter(|note| !note.drums && !frame.gone(note.end_us))
        .filter_map(move |note| {
            let span = frame.keyboard.span(note.key)?;
            keys.paints(span.black)
                .then(|| note_rect(frame, span, note))
        })
}

/// The shortest stretch a bend rests on another key to be drawn there, in microseconds: a glide
/// passing a key on its way is not a note on it.
const BENT_KEY_LEAST_US: u32 = 40_000;

/// How far the key a bent note has reached lights toward that key's color, from the key's own
/// unlit: less than the key struck, which is the one to press.
const BENT_KEY_LIGHT: f32 = 0.55;

/// The fill and edge of a note's box in `color`, struck at `velocity`: as [`note_box`] has them,
/// a soft note lifted toward white with [`Paint::strength`], and dark once `dimmed`.
fn note_colors(
    paint: &Paint,
    color: Rgb,
    velocity: u8,
    sounding: bool,
    dimmed: bool,
) -> (Rgb, Rgb) {
    let (mut fill, mut edge) = note_box(color, paint.look, sounding);
    // A soft note is lifted toward white, never darkened: a darker note on a dark stage is harder
    // to see, which is the opposite of what the level is there to say.
    if paint.strength
        && HitLevel::of_velocity(velocity) == HitLevel::Soft
        && lifts_soft(paint.coloring.scheme)
    {
        fill = tint(fill, SOFT_NOTE_LIFT);
        edge = if sounding {
            lit_edge(color, fill)
        } else {
            shade(fill, 0.55)
        };
    }
    if dimmed {
        (fill, edge) = dim_sounding(fill);
    }
    (fill, edge)
}

/// Where a stretch of a bent note on another key ([`pm_song::Bend::keys`]) falls on a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BentPlace {
    /// The key it sounds nearest.
    pub key: u8,
    /// That key on the keyboard.
    pub span: crate::keyboard::KeySpan,
    /// Its box.
    pub rect: FRect,
    /// Its start and end, in microseconds from the start of the song.
    pub from_us: u64,
    pub to_us: u64,
    /// The arrow into it, tail and tip: from the key the pitch comes from, at the moment it
    /// arrives; `None` where that moment is out of the falling area.
    pub arrow: Option<(FPoint, FPoint)>,
}

/// The stretches of `note` its bend takes to other keys that fall in `frame`, each a box on that
/// key from the moment the bend reaches it to the moment it leaves, with an arrow into it from
/// the key the pitch comes from: from the middle of that key's box, or the note's own, up to the
/// middle of the box's lower edge. Stretches shorter than [`BENT_KEY_LEAST_US`] are left out.
pub(crate) fn bent_places(frame: &Frame, note: &Note) -> Vec<BentPlace> {
    let mut places = Vec::new();
    let mut came_from = note.key;
    for bent in note.bend.keys(note.key) {
        if bent.to_us - bent.from_us < BENT_KEY_LEAST_US {
            continue;
        }
        let source = std::mem::replace(&mut came_from, bent.key);
        let from_us = note.start_us + u64::from(bent.from_us);
        let to_us = note.start_us + u64::from(bent.to_us);
        if frame.gone(to_us) || frame.y_unclamped(from_us) < frame.top {
            continue;
        }
        let Some(span) = frame.keyboard.span(bent.key) else {
            continue;
        };
        let rect = span_rect(frame, span, from_us, to_us);
        let arrow = frame.keyboard.span(source).and_then(|from| {
            let tip_y = frame.y_unclamped(from_us);
            if tip_y > frame.hit_y {
                return None;
            }
            let (tail_x, tip_x) = (from.x + from.w / 2.0, span.x + span.w / 2.0);
            // Up toward the box it points into, rising as much as it goes across, from no lower
            // than the note starts.
            let lowest = frame.y_of(note.start_us).max(tip_y);
            let tail_y = (tip_y + (tip_x - tail_x).abs() * 0.6).min(lowest);
            Some((FPoint::new(tail_x, tail_y), FPoint::new(tip_x, tip_y)))
        });
        places.push(BentPlace {
            key: bent.key,
            span,
            rect,
            from_us,
            to_us,
            arrow,
        });
    }
    places
}

/// Draws `place`, a stretch of the bent `note`: a box as a note's on that key, in its color,
/// lit while it sounds and named as a note is; then the arrow into it, white on a dark line.
fn draw_bent(
    pen: &mut Shapes,
    names: &mut DebugTexts,
    frame: &Frame,
    note: &Note,
    place: &BentPlace,
    paint: &Paint,
) {
    let now = frame.now_us;
    let sounding = !paint.silent && place.from_us <= now && now < place.to_us;
    let dimmed = paint.darken.darkens(place.from_us, now);
    let color = paint.coloring.of(place.key);
    let (fill, edge) = note_colors(paint, color, note.velocity, sounding, dimmed);
    let light = struck_light(place.from_us, now, paint.silent, paint.darken);
    let rect = place.rect;
    let largest = note_letter_largest(frame.keyboard.white_width());
    let lines = if sounding && !dimmed && rect.w > 4.0 && rect.h > 4.0 {
        2.0
    } else {
        1.0
    };
    // A bend to the next key, joined: one box over both keys for the bent stretch, the key
    // struck's color below the cut and the key bent to's above, so the note is seen to turn into
    // the other as it falls. A bend past the next key keeps the arrow: a box over both would
    // cover the key between.
    if let Some(struck) = joined_to(paint, frame, note, place) {
        let b_sounding = !paint.silent && note.start_us <= now && now < note.end_us;
        let b_dimmed = paint.darken.darkens(note.start_us, now);
        let b_color = paint.coloring.of(note.key);
        let (b_fill, _) = note_colors(paint, b_color, note.velocity, b_sounding, b_dimmed);
        let b_light = struck_light(note.start_us, now, paint.silent, paint.darken);
        let (struck_half, bent_half, outline) =
            joined_halves(note_rect(frame, struck, note), rect, place.key > note.key);
        pen.convex(&struck_half, with_light(b_fill, b_light));
        pen.convex(&bent_half, with_light(fill, light));
        pen.stroke(&[bent_half[0], bent_half[2]], false, 1.0, edge);
        pen.stroke(&outline, true, lines, edge);
        // Its name in the half of its own key that is all its color.
        let own = FRect::new(rect.x, rect.y, rect.w, rect.h * 0.5);
        if frame.names && !under_chord_label(frame, note_name(place.key), own) {
            queue_label_up_to(
                names,
                note_name(place.key),
                own,
                rgb(text_on(fill)),
                largest,
            );
        }
        return;
    }
    pen.framed(rect, with_light(fill, light), edge, lines);
    if frame.names && !under_chord_label(frame, note_name(place.key), rect) {
        queue_label_up_to(
            names,
            note_name(place.key),
            rect,
            rgb(text_on(fill)),
            largest,
        );
    }
    if let Some((tail, tip)) = place.arrow {
        let faded = |c: Rgb| {
            mix(
                c,
                theme::STAGE,
                paint.faded.clamp(0.0, 1.0) * SPOTLIGHT_FADE,
            )
        };
        draw_arrow(pen, tail, tip, (faded(WHITE), faded(theme::STAGE)));
    }
}

/// The key struck, where `place` is drawn joined to it ([`Paint::bend_join`]): a bend to the
/// next key, a semitone either way.
fn joined_to(
    paint: &Paint,
    frame: &Frame,
    note: &Note,
    place: &BentPlace,
) -> Option<crate::keyboard::KeySpan> {
    (paint.bend_join && note.key.abs_diff(place.key) == 1)
        .then(|| frame.keyboard.span(note.key))
        .flatten()
}

/// The box joining a note's box `struck` and the box `bent` of the next key it bends to, for
/// the bent stretch: as tall as `bent`, as wide as both, cut from its corner on the struck side
/// at the top to the bent side's at the bottom (`up` when the key bent to is the higher). Gives
/// the struck key's half (wide at the bottom, where the note starts as written), the bent key's
/// half (wide at the top), and the outline of the whole.
pub(crate) fn joined_halves(
    struck: FRect,
    bent: FRect,
    up: bool,
) -> ([FPoint; 3], [FPoint; 3], [FPoint; 4]) {
    let (x0, x1) = (
        struck.x.min(bent.x),
        (struck.x + struck.w).max(bent.x + bent.w),
    );
    let (top, bottom) = (bent.y, bent.y + bent.h);
    let (from, to) = if up { (x0, x1) } else { (x1, x0) };
    (
        [
            FPoint::new(from, top),
            FPoint::new(from, bottom),
            FPoint::new(to, bottom),
        ],
        [
            FPoint::new(from, top),
            FPoint::new(to, top),
            FPoint::new(to, bottom),
        ],
        [
            FPoint::new(x0, top),
            FPoint::new(x1, top),
            FPoint::new(x1, bottom),
            FPoint::new(x0, bottom),
        ],
    )
}

/// An arrow's head, its length along the shaft and its half width across.
const ARROW_HEAD: (f32, f32) = (7.0, 4.5);

/// Draws an arrow from `tail` to `tip` in `ink`, on a line of `under` around it so it reads over
/// any box.
fn draw_arrow(pen: &mut Shapes, tail: FPoint, tip: FPoint, (ink, under): (Rgb, Rgb)) {
    let (dx, dy) = (tip.x - tail.x, tip.y - tail.y);
    let len = dx.hypot(dy);
    if len < 1.0 {
        return;
    }
    let (ux, uy) = (dx / len, dy / len);
    let (long, half) = ARROW_HEAD;
    let base = FPoint::new(tip.x - ux * long, tip.y - uy * long);
    let head = |grow: f32| {
        [
            FPoint::new(tip.x + ux * grow, tip.y + uy * grow),
            FPoint::new(base.x - uy * (half + grow), base.y + ux * (half + grow)),
            FPoint::new(base.x + uy * (half + grow), base.y - ux * (half + grow)),
        ]
    };
    pen.stroke(&[tail, base], false, 4.0, under);
    pen.convex(&head(1.5), under);
    pen.stroke(&[tail, base], false, 2.0, ink);
    pen.convex(&head(0.0), ink);
}

/// Lights the key a sounding `note` is bent to, while its bend rests nearer that key than its own
/// (the stretches [`bent_places`] draws): [`BENT_KEY_LIGHT`] of the way to that key's own `color`,
/// so the key struck stays the one that reads as pressed. A key another note lights keeps that
/// note's color.
fn light_bent_key(frame: &Frame, note: &Note, color: impl Fn(u8) -> Rgb, lit: &mut Lit) {
    let at = frame.now_us.saturating_sub(note.start_us);
    for bent in note.bend.keys(note.key) {
        if bent.to_us - bent.from_us < BENT_KEY_LEAST_US
            || at < u64::from(bent.from_us)
            || at >= u64::from(bent.to_us)
        {
            continue;
        }
        let Some(span) = frame.keyboard.span(bent.key) else {
            continue;
        };
        let base = if span.black { BLACK_KEY } else { WHITE_KEY };
        let slot = &mut lit[usize::from(bent.key)];
        if slot.is_none() {
            *slot = Some(mix(base, color(bent.key), BENT_KEY_LIGHT));
        }
    }
}

/// A white key's own color, unlit.
pub(crate) const WHITE_KEY: Rgb = (235, 235, 230);

/// A black key's own color, unlit.
pub(crate) const BLACK_KEY: Rgb = (20, 20, 24);

fn note_rect(frame: &Frame, span: crate::keyboard::KeySpan, note: &Note) -> FRect {
    span_rect(frame, span, note.start_us, note.end_us)
}

/// Where a box on the key at `span` from `start_us` to `end_us` falls in `frame`, in pixels.
fn span_rect(frame: &Frame, span: crate::keyboard::KeySpan, start_us: u64, end_us: u64) -> FRect {
    let y_top = frame.y_of(end_us).max(frame.top);
    let y_bottom = frame.y_of(start_us).min(frame.hit_y);
    let h = (y_bottom - y_top).max(2.0);
    FRect::new(span.x + 1.0, y_top, (span.w - 2.0).max(1.0), h)
}

/// What a lane set to simplify its notes ([`LaneSimplify::On`]) does with a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fate {
    /// Drawn, until `.0`: its own end, or the end of the last strike merged into it.
    Kept(u64),
    /// A strike of the same key in the same chord again, soon after note `.0`, which now lasts
    /// through it: not drawn, but marked across that note where it starts.
    Restrike(usize),
    /// The same letter as a lower note of its chord, in another octave: not drawn.
    Folded,
}

/// How soon after a key ends the same key struck again is one note with it, in microseconds: a
/// strummed or picked pattern's repeats, not a new note.
const RESTRIKE_US: u64 = 250_000;

/// What becomes of each of `notes`, a song's in start order, on a lane that simplifies its notes
/// ([`Fate`]), each part read by itself (by `note_part`; a note past it is in no part). **One
/// octave**: of the keys a chord (notes starting within [`CHORD_US`]) strikes of one letter, only
/// the lowest is drawn. **Repeats merged**: a key struck again, in the same chord as the strike
/// before (the same keys, after the octaves are folded; a note alone is a chord of one), less than
/// [`RESTRIKE_US`] after it ended or while it sounds, lengthens the note before rather than
/// falling as a new one, as an accompaniment strums or picks again and again; the lane marks
/// where. A new chord starts new notes, even on the keys it shares, so each chord reads whole. A
/// tune's repeated notes merge too, so a lane with its tune is best left as written. Drum notes
/// are kept as they are.
pub(crate) fn simplified(notes: &[Note], note_part: &[u8]) -> Vec<Fate> {
    let mut fates: Vec<Fate> = notes.iter().map(|n| Fate::Kept(n.end_us)).collect();
    let mut by_part: Vec<Vec<usize>> = vec![Vec::new(); 256];
    for (i, note) in notes.iter().enumerate() {
        if !note.drums {
            by_part[usize::from(note_part.get(i).copied().unwrap_or(u8::MAX))].push(i);
        }
    }
    for indices in by_part {
        // Each key's run so far: the note drawn, when the run's last strike ends, and the keys of
        // the chord it was struck in.
        let mut runs: [Option<(usize, u64, u128)>; 128] = [None; 128];
        let mut at = 0;
        while at < indices.len() {
            let first = notes[indices[at]].start_us;
            let chord_len = indices[at..]
                .iter()
                .take_while(|&&i| notes[i].start_us <= first + CHORD_US)
                .count();
            let chord = &indices[at..at + chord_len];
            at += chord_len;
            // One octave: the lowest key of each letter stays.
            let mut lowest: [Option<u8>; 12] = [None; 12];
            for &i in chord {
                let key = notes[i].key;
                let letter = &mut lowest[usize::from(key % 12)];
                *letter = Some(letter.map_or(key, |low| low.min(key)));
            }
            let mut kept: Vec<usize> = Vec::with_capacity(chord.len());
            for &i in chord {
                let key = notes[i].key;
                if lowest[usize::from(key % 12)] == Some(key)
                    && !kept.iter().any(|&k| notes[k].key == key)
                {
                    kept.push(i);
                } else {
                    fates[i] = Fate::Folded;
                }
            }
            // Repeats merged, while the chord is the same.
            let keys = kept
                .iter()
                .fold(0u128, |keys, &i| keys | 1 << notes[i].key.min(127));
            for i in kept {
                let note = &notes[i];
                let run = &mut runs[usize::from(note.key.min(127))];
                match *run {
                    Some((head, end, before))
                        if before == keys && note.start_us <= end + RESTRIKE_US =>
                    {
                        let end = end.max(note.end_us);
                        fates[i] = Fate::Restrike(head);
                        fates[head] = Fate::Kept(end);
                        *run = Some((head, end, keys));
                    }
                    _ => *run = Some((i, note.end_us, keys)),
                }
            }
        }
    }
    fates
}

/// Whether each of `notes`, a song's in start order, is a strike a lane that simplifies its notes
/// draws, each part read by itself (by `note_part`), as [`simplified`] decides for the drawing: a
/// note kept, at its start; not a strike again merged into the note before, nor a key folded into
/// a lower one of its letter in its chord. Drum notes are all kept. What wait mode waits for on a
/// simplified lane, so that it cannot disagree with what the lane draws.
#[must_use]
pub fn simplified_strikes(notes: &[Note], note_part: &[u8]) -> Vec<bool> {
    simplified(notes, note_part)
        .into_iter()
        .map(|fate| matches!(fate, Fate::Kept(_)))
        .collect()
}

/// How long a key rests before the same key again starts a new run, in microseconds: after a
/// rest that long, the name of the note before is too far up to read.
const REST_US: u64 = 1_000_000;

/// Whether each of `notes`, a song's in start order, starts a run of its key in its part (by
/// `note_part`; a note past it is in no part): a run is the notes of a key in chord after chord of
/// the part, each starting less than [`REST_US`] after the one before it ends. Drum notes each
/// start one, as they fall in tracks.
pub(crate) fn run_starts(notes: &[Note], note_part: &[u8]) -> Vec<bool> {
    /// One part's chords as they are read: the keys of the chord before and of the one being
    /// read, one bit per key, and when each key last ended.
    #[derive(Clone)]
    struct Read {
        before: u128,
        chord: u128,
        chord_start: Option<u64>,
        ends: [u64; 128],
    }
    let fresh = Read {
        before: 0,
        chord: 0,
        chord_start: None,
        ends: [0; 128],
    };
    let mut parts = vec![fresh; 256];
    let mut starts = vec![true; notes.len()];
    for (i, (note, starts)) in notes.iter().zip(&mut starts).enumerate() {
        if note.drums {
            continue;
        }
        let part = &mut parts[usize::from(note_part.get(i).copied().unwrap_or(u8::MAX))];
        if part
            .chord_start
            .is_none_or(|start| note.start_us > start + CHORD_US)
        {
            part.before = part.chord;
            part.chord = 0;
            part.chord_start = Some(note.start_us);
        }
        let key = usize::from(note.key.min(127));
        let bit = 1u128 << key;
        *starts = part.before & bit == 0 || note.start_us >= part.ends[key] + REST_US;
        part.chord |= bit;
        part.ends[key] = part.ends[key].max(note.end_us);
    }
    starts
}

/// Whether each of `notes`, one part's in start order, is named when only the first of a run of
/// one key is, by `starts` (see [`run_starts`]): a run's first note with room for the name, by
/// `fits`, is named, so a run is not left bare because it starts too short. A run that started
/// before `notes` is taken as named, so its name does not move on to a later note once the first
/// has gone. Drum notes are left out, as they fall in tracks.
fn first_of_runs(notes: &[Note], starts: &[bool], fits: impl Fn(&Note) -> bool) -> Vec<bool> {
    let mut named = vec![true; notes.len()];
    // The keys whose current run has a name, one bit per key.
    let mut has_name = u128::MAX;
    for (i, (note, named)) in notes.iter().zip(&mut named).enumerate() {
        if note.drums {
            continue;
        }
        let bit = 1u128 << note.key.min(127);
        if starts.get(i).copied().unwrap_or(true) {
            has_name &= !bit;
        }
        *named = has_name & bit == 0;
        if *named && fits(note) {
            has_name |= bit;
        }
    }
    named
}

/// A falling note's fill and edge: in the part's look while it falls, and lit once it reaches the
/// keys and sounds. Lit, the fill stays as it was, so the note reads as easily, and only the edge
/// changes, drawn twice as thick: white, which stands out on any full color; on a fill too light
/// for white to show, a dark shade of the note's own color.
pub(crate) fn note_box(color: Rgb, look: Look, sounding: bool) -> (Rgb, Rgb) {
    let fill = match look {
        Look::Bright => color,
        Look::Dim => shade(color, 0.45),
    };
    if sounding {
        (fill, lit_edge(color, fill))
    } else {
        (fill, shade(fill, 0.55))
    }
}

/// The edge a note or drum hit of `color` is drawn in while it sounds, over its `fill`: white,
/// which stands out on any full color; on a fill too light for white to show, a dark shade of the
/// note's own color.
pub(crate) fn lit_edge(color: Rgb, fill: Rgb) -> Rgb {
    let (r, g, b) = fill;
    // Perceived brightness, 0-255 (ITU-R BT.601 weights).
    let luma = 0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b);
    if luma > 190.0 {
        shade(color, 0.3)
    } else {
        WHITE
    }
}

/// Which notes that have started are drawn dark ([`dim_sounding`]), so the brightest notes on the
/// stage are those still to play: chords, staff heads and names the same as falling notes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Darken {
    /// None: a note keeps its color to the end of its fall.
    #[default]
    Never,
    /// Each one as it starts sounding: the View panel's *Darken struck notes*.
    Started,
    /// Each one that started before now, not those starting at it: wait mode's. The song stands
    /// still on the start of the notes it waits for, which have to stay bright while the notes
    /// already played go dark. See [the
    /// decision](../../../docs/decisions/playback.md#wait-mode-darkens-the-notes-already-played).
    Before,
}

impl Darken {
    /// How a draw darkens notes: [`Darken::Before`] while wait mode is on, whatever
    /// `dim_sounding` (*Darken struck notes*) says, else [`Darken::Started`] with it.
    #[must_use]
    pub fn of(dim_sounding: bool, wait: bool) -> Self {
        if wait {
            Self::Before
        } else if dim_sounding {
            Self::Started
        } else {
            Self::Never
        }
    }

    /// Whether what starts at `start_us` is drawn dark at `now_us`.
    #[must_use]
    pub fn darkens(self, start_us: u64, now_us: u64) -> bool {
        match self {
            Self::Never => false,
            Self::Started => start_us <= now_us,
            Self::Before => start_us < now_us,
        }
    }
}

/// How far a note that has started is taken toward the stage when [`Darken`] darkens it: far
/// enough that the notes still to play stand out, not so far that a held note is lost on the
/// dark stage.
pub(crate) const DIM_SOUNDING: f32 = 0.6;

/// The fill and edge of a note of `fill` once [`Darken`] darkens it:
/// the fill taken [`DIM_SOUNDING`] of the way to the stage, and the edge the same, so no line
/// draws the eye back to it.
pub(crate) fn dim_sounding(fill: Rgb) -> (Rgb, Rgb) {
    let dark = mix(fill, theme::STAGE, DIM_SOUNDING);
    (dark, dark)
}

/// How far a soft note is lifted toward white while [`Paint::strength`] is on: enough to tell it
/// from a note struck normally, little enough that its pitch color is still its own.
pub(crate) const SOFT_NOTE_LIFT: f32 = 0.35;

/// Whether a soft note is lifted toward white in `scheme`: only where a note's color says its
/// pitch, one fixed color per pitch class, so a lifted note is still read as that pitch. With a
/// color per part the colors are whatever the parts were given, so a lifted note of one part can
/// land on another part's color; by octave a note's lightness is its place in the octave, so a
/// lifted note would read as a higher one.
pub(crate) fn lifts_soft(scheme: Scheme) -> bool {
    scheme == Scheme::PitchClass
}

/// The look every part's notes fall in, played or not, the drum guides too.
pub(crate) const FALLING: Look = Look::Bright;

/// The fill a part's notes fall in, from its `color`, in [`FALLING`]. The Parts panel draws the
/// part's number and timeline in it, so they are the same color as its notes.
pub(crate) fn falling_fill(color: Rgb) -> Rgb {
    note_box(color, FALLING, false).0
}

/// A part with drum notes: they fall in the drum strip's tracks, one track per kind of drum, and
/// light its pads; any melodic notes the part has fall on the keys as in the [`PianoRoll`].
#[derive(Debug, Clone, Copy, Default)]
pub struct DrumTracks;

impl DrumTracks {
    /// How long a hit stays lit after it starts, however short the note, in microseconds.
    pub const FLASH_US: u64 = 150_000;
    /// The shortest a hit is drawn, in pixels.
    const MIN_H: f32 = 6.0;
}

impl PartView for DrumTracks {
    fn draw(
        &self,
        canvas: &mut WindowCanvas,
        frame: &Frame,
        notes: &[Note],
        starts: &[bool],
        paint: Paint,
        lit: &mut Lit,
    ) -> Result<(), sdl3::Error> {
        PianoRoll.draw(canvas, frame, notes, starts, paint, lit)?;
        // The strip's tracks overlap no key, so they are drawn once, in the first pass.
        let Some(strip) = frame.drums.filter(|_| paint.keys == Keys::White) else {
            return Ok(());
        };
        let mut faded = Vec::new();
        let mut pen = Shapes::default();
        for note in notes.iter().filter(|n| n.drums) {
            let track = DrumTrack::of_key(note.key);
            let slot = strip.slot_of_key(note.key);
            let color = paint.coloring.soften(strip.slot_color(slot));
            let HitSwitch { heard, dark } =
                HitSwitch::of(paint.silent, frame.muted_tracks[track as usize]);
            // A hit sounds from its start until it ends, or for the flash, whichever is longer:
            // the same moment that lights its pad.
            let sounding = heard
                && note.start_us <= frame.now_us
                && frame.now_us < note.end_us.max(note.start_us + Self::FLASH_US);
            if note.start_us <= frame.now_us {
                if sounding {
                    lit.tracks[slot] = Some(color);
                }
                // Past the hit line a hit falls on to the pads, except while it still sounds:
                // its box stays at the line, lit, so the track says which hit is being played.
                if frame.gone(note.start_us) && !sounding {
                    continue;
                }
            }
            let level = HitLevel::of_velocity(note.velocity);
            let (fill, line) = match (paint.look, dark) {
                (_, true) => (shade(color, 0.25), shade(WHITE, 0.3)),
                (Look::Bright, false) => (color, WHITE),
                (Look::Dim, false) => (shade(color, 0.45), shade(WHITE, 0.55)),
            };
            let fill = level.fill(fill);
            let y_bottom = frame.y_of(note.start_us).min(frame.hit_y);
            let y_top = frame.y_of(note.end_us).max(frame.top);
            let h = (y_bottom - y_top).max(Self::MIN_H);
            let rect = FRect::new(
                strip.slot_x(slot) + 3.0,
                y_bottom - h,
                (strip.track_w - 6.0).max(1.0),
                h,
            );
            let edge = if sounding {
                lit_edge(color, fill)
            } else {
                shade(fill, 0.55)
            };
            // A second line inside the first while it sounds, so the lit edge reads at a
            // glance.
            let lines = if sounding && rect.w > 4.0 && rect.h > 4.0 {
                2.0
            } else {
                1.0
            };
            pen.framed(rect, fill, edge, lines);
            if let Some(mark) = level_mark(rect, level, if sounding { LIT_EDGE } else { 1.0 }) {
                fill_down_triangle(&mut pen, mark, line);
            }
            // Faded after every hit, with one change of the blend mode; only while a part is
            // being found on the screen.
            if paint.faded > 0.0 {
                faded.push(rect);
            }
        }
        pen.draw(canvas)?;
        draw_faded(canvas, faded, paint.faded)
    }
}

/// What the switches make of a falling drum hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct HitSwitch {
    /// Whether it is heard, so it lights itself and its pad as it sounds.
    heard: bool,
    /// Whether it falls dark, as its pad is drawn.
    dark: bool,
}

impl HitSwitch {
    /// A hit of a part that is `silent`, or of a drum switched `off` on its pad, is not heard.
    /// Only the drum switched off falls dark: a silent part may be the one the player carries (its
    /// lane's I play), so its hits keep their color to be read, as the notes of a silent part do.
    fn of(silent: bool, off: bool) -> Self {
        Self {
            heard: !silent && !off,
            dark: off,
        }
    }
}

/// How hard a drum is hit, in TickTapDrum's three levels: soft, normal and strong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitLevel {
    /// A ghost note or a quiet hi-hat.
    Soft,
    /// An ordinary hit.
    Normal,
    /// An accent.
    Strong,
}

impl HitLevel {
    /// The level of a hit at MIDI `velocity`, by TickTapDrum's bands: soft up to 60, its soft
    /// velocity; strong above 100, its normal one, as it rounds any louder step up to an accent.
    pub fn of_velocity(velocity: u8) -> Self {
        match velocity {
            0..=60 => Self::Soft,
            61..=100 => Self::Normal,
            _ => Self::Strong,
        }
    }

    /// A falling hit's fill at this level, from its track's `fill`: lighter when strong, darker
    /// when soft. Strong brightens the color itself, by up to half, and only then lifts it a
    /// little toward white: lifting it far toward white washed a dimmed track's color out to gray.
    pub fn fill(self, fill: Rgb) -> Rgb {
        match self {
            Self::Soft => shade(fill, 0.6),
            Self::Normal => fill,
            Self::Strong => {
                let top = fill.0.max(fill.1).max(fill.2).max(1);
                tint(shade(fill, (255.0 / f32::from(top)).min(1.5)), 0.15)
            }
        }
    }
}

/// White, for the mark of a strong hit.
const WHITE: Rgb = (255, 255, 255);

/// The edge a note being played is marked with on a dark ground, on every lane that is not one of
/// falling notes (a staff, a chord's card, a string's bar): the white a falling note is edged in.
pub(crate) const LIT: Rgb = WHITE;

/// Whether what lasts from `start_us` to `end_us` is marked as being played at `now_us`, as a
/// falling note is: its parts heard (not `silent`), the moment inside it, and not darkened by
/// [`Darken`], which keeps a started note from drawing the eye.
pub(crate) fn is_lit(
    (start_us, end_us): (u64, u64),
    now_us: u64,
    silent: bool,
    darken: Darken,
) -> bool {
    !silent && !darken.darkens(start_us, now_us) && start_us <= now_us && now_us < end_us
}

/// How long what is struck takes to go back to its own color, in microseconds of the song.
const STRUCK_US: u64 = 1_000_000;

/// How far toward white what is struck is taken at the moment it is: far enough to catch the eye,
/// not so far that its color, which is its pitch, is lost.
const STRUCK_LIGHT: f32 = 0.4;

/// How far toward white what started at `start_us` is taken at `now_us`, as it is struck:
/// [`STRUCK_LIGHT`] at its start, gone [`STRUCK_US`] later, fast at first. It goes by the song's
/// time alone, so it is the same after a pause or a jump. None in a `silent` part, nor where
/// [`Darken`] darkens notes: there what has started is not to draw the eye, and wait mode stands
/// still on the start of the notes it waits for, which keep their colors.
pub(crate) fn struck_light(start_us: u64, now_us: u64, silent: bool, darken: Darken) -> f32 {
    if silent || darken != Darken::Never {
        return 0.0;
    }
    match now_us.checked_sub(start_us) {
        Some(since) if since < STRUCK_US => {
            let left = 1.0 - since as f32 / STRUCK_US as f32;
            STRUCK_LIGHT * left * left
        }
        _ => 0.0,
    }
}

/// `color` with the light of being struck ([`struck_light`]) on it.
pub(crate) fn with_light(color: Rgb, light: f32) -> Rgb {
    if light > 0.0 {
        tint(color, light)
    } else {
        color
    }
}

/// The four sides of a line a pixel thick just outside `r`, to mark a bar being played with
/// [`LIT`] and leave its own color whole inside: sides full height, ends across them.
pub(crate) fn lit_edges(r: FRect) -> [FRect; 4] {
    [
        FRect::new(r.x - 1.0, r.y - 1.0, 1.0, r.h + 2.0),
        FRect::new(r.x + r.w, r.y - 1.0, 1.0, r.h + 2.0),
        FRect::new(r.x, r.y - 1.0, r.w, 1.0),
        FRect::new(r.x, r.y + r.h, r.w, 1.0),
    ]
}
/// How thick the edge of a note or hit being played is, in pixels.
const LIT_EDGE: f32 = 2.0;
/// How tall the mark of a strong hit is beside its width.
const LEVEL_MARK_RATIO: f32 = 0.55;
/// The tallest the mark gets, in pixels, however wide the track: a triangle as tall as a wide track
/// is across would take the whole hit.
const LEVEL_MARK_H: f32 = 10.0;
/// The most of a hit's height the mark takes, so a short hit keeps its color under it.
const LEVEL_MARK_OF_HIT: f32 = 0.4;
/// The shortest hit, in pixels, that the mark is drawn in.
const LEVEL_MARK_MIN_H: f32 = 10.0;

/// The box of the downward triangle marking a strong hit in a falling drum hit `rect`: its base
/// against the inside of the top edge, `inset` pixels in, and its point below the middle. None
/// when normal or soft, whose darker shade says enough, and none when the hit is too short for
/// it, where the mark would hide the color.
fn level_mark(rect: FRect, level: HitLevel, inset: f32) -> Option<FRect> {
    if level != HitLevel::Strong || rect.h < LEVEL_MARK_MIN_H + inset - 1.0 {
        return None;
    }
    let w = (rect.w - 2.0 * inset).max(1.0);
    let h = (w * LEVEL_MARK_RATIO)
        .min(LEVEL_MARK_H)
        .min(rect.h * LEVEL_MARK_OF_HIT)
        .min(rect.h - inset - 1.0)
        .max(1.0);
    Some(FRect::new(
        rect.x + (rect.w - w) / 2.0,
        rect.y + inset,
        w,
        h,
    ))
}

/// Fills the triangle that fits `box_`, its flat side along the top and its point at the bottom
/// middle, as rows a pixel tall: the strip's tracks are narrow, so the mark is a few pixels and
/// rows read as cleanly as a polygon would.
fn fill_down_triangle(pen: &mut Shapes, box_: FRect, color: Rgb) {
    let rows = box_.h.max(1.0) as u32;
    for row in 0..rows {
        let left = box_.w / 2.0 * (row as f32 / rows as f32);
        let w = (box_.w - 2.0 * left).max(1.0);
        pen.rect(
            FRect::new(box_.x + left, box_.y + row as f32, w, 1.0),
            color,
        );
    }
}

pub(crate) fn rgb((r, g, b): Rgb) -> Color {
    Color::RGB(r, g, b)
}

/// Height and width of a debug-font glyph, in pixels at scale 1.
const GLYPH: f32 = 8.0;
/// Room left beside a label inside its box, in pixels: little, so a sharp fits a black key.
const LABEL_MARGIN_X: f32 = 2.0;
/// Room left above and below a label inside its box, in pixels.
const LABEL_MARGIN_Y: f32 = 4.0;

/// The white key's width at which a sharp's name fits across a falling black-key note at text
/// scale 1, so every note's name reads on one line: the room the drum tracks leave the keys while
/// note names are shown.
pub const WHITE_FOR_NAMES: f32 =
    (2.0 * GLYPH + LABEL_MARGIN_X + 3.0) / crate::keyboard::Keyboard::BLACK_WIDTH;

/// The white key's width at which its falling note's letter is drawn at its largest
/// ([`label_fit`]): the letter, the room beside it, and the pixel each side of the note's box.
pub const WHITE_FOR_LETTER: f32 = 2.0 * GLYPH + LABEL_MARGIN_X + 2.0;

/// The largest text scale a falling note's letter takes, on keys wide enough for it: twice its
/// least room's, as a chord card's letters.
pub(crate) const NOTE_LETTERS_LARGEST: f32 = 4.0;

/// The text scale a falling note's letter is drawn at, at most, on a lane whose white keys are
/// `white` pixels wide: the largest whole scale, from 2 up to [`NOTE_LETTERS_LARGEST`], whose
/// letter fits across a white key's note ([`label_fit_up_to`]). So a lane's letters grow with its
/// keys rather than stopping at a size that suits the narrowest, and are one size on every white
/// key's note with the room; a short note, or a black key's, takes a smaller one.
pub(crate) fn note_letter_largest(white: f32) -> f32 {
    ((white - LABEL_MARGIN_X - 2.0) / GLYPH)
        .floor()
        .clamp(2.0, NOTE_LETTERS_LARGEST)
}

/// How far up from its box's bottom a falling note's letter reaches, at most, on a lane whose
/// white keys are `white` pixels wide: a sharp's letter at [`note_letter_largest`] with its sign
/// over it, and the room under and over it. A chord's name stops this far above the play line, so
/// the letters of the notes to play stay in sight.
pub(crate) fn note_letter_reach(white: f32) -> f32 {
    label_size(2.0, note_letter_largest(white), Layout::SharpAbove).1 + LABEL_MARGIN_Y
}

/// The room between a sharp's letter and the small sign set over it, in pixels.
const SHARP_GAP_Y: f32 = 1.0;

/// How a label's characters are set out in its box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Layout {
    /// On one line, all at the label's scale.
    Across,
    /// A sharp's letter at the label's scale and its sign at half that, raised beside it, as a
    /// superscript: narrower than the name on one line, so a black key's note keeps the letter at
    /// the size a white key's has.
    SharpBeside,
    /// A sharp's letter at the label's scale and its sign at half that, centered just over it: for
    /// a black key's note too narrow for the sign beside the letter.
    SharpAbove,
    /// One above the other, all at the label's scale.
    Stacked,
}

/// How a label is laid out in its box: its text scale, and how its characters are set out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct LabelFit {
    pub(crate) scale: f32,
    pub(crate) layout: Layout,
}

/// A label's size at `scale` in `layout`, `chars` characters long, in pixels.
fn label_size(chars: f32, scale: f32, layout: Layout) -> (f32, f32) {
    let g = GLYPH * scale;
    let sign = GLYPH * sign_scale(scale);
    match layout {
        Layout::Across => (chars * g, g),
        Layout::SharpBeside => (g + sign, g),
        Layout::SharpAbove => (g, g + sign + SHARP_GAP_Y),
        Layout::Stacked => (g, chars * g),
    }
}

/// The text scale of a sharp's small sign beside or over its letter at `scale`: half the letter's,
/// rounded up to a whole step, as the debug font loses strokes between them: 1 by a letter at 2,
/// 2 by one at 3 or 4, so the sign by a large letter is large enough to read.
fn sign_scale(scale: f32) -> f32 {
    (scale / 2.0).ceil().max(1.0)
}

/// Whether `text` is a sharp's name, as C#: a letter and the sign.
fn is_sharp_name(text: &str) -> bool {
    let mut chars = text.chars();
    matches!(
        (chars.next(), chars.next(), chars.next()),
        (Some(_), Some('#'), None)
    )
}

/// The layout `text` fits a box `w` by `h` in, first of: one line at text scale 2; for a sharp's
/// name, its letter at scale 2 with a small sign beside it, then over it; one line at scale 1; its
/// characters stacked, at 2 then 1. So a sharp's letter is as large as a natural's as long as
/// there is room for it, and the whole name is always shown; `None` only when the box is too small
/// for any of them, as a very short note. The small sign is only drawn at scale 1, its least: the
/// debug font loses strokes below it.
pub(crate) fn label_fit(text: &str, w: f32, h: f32) -> Option<LabelFit> {
    label_fit_up_to(text, w, h, 2.0)
}

/// As [`label_fit`], but trying first the whole text scales above 2 up to `largest`, largest first,
/// on one line or, for a sharp's name, with its sign beside then over the letter: for a falling
/// note on wide keys ([`note_letter_largest`]), or a chord card's keys.
pub(crate) fn label_fit_up_to(text: &str, w: f32, h: f32, largest: f32) -> Option<LabelFit> {
    let chars = text.chars().count() as f32;
    let sharp = is_sharp_name(text);
    let fits = |&(scale, layout): &(f32, Layout)| {
        let (lw, lh) = label_size(chars, scale, layout);
        lw + LABEL_MARGIN_X <= w && lh + LABEL_MARGIN_Y <= h
    };
    let larger = (3..=largest.max(2.0) as u8)
        .rev()
        .map(f32::from)
        .flat_map(|scale| {
            [
                (scale, Layout::Across),
                (scale, Layout::SharpBeside),
                (scale, Layout::SharpAbove),
            ]
        });
    larger
        .chain([
            (2.0, Layout::Across),
            (2.0, Layout::SharpBeside),
            (2.0, Layout::SharpAbove),
            (1.0, Layout::Across),
            (2.0, Layout::Stacked),
            (1.0, Layout::Stacked),
        ])
        .filter(|(_, layout)| sharp || !matches!(layout, Layout::SharpBeside | Layout::SharpAbove))
        .find(fits)
        .map(|(scale, layout)| LabelFit { scale, layout })
}

/// Where [`queue_label`] puts `text` in the note box `rect`, if it draws it at all: the letters
/// alone, at the box's lower end.
pub(crate) fn label_box(text: &str, rect: FRect) -> Option<FRect> {
    label_box_up_to(text, rect, 2.0)
}

/// As [`label_box`], for a label as large as `largest` ([`label_fit_up_to`]).
fn label_box_up_to(text: &str, rect: FRect, largest: f32) -> Option<FRect> {
    let LabelFit { scale, layout } = label_fit_up_to(text, rect.w, rect.h, largest)?;
    let (w, h) = label_size(text.chars().count() as f32, scale, layout);
    let bottom = rect.y + rect.h - LABEL_MARGIN_Y / 2.0;
    Some(FRect::new(rect.x + (rect.w - w) / 2.0, bottom - h, w, h))
}

/// Adds `text` to `texts`, centered across `rect`, its last line just above `rect`'s bottom, in
/// `color`, laid out as [`label_fit`] says; nothing if it does not fit at all.
pub(crate) fn queue_label(texts: &mut DebugTexts, text: &str, rect: FRect, color: Color) {
    queue_label_up_to(texts, text, rect, color, 2.0);
}

/// As [`queue_label`], for a label as large as `largest` ([`label_fit_up_to`]).
pub(crate) fn queue_label_up_to(
    texts: &mut DebugTexts,
    text: &str,
    rect: FRect,
    color: Color,
    largest: f32,
) {
    let Some(LabelFit { scale: s, layout }) = label_fit_up_to(text, rect.w, rect.h, largest) else {
        return;
    };
    let Some(place) = label_box_up_to(text, rect, largest) else {
        return;
    };
    let g = GLYPH * s;
    let mut buf = [0; 4];
    let mut chars = text.chars();
    match layout {
        Layout::Across => texts.push(text, place.x, place.y, s, color),
        Layout::Stacked => {
            for (i, c) in chars.enumerate() {
                texts.push(
                    c.encode_utf8(&mut buf),
                    place.x,
                    place.y + i as f32 * g,
                    s,
                    color,
                );
            }
        }
        Layout::SharpBeside | Layout::SharpAbove => {
            let letter = chars.next().unwrap_or(' ').encode_utf8(&mut buf);
            let (at, sign) = sharp_places(layout, place, s);
            texts.push(letter, at.0, at.1, s, color);
            texts.push("#", sign.0, sign.1, sign_scale(s), color);
        }
    }
}

/// The top left corners of a sharp's letter and of its small sign, at `scale` and half that, in
/// `layout`, the label filling `place`: the sign level with the letter's top beside it, or
/// centered over it.
fn sharp_places(layout: Layout, place: FRect, scale: f32) -> ((f32, f32), (f32, f32)) {
    let g = GLYPH * scale;
    let sign = GLYPH * sign_scale(scale);
    if layout == Layout::SharpBeside {
        ((place.x, place.y), (place.x + g, place.y))
    } else {
        (
            (place.x, place.y + place.h - g),
            (place.x + (g - sign) / 2.0, place.y),
        )
    }
}

/// The octave of `key`, as scientific pitch notation counts it: middle C (60) is in octave 4.
pub(crate) fn octave(key: u8) -> i8 {
    (key / 12) as i8 - 1
}

/// Adds `key`'s octave to `texts`, in small digits just above where [`queue_label`] puts `name`
/// in `rect`, so the name itself is drawn exactly as on every other key; written in the octave's
/// hue, dark or light against `fill`, the key's color ([`crate::color::octave_ink`]); nothing
/// where there is no room.
pub(crate) fn queue_octave(texts: &mut DebugTexts, key: u8, name: &str, rect: FRect, fill: Rgb) {
    if label_fit(name, rect.w, rect.h).is_none_or(|fit| fit.layout == Layout::Stacked) {
        return;
    }
    let Some(label) = label_box(name, rect) else {
        return;
    };
    let digits = octave(key).to_string();
    let w = digits.chars().count() as f32 * GLYPH;
    let y = label.y - GLYPH - 2.0;
    if w + LABEL_MARGIN_X > rect.w || y < rect.y + LABEL_MARGIN_Y / 2.0 {
        return;
    }
    let color = rgb(crate::color::octave_ink(key, fill));
    texts.push(&digits, rect.x + (rect.w - w) / 2.0, y, 1.0, color);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keyboard::KeyRange;

    #[test]
    fn the_sounds_of_one_drum_are_shades_of_its_color() {
        for track in DrumTrack::ALL {
            let shades: Vec<Rgb> = DrumSound::ALL
                .iter()
                .filter(|s| s.track() == track)
                .map(|s| s.color())
                .collect();
            let mut apart = shades.clone();
            apart.dedup();
            assert_eq!(apart.len(), shades.len(), "{track:?}: {shades:?}");
            if shades.len() == 1 {
                assert_eq!(shades[0], track.color(), "{track:?} keeps its color");
            }
        }
        let strip = DrumStrip {
            x: 0.0,
            track_w: 10.0,
            detailed: false,
        };
        assert_eq!(
            strip.slot_color(3),
            DrumTrack::Toms.color(),
            "one color a drum"
        );
    }

    #[test]
    fn each_pass_paints_its_own_keys_and_the_white_pass_comes_first() {
        assert_eq!(Keys::PASSES, [Keys::White, Keys::Black]);
        assert!(Keys::White.paints(false) && !Keys::White.paints(true));
        assert!(Keys::Black.paints(true) && !Keys::Black.paints(false));
    }

    #[test]
    fn a_struck_note_is_light_at_first_and_its_own_color_a_second_later() {
        let light = |now| struck_light(1_000_000, now, false, Darken::Never);
        assert_eq!(light(999_999), 0.0, "still to come");
        assert_eq!(light(1_000_000), STRUCK_LIGHT);
        assert!(
            light(1_300_000) < STRUCK_LIGHT * 0.5,
            "most of it goes at once"
        );
        assert!(light(1_300_000) > light(1_600_000));
        assert_eq!(light(2_000_000), 0.0);
        assert_eq!(with_light((10, 20, 30), 0.0), (10, 20, 30));
        // Not in a silent part, nor where started notes go dark, wait mode's among them.
        assert_eq!(struck_light(0, 0, true, Darken::Never), 0.0);
        assert_eq!(struck_light(0, 0, false, Darken::Started), 0.0);
        assert_eq!(struck_light(0, 0, false, Darken::Before), 0.0);
    }

    #[test]
    fn a_chord_or_staff_note_is_lit_only_while_heard_and_not_darkened() {
        let span = (1000, 2000);
        let never = Darken::Never;
        assert!(!is_lit(span, 999, false, never), "before it starts");
        assert!(is_lit(span, 1000, false, never), "as it starts");
        assert!(is_lit(span, 1999, false, never));
        assert!(!is_lit(span, 2000, false, never), "once it ends");
        assert!(!is_lit(span, 1500, true, never), "in a silent part");
        assert!(
            !is_lit(span, 1000, false, Darken::Started),
            "darkened as it starts"
        );
        assert!(
            is_lit(span, 1000, false, Darken::Before),
            "awaited, at its start"
        );
        assert!(
            !is_lit(span, 1001, false, Darken::Before),
            "darkened once past"
        );
    }

    #[test]
    fn wait_mode_darkens_only_the_notes_started_before_now() {
        assert_eq!(Darken::of(false, false), Darken::Never);
        assert_eq!(Darken::of(true, false), Darken::Started);
        assert_eq!(
            Darken::of(false, true),
            Darken::Before,
            "with or without the switch"
        );
        assert_eq!(Darken::of(true, true), Darken::Before);
        // The song stands still on the start of the notes it waits for: they stay bright, and
        // those played before them go dark.
        assert!(!Darken::Before.darkens(5000, 5000), "the notes awaited");
        assert!(Darken::Before.darkens(4999, 5000), "a note already played");
        assert!(!Darken::Before.darkens(5001, 5000), "a note still to come");
        assert!(Darken::Started.darkens(5000, 5000));
        assert!(!Darken::Never.darkens(0, 5000));
    }

    #[test]
    fn the_lit_edges_frame_a_bar_from_outside() {
        let bar = FRect::new(10.0, 20.0, 4.0, 30.0);
        let edges = lit_edges(bar);
        let (x0, y0) = (bar.x - 1.0, bar.y - 1.0);
        let (x1, y1) = (bar.x + bar.w + 1.0, bar.y + bar.h + 1.0);
        for e in edges {
            assert!(e.x >= x0 && e.y >= y0 && e.x + e.w <= x1 && e.y + e.h <= y1);
            let inside = e.x >= bar.x
                && e.x + e.w <= bar.x + bar.w
                && e.y >= bar.y
                && e.y + e.h <= bar.y + bar.h;
            assert!(!inside, "{e:?} covers the bar");
        }
    }

    #[test]
    fn a_sounding_note_dims_between_its_color_and_the_stage_with_no_edge() {
        use crate::color::luminance;
        for key in 0..128u8 {
            for color in [crate::color::pitch_class(key), crate::color::octave(key)] {
                let (fill, edge) = dim_sounding(color);
                assert_eq!(edge, fill, "no edge of another color");
                assert!(luminance(fill) <= luminance(color), "{color:?} darkens");
                assert!(
                    luminance(fill) >= luminance(theme::STAGE),
                    "{color:?} stays off the stage"
                );
            }
        }
    }

    fn simple_note(start_ms: u64, end_ms: u64, key: u8) -> Note {
        Note {
            start_us: start_ms * 1000,
            end_us: end_ms * 1000,
            key,
            velocity: 100,
            channel: 0,
            track: 0,
            drums: false,
            bend: pm_song::Bend::NONE,
        }
    }

    #[test]
    fn a_strummed_chord_is_one_note_a_key_in_one_octave() {
        // G major strummed four times, 200 ms on and 50 ms off, G doubled an octave up.
        let mut notes = Vec::new();
        for strum in 0..4u64 {
            let at = strum * 250;
            for key in [55, 59, 62, 67] {
                notes.push(simple_note(at, at + 200, key));
            }
        }
        let fates = simplified(&notes, &vec![0; notes.len()]);
        // The first strike of G, B and D lasts through the last one; the high G is folded.
        assert_eq!(fates[0], Fate::Kept(950_000));
        assert_eq!(fates[1], Fate::Kept(950_000));
        assert_eq!(fates[2], Fate::Kept(950_000));
        assert_eq!(fates[3], Fate::Folded);
        for strum in 1..4 {
            let at = strum * 4;
            assert_eq!(fates[at], Fate::Restrike(0));
            assert_eq!(fates[at + 1], Fate::Restrike(1));
            assert_eq!(fates[at + 2], Fate::Restrike(2));
            assert_eq!(fates[at + 3], Fate::Folded);
        }
    }

    #[test]
    fn a_picked_note_again_is_one_note_and_parts_stay_apart() {
        // A note picked again and again alone merges as a chord's does; struck in another chord
        // (E with G), it starts anew.
        let notes = [
            simple_note(0, 200, 64),
            simple_note(210, 400, 64),
            simple_note(410, 600, 64),
            simple_note(410, 600, 67),
        ];
        let fates = simplified(&notes, &[0, 0, 0, 0]);
        assert_eq!(fates[0], Fate::Kept(400_000));
        assert_eq!(fates[1], Fate::Restrike(0));
        assert_eq!(fates[2], Fate::Kept(600_000));
        assert_eq!(fates[3], Fate::Kept(600_000));
        // The same key an octave apart in two parts is two parts' notes: both stay.
        let notes = [simple_note(0, 200, 48), simple_note(0, 200, 60)];
        let fates = simplified(&notes, &[0, 1]);
        assert_eq!(fates, vec![Fate::Kept(200_000), Fate::Kept(200_000)]);
        // A strike again after a long rest is a new note.
        let notes = [
            simple_note(0, 200, 55),
            simple_note(0, 200, 59),
            simple_note(1000, 1200, 55),
            simple_note(1000, 1200, 59),
        ];
        let fates = simplified(&notes, &[0; 4]);
        assert_eq!(fates[2], Fate::Kept(1_200_000));
    }

    #[test]
    fn the_strikes_of_a_simplified_lane_are_the_notes_it_keeps() {
        // G struck twice with B, the G an octave up folded, and a drum hit kept as it is.
        let mut drum = simple_note(0, 100, 36);
        drum.drums = true;
        let notes = [
            simple_note(0, 200, 55),
            simple_note(0, 200, 59),
            simple_note(0, 200, 67),
            drum,
            simple_note(250, 450, 55),
            simple_note(250, 450, 59),
        ];
        assert_eq!(
            simplified_strikes(&notes, &[0; 6]),
            [true, true, false, true, false, false]
        );
    }

    #[test]
    fn a_spotlight_lights_a_part_or_a_lanes_parts() {
        let one = Spotlit::part(3);
        assert!(one.lights(3) && !one.lights(2) && !one.lights(67));
        let lane = Spotlit::parts([0, 64, 130, 255]);
        assert!([0, 64, 130, 255].iter().all(|&p| lane.lights(p)));
        assert!(!lane.lights(1) && !lane.lights(256));
        // A lane with no part lights none: every part fades.
        assert!(!Spotlit::parts([]).lights(0));
    }

    #[test]
    fn a_spotlight_fades_in_quickly_holds_still_and_comes_back_slower() {
        use std::time::Duration;
        let at = |ms: u64| spotlight_strength(Duration::from_millis(ms));
        let whole = SPOTLIGHT_FOR.as_millis() as u64;
        let (into, back) = (
            SPOTLIGHT_IN.as_millis() as u64,
            SPOTLIGHT_OUT.as_millis() as u64,
        );
        assert!(into < back, "it fades in faster than it comes back");
        // Nothing at the click itself, half way down half way through the fade in, full at its
        // end and held there, with no pulse along the way.
        assert!(at(0).unwrap() < 0.01);
        assert!((at(into / 2).unwrap() - 0.5).abs() < 0.01);
        for ms in [into, 400, 800, 1200, whole - back - 1] {
            assert!(at(ms).unwrap() > 0.99, "{ms} ms");
        }
        // Coming back over the last stretch, and over at the end.
        assert!((at(whole - back / 2).unwrap() - 0.5).abs() < 0.01);
        assert!(at(whole - 1).unwrap() < 0.01);
        assert_eq!(at(whole), None);
    }

    fn at(start_ms: u64, key: u8) -> Note {
        Note {
            start_us: start_ms * 1000,
            end_us: start_ms * 1000 + 250_000,
            key,
            velocity: 100,
            channel: 0,
            track: 0,
            drums: false,
            bend: pm_song::Bend::NONE,
        }
    }

    #[test]
    fn middle_c_is_in_octave_four() {
        assert_eq!(octave(60), 4);
        assert_eq!(octave(72), 5);
        assert_eq!(octave(0), -1);
        assert_eq!(octave(127), 9);
    }

    #[test]
    fn only_the_first_of_a_run_of_one_key_is_named() {
        // E with A, E with A, E with G#, E with G#, then A again: chords a few ms apart.
        let notes = [
            at(0, 64),
            at(0, 69),
            at(500, 64),
            at(510, 69),
            at(1000, 68),
            at(1000, 64),
            at(1500, 64),
            at(1500, 68),
            at(2000, 69),
        ];
        let starts = run_starts(&notes, &[0; 9]);
        assert_eq!(
            starts,
            [true, true, false, false, true, false, false, false, true]
        );
        let named = first_of_runs(&notes, &starts, |_| true);
        assert_eq!(named, starts);
        // Once the first E has gone from the list, the E after it is still not named: the name
        // does not move down the run.
        let later = first_of_runs(&notes[2..], &starts[2..], |_| true);
        assert_eq!(later, [false, false, true, false, false, false, true]);
        // A run whose first E is too short for its name names the next E instead.
        let roomy = |note: &Note| note.start_us != 0;
        let named = first_of_runs(&notes, &starts, roomy);
        assert_eq!(
            named,
            [true, true, true, true, true, false, false, false, true]
        );
    }

    #[test]
    fn a_key_after_a_long_rest_starts_a_new_run() {
        // E, then E again after a rest of over a second; then E at once after it.
        let mut notes = [at(0, 64), at(1_500, 64), at(1_800, 64)];
        notes[0].end_us = 400_000;
        notes[1].end_us = 1_700_000;
        assert_eq!(run_starts(&notes, &[0; 3]), [true, true, false]);
    }

    #[test]
    fn runs_are_kept_apart_by_part() {
        // E in part 0, then E in part 1, which is its part's first; then part 0's next chord,
        // which goes on with its run.
        let notes = [at(0, 64), at(500, 64), at(1000, 64)];
        assert_eq!(run_starts(&notes, &[0, 1, 0]), [true, true, false]);
        // Part 0 plays a G between: its E after that starts a new run.
        let notes = [at(0, 64), at(500, 67), at(1000, 64)];
        assert_eq!(run_starts(&notes, &[0, 0, 0]), [true, true, true]);
    }

    #[test]
    fn a_note_lights_up_in_its_own_color_once_it_sounds() {
        let color = (200, 60, 40);
        let (falling, falling_edge) = note_box(color, Look::Bright, false);
        assert_eq!(falling, color);
        assert_ne!(falling_edge, color);
        let (lit, lit_edge) = note_box(color, Look::Bright, true);
        assert_eq!(lit, color, "the fill does not change");
        assert_eq!(lit_edge, WHITE, "the edge lights white");
        let (dim_falling, _) = note_box(color, Look::Dim, false);
        let (dim_lit, dim_edge) = note_box(color, Look::Dim, true);
        assert_eq!(dim_lit, dim_falling, "a guide keeps its fill too");
        assert_eq!(dim_edge, WHITE, "and lights the same edge");
        // On a fill too light for white, a dark shade of the note's color.
        let pale = (250, 245, 160);
        let (_, pale_edge) = note_box(pale, Look::Bright, true);
        assert!(
            pale_edge.0 < 100 && pale_edge.1 < 100,
            "{pale_edge:?} is dark"
        );
    }

    #[test]
    fn a_silent_parts_hits_keep_their_color_and_light_nothing_and_a_muted_drums_fall_dark() {
        let switch = |heard, dark| HitSwitch { heard, dark };
        assert_eq!(HitSwitch::of(false, false), switch(true, false));
        assert_eq!(
            HitSwitch::of(true, false),
            switch(false, false),
            "the player's own part (I play) is there to be read"
        );
        assert_eq!(HitSwitch::of(false, true), switch(false, true));
        assert_eq!(HitSwitch::of(true, true), switch(false, true));
    }

    #[test]
    fn drum_keys_fall_in_the_track_of_their_drum() {
        assert_eq!(DrumTrack::of_key(36), DrumTrack::Kick);
        assert_eq!(DrumTrack::of_key(38), DrumTrack::Snare);
        assert_eq!(DrumTrack::of_key(42), DrumTrack::HiHat);
        assert_eq!(DrumTrack::of_key(45), DrumTrack::Toms);
        assert_eq!(DrumTrack::of_key(49), DrumTrack::Cymbals);
        assert_eq!(DrumTrack::of_key(56), DrumTrack::Other, "cowbell");
        let strip = DrumStrip {
            x: 10.0,
            track_w: 50.0,
            detailed: false,
        };
        assert_eq!(strip.width(), 300.0);
        assert_eq!(strip.slot_x(strip.slot_of_key(36)), 110.0);
        assert_eq!(strip.slot_track(2), DrumTrack::Kick);
    }

    #[test]
    fn each_finer_drum_sound_belongs_to_the_track_of_its_keys() {
        for key in 0..128 {
            assert_eq!(
                DrumSound::of_key(key).track(),
                DrumTrack::of_key(key),
                "key {key}"
            );
        }
        // Left to right in the order of their tracks, so the drums stay where they were.
        let tracks = DrumSound::ALL.map(DrumSound::track);
        assert!(
            tracks.is_sorted_by_key(|track| *track as usize),
            "{tracks:?}"
        );
        let strip = DrumStrip {
            x: 0.0,
            track_w: 40.0,
            detailed: true,
        };
        assert_eq!(strip.slots(), 13);
        assert_eq!(
            strip.slot_name(
                strip.slot_of_key(46),
                crate::words::messages(sm_locale::Locale::English)
            ),
            "Open hat"
        );
        assert_eq!(strip.slot_track(strip.slot_of_key(41)), DrumTrack::Toms);
    }

    #[test]
    fn a_hit_shows_its_level_in_its_shade_and_a_mark() {
        assert_eq!(HitLevel::of_velocity(40), HitLevel::Soft);
        assert_eq!(HitLevel::of_velocity(60), HitLevel::Soft);
        assert_eq!(HitLevel::of_velocity(61), HitLevel::Normal);
        assert_eq!(HitLevel::of_velocity(100), HitLevel::Normal);
        assert_eq!(HitLevel::of_velocity(101), HitLevel::Strong);
        assert_eq!(HitLevel::of_velocity(127), HitLevel::Strong);
        let color = (200, 60, 40);
        let brightness = |(r, g, b): Rgb| u32::from(r) + u32::from(g) + u32::from(b);
        assert_eq!(HitLevel::Normal.fill(color), color);
        assert!(brightness(HitLevel::Strong.fill(color)) > brightness(color));
        assert!(brightness(HitLevel::Soft.fill(color)) < brightness(color));
        // A strong hit keeps its track's hue, dimmed or not: red stays well above green and blue.
        for track in [color, shade(color, 0.45)] {
            let (r, g, b) = HitLevel::Strong.fill(track);
            assert!(
                r > g.max(b) + 80,
                "{:?} washed out to {:?}",
                track,
                (r, g, b)
            );
        }
        // Too short a hit has no mark: it would hide the color.
        let short = FRect::new(10.0, 100.0, 14.0, LEVEL_MARK_MIN_H - 1.0);
        assert_eq!(level_mark(short, HitLevel::Strong, 1.0), None);
        // The shortest hit with a mark, only when strong: at its top, inside it.
        let rect = FRect::new(10.0, 100.0, 14.0, LEVEL_MARK_MIN_H);
        assert_eq!(level_mark(rect, HitLevel::Normal, 1.0), None);
        assert_eq!(level_mark(rect, HitLevel::Soft, 1.0), None);
        let mark = level_mark(rect, HitLevel::Strong, 1.0).unwrap();
        assert!(mark.y > rect.y && mark.y < rect.y + rect.h / 2.0);
        assert!(mark.y + mark.h < rect.y + rect.h);
        assert!(mark.x >= rect.x && mark.x + mark.w <= rect.x + rect.w);
        // It is centered across the hit, and taller than a line.
        assert!(
            (mark.x - rect.x - (rect.x + rect.w - mark.x - mark.w)).abs() < 0.01,
            "{mark:?} is not centered in {rect:?}"
        );
        assert!(mark.h > 2.0);
        // It never takes more than part of a short hit, so the color still reads under it.
        assert!(mark.y + mark.h <= rect.y + rect.h / 2.0);
        // Its base is the whole top of the hit, inside the edge, whatever the track's width; on a
        // wide track it stops growing taller, so it never takes the whole hit.
        for w in [8.0, 14.0, 60.0] {
            let hit = FRect::new(0.0, 0.0, w, 40.0);
            let mark = level_mark(hit, HitLevel::Strong, 1.0).unwrap();
            assert_eq!(mark.w, w - 2.0, "the base of the mark on a hit {w} wide");
            assert_eq!(mark.x, hit.x + 1.0);
            assert!(mark.h <= LEVEL_MARK_H);
            // Tall enough to read as a triangle rather than a notch in the edge.
            assert!(
                mark.h >= 3.0,
                "the mark on a hit {w} wide is {} tall",
                mark.h
            );
        }
    }

    #[test]
    fn a_soft_note_is_lifted_toward_white_only_where_the_colors_are_the_pitches() {
        assert!(lifts_soft(Scheme::PitchClass));
        // With a color per part, a lifted note could land on another part's color.
        assert!(!lifts_soft(Scheme::Part));
        // By octave, a lifted note would read as a higher note of its octave.
        assert!(!lifts_soft(Scheme::Octave));
        let brightness = |(r, g, b): Rgb| u32::from(r) + u32::from(g) + u32::from(b);
        for key in [60, 61, 66, 71] {
            let color = Coloring {
                scheme: Scheme::PitchClass,
                part_color: None,
                soft: false,
            }
            .of(key);
            let lifted = tint(color, SOFT_NOTE_LIFT);
            // Lighter than the note struck normally, never darker: a darker note on a dark stage
            // is harder to see, not easier.
            assert!(
                brightness(lifted) > brightness(color),
                "{key} stayed as dark"
            );
            // Still its own color: the channel that leads keeps its lead over the others, so the
            // pitch is read from the note as before.
            let lead = |(r, g, b): Rgb| [r, g, b].iter().position(|c| *c == r.max(g).max(b));
            assert_eq!(lead(lifted), lead(color), "{key} changed hue");
        }
    }

    #[test]
    fn a_hit_being_played_lights_its_edge_white_clear_of_the_strong_hits_mark() {
        let luma =
            |(r, g, b): Rgb| 0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b);
        for track in DrumTrack::ALL {
            let color = track.color();
            let edge = lit_edge(color, color);
            if luma(color) > 190.0 {
                // Too light for white to show: a dark shade of the track's own color, well darker
                // than the unlit edge, so the hit still reads as being played.
                assert!(
                    luma(edge) < luma(shade(color, 0.55)),
                    "{track:?} lights in {edge:?}, no darker than its unlit edge"
                );
            } else {
                assert_eq!(edge, WHITE, "{track:?} does not light white");
            }
        }
        // Every track dark enough for it lights white, as a note's edge does.
        assert!(
            DrumTrack::ALL
                .iter()
                .any(|track| lit_edge(track.color(), track.color()) == WHITE)
        );
        // While lit, the strong hit's mark sits against the thicker edge, not under it.
        let rect = FRect::new(10.0, 100.0, 14.0, 40.0);
        let lit = level_mark(rect, HitLevel::Strong, LIT_EDGE).unwrap();
        assert_eq!(lit.y, rect.y + LIT_EDGE, "the mark leaves the edge a gap");
        assert!(lit.y > level_mark(rect, HitLevel::Strong, 1.0).unwrap().y);
        assert!(lit.x >= rect.x + LIT_EDGE && lit.x + lit.w <= rect.x + rect.w - LIT_EDGE);
    }

    #[test]
    fn a_label_takes_the_largest_scale_that_fits() {
        let fit = |scale, layout| Some(LabelFit { scale, layout });
        let across = |scale| fit(scale, Layout::Across);
        let stacked = |scale| fit(scale, Layout::Stacked);
        assert_eq!(label_fit("C", 60.0, 40.0), across(2.0));
        assert_eq!(label_fit("C#", 34.0, 40.0), across(2.0), "a wide black key");
        assert_eq!(label_fit("C", 60.0, 14.0), across(1.0), "too short for 2");
        assert_eq!(
            label_fit("C#", 12.0, 30.0),
            stacked(1.0),
            "a sharp on the narrowest black key"
        );
        assert_eq!(
            label_fit("C#", 18.0, 20.0),
            across(1.0),
            "too short for the sign over"
        );
        assert_eq!(label_fit("C#", 12.0, 12.0), None, "no room either way");
        assert_eq!(label_fit("C", 60.0, 8.0), None, "a short note");
        // At the white key's width the drum tracks leave for names, a sharp fits on one line.
        let black_note = WHITE_FOR_NAMES * 0.6 - 2.0;
        assert!(label_fit("C#", black_note, 40.0).is_some_and(|f| f.layout != Layout::Stacked));
    }

    #[test]
    fn a_falling_notes_letter_grows_with_its_keys() {
        // Keys too narrow for more keep a note's letter at 2, the size it always had.
        assert_eq!(note_letter_largest(10.0), 2.0);
        assert_eq!(note_letter_largest(WHITE_FOR_LETTER), 2.0);
        assert_eq!(note_letter_largest(27.9), 2.0);
        assert_eq!(note_letter_largest(28.0), 3.0);
        assert_eq!(note_letter_largest(36.0), 4.0);
        assert_eq!(note_letter_largest(200.0), NOTE_LETTERS_LARGEST);
        // At the largest a lane allows, its white keys' notes take it, their box a key's less the
        // pixel each side.
        for white in [WHITE_FOR_LETTER, 28.0, 36.0, 64.0] {
            let largest = note_letter_largest(white);
            let fit = label_fit_up_to("C", white - 2.0, 80.0, largest).unwrap();
            assert_eq!(fit.scale, largest, "a white key {white} wide");
        }
        // A short note keeps a smaller letter rather than none.
        let short = label_fit_up_to("C", 34.0, 24.0, note_letter_largest(36.0)).unwrap();
        assert_eq!(short.scale, 2.0);
    }

    #[test]
    fn a_label_can_be_larger_where_it_is_let() {
        let fit =
            |text, w, h, largest| label_fit_up_to(text, w, h, largest).map(|f| (f.scale, f.layout));
        // Never larger than 2 unless asked, however much room.
        assert_eq!(label_fit("C", 200.0, 200.0).map(|f| f.scale), Some(2.0));
        assert_eq!(fit("C", 200.0, 200.0, 4.0), Some((4.0, Layout::Across)));
        assert_eq!(fit("C", 30.0, 30.0, 4.0), Some((3.0, Layout::Across)));
        assert_eq!(fit("C", 20.0, 20.0, 4.0), Some((2.0, Layout::Across)));
        // A sharp's letter grows too, its sign half of it rounded up: 1 by a 2, 2 by a 3 or a 4.
        assert_eq!(fit("C#", 34.0, 60.0, 4.0), Some((4.0, Layout::SharpAbove)));
        assert_eq!(fit("C#", 42.0, 30.0, 4.0), Some((3.0, Layout::SharpBeside)));
        assert_eq!(fit("C#", 28.0, 50.0, 4.0), Some((3.0, Layout::SharpAbove)));
        assert_eq!(fit("C#", 34.0, 30.0, 4.0), Some((2.0, Layout::Across)));
        assert_eq!(sign_scale(2.0), 1.0);
        assert_eq!(sign_scale(3.0), 2.0);
        assert_eq!(sign_scale(4.0), 2.0);
        // Every larger label fits inside its box.
        for (w, h) in [(34.0, 40.0), (34.0, 30.0), (60.0, 60.0)] {
            let rect = FRect::new(10.0, 10.0, w, h);
            let place = label_box_up_to("F#", rect, 4.0).expect("fits");
            assert!(place.x >= rect.x && place.x + place.w <= rect.x + rect.w);
            assert!(place.y >= rect.y && place.y + place.h <= rect.y + rect.h);
        }
    }

    #[test]
    fn a_sharps_letter_keeps_a_naturals_size_while_there_is_room() {
        let fit = |w, h| label_fit("C#", w, h).map(|f| (f.scale, f.layout));
        // Too narrow for C# on one line at 2, but the letter still takes 2, the sign beside it.
        assert_eq!(fit(30.0, 40.0), Some((2.0, Layout::SharpBeside)));
        assert_eq!(fit(26.0, 20.0), Some((2.0, Layout::SharpBeside)));
        // Narrower, the sign goes over the letter, which keeps its size.
        assert_eq!(fit(25.0, 40.0), Some((2.0, Layout::SharpAbove)));
        assert_eq!(fit(18.0, 29.0), Some((2.0, Layout::SharpAbove)));
        // A natural's name never takes a sharp's layouts.
        assert_eq!(
            label_fit("CD", 30.0, 40.0).map(|f| f.layout),
            Some(Layout::Across)
        );
        // Every sharp's name fits inside its box, whatever the layout.
        for (w, h) in [(30.0, 40.0), (20.0, 40.0), (40.0, 40.0), (12.0, 40.0)] {
            let rect = FRect::new(10.0, 10.0, w, h);
            let place = label_box("F#", rect).expect("fits");
            assert!(
                place.x >= rect.x && place.x + place.w <= rect.x + rect.w,
                "{w}x{h}"
            );
            assert!(
                place.y >= rect.y && place.y + place.h <= rect.y + rect.h,
                "{w}x{h}"
            );
        }
    }

    #[test]
    fn a_sharps_small_sign_sits_beside_or_over_its_letter() {
        let (s, g) = (2.0, GLYPH * 2.0);
        let sign = GLYPH * s / 2.0;
        // Beside: the sign's top is the letter's top, its left the letter's right.
        let place = label_box("C#", FRect::new(0.0, 0.0, 30.0, 40.0)).unwrap();
        let (letter, at) = sharp_places(Layout::SharpBeside, place, s);
        assert_eq!(at, (letter.0 + g, letter.1));
        assert_eq!(at.0 + sign, place.x + place.w, "the sign ends the label");
        assert_eq!(
            letter.1 + g,
            place.y + place.h,
            "the letter sits on the label's foot"
        );
        // Over: the sign is centered over the letter, a gap between.
        let place = label_box("C#", FRect::new(0.0, 0.0, 20.0, 40.0)).unwrap();
        let (letter, at) = sharp_places(Layout::SharpAbove, place, s);
        assert_eq!(at.0 + sign / 2.0, letter.0 + g / 2.0);
        assert_eq!(at.1 + sign + SHARP_GAP_Y, letter.1);
        assert_eq!(letter.1 + g, place.y + place.h);
    }

    /// A frame a second tall over `keyboard`, at `now_us`: a pixel a millisecond, the keys at
    /// 1000 and no hit line, so a moment is at the keys as it sounds.
    fn bend_frame(keyboard: &Keyboard, now_us: u64) -> Frame<'_> {
        Frame {
            keyboard,
            top: 0.0,
            hit_y: 1000.0,
            line_y: 1000.0,
            now_us,
            lookahead_us: 1_000_000,
            drums: None,
            muted_tracks: [false; DrumTrack::ALL.len()],
            names: false,
            repeated_names: false,
            chord_labels: &[],
            corner_clear: 0.0,
        }
    }

    /// A B4 sounding 414 ms, bent a semitone up 80 ms in and back at 400 ms, as a saxophone's B
    /// bent to C.
    fn bent_b() -> Note {
        let point = |at_ms: u32, cents: i16| pm_song::BendPoint {
            at_us: at_ms * 1000,
            cents,
        };
        Note {
            bend: pm_song::Bend::new(&[
                point(80, 0),
                point(80, 100),
                point(400, 100),
                point(400, 0),
            ]),
            ..simple_note(0, 414, 71)
        }
    }

    fn middle(keyboard: &Keyboard, key: u8) -> f32 {
        let span = keyboard.span(key).expect("on the keyboard");
        span.x + span.w / 2.0
    }

    #[test]
    fn a_bent_note_has_a_box_on_the_key_it_bends_to_from_when_it_gets_there() {
        let keyboard = Keyboard::new(KeyRange::fitting(60, 84), 1000.0);
        let places = bent_places(&bend_frame(&keyboard, 0), &bent_b());
        assert_eq!(places.len(), 1);
        let c = places[0];
        assert_eq!(c.key, 72);
        assert_eq!((c.from_us, c.to_us), (80_000, 400_000));
        let span = keyboard.span(72).expect("C5");
        assert_eq!(c.rect, FRect::new(span.x + 1.0, 600.0, span.w - 2.0, 320.0));
        // The arrow comes from the middle of the B box, rising as much as it goes across, and
        // ends at the middle of the C box's lower edge.
        let (tail, tip) = c.arrow.expect("an arrow");
        let (b, c) = (middle(&keyboard, 71), middle(&keyboard, 72));
        assert_eq!((tail.x, tail.y), (b, 920.0 + (c - b) * 0.6));
        assert_eq!((tip.x, tip.y), (c, 920.0));
    }

    #[test]
    fn a_joined_bend_is_the_struck_color_below_the_cut_and_the_bent_one_above() {
        let struck = FRect::new(10.0, 100.0, 20.0, 300.0);
        let bent = FRect::new(32.0, 200.0, 20.0, 100.0);
        let (low, high, outline) = joined_halves(struck, bent, true);
        let p = |x: f32, y: f32| FPoint::new(x, y);
        // Up: the cut runs from the top left to the bottom right.
        assert_eq!(low, [p(10.0, 200.0), p(10.0, 300.0), p(52.0, 300.0)]);
        assert_eq!(high, [p(10.0, 200.0), p(52.0, 200.0), p(52.0, 300.0)]);
        assert_eq!(
            outline,
            [
                p(10.0, 200.0),
                p(52.0, 200.0),
                p(52.0, 300.0),
                p(10.0, 300.0)
            ]
        );
        // Down, struck on the right: mirrored.
        let (low, high, _) = joined_halves(bent, struck, false);
        assert_eq!(low, [p(52.0, 100.0), p(52.0, 400.0), p(10.0, 400.0)]);
        assert_eq!(high, [p(52.0, 100.0), p(10.0, 100.0), p(10.0, 400.0)]);
    }

    #[test]
    fn a_bent_box_is_cut_where_it_has_reached_the_keys_and_loses_its_arrow() {
        let keyboard = Keyboard::new(KeyRange::fitting(60, 84), 1000.0);
        let places = bent_places(&bend_frame(&keyboard, 200_000), &bent_b());
        let span = keyboard.span(72).expect("C5");
        assert_eq!(
            places[0].rect,
            FRect::new(span.x + 1.0, 800.0, span.w - 2.0, 200.0)
        );
        assert_eq!(
            places[0].arrow, None,
            "the moment it got there is past the keys"
        );
    }

    #[test]
    fn a_glide_passing_a_key_draws_no_box_on_it() {
        let keyboard = Keyboard::new(KeyRange::fitting(60, 84), 1000.0);
        let point = |at_ms: u32, cents: i16| pm_song::BendPoint {
            at_us: at_ms * 1000,
            cents,
        };
        // A tone up in 40 ms: 20 ms on C#, then held on D.
        let note = Note {
            bend: pm_song::Bend::new(&[point(0, 0), point(40, 200), point(500, 200)]),
            ..simple_note(0, 500, 60)
        };
        let places = bent_places(&bend_frame(&keyboard, 0), &note);
        let keys: Vec<u8> = places.iter().map(|p| p.key).collect();
        assert_eq!(keys, [62]);
        // Its arrow comes from the key struck, the last one drawn.
        let (tail, _) = places[0].arrow.expect("an arrow");
        assert_eq!(tail.x, middle(&keyboard, 60));
    }

    #[test]
    fn a_bent_note_lights_the_key_it_has_reached_softer_in_that_keys_color() {
        let keyboard = Keyboard::new(KeyRange::fitting(60, 84), 1000.0);
        let (teal, green) = ((40, 190, 170), (60, 200, 60));
        let color = |key: u8| if key == 72 { green } else { teal };
        let mut lit = Lit::default();
        light_bent_key(&bend_frame(&keyboard, 50_000), &bent_b(), color, &mut lit);
        assert_eq!(lit, Lit::default(), "not bent yet");
        light_bent_key(&bend_frame(&keyboard, 200_000), &bent_b(), color, &mut lit);
        assert_eq!(lit[72], Some(mix(WHITE_KEY, green, BENT_KEY_LIGHT)));
        assert_eq!(lit[71], None, "the key struck is the note's own to light");
        // A key another note lights keeps that note's color.
        let mut lit = Lit::default();
        lit[72] = Some((1, 2, 3));
        light_bent_key(&bend_frame(&keyboard, 200_000), &bent_b(), color, &mut lit);
        assert_eq!(lit[72], Some((1, 2, 3)));
    }
}
