//! Draws a frame: falling notes, the keyboard they fall onto, and a line of text over them.

use pm_song::{DRUM_CHANNEL, Song};
use sdl3::pixels::Color;
use sdl3::render::{Canvas, FPoint, FRect, RenderTarget};

use crate::colour::{Rgb, pitch_class, shade};
use crate::keyboard::{KeyRange, Keyboard};

/// The text drawn over the screen.
#[derive(Debug, Clone, Default)]
pub struct Overlay {
    /// Top line, left: what is playing.
    pub title: String,
    /// Top line, right: position and state.
    pub status: String,
    /// A message in the middle of the screen, such as an error or how to start.
    pub message: Vec<String>,
    /// Bottom line over the keyboard: the keys.
    pub help: String,
}

/// The falling-notes screen for one song.
#[derive(Debug, Clone)]
pub struct Screen {
    range: KeyRange,
    /// How far ahead the screen shows, in microseconds: the time a note takes to fall.
    lookahead_us: u64,
}

impl Default for Screen {
    fn default() -> Self {
        Self::new(KeyRange::PIANO)
    }
}

impl Screen {
    /// Height of the debug font, in pixels at scale 1.
    const GLYPH: f32 = 8.0;
    /// Text scale.
    const TEXT_SCALE: f32 = 2.0;

    /// A screen showing `range`.
    pub fn new(range: KeyRange) -> Self {
        Self {
            range,
            lookahead_us: 3_000_000,
        }
    }

    /// A screen fitted to the keys `song` plays.
    pub fn for_song(song: &Song) -> Self {
        match song.melodic_key_range() {
            Some((lo, hi)) => Self::new(KeyRange::around(lo, hi)),
            None => Self::default(),
        }
    }

    /// Draws one frame at `now_us` into `canvas`, which is cleared first.
    pub fn draw<T: RenderTarget>(
        &self,
        canvas: &mut Canvas<T>,
        song: Option<&Song>,
        now_us: u64,
        overlay: &Overlay,
    ) -> Result<(), sdl3::Error> {
        let (width, height) = canvas.output_size()?;
        let (width, height) = (width as f32, height as f32);
        let text_h = Self::GLYPH * Self::TEXT_SCALE;
        // Title line, then the help line at scale 1, then the notes.
        let top = text_h + Self::GLYPH + 22.0;
        let keys_h = (height * 0.18).clamp(60.0, 200.0);
        let hit_y = height - keys_h;
        let fall_h = (hit_y - top).max(1.0);

        canvas.set_draw_color(Color::RGB(18, 18, 24));
        canvas.clear();

        let keyboard = Keyboard::new(self.range, width);
        let mut lit: [Option<Rgb>; 128] = [None; 128];

        if let Some(song) = song {
            // Octave guides: a faint line at each C.
            canvas.set_draw_color(Color::RGB(34, 34, 44));
            for key in (self.range.first..=self.range.last).filter(|k| k % 12 == 0) {
                if let Some(span) = keyboard.span(key) {
                    canvas.draw_line(FPoint::new(span.x, top), FPoint::new(span.x, hit_y))?;
                }
            }

            let until = now_us + self.lookahead_us;
            let y_of = |t: u64| -> f32 {
                let ahead = t.saturating_sub(now_us) as f32 / self.lookahead_us as f32;
                hit_y - ahead * fall_h
            };
            // White-key notes first, so black-key notes, narrower, are drawn over them.
            for black_pass in [false, true] {
                for (_, note) in song.notes_between(now_us, until) {
                    if note.channel == DRUM_CHANNEL {
                        continue;
                    }
                    let Some(span) = keyboard.span(note.key) else {
                        continue;
                    };
                    if span.black != black_pass {
                        continue;
                    }
                    let colour = pitch_class(note.key);
                    if note.start_us <= now_us {
                        lit[usize::from(note.key)] = Some(colour);
                    }
                    let y_top = y_of(note.end_us).max(top);
                    let y_bottom = y_of(note.start_us).min(hit_y);
                    let h = (y_bottom - y_top).max(2.0);
                    let rect = FRect::new(span.x + 1.0, y_top, (span.w - 2.0).max(1.0), h);
                    canvas.set_draw_color(rgb(colour));
                    canvas.fill_rect(rect)?;
                    canvas.set_draw_color(rgb(shade(colour, 0.55)));
                    canvas.draw_rect(rect)?;
                }
            }
        }

        // The line notes reach.
        canvas.set_draw_color(Color::RGB(200, 200, 210));
        canvas.fill_rect(FRect::new(0.0, hit_y - 2.0, width, 2.0))?;

        self.draw_keyboard(canvas, &keyboard, hit_y, keys_h, &lit)?;
        Self::draw_text(canvas, overlay, width, height, keys_h)?;
        Ok(())
    }

    fn draw_keyboard<T: RenderTarget>(
        &self,
        canvas: &mut Canvas<T>,
        keyboard: &Keyboard,
        y: f32,
        h: f32,
        lit: &[Option<Rgb>; 128],
    ) -> Result<(), sdl3::Error> {
        for black_pass in [false, true] {
            for key in self.range.first..=self.range.last {
                let Some(span) = keyboard.span(key) else {
                    continue;
                };
                if span.black != black_pass {
                    continue;
                }
                let lit = lit[usize::from(key)];
                let (rect, base) = if span.black {
                    (FRect::new(span.x, y, span.w, h * 0.62), (20, 20, 24))
                } else {
                    (FRect::new(span.x, y, span.w, h), (235, 235, 230))
                };
                canvas.set_draw_color(rgb(lit.unwrap_or(base)));
                canvas.fill_rect(rect)?;
                canvas.set_draw_color(Color::RGB(60, 60, 66));
                canvas.draw_rect(rect)?;
            }
        }
        Ok(())
    }

    fn draw_text<T: RenderTarget>(
        canvas: &mut Canvas<T>,
        overlay: &Overlay,
        width: f32,
        height: f32,
        keys_h: f32,
    ) -> Result<(), sdl3::Error> {
        let s = Self::TEXT_SCALE;
        let glyph = Self::GLYPH;
        // Text is drawn in scaled coordinates.
        canvas.set_scale(s, s)?;
        let (w, h) = (width / s, height / s);
        let text_width = |t: &str| t.chars().count() as f32 * glyph;

        canvas.set_draw_color(Color::RGB(230, 230, 235));
        canvas.draw_debug_text(&overlay.title, FPoint::new(4.0, 3.0))?;
        canvas.draw_debug_text(
            &overlay.status,
            FPoint::new(w - text_width(&overlay.status) - 4.0, 3.0),
        )?;

        let lines = overlay.message.len() as f32;
        let mut y = (h - keys_h / s) / 2.0 - lines * (glyph + 4.0) / 2.0;
        canvas.set_draw_color(Color::RGB(255, 220, 120));
        for line in &overlay.message {
            canvas.draw_debug_text(line, FPoint::new((w - text_width(line)) / 2.0, y))?;
            y += glyph + 4.0;
        }

        // The keys, small, under the title, where no note falls.
        canvas.set_scale(1.0, 1.0)?;
        canvas.set_draw_color(Color::RGB(140, 140, 150));
        canvas.draw_debug_text(&overlay.help, FPoint::new(8.0, glyph * s + 10.0))?;
        Ok(())
    }
}

fn rgb((r, g, b): Rgb) -> Color {
    Color::RGB(r, g, b)
}
