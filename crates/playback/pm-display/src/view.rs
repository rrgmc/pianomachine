//! How a part's notes are drawn. Every part uses the [`PianoRoll`] for now; an instrument view
//! (fretboard, drum lanes) implements [`PartView`] and is chosen per part.

use pm_song::{DRUM_CHANNEL, Note};
use sdl3::pixels::Color;
use sdl3::render::{FPoint, FRect, WindowCanvas};

use crate::colour::{Colouring, Rgb, shade, text_on};
use crate::keyboard::{Keyboard, note_name};

/// How strongly a part's notes are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// A part the player plays: full colour.
    Bright,
    /// Watch mode, no part played: every part is shown, dimmed.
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
}

/// How a part's notes are drawn: how strongly, and in which colours.
#[derive(Debug, Clone, Copy)]
pub struct Paint {
    /// Full colour or dimmed.
    pub look: Look,
    /// The colour of each note.
    pub colouring: Colouring,
}

impl Frame<'_> {
    /// The height of the moment `t_us`: [`Frame::hit_y`] now, [`Frame::top`] a lookahead ahead.
    pub fn y_of(&self, t_us: u64) -> f32 {
        let ahead = t_us.saturating_sub(self.now_us) as f32 / self.lookahead_us.max(1) as f32;
        self.hit_y - ahead * (self.hit_y - self.top).max(1.0)
    }
}

/// The keys lit at this moment, by key number, in the colour of the note lighting each.
pub type Lit = [Option<Rgb>; 128];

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

/// Falling notes over the keyboard, coloured by the scheme and named at their lower end where
/// the name fits. Percussion is not drawn: drum keys
/// are sounds, not pitches.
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
                let Some(span) = frame.keyboard.span(note.key) else {
                    continue;
                };
                if span.black != black_pass {
                    continue;
                }
                let colour = paint.colouring.of(note.key);
                if note.start_us <= frame.now_us {
                    lit[usize::from(note.key)] = Some(colour);
                }
                let fill = match paint.look {
                    Look::Bright => colour,
                    Look::Dim => shade(colour, 0.45),
                };
                let y_top = frame.y_of(note.end_us).max(frame.top);
                let y_bottom = frame.y_of(note.start_us).min(frame.hit_y);
                let h = (y_bottom - y_top).max(2.0);
                let rect = FRect::new(span.x + 1.0, y_top, (span.w - 2.0).max(1.0), h);
                canvas.set_draw_color(rgb(fill));
                canvas.fill_rect(rect)?;
                canvas.set_draw_color(rgb(shade(fill, 0.55)));
                canvas.draw_rect(rect)?;
                // The note's name at its lower end, the end that reaches the keys first.
                draw_label(canvas, note_name(note.key), rect, rgb(text_on(fill)))?;
            }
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

/// The largest text scale, 2 or 1, at which `text` fits a box `w` by `h`; `None` if it does not
/// fit even at 1, as a sharp's name on a narrow black key.
pub(crate) fn label_scale(text: &str, w: f32, h: f32) -> Option<f32> {
    let chars = text.chars().count() as f32;
    [2.0, 1.0]
        .into_iter()
        .find(|s| chars * GLYPH * s + LABEL_MARGIN_X <= w && GLYPH * s + LABEL_MARGIN_Y <= h)
}

/// Draws `text` centred across `rect`, its baseline just above `rect`'s bottom, in `colour`, as
/// large as fits; draws nothing if it does not fit.
pub(crate) fn draw_label(
    canvas: &mut WindowCanvas,
    text: &str,
    rect: FRect,
    colour: Color,
) -> Result<(), sdl3::Error> {
    let Some(s) = label_scale(text, rect.w, rect.h) else {
        return Ok(());
    };
    let text_w = text.chars().count() as f32 * GLYPH * s;
    let x = rect.x + (rect.w - text_w) / 2.0;
    let y = rect.y + rect.h - GLYPH * s - LABEL_MARGIN_Y / 2.0;
    canvas.set_draw_color(colour);
    canvas.set_scale(s, s)?;
    canvas.draw_debug_text(text, FPoint::new(x / s, y / s))?;
    canvas.set_scale(1.0, 1.0)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_takes_the_largest_scale_that_fits() {
        assert_eq!(label_scale("C", 60.0, 40.0), Some(2.0));
        assert_eq!(label_scale("C#", 30.0, 40.0), Some(1.0), "too narrow for 2");
        assert_eq!(label_scale("C", 60.0, 14.0), Some(1.0), "too short for 2");
        assert_eq!(label_scale("C#", 17.0, 40.0), None, "no room at all");
        assert_eq!(label_scale("C", 60.0, 8.0), None, "a short note");
    }
}
