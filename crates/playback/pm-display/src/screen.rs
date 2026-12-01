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
    /// Height of a line of [`Text::small`], which sets the height of the help lines.
    help_line_h: f32,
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
    /// Left edges of the Play box's column, the Mute box's, and the name's; the key's column is
    /// left of the Play box.
    play_x: f32,
    mute_x: f32,
    name_x: f32,
}

impl Panel {
    /// Room left around the list's text, in pixels.
    const PAD: f32 = 8.0;

    /// Top of line `line`.
    fn line_y(&self, line: usize) -> f32 {
        self.y + Self::PAD / 2.0 + line as f32 * self.line_h
    }
}

impl Screen {
    /// Height of the debug font, in pixels at scale 1.
    const GLYPH: f32 = 8.0;
    /// Text scale.
    const TEXT_SCALE: f32 = 2.0;
    /// The parts list's widest share of the window; longer names are cut.
    const PANEL_SHARE: f32 = 0.45;
    /// Lines of help under the title.
    pub const HELP_LINES: usize = 2;

    /// A screen showing `range`.
    pub fn new(range: KeyRange) -> Self {
        Self {
            range,
            lookahead_us: 3_000_000,
            views: Vec::new(),
            hands: Vec::new(),
            unassigned: PianoRoll,
            line_h: Self::GLYPH * Self::TEXT_SCALE,
            help_line_h: Self::GLYPH + 4.0,
        }
    }

    /// Lays the title and help lines out for `text`: the title in its size, the help in
    /// [`Text::small`].
    pub fn with_text(mut self, text: &Text) -> Self {
        self.line_h = text.line_height();
        self.help_line_h = text.small().line_height();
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
        self.help_y() + Self::HELP_LINES as f32 * self.help_line_h + 8.0
    }

    fn keys_h(height: f32) -> f32 {
        (height * 0.18).clamp(60.0, 200.0)
    }

    /// Where the parts list lies in a frame `width` wide, its text in `text`'s small size.
    fn panel(&self, text: &Text, width: f32, overlay: &Overlay) -> Option<Panel> {
        if overlay.parts.is_empty() {
            return None;
        }
        let small = text.small();
        let pad = Panel::PAD;
        let key_w = overlay
            .parts
            .iter()
            .filter_map(|p| p.key)
            .map(|k| small.width(k.encode_utf8(&mut [0; 4])))
            .fold(0.0, f32::max)
            + pad;
        let box_w = small.width("Play").max(small.width("Mute")) + pad * 1.5;
        let name_w = overlay
            .parts
            .iter()
            .map(|p| small.width(&p.name))
            .fold(small.width("Part"), f32::max);
        let line_h = small.line_height() + 6.0;
        let w = (key_w + 2.0 * box_w + name_w + 2.0 * pad).min(width * Self::PANEL_SHARE);
        let h = (overlay.parts.len() + 1) as f32 * line_h + pad;
        let x = (width - w - 8.0).max(0.0);
        let play_x = x + pad + key_w;
        Some(Panel {
            x,
            y: self.top() + 6.0,
            w,
            h,
            line_h,
            play_x,
            mute_x: play_x + box_w,
            name_x: play_x + 2.0 * box_w,
        })
    }

    /// What is at `(x, y)` in the parts list, in pixels of a frame `width` wide whose text is
    /// drawn with `text`.
    pub fn panel_hit(
        &self,
        text: &Text,
        width: f32,
        overlay: &Overlay,
        x: f32,
        y: f32,
    ) -> Option<PanelHit> {
        let panel = self.panel(text, width, overlay)?;
        if x < panel.x || x > panel.x + panel.w || y < panel.line_y(0) {
            return None;
        }
        let line = ((y - panel.line_y(0)) / panel.line_h) as usize;
        let part = line.checked_sub(1).filter(|p| *p < overlay.parts.len())?;
        Some(if (panel.mute_x..panel.name_x).contains(&x) {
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
                let right = self.panel(text, width, overlay).map_or(width, |p| p.x);
                let area = FRect::new(0.0, top, right, hit_y - top);
                draw_lyrics(canvas, view, shown.song, now_us, area)?;
            }
        }

        // The line notes reach.
        canvas.set_draw_color(Color::RGB(200, 200, 210));
        canvas.fill_rect(FRect::new(0.0, hit_y - 2.0, width, 2.0))?;

        self.draw_keyboard(canvas, &keyboard, hit_y, keys_h, &lit)?;
        self.draw_parts(canvas, text, overlay, width)?;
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
            }
        }
        Ok(())
    }

    fn draw_parts(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        overlay: &Overlay,
        width: f32,
    ) -> Result<(), sdl3::Error> {
        let Some(panel) = self.panel(text, width, overlay) else {
            return Ok(());
        };
        let small = text.small();
        canvas.set_blend_mode(BlendMode::Blend);
        canvas.set_draw_color(Color::RGBA(10, 10, 14, 200));
        canvas.fill_rect(FRect::new(panel.x, panel.y, panel.w, panel.h))?;
        canvas.set_blend_mode(BlendMode::None);

        let box_w = panel.mute_x - panel.play_x;
        let centred = |label: &str, column: f32| column + (box_w - small.width(label)) / 2.0;
        let text_y = |line: usize| panel.line_y(line) + 3.0;
        let heading = Color::RGB(140, 140, 150);
        for (label, x) in [
            ("Play", centred("Play", panel.play_x)),
            ("Mute", centred("Mute", panel.mute_x)),
            ("Part", panel.name_x),
        ] {
            small.draw(canvas, label, x, text_y(0), heading)?;
        }
        // Names longer than the list is wide are cut at its edge.
        let previous = canvas.clip_rect();
        canvas.set_clip_rect(sdl3::rect::Rect::new(
            panel.x as i32,
            panel.y as i32,
            (panel.w - Panel::PAD / 2.0).max(1.0) as u32,
            panel.h as u32,
        ));
        let side = (small.line_height() * 0.6).max(6.0);
        for (i, part) in overlay.parts.iter().enumerate() {
            let line = i + 1;
            let colour = match (part.played, part.muted) {
                (true, _) => Color::RGB(255, 220, 120),
                (false, false) => Color::RGB(170, 170, 180),
                (false, true) => Color::RGB(100, 100, 110),
            };
            if let Some(key) = part.key {
                let key = key.encode_utf8(&mut [0; 4]).to_owned();
                small.draw(canvas, &key, panel.x + Panel::PAD, text_y(line), colour)?;
            }
            let box_y = panel.line_y(line) + (panel.line_h - side) / 2.0;
            for (on, column, fill) in [
                (part.played, panel.play_x, Color::RGB(255, 220, 120)),
                (part.muted, panel.mute_x, Color::RGB(220, 100, 100)),
            ] {
                let rect = FRect::new(column + (box_w - side) / 2.0, box_y, side, side);
                if on {
                    canvas.set_draw_color(fill);
                    canvas.fill_rect(rect)?;
                }
                canvas.set_draw_color(Color::RGB(150, 150, 160));
                canvas.draw_rect(rect)?;
            }
            small.draw(canvas, &part.name, panel.name_x, text_y(line), colour)?;
        }
        canvas.set_clip_rect(previous);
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

        // The keys, small, under the title, where no note falls; shrunk together to fit a
        // narrow window.
        let small = text.small();
        let help: Vec<&str> = overlay.help.lines().take(Self::HELP_LINES).collect();
        let widest = help.iter().map(|l| small.width(l)).fold(0.0, f32::max);
        let scale = help_scale(widest, width - 16.0);
        for (i, line) in help.iter().enumerate() {
            let y = self.help_y() + i as f32 * self.help_line_h;
            small.draw_scaled(canvas, line, 8.0, y, Color::RGB(140, 140, 150), scale)?;
        }
        Ok(())
    }
}

/// How much lines `widest` pixels wide are shrunk to fit `room`: never grown.
fn help_scale(widest: f32, room: f32) -> f32 {
    if widest > room && widest > 0.0 {
        (room / widest).max(0.1)
    } else {
        1.0
    }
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
        let text = Text::debug();
        let overlay = overlay(3);
        let panel = screen.panel(&text, 1280.0, &overlay).expect("panel");
        let line = |l: usize| panel.line_y(l) + panel.line_h / 2.0;
        let hit = |x, y| screen.panel_hit(&text, 1280.0, &overlay, x, y);
        assert_eq!(hit(panel.play_x + 2.0, line(1)), Some(PanelHit::Play(0)));
        assert_eq!(hit(panel.mute_x + 2.0, line(1)), Some(PanelHit::Mute(0)));
        assert_eq!(
            hit(panel.name_x + 20.0, line(3)),
            Some(PanelHit::Play(2)),
            "the name"
        );
        assert_eq!(hit(panel.play_x + 2.0, line(0)), None, "heading");
        assert_eq!(hit(panel.play_x + 2.0, line(4)), None, "below");
        assert_eq!(hit(5.0, line(1)), None, "left of the list");
        assert_eq!(
            screen.panel_hit(&text, 1280.0, &Overlay::default(), panel.play_x, line(1)),
            None
        );
    }

    #[test]
    fn help_shrinks_to_fit_and_never_grows() {
        assert_eq!(help_scale(500.0, 1000.0), 1.0);
        assert_eq!(help_scale(1000.0, 500.0), 0.5);
        assert_eq!(help_scale(0.0, 500.0), 1.0);
    }
}
