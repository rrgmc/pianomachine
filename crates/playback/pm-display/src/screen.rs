//! Draws a frame: falling notes, the keyboard they fall onto, the parts, and text over them.
//!
//! **Muted parts are drawn; audible parts are hidden.** The parts the player turned off are the
//! ones they play, so only those notes fall; the accompaniment is heard, not drawn. With no part
//! muted, every note is drawn dimmed (watch mode).

use pm_song::{NO_PART, Note, Parts, Song};
use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FPoint, FRect, WindowCanvas};

use crate::colour::Rgb;
use crate::keyboard::{KeyRange, Keyboard};
use crate::view::{Frame, Lit, Look, PartView, PianoRoll, rgb};

/// The text drawn over the screen.
#[derive(Debug, Clone, Default)]
pub struct Overlay {
    /// Top line, left: what is playing.
    pub title: String,
    /// Top line, right: position and state.
    pub status: String,
    /// A message in the middle of the screen, such as an error or how to start.
    pub message: Vec<String>,
    /// Small line under the title: the keys.
    pub help: String,
    /// The parts list, top right; empty to hide it.
    pub parts: Vec<PartLine>,
}

/// One line of the parts list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartLine {
    /// The part's name.
    pub name: String,
    /// The key that toggles it, if any.
    pub key: Option<char>,
    /// Whether it is muted, which is to say the player plays it.
    pub muted: bool,
}

/// A song as the screen shows it: its notes, its parts, and which parts are muted.
#[derive(Debug, Clone, Copy)]
pub struct Shown<'a> {
    /// The song.
    pub song: &'a Song,
    /// Its parts.
    pub parts: &'a Parts,
    /// Whether each part is muted, by part number.
    pub muted: &'a [bool],
}

/// The falling-notes screen for one song.
#[derive(Debug)]
pub struct Screen {
    range: KeyRange,
    /// How far ahead the screen shows, in microseconds: the time a note takes to fall.
    lookahead_us: u64,
    /// How each part is drawn, by part number.
    views: Vec<Box<dyn PartView>>,
    /// How notes in no part are drawn, in watch mode.
    unassigned: PianoRoll,
}

impl Default for Screen {
    fn default() -> Self {
        Self::new(KeyRange::PIANO)
    }
}

/// Where the parts list lies, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Panel {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    /// Height of a line; line 0 is the heading, line `n + 1` is part `n`.
    line_h: f32,
}

impl Screen {
    /// Height of the debug font, in pixels at scale 1.
    const GLYPH: f32 = 8.0;
    /// Text scale.
    const TEXT_SCALE: f32 = 2.0;
    /// Text scale of the parts list, smaller so long instrument names fit.
    const PANEL_SCALE: f32 = 1.5;
    const PANEL_HEADING: &str = "Parts  [x] = you play";

    /// A screen showing `range`.
    pub fn new(range: KeyRange) -> Self {
        Self {
            range,
            lookahead_us: 3_000_000,
            views: Vec::new(),
            unassigned: PianoRoll,
        }
    }

    /// A screen fitted to the keys `song` plays, with a piano roll for each of `parts`.
    pub fn for_song(song: &Song, parts: &Parts) -> Self {
        let mut screen = match song.melodic_key_range() {
            Some((lo, hi)) => Self::new(KeyRange::around(lo, hi)),
            None => Self::default(),
        };
        screen.views = parts
            .parts
            .iter()
            .map(|_| Box::new(PianoRoll) as Box<dyn PartView>)
            .collect();
        screen
    }

    /// Top of the falling area, under the title and help lines.
    fn top() -> f32 {
        Self::GLYPH * Self::TEXT_SCALE + Self::GLYPH + 22.0
    }

    fn keys_h(height: f32) -> f32 {
        (height * 0.18).clamp(60.0, 200.0)
    }

    fn panel(width: f32, overlay: &Overlay) -> Option<Panel> {
        if overlay.parts.is_empty() {
            return None;
        }
        let glyph = Self::GLYPH * Self::PANEL_SCALE;
        let chars = overlay
            .parts
            .iter()
            .map(|p| Self::part_label(p).chars().count())
            .chain([Self::PANEL_HEADING.len()])
            .max()
            .unwrap_or(0);
        let line_h = glyph + 6.0;
        let w = chars as f32 * glyph + 16.0;
        let h = (overlay.parts.len() + 1) as f32 * line_h + 8.0;
        Some(Panel {
            x: (width - w - 8.0).max(0.0),
            y: Self::top() + 6.0,
            w,
            h,
            line_h,
        })
    }

    fn part_label(line: &PartLine) -> String {
        format!(
            "{} [{}] {}",
            line.key.unwrap_or(' '),
            if line.muted { 'x' } else { ' ' },
            line.name
        )
    }

    /// The part whose line in the parts list is at `(x, y)`, in pixels of a frame `width` wide.
    pub fn part_at(&self, width: f32, overlay: &Overlay, x: f32, y: f32) -> Option<usize> {
        let panel = Self::panel(width, overlay)?;
        if x < panel.x || x > panel.x + panel.w || y < panel.y + 4.0 {
            return None;
        }
        let line = ((y - panel.y - 4.0) / panel.line_h) as usize;
        let part = line.checked_sub(1)?;
        (part < overlay.parts.len()).then_some(part)
    }

    /// Draws one frame at `now_us` into `canvas`, which is cleared first.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        shown: Option<Shown>,
        now_us: u64,
        overlay: &Overlay,
    ) -> Result<(), sdl3::Error> {
        let (width, height) = canvas.output_size()?;
        let (width, height) = (width as f32, height as f32);
        let top = Self::top();
        let keys_h = Self::keys_h(height);
        let hit_y = height - keys_h;

        canvas.set_draw_color(Color::RGB(18, 18, 24));
        canvas.clear();

        let keyboard = Keyboard::new(self.range, width);
        let mut lit: Lit = [None; 128];

        if let Some(shown) = shown {
            // Octave guides: a faint line at each C.
            canvas.set_draw_color(Color::RGB(34, 34, 44));
            for key in (self.range.first..=self.range.last).filter(|k| k % 12 == 0) {
                if let Some(span) = keyboard.span(key) {
                    canvas.draw_line(FPoint::new(span.x, top), FPoint::new(span.x, hit_y))?;
                }
            }
            let frame = Frame {
                keyboard: &keyboard,
                top,
                hit_y,
                now_us,
                lookahead_us: self.lookahead_us,
            };
            self.draw_notes(canvas, &frame, shown, &mut lit)?;
        }

        // The line notes reach.
        canvas.set_draw_color(Color::RGB(200, 200, 210));
        canvas.fill_rect(FRect::new(0.0, hit_y - 2.0, width, 2.0))?;

        self.draw_keyboard(canvas, &keyboard, hit_y, keys_h, &lit)?;
        Self::draw_parts(canvas, overlay, width)?;
        Self::draw_text(canvas, overlay, width, height, keys_h)?;
        Ok(())
    }

    /// Draws the muted parts' notes, or every note dimmed when no part is muted.
    fn draw_notes(
        &self,
        canvas: &mut WindowCanvas,
        frame: &Frame,
        shown: Shown,
        lit: &mut Lit,
    ) -> Result<(), sdl3::Error> {
        let watching = !shown.muted.iter().any(|m| *m);
        let look = if watching { Look::Dim } else { Look::Bright };
        // One list per part, then one for notes in no part.
        let mut by_part: Vec<Vec<Note>> = vec![Vec::new(); self.views.len() + 1];
        let until = frame.now_us + self.lookahead_us;
        for (i, note) in shown.song.notes_between(frame.now_us, until) {
            let part = shown.parts.note_part.get(i).copied().unwrap_or(NO_PART);
            let muted = shown.muted.get(usize::from(part)).copied().unwrap_or(false);
            if !(watching || muted) {
                continue;
            }
            let list = usize::from(part).min(self.views.len());
            by_part[list].push(*note);
        }
        for (part, notes) in by_part.iter().enumerate() {
            if notes.is_empty() {
                continue;
            }
            let view: &dyn PartView = self.views.get(part).map_or(&self.unassigned, |v| &**v);
            view.draw(canvas, frame, notes, look, lit)?;
        }
        Ok(())
    }

    fn draw_keyboard(
        &self,
        canvas: &mut WindowCanvas,
        keyboard: &Keyboard,
        y: f32,
        h: f32,
        lit: &Lit,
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
                let (rect, base): (FRect, Rgb) = if span.black {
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

    fn draw_parts(
        canvas: &mut WindowCanvas,
        overlay: &Overlay,
        width: f32,
    ) -> Result<(), sdl3::Error> {
        let Some(panel) = Self::panel(width, overlay) else {
            return Ok(());
        };
        canvas.set_blend_mode(BlendMode::Blend);
        canvas.set_draw_color(Color::RGBA(10, 10, 14, 200));
        canvas.fill_rect(FRect::new(panel.x, panel.y, panel.w, panel.h))?;
        canvas.set_blend_mode(BlendMode::None);

        let s = Self::PANEL_SCALE;
        canvas.set_scale(s, s)?;
        let x = (panel.x + 8.0) / s;
        let line_y = |line: usize| (panel.y + 6.0 + line as f32 * panel.line_h) / s;
        canvas.set_draw_color(Color::RGB(140, 140, 150));
        canvas.draw_debug_text(Self::PANEL_HEADING, FPoint::new(x, line_y(0)))?;
        for (i, part) in overlay.parts.iter().enumerate() {
            canvas.set_draw_color(if part.muted {
                Color::RGB(255, 220, 120)
            } else {
                Color::RGB(170, 170, 180)
            });
            canvas.draw_debug_text(&Self::part_label(part), FPoint::new(x, line_y(i + 1)))?;
        }
        canvas.set_scale(1.0, 1.0)?;
        Ok(())
    }

    fn draw_text(
        canvas: &mut WindowCanvas,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn overlay(parts: usize) -> Overlay {
        Overlay {
            parts: (0..parts)
                .map(|i| PartLine {
                    name: format!("Part {i}"),
                    key: None,
                    muted: false,
                })
                .collect(),
            ..Overlay::default()
        }
    }

    #[test]
    fn a_click_on_a_part_line_finds_the_part() {
        let screen = Screen::default();
        let overlay = overlay(3);
        let panel = Screen::panel(1280.0, &overlay).expect("panel");
        let x = panel.x + 20.0;
        let middle_of = |line: usize| panel.y + 4.0 + (line as f32 + 0.5) * panel.line_h;
        assert_eq!(
            screen.part_at(1280.0, &overlay, x, middle_of(0)),
            None,
            "heading"
        );
        assert_eq!(screen.part_at(1280.0, &overlay, x, middle_of(1)), Some(0));
        assert_eq!(screen.part_at(1280.0, &overlay, x, middle_of(3)), Some(2));
        assert_eq!(
            screen.part_at(1280.0, &overlay, x, middle_of(4)),
            None,
            "below"
        );
        assert_eq!(
            screen.part_at(1280.0, &overlay, 5.0, middle_of(1)),
            None,
            "left"
        );
        assert_eq!(
            screen.part_at(1280.0, &Overlay::default(), x, middle_of(1)),
            None
        );
    }
}
