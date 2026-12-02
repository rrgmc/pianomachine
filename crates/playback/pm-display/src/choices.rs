//! A small list to pick one thing from, drawn over the middle of the screen: the MIDI ports.
//!
//! Laid out by [`ChoiceLayout`], with no drawing, so a click is found from the same layout that
//! draws it. A list longer than the room scrolls to keep the selected line in view; the app only
//! keeps which line is selected.

use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FPoint, FRect, WindowCanvas};

use crate::text::Text;

/// A list to pick from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChoiceList {
    /// What is picked, as the heading says it.
    pub title: String,
    /// The lines, in order.
    pub items: Vec<String>,
    /// The line the arrows are on.
    pub selected: usize,
    /// The line chosen now, marked.
    pub current: Option<usize>,
    /// How to use it, dim at the bottom.
    pub hint: String,
    /// The lines a thin rule is drawn above, setting groups of lines apart.
    pub separators: Vec<usize>,
    /// The lines that title the group under them: drawn dim, never marked as selected. Whoever
    /// keeps the selection keeps it off them.
    pub headings: Vec<usize>,
}

/// What a click hit while a list is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChoiceHit {
    /// A line, by its index in the list.
    Item(usize),
    /// The list, but no line: the heading or the hint.
    Inside,
    /// Outside the list.
    Outside,
}

/// Where a list lies, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ChoiceLayout {
    pub rect: FRect,
    pub line_h: f32,
    /// The first line in view.
    pub first: usize,
    /// How many lines are in view.
    pub rows: usize,
}

/// Room around the list's text.
const PAD: f32 = 12.0;
/// The widest the list gets, as a share of the window.
const SHARE: f32 = 0.8;

impl ChoiceLayout {
    /// Lays `list` out over `area` (the falling area), its text in `text`.
    pub fn new(text: &Text, area: FRect, list: &ChoiceList) -> Self {
        let line_h = text.line_height() + 6.0;
        let small = text.small();
        let widest = list
            .items
            .iter()
            .map(|item| text.width(item) + text.width("\u{2022} "))
            .chain([text.width(&list.title), small.width(&list.hint)])
            .fold(0.0, f32::max);
        let w = (widest + 2.0 * PAD).min(area.w * SHARE);
        // Heading and hint around the lines.
        let chrome = line_h + small.line_height() + 3.0 * PAD;
        let room = ((area.h - chrome) / line_h).floor().max(1.0) as usize;
        let rows = list.items.len().min(room).max(1);
        let first = list
            .selected
            .saturating_sub(rows - 1)
            .min(list.items.len().saturating_sub(rows));
        let h = chrome + rows as f32 * line_h;
        let rect = FRect::new(
            area.x + (area.w - w) / 2.0,
            area.y + ((area.h - h) / 2.0).max(0.0),
            w,
            h,
        );
        Self {
            rect,
            line_h,
            first,
            rows,
        }
    }

    /// Top of line `row` of the lines in view.
    fn row_y(&self, row: usize) -> f32 {
        self.rect.y + PAD + self.line_h + PAD / 2.0 + row as f32 * self.line_h
    }

    /// What is at `(x, y)`.
    pub fn hit(&self, list: &ChoiceList, x: f32, y: f32) -> ChoiceHit {
        let r = self.rect;
        if !((r.x..=r.x + r.w).contains(&x) && (r.y..=r.y + r.h).contains(&y)) {
            return ChoiceHit::Outside;
        }
        let top = self.row_y(0);
        if y < top {
            return ChoiceHit::Inside;
        }
        let row = ((y - top) / self.line_h) as usize;
        let i = self.first + row;
        match row < self.rows && i < list.items.len() && !list.headings.contains(&i) {
            true => ChoiceHit::Item(i),
            false => ChoiceHit::Inside,
        }
    }

    /// Draws `list`.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        list: &ChoiceList,
    ) -> Result<(), sdl3::Error> {
        let r = self.rect;
        canvas.set_blend_mode(BlendMode::Blend);
        canvas.set_draw_color(Color::RGBA(14, 14, 20, 235));
        canvas.fill_rect(r)?;
        canvas.set_blend_mode(BlendMode::None);
        canvas.set_draw_color(Color::RGB(255, 220, 120));
        canvas.draw_rect(r)?;
        let previous = canvas.clip_rect();
        canvas.set_clip_rect(sdl3::rect::Rect::new(
            r.x as i32,
            r.y as i32,
            (r.w - PAD / 2.0).max(1.0) as u32,
            r.h as u32,
        ));
        text.draw(
            canvas,
            &list.title,
            r.x + PAD,
            r.y + PAD,
            Color::RGB(230, 230, 235),
        )?;
        let bullet = text.width("\u{2022} ");
        for row in 0..self.rows {
            let i = self.first + row;
            let Some(item) = list.items.get(i) else {
                break;
            };
            let y = self.row_y(row);
            if row > 0 && list.separators.contains(&i) {
                canvas.set_draw_color(Color::RGB(72, 72, 88));
                canvas.draw_line(FPoint::new(r.x + PAD, y), FPoint::new(r.x + r.w - PAD, y))?;
            }
            if list.headings.contains(&i) {
                text.draw(canvas, item, r.x + PAD, y + 3.0, Color::RGB(140, 140, 150))?;
                continue;
            }
            if i == list.selected {
                canvas.set_draw_color(Color::RGB(52, 52, 70));
                canvas.fill_rect(FRect::new(r.x + 2.0, y, r.w - 4.0, self.line_h))?;
            }
            let ink = if list.current == Some(i) {
                Color::RGB(255, 220, 120)
            } else {
                Color::RGB(200, 200, 210)
            };
            if list.current == Some(i) {
                text.draw(canvas, "\u{2022}", r.x + PAD, y + 3.0, ink)?;
            }
            text.draw(canvas, item, r.x + PAD + bullet, y + 3.0, ink)?;
        }
        let small = text.small();
        let hint_y = r.y + r.h - PAD - small.line_height();
        small.draw(
            canvas,
            &list.hint,
            r.x + PAD,
            hint_y,
            Color::RGB(140, 140, 150),
        )?;
        canvas.set_clip_rect(previous);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(items: usize, selected: usize) -> ChoiceList {
        ChoiceList {
            headings: Vec::new(),
            title: "MIDI output".into(),
            items: (0..items).map(|i| format!("Port {i}")).collect(),
            selected,
            current: Some(0),
            hint: "Up/Down  Enter  Esc".into(),
            separators: vec![1],
        }
    }

    #[test]
    fn a_click_finds_the_line() {
        let text = Text::debug();
        let list = list(3, 0);
        let area = FRect::new(0.0, 80.0, 1280.0, 500.0);
        let layout = ChoiceLayout::new(&text, area, &list);
        assert_eq!((layout.first, layout.rows), (0, 3));
        let x = layout.rect.x + 20.0;
        let mid = |row: usize| layout.row_y(row) + layout.line_h / 2.0;
        assert_eq!(layout.hit(&list, x, mid(0)), ChoiceHit::Item(0));
        assert_eq!(layout.hit(&list, x, mid(2)), ChoiceHit::Item(2));
        assert_eq!(layout.hit(&list, x, layout.rect.y + 4.0), ChoiceHit::Inside);
        assert_eq!(layout.hit(&list, x, mid(3)), ChoiceHit::Inside, "the hint");
        assert_eq!(layout.hit(&list, 2.0, mid(0)), ChoiceHit::Outside);

        let titled = ChoiceList {
            headings: vec![1],
            ..list
        };
        assert_eq!(
            layout.hit(&titled, x, mid(1)),
            ChoiceHit::Inside,
            "a heading is no line to pick"
        );
    }

    #[test]
    fn a_long_list_scrolls_to_the_selected_line() {
        let text = Text::debug();
        let area = FRect::new(0.0, 80.0, 1280.0, 200.0);
        let long = list(40, 30);
        let layout = ChoiceLayout::new(&text, area, &long);
        assert!(layout.rows < 40, "{}", layout.rows);
        assert!(layout.rect.h <= area.h, "{:?}", layout.rect);
        assert!((layout.first..layout.first + layout.rows).contains(&30));
        let x = layout.rect.x + 20.0;
        let last = layout.row_y(layout.rows - 1) + 2.0;
        assert_eq!(layout.hit(&long, x, last), ChoiceHit::Item(30));
    }
}
