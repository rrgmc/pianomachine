//! How a part's notes are drawn. A melodic part uses the [`PianoRoll`]; a part with drum notes
//! uses [`DrumLanes`], which draws them in lanes by kind of drum (kick, snare, hi-hat...) in a
//! strip beside the keyboard. Another instrument view (a fretboard) implements [`PartView`] and is
//! chosen per part.

use pm_song::{DRUM_CHANNEL, Note};
use sdl3::pixels::Color;
use sdl3::render::{FPoint, FRect, WindowCanvas};

use crate::color::{Coloring, Rgb, shade, text_on, tint};
use crate::keyboard::{Keyboard, note_name};

/// How strongly a part's notes are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// A part the player plays: full color.
    Bright,
    /// Watch mode, no part played: every part is shown, dimmed; or the drums of a part not played,
    /// shown as a guide.
    Dim,
}

/// Where a frame's notes go: the falling area over the keyboard, and the moment shown.
#[derive(Debug)]
pub struct Frame<'a> {
    /// The keyboard the notes fall onto.
    pub keyboard: &'a Keyboard,
    /// Top of the falling area, in pixels.
    pub top: f32,
    /// The line notes reach as they sound, in pixels.
    pub hit_y: f32,
    /// The moment shown, in microseconds.
    pub now_us: u64,
    /// How far ahead the falling area reaches, in microseconds.
    pub lookahead_us: u64,
    /// Where drum notes fall, when the drum strip is shown.
    pub drums: Option<DrumStrip>,
    /// The drum lanes silent, muted or left out of a solo, in [`DrumLane::ALL`]'s order: their
    /// notes fall dimmed and light nothing.
    pub muted_lanes: [bool; DrumLane::ALL.len()],
    /// Whether falling notes carry their note's name.
    pub names: bool,
}

/// The strip of drum lanes beside the keyboard, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrumStrip {
    /// Left edge.
    pub x: f32,
    /// Width of a lane.
    pub lane_w: f32,
}

impl DrumStrip {
    /// Width of the whole strip.
    pub fn width(&self) -> f32 {
        self.lane_w * DrumLane::ALL.len() as f32
    }

    /// Left edge of `lane`.
    pub fn lane_x(&self, lane: DrumLane) -> f32 {
        self.x + lane as usize as f32 * self.lane_w
    }
}

/// A lane of the drum strip: the General MIDI drum sounds, grouped by the drum that makes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrumLane {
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

impl DrumLane {
    /// The lanes, left to right.
    pub const ALL: [Self; 6] = [
        Self::HiHat,
        Self::Snare,
        Self::Kick,
        Self::Toms,
        Self::Cymbals,
        Self::Other,
    ];

    /// The lane of General MIDI drum key `key`.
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

    /// Its label.
    pub fn name(self) -> &'static str {
        match self {
            Self::HiHat => "Hi-hat",
            Self::Snare => "Snare",
            Self::Kick => "Kick",
            Self::Toms => "Toms",
            Self::Cymbals => "Cymbals",
            Self::Other => "Other",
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
}

impl Frame<'_> {
    /// The height of the moment `t_us`: [`Frame::hit_y`] now, [`Frame::top`] a lookahead ahead.
    pub fn y_of(&self, t_us: u64) -> f32 {
        let ahead = t_us.saturating_sub(self.now_us) as f32 / self.lookahead_us.max(1) as f32;
        self.hit_y - ahead * (self.hit_y - self.top).max(1.0)
    }
}

/// What is lit at this moment: the keys, by key number, and the drum lanes' pads, each in the
/// color of the note lighting it. Indexing it by a key number reaches the keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lit {
    /// The keys, by key number.
    pub keys: [Option<Rgb>; 128],
    /// The drum lanes' pads, in [`DrumLane::ALL`]'s order.
    pub lanes: [Option<Rgb>; DrumLane::ALL.len()],
}

impl Default for Lit {
    fn default() -> Self {
        Self {
            keys: [None; 128],
            lanes: [None; DrumLane::ALL.len()],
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
    /// those sounding now.
    fn draw(
        &self,
        canvas: &mut WindowCanvas,
        frame: &Frame,
        notes: &[Note],
        paint: Paint,
        lit: &mut Lit,
    ) -> Result<(), sdl3::Error>;
}

/// Falling notes over the keyboard, colored by the scheme and named at their lower end, with
/// [`Frame::names`], stacked where the name is too wide for the note. Percussion is left to [`DrumLanes`]: drum keys are sounds, not pitches.
#[derive(Debug, Clone, Copy, Default)]
pub struct PianoRoll;

impl PartView for PianoRoll {
    fn draw(
        &self,
        canvas: &mut WindowCanvas,
        frame: &Frame,
        notes: &[Note],
        paint: Paint,
        lit: &mut Lit,
    ) -> Result<(), sdl3::Error> {
        // White-key notes first, so black-key notes, narrower, are drawn over them.
        for black_pass in [false, true] {
            for note in notes {
                if note.channel == DRUM_CHANNEL {
                    continue;
                }
                // A note that has ended is only in the list so a short drum hit stays lit.
                if note.end_us <= frame.now_us {
                    continue;
                }
                let Some(span) = frame.keyboard.span(note.key) else {
                    continue;
                };
                if span.black != black_pass {
                    continue;
                }
                let color = paint.coloring.of(note.key);
                let sounding = !paint.silent && note.start_us <= frame.now_us;
                if sounding {
                    lit[usize::from(note.key)] = Some(color);
                }
                let (fill, edge) = note_box(color, paint.look, sounding);
                let y_top = frame.y_of(note.end_us).max(frame.top);
                let y_bottom = frame.y_of(note.start_us).min(frame.hit_y);
                let h = (y_bottom - y_top).max(2.0);
                let rect = FRect::new(span.x + 1.0, y_top, (span.w - 2.0).max(1.0), h);
                canvas.set_draw_color(rgb(fill));
                canvas.fill_rect(rect)?;
                canvas.set_draw_color(rgb(edge));
                canvas.draw_rect(rect)?;
                if sounding && rect.w > 4.0 && rect.h > 4.0 {
                    // A second line inside the first, so the light edge reads at a glance.
                    let inner = FRect::new(rect.x + 1.0, rect.y + 1.0, rect.w - 2.0, rect.h - 2.0);
                    canvas.draw_rect(inner)?;
                }
                // The note's name at its lower end, the end that reaches the keys first.
                if frame.names {
                    draw_label(canvas, note_name(note.key), rect, rgb(text_on(fill)))?;
                }
            }
        }
        Ok(())
    }
}

/// A falling note's fill and edge: in the part's look while it falls, and lit once it reaches the
/// keys and sounds. Lit, the fill stays as it was, so the note reads as easily, and only the edge
/// changes: a lighter shade of the note's own color, drawn twice as thick.
fn note_box(color: Rgb, look: Look, sounding: bool) -> (Rgb, Rgb) {
    let fill = match look {
        Look::Bright => color,
        Look::Dim => shade(color, 0.45),
    };
    if sounding {
        (fill, tint(color, 0.5))
    } else {
        (fill, shade(fill, 0.55))
    }
}

/// A part with drum notes: they fall in the drum strip's lanes, one lane per kind of drum, and
/// light its pads; any melodic notes the part has fall on the keys as in the [`PianoRoll`].
#[derive(Debug, Clone, Copy, Default)]
pub struct DrumLanes;

impl DrumLanes {
    /// How long a hit stays lit after it starts, however short the note, in microseconds.
    pub const FLASH_US: u64 = 150_000;
    /// The shortest a hit is drawn, in pixels.
    const MIN_H: f32 = 6.0;
}

impl PartView for DrumLanes {
    fn draw(
        &self,
        canvas: &mut WindowCanvas,
        frame: &Frame,
        notes: &[Note],
        paint: Paint,
        lit: &mut Lit,
    ) -> Result<(), sdl3::Error> {
        PianoRoll.draw(canvas, frame, notes, paint, lit)?;
        let Some(strip) = frame.drums else {
            return Ok(());
        };
        for note in notes.iter().filter(|n| n.channel == DRUM_CHANNEL) {
            let lane = DrumLane::of_key(note.key);
            let color = lane.color();
            let muted = paint.silent || frame.muted_lanes[lane as usize];
            if note.start_us <= frame.now_us {
                if !muted && frame.now_us < note.end_us.max(note.start_us + Self::FLASH_US) {
                    lit.lanes[lane as usize] = Some(color);
                }
                continue;
            }
            let fill = match (paint.look, muted) {
                (_, true) => shade(color, 0.25),
                (Look::Bright, false) => color,
                (Look::Dim, false) => shade(color, 0.45),
            };
            let y_bottom = frame.y_of(note.start_us).min(frame.hit_y);
            let y_top = frame.y_of(note.end_us).max(frame.top);
            let h = (y_bottom - y_top).max(Self::MIN_H);
            let rect = FRect::new(
                strip.lane_x(lane) + 3.0,
                y_bottom - h,
                (strip.lane_w - 6.0).max(1.0),
                h,
            );
            canvas.set_draw_color(rgb(fill));
            canvas.fill_rect(rect)?;
            canvas.set_draw_color(rgb(shade(fill, 0.55)));
            canvas.draw_rect(rect)?;
        }
        Ok(())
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
/// scale 1, so every note's name reads on one line: the room the drum lanes leave the keys while
/// note names are shown.
pub const WHITE_FOR_NAMES: f32 =
    (2.0 * GLYPH + LABEL_MARGIN_X + 3.0) / crate::keyboard::Keyboard::BLACK_WIDTH;

/// How a label is laid out in its box: its text scale, and whether its characters are stacked one
/// above the other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct LabelFit {
    pub(crate) scale: f32,
    pub(crate) stacked: bool,
}

/// The largest text scale, 2 or 1, at which `text` fits a box `w` by `h` on one line; failing
/// that, its characters stacked, as a sharp's name on a narrow black key, so the whole name is
/// always shown; `None` only when the box is too small for even that, as a very short note.
pub(crate) fn label_fit(text: &str, w: f32, h: f32) -> Option<LabelFit> {
    let chars = text.chars().count() as f32;
    let across =
        |s: f32| chars * GLYPH * s + LABEL_MARGIN_X <= w && GLYPH * s + LABEL_MARGIN_Y <= h;
    let stacked =
        |s: f32| GLYPH * s + LABEL_MARGIN_X <= w && chars * GLYPH * s + LABEL_MARGIN_Y <= h;
    let fit = |stacked| move |scale| LabelFit { scale, stacked };
    [2.0, 1.0]
        .into_iter()
        .find(|s| across(*s))
        .map(fit(false))
        .or_else(|| [2.0, 1.0].into_iter().find(|s| stacked(*s)).map(fit(true)))
}

/// Draws `text` centered across `rect`, its last line just above `rect`'s bottom, in `color`, as
/// large as fits, its characters stacked when it does not fit on one line; draws nothing if it
/// does not fit at all.
pub(crate) fn draw_label(
    canvas: &mut WindowCanvas,
    text: &str,
    rect: FRect,
    color: Color,
) -> Result<(), sdl3::Error> {
    let Some(LabelFit { scale: s, stacked }) = label_fit(text, rect.w, rect.h) else {
        return Ok(());
    };
    let chars = text.chars().count() as f32;
    let bottom = rect.y + rect.h - LABEL_MARGIN_Y / 2.0;
    canvas.set_draw_color(color);
    canvas.set_scale(s, s)?;
    if stacked {
        let x = rect.x + (rect.w - GLYPH * s) / 2.0;
        let mut y = bottom - chars * GLYPH * s;
        let mut buf = [0; 4];
        for c in text.chars() {
            canvas.draw_debug_text(c.encode_utf8(&mut buf), FPoint::new(x / s, y / s))?;
            y += GLYPH * s;
        }
    } else {
        let x = rect.x + (rect.w - chars * GLYPH * s) / 2.0;
        let y = bottom - GLYPH * s;
        canvas.draw_debug_text(text, FPoint::new(x / s, y / s))?;
    }
    canvas.set_scale(1.0, 1.0)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_lights_up_in_its_own_color_once_it_sounds() {
        let color = (200, 60, 40);
        let (falling, falling_edge) = note_box(color, Look::Bright, false);
        assert_eq!(falling, color);
        assert_ne!(falling_edge, color);
        let (lit, lit_edge) = note_box(color, Look::Bright, true);
        assert_eq!(lit, color, "the fill does not change");
        assert!(
            lit_edge.0 > color.0 && lit_edge.1 > color.1 && lit_edge.2 > color.2,
            "the edge is a lighter shade of the note's color"
        );
        let (dim_falling, _) = note_box(color, Look::Dim, false);
        let (dim_lit, dim_edge) = note_box(color, Look::Dim, true);
        assert_eq!(dim_lit, dim_falling, "a watched note keeps its fill too");
        assert_eq!(dim_edge, lit_edge, "and lights the same edge");
    }

    #[test]
    fn drum_keys_fall_in_the_lane_of_their_drum() {
        assert_eq!(DrumLane::of_key(36), DrumLane::Kick);
        assert_eq!(DrumLane::of_key(38), DrumLane::Snare);
        assert_eq!(DrumLane::of_key(42), DrumLane::HiHat);
        assert_eq!(DrumLane::of_key(45), DrumLane::Toms);
        assert_eq!(DrumLane::of_key(49), DrumLane::Cymbals);
        assert_eq!(DrumLane::of_key(56), DrumLane::Other, "cowbell");
        let strip = DrumStrip {
            x: 10.0,
            lane_w: 50.0,
        };
        assert_eq!(strip.width(), 300.0);
        assert_eq!(strip.lane_x(DrumLane::Kick), 110.0);
    }

    #[test]
    fn a_label_takes_the_largest_scale_that_fits() {
        let across = |scale| {
            Some(LabelFit {
                scale,
                stacked: false,
            })
        };
        let stacked = |scale| {
            Some(LabelFit {
                scale,
                stacked: true,
            })
        };
        assert_eq!(label_fit("C", 60.0, 40.0), across(2.0));
        assert_eq!(label_fit("C#", 30.0, 40.0), across(1.0), "too narrow for 2");
        assert_eq!(label_fit("C", 60.0, 14.0), across(1.0), "too short for 2");
        assert_eq!(
            label_fit("C#", 17.0, 40.0),
            stacked(1.0),
            "a sharp on a black key"
        );
        assert_eq!(label_fit("C#", 18.0, 40.0), across(1.0));
        assert_eq!(
            label_fit("C#", 18.0, 60.0),
            across(1.0),
            "one line before a larger stack"
        );
        assert_eq!(label_fit("C#", 12.0, 30.0), stacked(1.0));
        assert_eq!(label_fit("C#", 12.0, 12.0), None, "no room either way");
        assert_eq!(label_fit("C", 60.0, 8.0), None, "a short note");
        // At the white key's width the drum lanes leave for names, a sharp fits on one line.
        let black_note = WHITE_FOR_NAMES * 0.6 - 2.0;
        assert_eq!(label_fit("C#", black_note, 40.0), across(1.0));
    }
}
