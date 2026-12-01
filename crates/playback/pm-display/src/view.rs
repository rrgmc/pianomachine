//! How a part's notes are drawn. Every part uses the [`PianoRoll`] for now; an instrument view
//! (fretboard, drum lanes) implements [`PartView`] and is chosen per part.

use pm_song::{DRUM_CHANNEL, Note};
use sdl3::pixels::Color;
use sdl3::render::{FRect, WindowCanvas};

use crate::colour::{Rgb, pitch_class, shade};
use crate::keyboard::Keyboard;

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
        look: Look,
        lit: &mut Lit,
    ) -> Result<(), sdl3::Error>;
}

/// Falling notes over the keyboard, coloured by pitch class. Percussion is not drawn: drum keys
/// are sounds, not pitches.
#[derive(Debug, Clone, Copy, Default)]
pub struct PianoRoll;

impl PartView for PianoRoll {
    fn draw(
        &self,
        canvas: &mut WindowCanvas,
        frame: &Frame,
        notes: &[Note],
        look: Look,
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
                let colour = pitch_class(note.key);
                if note.start_us <= frame.now_us {
                    lit[usize::from(note.key)] = Some(colour);
                }
                let fill = match look {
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
            }
        }
        Ok(())
    }
}

pub(crate) fn rgb((r, g, b): Rgb) -> Color {
    Color::RGB(r, g, b)
}
