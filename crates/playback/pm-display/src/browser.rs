//! The song browser: a search line over one list of songs.
//!
//! This module only lays out and draws; which songs match and which is selected is the app's.
//! [`BrowserLayout`] is pure arithmetic, so a click can be mapped to a row without drawing.

use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FRect, WindowCanvas};

use crate::choices::{ChoiceHit, ChoiceLayout, ChoiceList};
use crate::text::Text;

/// One song as the browser lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserRow {
    /// The title, drawn bright.
    pub title: String,
    /// Artist and package, drawn dim after the title.
    pub detail: String,
    /// Why the song does not play, if it was checked and does not: the row is drawn dimmed,
    /// marked unplayable, with the reason when it is selected.
    pub problem: Option<String>,
}

/// What the browser shows this frame.
#[derive(Debug, Clone, Copy)]
pub struct BrowserView<'a> {
    /// What has been typed.
    pub query: &'a str,
    /// The rows in view, from the list's `first`.
    pub rows: &'a [BrowserRow],
    /// Which of `rows` is selected, if it is in view.
    pub selected: Option<usize>,
    /// A line at the bottom: how many songs match, and the keys.
    pub footer: &'a str,
    /// Problems and notices, drawn over the bottom of the list.
    pub messages: &'a [String],
    /// The language of what this crate words: the search hint and the unplayable mark. The rest
    /// arrives already in it.
    pub locale: pm_locale::Locale,
    /// A list to pick from, over the middle of the browser, if one is open.
    pub choices: Option<&'a ChoiceList>,
    /// Points to pixels, and whether the screen is touched.
    pub scale: crate::ui::Scale,
}

/// Where the browser's parts lie in a frame, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrowserLayout {
    width: f32,
    line_h: f32,
    search_y: f32,
    list_y: f32,
    row_h: f32,
    /// How many rows fit.
    pub rows: usize,
    footer_y: f32,
}

impl BrowserLayout {
    const MARGIN: f32 = 24.0;

    /// The layout of a `width` × `height` frame with lines `line_h` high.
    pub fn new(width: f32, height: f32, line_h: f32) -> Self {
        let search_y = Self::MARGIN + line_h + 16.0;
        let list_y = search_y + line_h + 28.0;
        let row_h = line_h + 14.0;
        let footer_y = height - Self::MARGIN - line_h;
        let rows = ((footer_y - 12.0 - list_y) / row_h).max(1.0) as usize;
        Self {
            width,
            line_h,
            search_y,
            list_y,
            row_h,
            rows,
            footer_y,
        }
    }

    /// The height of a row, in pixels.
    pub fn row_height(&self) -> f32 {
        self.row_h
    }

    /// The row in view at height `y`, counted from the first in view.
    pub fn row_at(&self, y: f32) -> Option<usize> {
        if y < self.list_y {
            return None;
        }
        let row = ((y - self.list_y) / self.row_h) as usize;
        (row < self.rows).then_some(row)
    }

    /// Whether height `y` is on the search box, which a tap on a touch screen opens the on-screen
    /// keyboard for.
    pub fn on_search(&self, y: f32) -> bool {
        let search = self.search_rect();
        y >= search.y && y < search.y + search.h
    }

    fn search_rect(&self) -> FRect {
        FRect::new(
            Self::MARGIN - 8.0,
            self.search_y - 8.0,
            self.width - 2.0 * Self::MARGIN + 16.0,
            self.line_h + 16.0,
        )
    }

    fn row_rect(&self, row: usize) -> FRect {
        FRect::new(
            Self::MARGIN - 8.0,
            self.list_y + row as f32 * self.row_h,
            self.width - 2.0 * Self::MARGIN + 16.0,
            self.row_h,
        )
    }
}

/// Draws the browser into `canvas`, which is cleared first.
pub fn draw_browser(
    canvas: &mut WindowCanvas,
    text: &Text,
    layout: &BrowserLayout,
    view: &BrowserView,
) -> Result<(), sdl3::Error> {
    let m = BrowserLayout::MARGIN;
    canvas.set_draw_color(Color::RGB(18, 18, 24));
    canvas.clear();

    let words = crate::words::messages(view.locale);
    // The product's name, which is not translated.
    text.draw(canvas, "PianoMachine", m, m, Color::RGB(230, 230, 235))?;

    // The search line, with a caret after what has been typed.
    canvas.set_draw_color(Color::RGB(34, 34, 44));
    canvas.fill_rect(layout.search_rect())?;
    if view.query.is_empty() {
        text.draw(
            canvas,
            &words.msg("browser-search-hint"),
            m + 8.0,
            layout.search_y,
            Color::RGB(110, 110, 120),
        )?;
    } else {
        text.draw(
            canvas,
            view.query,
            m,
            layout.search_y,
            Color::RGB(230, 230, 235),
        )?;
    }
    let caret_x = m + text.width(view.query) + 2.0;
    canvas.set_draw_color(Color::RGB(255, 220, 120));
    canvas.fill_rect(FRect::new(caret_x, layout.search_y, 2.0, layout.line_h))?;

    for (i, row) in view.rows.iter().enumerate().take(layout.rows) {
        let rect = layout.row_rect(i);
        let selected = view.selected == Some(i);
        if selected {
            canvas.set_draw_color(Color::RGB(52, 52, 70));
            canvas.fill_rect(rect)?;
        }
        let y = rect.y + 7.0;
        let title = match (selected, row.problem.is_some()) {
            (true, false) => Color::RGB(255, 220, 120),
            (false, false) => Color::RGB(230, 230, 235),
            (true, true) => Color::RGB(170, 150, 120),
            (false, true) => Color::RGB(110, 110, 120),
        };
        text.draw(canvas, &row.title, m, y, title)?;
        let mut x = m + text.width(&row.title) + 24.0;
        if !row.detail.is_empty() {
            let detail = if row.problem.is_some() {
                Color::RGB(85, 85, 98)
            } else {
                Color::RGB(130, 130, 145)
            };
            text.draw(canvas, &row.detail, x, y, detail)?;
            x += text.width(&row.detail) + 24.0;
        }
        if let Some(problem) = &row.problem {
            let mark = if selected {
                words.msg_with(
                    "browser-unplayable-why",
                    &[("problem", problem.as_str().into())],
                )
            } else {
                words.msg("browser-unplayable")
            };
            text.draw(canvas, &mark, x, y, Color::RGB(220, 120, 100))?;
        }
    }

    if !view.messages.is_empty() {
        let h = view.messages.len() as f32 * (layout.line_h + 6.0) + 16.0;
        let y = layout.footer_y - 12.0 - h;
        canvas.set_blend_mode(BlendMode::Blend);
        canvas.set_draw_color(Color::RGBA(10, 10, 14, 230));
        canvas.fill_rect(FRect::new(m - 8.0, y, layout.width - 2.0 * m + 16.0, h))?;
        canvas.set_blend_mode(BlendMode::None);
        for (i, line) in view.messages.iter().enumerate() {
            let line_y = y + 8.0 + i as f32 * (layout.line_h + 6.0);
            text.draw(canvas, line, m, line_y, Color::RGB(255, 170, 120))?;
        }
    }

    text.draw(
        canvas,
        view.footer,
        m,
        layout.footer_y,
        Color::RGB(140, 140, 150),
    )?;
    if let Some(list) = view.choices {
        let (w, h) = canvas.output_size()?;
        let area = FRect::new(0.0, 0.0, w as f32, h as f32);
        ChoiceLayout::new(text, area, list, view.scale).draw(canvas, text, list)?;
    }
    Ok(())
}

/// What a click at `(x, y)` hits of `list`, drawn over the browser in a frame `size` (width,
/// height) at `scale` whose text is drawn with `text`.
pub fn browser_choice_hit(
    text: &Text,
    (size, scale): ((f32, f32), crate::ui::Scale),
    list: &ChoiceList,
    x: f32,
    y: f32,
) -> ChoiceHit {
    let area = FRect::new(0.0, 0.0, size.0, size.1);
    ChoiceLayout::new(text, area, list, scale).hit(list, x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_finds_the_row_under_it() {
        let layout = BrowserLayout::new(1280.0, 720.0, 20.0);
        assert!(layout.rows > 10, "{layout:?}");
        let row = layout.row_rect(3);
        assert_eq!(layout.row_at(row.y + 1.0), Some(3));
        assert_eq!(layout.row_at(row.y + row.h - 1.0), Some(3));
        assert_eq!(layout.row_at(layout.search_y), None);
        assert_eq!(layout.row_at(layout.footer_y + 5.0), None);
        assert!(layout.on_search(layout.search_y));
        assert!(!layout.on_search(row.y + 1.0));
    }
}
