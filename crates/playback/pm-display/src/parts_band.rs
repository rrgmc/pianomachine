//! The parts band: a strip across the top of the Stage with a thin row per part of the song, to
//! find which part plays what one hears while the Stage still shows.
//!
//! A row has the part's light, its picture and name, the badge of the lane it is on, and its notes
//! over the last [`PAST_US`] and the next [`AHEAD_US`], scrolling right to left toward a *now*
//! line. It is not a piano roll: a note is a short dash as long as the note, set higher or lower
//! in its row by its pitch within the part's own range, so a tune still rises and falls, a pad
//! holds and a drum part ticks.
//!
//! **Its height is capped** at [`SHARE`] of the Stage, and a song of many parts takes columns
//! first ([`BandShape::of`]): one column of rows while they fit, then two, then three; then the
//! rows thin down to a line of text; only then does it scroll.

use std::cell::{Cell, RefCell};

use pm_song::Song;
use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FRect, WindowCanvas};

use crate::color::{Rgb, shade};
use crate::lane::Letter;
use crate::screen::PartLine;
use crate::text::Text;
use crate::ui::{Align, Layer, Scale, Shapes, Size, Style, theme};
use crate::view::{SPOTLIGHT_FADE, rgb};

/// How far back a row shows, in microseconds: enough to see what just played.
pub const PAST_US: u64 = 1_500_000;

/// How far ahead a row shows, in microseconds: enough to see a part about to come in.
pub const AHEAD_US: u64 = 6_000_000;

/// The most of the Stage's height the band takes.
pub const SHARE: f32 = 0.25;

/// The most columns of rows the band stands side by side.
pub const MAX_COLUMNS: usize = 3;

/// A row's height when there is room, in lines of small text.
const ROW_LINES: f32 = 1.35;

/// The narrowest a column gets, in lines of small text: room for a name and a timeline.
const COLUMN_LINES: f32 = 20.0;

/// The room above the first row and under the last, in points.
const PAD_PT: f32 = 4.0;

/// The room between two columns, in points.
const COLUMN_GAP_PT: f32 = 12.0;

/// The band's background: All parts' warm dark, so it reads as a small All parts and never as a
/// lane of the Stage.
const BACK: Rgb = (29, 27, 22);

/// A row's background behind the part under the parts list's cursor.
const CURSOR_BACK: Rgb = (44, 46, 72);

/// The frame of the row of the part under the cursor.
const CURSOR_FRAME: Rgb = (150, 150, 235);

/// The frame of the row of a part soloed, or held to sound alone: the Solo color.
const HELD_FRAME: Rgb = (110, 190, 250);

/// A light that is off.
const LIGHT_OFF: Rgb = (70, 66, 58);

/// How a band of rows is laid out: how many columns, how many rows each holds and shows, and how
/// tall a row is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BandShape {
    /// The columns of rows, side by side.
    pub columns: usize,
    /// The rows each column holds, the last perhaps fewer.
    pub rows: usize,
    /// The rows each column shows at once: fewer than [`BandShape::rows`] when the band scrolls.
    pub shown: usize,
    /// A row's height, in pixels.
    pub row_h: f32,
    /// The room above the first row and under the last, in pixels.
    pub pad: f32,
}

impl BandShape {
    /// How the rows of `count` parts stand in a band over a stage `(width, height)` in pixels,
    /// small text `line_h` pixels tall, at `scale`: in one column at [a comfortable
    /// height](ROW_LINES) while they fit under [`SHARE`] of the stage, then in two or three
    /// columns ([`MAX_COLUMNS`], each at least [`COLUMN_LINES`] wide), then in rows thinner down
    /// to a line of text, and only then scrolling. `None` for no part.
    #[must_use]
    pub fn of(
        count: usize,
        (width, height): (f32, f32),
        line_h: f32,
        scale: Scale,
    ) -> Option<Self> {
        if count == 0 || line_h <= 0.0 {
            return None;
        }
        let pad = scale.pt(PAD_PT).round();
        let least = line_h.ceil();
        let room = (height * SHARE - 2.0 * pad).max(least);
        let natural = (line_h * ROW_LINES).round().max(least);
        let most_columns =
            ((width / (line_h * COLUMN_LINES)).floor() as usize).clamp(1, MAX_COLUMNS);
        let rows_of = |columns: usize| count.div_ceil(columns);
        if let Some(columns) =
            (1..=most_columns).find(|&columns| rows_of(columns) as f32 * natural <= room)
        {
            let rows = rows_of(columns);
            return Some(Self {
                columns,
                rows,
                shown: rows,
                row_h: natural,
                pad,
            });
        }
        let columns = most_columns;
        let rows = rows_of(columns);
        let thin = (room / rows as f32).floor();
        if thin >= least {
            return Some(Self {
                columns,
                rows,
                shown: rows,
                row_h: thin,
                pad,
            });
        }
        let shown = ((room / least).floor() as usize).clamp(1, rows);
        Some(Self {
            columns,
            rows,
            shown,
            row_h: least,
            pad,
        })
    }

    /// The band's height, in pixels.
    #[must_use]
    pub fn height(&self) -> f32 {
        self.shown as f32 * self.row_h + 2.0 * self.pad
    }

    /// How many rows the band can scroll past.
    #[must_use]
    pub fn most_scroll(&self) -> usize {
        self.rows - self.shown
    }
}

/// What a frame of the band draws.
#[derive(Debug, Clone, Copy)]
pub struct BandView<'a> {
    /// The song.
    pub song: &'a Song,
    /// Each note's part, by note number, as [`pm_song::Parts::note_part`] has it.
    pub note_part: &'a [u8],
    /// The parts, by part number: their names, pictures, colors, lights, lanes and switches.
    pub parts: &'a [PartLine],
    /// The part under the parts list's cursor, whose row is framed.
    pub cursor: Option<usize>,
    /// The part held to sound alone, whose row is framed in the Solo color.
    pub held: Option<usize>,
    /// The parts picked out by a click on a part's number or a lane's letter, and how far the
    /// other parts are faded ([`crate::view::spotlight_strength`]): their rows' lines fade into
    /// the band as the Stage's notes do.
    pub spotlight: Option<(crate::view::Spotlit, f32)>,
    /// Where the song is, in microseconds.
    pub now_us: u64,
    /// Points to pixels.
    pub scale: Scale,
}

/// The parts band of one song: the parts it shows, each part's range of keys, and where the last
/// frame drew each row.
#[derive(Debug, Default)]
pub struct PartsBand {
    /// The parts with a row, in order: every part with a pitched note, drums left out, as they
    /// say little about which part plays a tune.
    rows: Vec<usize>,
    /// The lowest and highest key each part plays, by part number; `None` for a part with no note.
    ranges: Vec<Option<(u8, u8)>>,
    /// Where the last frame drew each row, in the window's pixels, and its part.
    spots: RefCell<Vec<(FRect, usize)>>,
    /// Where the last frame drew each row's lane box (its lane's badge, or an empty box for a
    /// part on none), in the window's pixels, and its part.
    boxes: RefCell<Vec<(FRect, usize)>>,
    /// The rows scrolled past, in every column.
    scroll: Cell<usize>,
}

impl PartsBand {
    /// The band of `song`, whose notes' parts `note_part` gives; `drums` says, by part number,
    /// which parts are drums (a kit, or an unpitched percussion program), which get no row.
    #[must_use]
    pub fn for_song(song: &Song, note_part: &[u8], drums: &[bool]) -> Self {
        let mut ranges: Vec<Option<(u8, u8)>> = vec![None; drums.len()];
        for (i, note) in song.notes.iter().enumerate() {
            let part = usize::from(note_part.get(i).copied().unwrap_or(pm_song::NO_PART));
            if note.drums || drums.get(part).copied().unwrap_or(true) {
                continue;
            }
            if let Some(range) = ranges.get_mut(part) {
                *range = Some(range.map_or((note.key, note.key), |(lo, hi)| {
                    (lo.min(note.key), hi.max(note.key))
                }));
            }
        }
        let rows = (0..ranges.len()).filter(|&p| ranges[p].is_some()).collect();
        Self {
            rows,
            ranges,
            spots: RefCell::default(),
            boxes: RefCell::default(),
            scroll: Cell::new(0),
        }
    }

    /// How many rows the band has: one per part it shows.
    #[must_use]
    pub fn count(&self) -> usize {
        self.rows.len()
    }

    /// The part whose row the last frame drew at `(x, y)`, in the window's pixels.
    #[must_use]
    pub fn hit(&self, x: f32, y: f32) -> Option<usize> {
        self.spots
            .borrow()
            .iter()
            .find(|(spot, _)| {
                x >= spot.x && x < spot.x + spot.w && y >= spot.y && y < spot.y + spot.h
            })
            .map(|&(_, part)| part)
    }

    /// The part whose lane box the last frame drew at `(x, y)`, in the window's pixels, and where
    /// the box is: a click there opens the list of lanes to put the part on.
    #[must_use]
    pub fn box_hit(&self, x: f32, y: f32) -> Option<(usize, FRect)> {
        // A little room around the box, as it is small.
        self.boxes
            .borrow()
            .iter()
            .find(|(b, _)| {
                let m = b.h * 0.25;
                x >= b.x - m && x < b.x + b.w + m && y >= b.y - m && y < b.y + b.h + m
            })
            .map(|&(b, part)| (part, b))
    }

    /// Scrolls the rows by `rows`, down for more, within what `shape` can scroll past.
    pub fn scroll_by(&self, rows: isize, shape: BandShape) {
        let most = shape.most_scroll() as isize;
        let at = (self.scroll.get() as isize + rows).clamp(0, most);
        self.scroll.set(at as usize);
    }

    /// Draws the band into `rect` of the window, laid out as `shape`.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        view: &BandView,
        rect: FRect,
        shape: BandShape,
    ) -> Result<(), sdl3::Error> {
        self.spots.borrow_mut().clear();
        self.boxes.borrow_mut().clear();
        let s = view.scale;
        canvas.set_draw_color(rgb(BACK));
        canvas.fill_rect(rect)?;
        let edge = s.pt(1.0).max(1.0).round();
        canvas.set_draw_color(rgb(theme::ACCENT));
        canvas.fill_rect(FRect::new(rect.x, rect.y + rect.h - edge, rect.w, edge))?;
        let scroll = self.scroll.get().min(shape.most_scroll());
        self.scroll.set(scroll);
        let notes = self.window_notes(view);
        let gap = s.pt(COLUMN_GAP_PT).round();
        let pad = s.pt(8.0).round();
        let columns = shape.columns.max(1);
        let column_w =
            ((rect.w - 2.0 * pad - gap * (columns - 1) as f32) / columns as f32).max(1.0);
        let top = rect.y + shape.pad;
        for column in 0..columns {
            let x = rect.x + pad + column as f32 * (column_w + gap);
            let mut now_x = None;
            for row in 0..shape.shown {
                let index = column * shape.rows + scroll + row;
                let Some(&part) = self.rows.get(index) else {
                    break;
                };
                if scroll + row >= shape.rows || part >= view.parts.len() {
                    break;
                }
                let at = FRect::new(x, top + row as f32 * shape.row_h, column_w, shape.row_h);
                now_x = Some(self.draw_row(canvas, text, view, (part, &notes[part]), at)?);
            }
            if let Some(now_x) = now_x {
                draw_now(canvas, now_x, (top, shape.shown as f32 * shape.row_h), s)?;
            }
        }
        if shape.most_scroll() > 0 {
            draw_scroll(canvas, rect, shape, scroll, s)?;
        }
        Ok(())
    }

    /// The notes of each part sounding within the window around `view`'s now, by part number:
    /// `(start_us, end_us, key)`.
    fn window_notes(&self, view: &BandView) -> Vec<Vec<(u64, u64, u8)>> {
        let mut notes = vec![Vec::new(); view.parts.len()];
        let from = view.now_us.saturating_sub(PAST_US);
        for (i, note) in view.song.notes_between(from, view.now_us + AHEAD_US) {
            let part = usize::from(view.note_part.get(i).copied().unwrap_or(pm_song::NO_PART));
            if let Some(list) = notes.get_mut(part) {
                list.push((note.start_us, note.end_us, note.key));
            }
        }
        notes
    }

    /// Draws the row of `part`, whose notes in the window are `notes`, in `at`; gives back where
    /// its *now* line stands.
    fn draw_row(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        view: &BandView,
        (part, notes): (usize, &[(u64, u64, u8)]),
        at: FRect,
    ) -> Result<f32, sdl3::Error> {
        let s = view.scale;
        let line = &view.parts[part];
        self.spots.borrow_mut().push((at, part));
        let font = text.small();
        let inset = s.pt(1.0).max(1.0);
        if view.cursor == Some(part) {
            canvas.set_draw_color(rgb(CURSOR_BACK));
            canvas.fill_rect(at)?;
        }
        let framed = if view.held == Some(part) || line.solo {
            Some(HELD_FRAME)
        } else if view.cursor == Some(part) {
            Some(CURSOR_FRAME)
        } else {
            None
        };
        if let Some(color) = framed {
            canvas.set_draw_color(rgb(color));
            canvas.draw_rect(FRect::new(at.x, at.y, at.w, at.h - inset))?;
        }
        let side = (at.h * 0.72)
            .round()
            .clamp(4.0, font.line_height().max(4.0));
        let mid = at.y + at.h / 2.0;
        let mut x = at.x + s.pt(4.0);
        // The light, lit while a note of the part sounds.
        let light = (side * 0.5).round().max(3.0);
        let lit = line.sounding.unwrap_or(false);
        let mut pen = Shapes::default();
        let light_color = if lit { line.icon_color } else { LIGHT_OFF };
        pen.rounded(
            FRect::new(x, mid - light / 2.0, light, light),
            light / 2.0,
            light_color,
        );
        pen.draw(canvas)?;
        x += light + s.pt(5.0);
        crate::pictures::kind(
            canvas,
            FRect::new(x, mid - side / 2.0, side, side),
            line.kind,
            line.icon_color,
        )?;
        x += side + s.pt(5.0);
        // The name, then the lane's badge, in what a column leaves before its timeline.
        let names_w = (at.w * 0.4).clamp(font.line_height() * 6.0, font.line_height() * 11.0);
        let badge = (at.h * 0.8).round().min(font.line_height());
        let timeline_x = at.x + names_w;
        let name_w = (timeline_x - x - badge - s.pt(8.0)).max(0.0);
        let active = !notes.is_empty();
        let quiet = line.muted || (!line.solo && view.parts.iter().any(|p| p.solo));
        let ink = if active && !quiet {
            theme::INK
        } else {
            theme::DIM
        };
        let name = crate::screen::fit_name(font, &line.name, name_w);
        font.draw(
            canvas,
            &name,
            x,
            (mid - font.line_height() / 2.0).round(),
            rgb(ink),
        )?;
        // The lane box: the lane's badge, or an empty box for a part on none; a click on it
        // opens the list of lanes to put the part on.
        let spot = FRect::new(
            timeline_x - badge - s.pt(6.0),
            (mid - badge / 2.0).round(),
            badge,
            badge,
        );
        self.boxes.borrow_mut().push((spot, part));
        match Letter::from_index(usize::from(line.lane)).filter(|_| line.played) {
            Some(letter) => crate::screen::draw_badge(canvas, font, spot, letter)?,
            // As the Lanes panel's chip of a part on no lane: a faint button with a dim dash.
            None => {
                let mut layer: Layer<()> = Layer::new(s, crate::ui::THEME);
                layer.button(spot, ("", None), Style::Mini, false, ());
                layer.label(spot, "\u{2013}", Size::Small, theme::DIM, Align::Center);
                layer.draw(canvas, text, None)?;
            }
        }
        // The timeline: the window, from PAST_US behind to AHEAD_US ahead.
        let timeline_w = (at.x + at.w - timeline_x).max(1.0);
        let window = (PAST_US + AHEAD_US) as f32;
        let now_x = timeline_x + timeline_w * PAST_US as f32 / window;
        let px_per_us = timeline_w / window;
        // A margin above and under the notes, so one row's lowest never meets the next's highest.
        let thick = (at.h * 0.18).round().max(2.0);
        let margin = (at.h * 0.14).round().max(inset);
        let room = (at.h - 2.0 * margin - thick).max(0.0);
        let (lo, hi) = self.ranges.get(part).copied().flatten().unwrap_or((60, 60));
        let color = line.icon_color;
        let (bright, dark) = if quiet {
            (shade(color, 0.45), shade(color, 0.3))
        } else {
            (color, shade(color, 0.45))
        };
        // While another part is picked out, this one's lines fade into the band.
        let fade = view
            .spotlight
            .filter(|(lit, _)| !lit.lights(part))
            .map_or(0.0, |(_, strength)| strength * SPOTLIGHT_FADE);
        let (bright, dark) = (toward(bright, BACK, fade), toward(dark, BACK, fade));
        let least = s.pt(2.0).max(2.0);
        canvas.set_blend_mode(BlendMode::None);
        for &(start, end, key) in notes {
            let x0 = now_x + (start as f32 - view.now_us as f32) * px_per_us;
            let x1 = now_x + (end as f32 - view.now_us as f32) * px_per_us;
            let (x0, x1) = (x0.max(timeline_x), x1.max(x0 + least).min(at.x + at.w));
            if x1 <= x0 {
                continue;
            }
            let height = if hi > lo {
                f32::from(key.saturating_sub(lo)) / f32::from(hi - lo)
            } else {
                0.5
            };
            let y = at.y + margin + (1.0 - height) * room;
            let past = end <= view.now_us;
            canvas.set_draw_color(rgb(if past { dark } else { bright }));
            canvas.fill_rect(FRect::new(x0.round(), y.round(), (x1 - x0).max(1.0), thick))?;
        }
        Ok(now_x)
    }
}

/// `color` moved `t` (0 to 1) of the way to `to`.
fn toward(color: Rgb, to: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let mix = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8;
    (mix(color.0, to.0), mix(color.1, to.1), mix(color.2, to.2))
}

/// Draws the *now* line at `x`, dashed in the hit line's green, from `top` down `height` pixels.
fn draw_now(
    canvas: &mut WindowCanvas,
    x: f32,
    (top, height): (f32, f32),
    s: Scale,
) -> Result<(), sdl3::Error> {
    let (dash, gap) = (s.pt(3.0).max(2.0), s.pt(2.0).max(1.0));
    let width = s.pt(1.0).max(1.0).round();
    let (r, g, b) = theme::NOW;
    canvas.set_draw_color(Color::RGB(r, g, b));
    let mut y = top;
    while y < top + height {
        let h = dash.min(top + height - y);
        canvas.fill_rect(FRect::new(x.round(), y, width, h))?;
        y += dash + gap;
    }
    Ok(())
}

/// Draws where a band that scrolls is: a thin bar at its right edge, its thumb where the rows
/// shown stand among all of them.
fn draw_scroll(
    canvas: &mut WindowCanvas,
    rect: FRect,
    shape: BandShape,
    scroll: usize,
    s: Scale,
) -> Result<(), sdl3::Error> {
    let w = s.pt(3.0).max(2.0).round();
    let track = FRect::new(
        rect.x + rect.w - w - s.pt(2.0),
        rect.y + shape.pad,
        w,
        rect.h - 2.0 * shape.pad,
    );
    canvas.set_draw_color(rgb(LIGHT_OFF));
    canvas.fill_rect(track)?;
    let share = shape.shown as f32 / shape.rows as f32;
    let thumb_h = (track.h * share).max(w * 2.0);
    let at = scroll as f32 / shape.most_scroll().max(1) as f32;
    canvas.set_draw_color(rgb(theme::DIM));
    canvas.fill_rect(FRect::new(
        track.x,
        track.y + (track.h - thumb_h) * at,
        w,
        thumb_h,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINE: f32 = 16.0;

    fn shape(count: usize, size: (f32, f32)) -> BandShape {
        BandShape::of(count, size, LINE, Scale::default()).unwrap()
    }

    #[test]
    fn a_faded_line_moves_toward_the_band() {
        let color = (200, 100, 50);
        assert_eq!(toward(color, BACK, 0.0), color);
        assert_eq!(toward(color, BACK, 1.0), BACK);
        let (r, g, b) = toward(color, BACK, SPOTLIGHT_FADE);
        assert!(r < 200 && r > BACK.0 && g < 100 && b < 50);
    }

    #[test]
    fn no_part_has_no_band() {
        assert_eq!(
            BandShape::of(0, (1920.0, 900.0), LINE, Scale::default()),
            None
        );
    }

    #[test]
    fn a_few_parts_stand_in_one_column_at_full_height() {
        let band = shape(6, (1920.0, 900.0));
        assert_eq!((band.columns, band.rows, band.shown), (1, 6, 6));
        assert_eq!(band.row_h, (LINE * ROW_LINES).round());
    }

    #[test]
    fn many_parts_take_columns_before_thinner_rows() {
        // A quarter of 900 holds 10 rows of 22: sixteen parts take two columns of eight.
        let band = shape(16, (1920.0, 900.0));
        assert_eq!((band.columns, band.rows, band.shown), (2, 8, 8));
        assert_eq!(band.row_h, (LINE * ROW_LINES).round());
    }

    #[test]
    fn past_the_most_columns_the_rows_thin_down() {
        // Three columns of twelve at 22 would be 264, past the room: the rows thin instead.
        let band = shape(36, (1920.0, 900.0));
        assert_eq!((band.columns, band.rows, band.shown), (3, 12, 12));
        assert!(band.row_h < (LINE * ROW_LINES).round() && band.row_h >= LINE);
        assert!(band.height() <= 900.0 * SHARE + 0.5);
    }

    #[test]
    fn a_narrow_stage_keeps_fewer_columns() {
        // 600 pixels hold one column of 20 lines of 16 (320): sixteen parts thin, then scroll.
        let band = shape(16, (600.0, 600.0));
        assert_eq!(band.columns, 1);
        assert!(band.shown < band.rows);
        assert!(band.height() <= 600.0 * SHARE + 0.5);
    }

    #[test]
    fn the_band_never_takes_more_than_its_share() {
        for count in 1..=64 {
            for size in [
                (1920.0, 900.0),
                (1366.0, 600.0),
                (800.0, 1000.0),
                (2560.0, 1300.0),
            ] {
                let band = shape(count, size);
                let most = (size.1 * SHARE).max(LINE.ceil() + 2.0 * band.pad);
                assert!(band.height() <= most + 0.5, "{count} parts in {size:?}");
                assert!(
                    band.columns * band.rows >= count,
                    "{count} parts in {size:?}"
                );
            }
        }
    }

    #[test]
    fn scrolling_stays_within_the_rows() {
        let band = PartsBand::default();
        let shape = shape(40, (700.0, 400.0));
        band.scroll_by(100, shape);
        assert_eq!(band.scroll.get(), shape.most_scroll());
        band.scroll_by(-1000, shape);
        assert_eq!(band.scroll.get(), 0);
    }
}
