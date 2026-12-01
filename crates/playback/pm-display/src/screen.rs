//! Draws a frame: falling notes, the keyboard they fall onto, the parts, and text over them.
//! Keys and falling notes carry their note's name (C, D, E...) wherever it fits; a sharp's name
//! is left off a black key too narrow for it.
//!
//! **Only the parts the player plays are drawn.** Their notes fall in full colour; the rest of the
//! song is not drawn. With no part chosen, every note is drawn dimmed (watch mode). Whether a part
//! sounds is a separate switch: a part being played can stay audible as a guide, and a part not
//! being played can be muted.

use pm_song::{DRUM_CHANNEL, NO_PART, Note, Parts, Song};
use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FPoint, FRect, WindowCanvas};

use crate::colour::{Colouring, Hand, Scheme};
use crate::colour::{Rgb, text_on};
use crate::keyboard::{KeyRange, Keyboard, note_name};
use crate::lyrics::{LyricsView, draw_lyrics};
use crate::text::Text;
use crate::view::{Frame, Lit, Look, Paint, PartView, PianoRoll, draw_label, rgb};

/// The text drawn over the screen.
#[derive(Debug, Clone, Default)]
pub struct Overlay {
    /// Top line, left: what is playing.
    pub title: String,
    /// Top line, right: position and state.
    pub status: String,
    /// A message in the middle of the screen, such as an error or how to start.
    pub message: Vec<String>,
    /// Small lines under the title: the keys, at most [`Screen::HELP_LINES`] lines, one per line
    /// of the string.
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
    /// Whether the player plays it, so its notes are drawn.
    pub played: bool,
    /// Whether it is silent.
    pub muted: bool,
}

/// What a click on the parts list hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelHit {
    /// A part's name or its Play box: toggle whether the player plays it.
    Play(usize),
    /// A part's Mute box: toggle whether it sounds.
    Mute(usize),
}

/// A song as the screen shows it: its notes, its parts, and which parts the player plays.
#[derive(Debug, Clone, Copy)]
pub struct Shown<'a> {
    /// The song.
    pub song: &'a Song,
    /// Its parts.
    pub parts: &'a Parts,
    /// Whether the player plays each part, by part number.
    pub played: &'a [bool],
    /// The loop's A and B, in microseconds, drawn across the falling notes as they come.
    pub loop_marks: [Option<u64>; 2],
    /// Semitones the player transposes by: melodic notes are drawn on the keys they sound on.
    pub transpose: i8,
    /// How the song's lyrics are drawn; `None` hides them.
    pub lyrics: Option<LyricsView<'a>>,
    /// How notes are coloured.
    pub scheme: Scheme,
    /// Keys held down on a MIDI instrument, one bit per key: drawn with an outline and a mark,
    /// over whatever colour the key has. 0 with no MIDI input.
    pub held: u128,
}

/// The falling-notes screen for one song.
#[derive(Debug)]
pub struct Screen {
    range: KeyRange,
    /// How far ahead the screen shows, in microseconds: the time a note takes to fall.
    lookahead_us: u64,
    /// How each part is drawn, by part number.
    views: Vec<Box<dyn PartView>>,
    /// The hand each part plays, by part number, where its selectors split it by keys.
    hands: Vec<Option<Hand>>,
    /// How notes in no part are drawn, in watch mode.
    unassigned: PianoRoll,
    /// Height of a line of [`Text`], which sets the height of the title line.
    line_h: f32,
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
    /// Laid out over [`Screen::part_label`]'s columns: key, Play box, Mute box, name.
    const PANEL_HEADING: &str = "  Play Mute Part";
    /// The columns of the Mute box, heading included.
    const MUTE_COLUMNS: std::ops::Range<usize> = 6..11;
    /// Lines of help under the title.
    pub const HELP_LINES: usize = 2;
    /// Height of a help line, in pixels.
    const HELP_LINE_H: f32 = Self::GLYPH + 4.0;

    /// A screen showing `range`.
    pub fn new(range: KeyRange) -> Self {
        Self {
            range,
            lookahead_us: 3_000_000,
            views: Vec::new(),
            hands: Vec::new(),
            unassigned: PianoRoll,
            line_h: Self::GLYPH * Self::TEXT_SCALE,
        }
    }

    /// Lays the title line out for text `line_h` pixels high, as [`Text::line_height`] gives it.
    pub fn with_line_height(mut self, line_h: f32) -> Self {
        self.line_h = line_h;
        self
    }

    /// Where the help line goes, under the title line.
    fn help_y(&self) -> f32 {
        self.line_h + 8.0
    }

    /// A screen fitted to the keys `song` plays transposed by `transpose`, with a piano roll for
    /// each of `parts`.
    pub fn for_song(song: &Song, parts: &Parts, transpose: i8) -> Self {
        let shift = |key: u8| (i16::from(key) + i16::from(transpose)).clamp(0, 127) as u8;
        let mut screen = match song.melodic_key_range() {
            Some((lo, hi)) => Self::new(KeyRange::around(shift(lo), shift(hi))),
            None => Self::default(),
        };
        screen.views = parts
            .parts
            .iter()
            .map(|_| Box::new(PianoRoll) as Box<dyn PartView>)
            .collect();
        screen.hands = parts.parts.iter().map(Hand::of_part).collect();
        screen
    }

    /// Top of the falling area, under the title and help lines.
    fn top(&self) -> f32 {
        self.help_y() + Self::HELP_LINES as f32 * Self::HELP_LINE_H + 8.0
    }

    fn keys_h(height: f32) -> f32 {
        (height * 0.18).clamp(60.0, 200.0)
    }

    fn panel(&self, width: f32, overlay: &Overlay) -> Option<Panel> {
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
            y: self.top() + 6.0,
            w,
            h,
            line_h,
        })
    }

    fn part_label(line: &PartLine) -> String {
        let mark = |on: bool| if on { 'x' } else { ' ' };
        format!(
            "{}  [{}]  [{}] {}",
            line.key.unwrap_or(' '),
            mark(line.played),
            mark(line.muted),
            line.name
        )
    }

    /// What is at `(x, y)` in the parts list, in pixels of a frame `width` wide.
    pub fn panel_hit(&self, width: f32, overlay: &Overlay, x: f32, y: f32) -> Option<PanelHit> {
        let panel = self.panel(width, overlay)?;
        if x < panel.x || x > panel.x + panel.w || y < panel.y + 4.0 {
            return None;
        }
        let line = ((y - panel.y - 4.0) / panel.line_h) as usize;
        let part = line.checked_sub(1).filter(|p| *p < overlay.parts.len())?;
        let column = ((x - panel.x - 8.0) / (Self::GLYPH * Self::PANEL_SCALE)).max(0.0) as usize;
        Some(if Self::MUTE_COLUMNS.contains(&column) {
            PanelHit::Mute(part)
        } else {
            PanelHit::Play(part)
        })
    }

    /// Draws one frame at `now_us` into `canvas`, which is cleared first. The title, status and
    /// messages are drawn with `text`.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        shown: Option<Shown>,
        now_us: u64,
        overlay: &Overlay,
    ) -> Result<(), sdl3::Error> {
        let (width, height) = canvas.output_size()?;
        let (width, height) = (width as f32, height as f32);
        let top = self.top();
        let keys_h = Self::keys_h(height);
        let hit_y = height - keys_h;

        canvas.set_draw_color(Color::RGB(18, 18, 24));
        canvas.clear();

        let keyboard = Keyboard::new(self.range, width);
        let mut lit: Lit = [None; 128];
        let held = shown.map_or(0, |s| s.held);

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
            draw_loop_marks(canvas, &frame, shown.loop_marks, width)?;
            if let Some(view) = shown.lyrics {
                // Left of the parts list, so neither hides the other.
                let right = self.panel(width, overlay).map_or(width, |p| p.x);
                let area = FRect::new(0.0, top, right, hit_y - top);
                draw_lyrics(canvas, view, shown.song, now_us, area)?;
            }
        }

        // The line notes reach.
        canvas.set_draw_color(Color::RGB(200, 200, 210));
        canvas.fill_rect(FRect::new(0.0, hit_y - 2.0, width, 2.0))?;

        self.draw_keyboard(canvas, &keyboard, hit_y, keys_h, &lit, held)?;
        self.draw_parts(canvas, overlay, width)?;
        self.draw_text(canvas, text, overlay, width, height, keys_h)?;
        Ok(())
    }

    /// Draws the notes of the parts the player plays, or every note dimmed when they play none.
    fn draw_notes(
        &self,
        canvas: &mut WindowCanvas,
        frame: &Frame,
        shown: Shown,
        lit: &mut Lit,
    ) -> Result<(), sdl3::Error> {
        let watching = !shown.played.iter().any(|p| *p);
        let look = if watching { Look::Dim } else { Look::Bright };
        // One list per part, then one for notes in no part.
        let mut by_part: Vec<Vec<Note>> = vec![Vec::new(); self.views.len() + 1];
        let until = frame.now_us + self.lookahead_us;
        for (i, note) in shown.song.notes_between(frame.now_us, until) {
            let part = shown.parts.note_part.get(i).copied().unwrap_or(NO_PART);
            let played = shown
                .played
                .get(usize::from(part))
                .copied()
                .unwrap_or(false);
            if !(watching || played) {
                continue;
            }
            let list = usize::from(part).min(self.views.len());
            let mut note = *note;
            if note.channel != DRUM_CHANNEL {
                note.key = (i16::from(note.key) + i16::from(shown.transpose)).clamp(0, 127) as u8;
            }
            by_part[list].push(note);
        }
        for (part, notes) in by_part.iter().enumerate() {
            if notes.is_empty() {
                continue;
            }
            let view: &dyn PartView = self.views.get(part).map_or(&self.unassigned, |v| &**v);
            let paint = Paint {
                look,
                colouring: Colouring {
                    scheme: shown.scheme,
                    part: (part < self.views.len()).then_some(part),
                    hand: self.hands.get(part).copied().flatten(),
                },
            };
            view.draw(canvas, frame, notes, paint, lit)?;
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
        held: u128,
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
                let label = match (lit, span.black) {
                    (Some(colour), _) => text_on(colour),
                    (None, true) => (150, 150, 158),
                    (None, false) => (110, 110, 118),
                };
                draw_label(canvas, note_name(key), rect, rgb(label))?;
                if held & (1u128 << key) != 0 {
                    draw_held(canvas, rect, lit.unwrap_or(base))?;
                }
            }
        }
        Ok(())
    }

    fn draw_parts(
        &self,
        canvas: &mut WindowCanvas,
        overlay: &Overlay,
        width: f32,
    ) -> Result<(), sdl3::Error> {
        let Some(panel) = self.panel(width, overlay) else {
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
            canvas.set_draw_color(match (part.played, part.muted) {
                (true, _) => Color::RGB(255, 220, 120),
                (false, false) => Color::RGB(170, 170, 180),
                (false, true) => Color::RGB(100, 100, 110),
            });
            canvas.draw_debug_text(&Self::part_label(part), FPoint::new(x, line_y(i + 1)))?;
        }
        canvas.set_scale(1.0, 1.0)?;
        Ok(())
    }

    fn draw_text(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        overlay: &Overlay,
        width: f32,
        height: f32,
        keys_h: f32,
    ) -> Result<(), sdl3::Error> {
        let line_h = text.line_height();
        let y = 4.0;
        let white = Color::RGB(230, 230, 235);
        text.draw(canvas, &overlay.title, 8.0, y, white)?;
        let status_x = width - text.width(&overlay.status) - 8.0;
        text.draw(canvas, &overlay.status, status_x, y, white)?;

        let lines = overlay.message.len() as f32;
        let mut y = (height - keys_h) / 2.0 - lines * (line_h + 8.0) / 2.0;
        for line in &overlay.message {
            let x = (width - text.width(line)) / 2.0;
            text.draw(canvas, line, x, y, Color::RGB(255, 220, 120))?;
            y += line_h + 8.0;
        }

        // The keys, small, under the title, where no note falls.
        canvas.set_draw_color(Color::RGB(140, 140, 150));
        for (i, line) in overlay.help.lines().take(Self::HELP_LINES).enumerate() {
            let y = self.help_y() + i as f32 * Self::HELP_LINE_H;
            canvas.draw_debug_text(line, FPoint::new(8.0, y))?;
        }
        Ok(())
    }
}

/// The colour that marks a held key whose fill is `fill`: near black on a light fill, near
/// white on a dark one, so it reads over a white or black key and over every pitch colour.
fn held_mark(fill: Rgb) -> Rgb {
    let (r, g, b) = fill;
    let luma = 0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b);
    if luma > 110.0 {
        (16, 16, 20)
    } else {
        (250, 250, 250)
    }
}

/// Room left under a held key's bar for the key's name, in pixels.
const HELD_LABEL_ROOM: f32 = 22.0;

/// Marks a key held on a MIDI instrument: a thick outline just inside the key, and a bar across
/// it above its name, in [`held_mark`]'s colour. The key keeps its fill, so a key lit by a note and held
/// shows both: the player's key matches the note's.
fn draw_held(canvas: &mut WindowCanvas, key: FRect, fill: Rgb) -> Result<(), sdl3::Error> {
    let mark = rgb(held_mark(fill));
    canvas.set_draw_color(mark);
    let edge = (key.w * 0.12).clamp(2.0, 4.0);
    let inner = FRect::new(key.x + 1.0, key.y + 1.0, key.w - 2.0, key.h - 2.0);
    for i in 0..edge as i32 {
        let i = i as f32;
        canvas.draw_rect(FRect::new(
            inner.x + i,
            inner.y + i,
            inner.w - 2.0 * i,
            inner.h - 2.0 * i,
        ))?;
    }
    // Above the key's name, which stays readable.
    let bar_h = (key.h * 0.07).clamp(5.0, 12.0);
    let bar = FRect::new(
        inner.x + edge + 1.0,
        inner.y + inner.h - edge - HELD_LABEL_ROOM - bar_h,
        (inner.w - 2.0 * edge - 2.0).max(1.0),
        bar_h,
    );
    canvas.fill_rect(bar)
}

/// The loop's A and B, as lines across the falling area at their moment, labelled at the left.
fn draw_loop_marks(
    canvas: &mut WindowCanvas,
    frame: &Frame,
    marks: [Option<u64>; 2],
    width: f32,
) -> Result<(), sdl3::Error> {
    let until = frame.now_us + frame.lookahead_us;
    for (mark, label) in marks.into_iter().zip(["A", "B"]) {
        let Some(at) = mark.filter(|at| (frame.now_us..=until).contains(at)) else {
            continue;
        };
        let y = frame.y_of(at);
        canvas.set_draw_color(Color::RGB(255, 220, 120));
        canvas.fill_rect(FRect::new(0.0, y - 1.0, width, 2.0))?;
        canvas.set_scale(2.0, 2.0)?;
        canvas.draw_debug_text(label, FPoint::new(4.0, (y - 20.0) / 2.0))?;
        canvas.set_scale(1.0, 1.0)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_held_mark_stands_out_on_every_key_colour() {
        let luma =
            |(r, g, b): Rgb| 0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b);
        let fills = [(235, 235, 230), (20, 20, 24)]
            .into_iter()
            .chain((0..128).map(crate::colour::pitch_class))
            .chain(
                (0..128).map(|key| crate::colour::by_octave(crate::colour::pitch_class(key), key)),
            );
        for fill in fills {
            let mark = held_mark(fill);
            assert!(
                (luma(mark) - luma(fill)).abs() > 90.0,
                "{fill:?} against {mark:?}"
            );
        }
    }

    fn overlay(parts: usize) -> Overlay {
        Overlay {
            parts: (0..parts)
                .map(|i| PartLine {
                    name: format!("Part {i}"),
                    key: None,
                    played: false,
                    muted: false,
                })
                .collect(),
            ..Overlay::default()
        }
    }

    #[test]
    fn a_click_on_the_parts_list_finds_the_part_and_the_column() {
        let screen = Screen::default();
        let overlay = overlay(3);
        let panel = screen.panel(1280.0, &overlay).expect("panel");
        let column = |c: usize| panel.x + 8.0 + (c as f32 + 0.5) * Screen::GLYPH * 1.5;
        let line = |l: usize| panel.y + 4.0 + (l as f32 + 0.5) * panel.line_h;
        let hit = |x, y| screen.panel_hit(1280.0, &overlay, x, y);
        // "1  [x]  [ ] Part 0": the Play box is columns 3-5, the Mute box 8-10.
        assert_eq!(hit(column(4), line(1)), Some(PanelHit::Play(0)));
        assert_eq!(hit(column(9), line(1)), Some(PanelHit::Mute(0)));
        assert_eq!(
            hit(column(14), line(3)),
            Some(PanelHit::Play(2)),
            "the name"
        );
        assert_eq!(hit(column(4), line(0)), None, "heading");
        assert_eq!(hit(column(4), line(4)), None, "below");
        assert_eq!(hit(5.0, line(1)), None, "left of the list");
        assert_eq!(
            screen.panel_hit(1280.0, &Overlay::default(), column(4), line(1)),
            None
        );
    }
}
