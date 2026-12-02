//! The keys sheet: every key of the song screen, in sections, over the screen while it is open.
//!
//! Laid out by [`HelpLayout`], with no drawing, so a click is found from the same layout that
//! draws it and the layout is tested without a window. The sections flow down columns, as many
//! columns as the window's width holds; what does not fit goes on further pages, turned with the
//! arrows. A section starts a column rather than leave its heading alone at the bottom of one,
//! and a section carried on into the next column has its heading there again, marked as more.
//! The panel keeps one size on every page, so it does not jump as the pages turn.

use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FRect, WindowCanvas};

use crate::text::Text;

/// The keys sheet, as the app fills it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HelpSheet {
    /// The heading over the sheet.
    pub title: String,
    /// The sections, in order.
    pub sections: Vec<HelpSection>,
    /// The page shown, from 0; past the last, the last.
    pub page: usize,
    /// The language of the footer, which this crate words; the rest arrives already in it.
    pub locale: pm_locale::Locale,
}

/// One section of the sheet: a heading and its keys.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HelpSection {
    /// The heading.
    pub title: String,
    /// Each key, as `(keys, what they do)`.
    pub keys: Vec<(String, String)>,
}

/// One line of the sheet as laid out: a section's heading, or one of its keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HelpLine {
    /// Section `.0`'s heading; `.1` when the section carries on from the column before.
    Heading(usize, bool),
    /// Key `.1` of section `.0`.
    Key(usize, usize),
}

/// A line placed on a page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Placed {
    pub line: HelpLine,
    /// The column, from 0.
    pub column: usize,
    /// The row in the column, from 0.
    pub row: usize,
}

/// Where the sheet lies, in pixels, and what is on each page.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct HelpLayout {
    pub rect: FRect,
    pub line_h: f32,
    /// Width of a column, and of its keys before the words.
    pub column_w: f32,
    pub keys_w: f32,
    /// The lines of each page; at least one page.
    pub pages: Vec<Vec<Placed>>,
}

/// Room around the sheet's text.
const PAD: f32 = 14.0;
/// Room between the keys and what they do.
const KEYS_GAP: f32 = 12.0;
/// Room between columns.
const COLUMN_GAP: f32 = 28.0;
/// The most columns, however wide the window: past it the lines are too far to follow.
const MAX_COLUMNS: usize = 4;
/// The share of the area the sheet takes at most, each way.
const SHARE: f32 = 0.98;

impl HelpLayout {
    /// Lays `sheet` out over `area`, its keys and words in `text`, the heading and the footer
    /// too.
    pub fn new(text: &Text, area: FRect, sheet: &HelpSheet) -> Self {
        let more = crate::words::messages(sheet.locale).msg("help-more");
        let line_h = text.line_height() + 2.0;
        let keys_w = sheet
            .sections
            .iter()
            .flat_map(|s| &s.keys)
            .map(|(keys, _)| text.width(keys))
            .fold(0.0, f32::max);
        let words_w = sheet
            .sections
            .iter()
            .flat_map(|s| {
                s.keys
                    .iter()
                    .map(|(_, words)| text.width(words))
                    .chain([text.width(&s.title) + text.width(" ") + text.width(&more)])
            })
            .fold(0.0, f32::max);
        let max_w = (area.w * SHARE - 2.0 * PAD).max(1.0);
        let column_w = (keys_w + KEYS_GAP + words_w).min(max_w);
        let columns = (((max_w + COLUMN_GAP) / (column_w + COLUMN_GAP)).floor() as usize)
            .clamp(1, MAX_COLUMNS);
        // The heading over the columns, and the footer under them.
        let chrome = 2.0 * line_h + 3.0 * PAD;
        let room = (((area.h * SHARE - chrome) / line_h).floor() as usize).max(2);
        let pages = flow(sheet, columns, room);

        let used_columns = pages
            .iter()
            .flatten()
            .map(|p| p.column + 1)
            .max()
            .unwrap_or(1);
        let used_rows = pages.iter().flatten().map(|p| p.row + 1).max().unwrap_or(1);
        let words = crate::words::messages(sheet.locale);
        let footer_w = footer(words, pages.len(), 0).map_or(0.0, |f| text.small().width(&f));
        let w = (used_columns as f32 * column_w + (used_columns - 1) as f32 * COLUMN_GAP)
            .max(text.width(&sheet.title))
            .max(footer_w)
            + 2.0 * PAD;
        let h = chrome + used_rows as f32 * line_h;
        let rect = FRect::new(
            area.x + (area.w - w) / 2.0,
            area.y + ((area.h - h) / 2.0).max(0.0),
            w,
            h,
        );
        Self {
            rect,
            line_h,
            column_w,
            keys_w,
            pages,
        }
    }

    /// The page `page` shows: the last when it is past it.
    pub fn page(&self, page: usize) -> usize {
        page.min(self.pages.len() - 1)
    }

    /// Top left of `placed`.
    fn at(&self, placed: &Placed) -> (f32, f32) {
        let x = self.rect.x + PAD + placed.column as f32 * (self.column_w + COLUMN_GAP);
        let y = self.rect.y + PAD + self.line_h + PAD + placed.row as f32 * self.line_h;
        (x, y)
    }

    /// Whether `(x, y)` is on the sheet.
    pub fn inside(&self, x: f32, y: f32) -> bool {
        let r = self.rect;
        (r.x..=r.x + r.w).contains(&x) && (r.y..=r.y + r.h).contains(&y)
    }

    /// Draws page `page` of `sheet`.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        sheet: &HelpSheet,
    ) -> Result<(), sdl3::Error> {
        let r = self.rect;
        canvas.set_blend_mode(BlendMode::Blend);
        canvas.set_draw_color(Color::RGBA(14, 14, 20, 242));
        canvas.fill_rect(r)?;
        canvas.set_blend_mode(BlendMode::None);
        let amber = Color::RGB(255, 220, 120);
        canvas.set_draw_color(amber);
        canvas.draw_rect(r)?;
        let previous = canvas.clip_rect();
        canvas.set_clip_rect(sdl3::rect::Rect::new(
            r.x as i32,
            r.y as i32,
            r.w.max(1.0) as u32,
            r.h.max(1.0) as u32,
        ));
        let white = Color::RGB(235, 235, 240);
        text.draw(canvas, &sheet.title, r.x + PAD, r.y + PAD, white)?;

        let page = self.page(sheet.page);
        for placed in &self.pages[page] {
            let (x, y) = self.at(placed);
            let y_text = y + 2.0;
            match placed.line {
                HelpLine::Heading(s, more) => {
                    let title = &sheet.sections[s].title;
                    text.draw(canvas, title, x, y_text, white)?;
                    if more {
                        let x = x + text.width(title) + text.width(" ");
                        let more = crate::words::messages(sheet.locale).msg("help-more");
                        text.draw(canvas, &more, x, y_text, Color::RGB(140, 140, 150))?;
                    }
                    canvas.set_draw_color(Color::RGB(90, 90, 110));
                    canvas.fill_rect(FRect::new(x, y + self.line_h - 3.0, self.column_w, 1.0))?;
                }
                HelpLine::Key(s, k) => {
                    let (keys, words) = &sheet.sections[s].keys[k];
                    text.draw(canvas, keys, x, y_text, amber)?;
                    let words_x = x + self.keys_w + KEYS_GAP;
                    text.draw(canvas, words, words_x, y_text, Color::RGB(200, 200, 210))?;
                }
            }
        }

        let words = crate::words::messages(sheet.locale);
        if let Some(footer) = footer(words, self.pages.len(), page) {
            let small = text.small();
            let y = r.y + r.h - PAD - small.line_height();
            small.draw(canvas, &footer, r.x + PAD, y, Color::RGB(150, 150, 160))?;
        }
        canvas.set_clip_rect(previous);
        Ok(())
    }
}

/// What the footer says on page `page` of `pages`.
fn footer(words: &pm_locale::Catalog, pages: usize, page: usize) -> Option<String> {
    Some(if pages > 1 {
        words
            .msg_with(
                "help-footer-pages",
                &[("page", (page + 1).into()), ("pages", pages.into())],
            )
            .into_owned()
    } else {
        words.msg("help-footer").into_owned()
    })
}

/// The fewest keys a section starts with at the bottom of a column, rather than in the next.
const MIN_KEYS: usize = 3;

/// Flows `sheet`'s lines down `columns` columns of `rows` rows a page, into pages: a blank row
/// before each section but a column's first, and a section started at the bottom of a column
/// only with [`MIN_KEYS`] of its keys under its heading (or all, when it has fewer).
fn flow(sheet: &HelpSheet, columns: usize, rows: usize) -> Vec<Vec<Placed>> {
    let mut pages = vec![Vec::new()];
    let (mut column, mut row) = (0, 0);
    let next_column = |column: &mut usize, row: &mut usize, pages: &mut Vec<Vec<Placed>>| {
        *row = 0;
        *column += 1;
        if *column == columns {
            *column = 0;
            pages.push(Vec::new());
        }
    };
    for (s, section) in sheet.sections.iter().enumerate() {
        if section.keys.is_empty() {
            continue;
        }
        let gap = usize::from(row > 0);
        // The heading and a few keys, or a column of its own.
        let start = 1 + section.keys.len().min(MIN_KEYS);
        if row > 0 && row + gap + start > rows {
            next_column(&mut column, &mut row, &mut pages);
        } else {
            row += gap;
        }
        let lines = std::iter::once(HelpLine::Heading(s, false))
            .chain((0..section.keys.len()).map(|k| HelpLine::Key(s, k)));
        // The section's keys in this column so far.
        let mut here = 0;
        for line in lines {
            // A key never carries on alone: with two left and room for one, both go on.
            let widow = match line {
                HelpLine::Key(_, k) => {
                    row + 1 == rows && section.keys.len() - k == 2 && here >= MIN_KEYS
                }
                HelpLine::Heading(..) => false,
            };
            if row == rows || widow {
                next_column(&mut column, &mut row, &mut pages);
                here = 0;
                let line = HelpLine::Heading(s, true);
                pages
                    .last_mut()
                    .expect("a page")
                    .push(Placed { line, column, row });
                row += 1;
            }
            pages
                .last_mut()
                .expect("a page")
                .push(Placed { line, column, row });
            row += 1;
            here += usize::from(matches!(line, HelpLine::Key(..)));
        }
    }
    pages
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(sizes: &[usize]) -> HelpSheet {
        HelpSheet {
            title: "Keys".into(),
            locale: pm_locale::Locale::English,
            sections: sizes
                .iter()
                .enumerate()
                .map(|(s, &n)| HelpSection {
                    title: format!("Section {s}"),
                    keys: (0..n)
                        .map(|k| (format!("K{k}"), format!("does {k}")))
                        .collect(),
                })
                .collect(),
            page: 0,
        }
    }

    #[test]
    fn sections_flow_down_columns_with_a_row_between_them() {
        let pages = flow(&sheet(&[2, 2]), 2, 10);
        assert_eq!(pages.len(), 1);
        let rows: Vec<(usize, usize)> = pages[0].iter().map(|p| (p.column, p.row)).collect();
        assert_eq!(rows, [(0, 0), (0, 1), (0, 2), (0, 4), (0, 5), (0, 6)]);
    }

    #[test]
    fn a_heading_is_never_last_in_a_column() {
        // Section 1 would start on row 4 of 5: its heading moves to the next column.
        let pages = flow(&sheet(&[2, 2]), 2, 5);
        let heading = pages[0]
            .iter()
            .find(|p| p.line == HelpLine::Heading(1, false))
            .expect("heading");
        assert_eq!((heading.column, heading.row), (1, 0));
    }

    #[test]
    fn a_key_never_carries_on_alone() {
        // Seven keys and a heading in columns of seven rows: six would fit, leaving one over.
        let pages = flow(&sheet(&[7]), 2, 7);
        let second: Vec<HelpLine> = pages[0]
            .iter()
            .filter(|p| p.column == 1)
            .map(|p| p.line)
            .collect();
        assert_eq!(
            second,
            [
                HelpLine::Heading(0, true),
                HelpLine::Key(0, 5),
                HelpLine::Key(0, 6)
            ]
        );
    }

    #[test]
    fn what_does_not_fit_goes_on_another_page() {
        let pages = flow(&sheet(&[9, 9, 9]), 2, 6);
        assert!(pages.len() > 1, "{}", pages.len());
        let keys = pages
            .iter()
            .flatten()
            .filter(|p| matches!(p.line, HelpLine::Key(..)))
            .count();
        assert_eq!(keys, 27, "every key is on a page");
        for page in &pages {
            assert!(page.iter().all(|p| p.column < 2 && p.row < 6));
            // Every column starts with a heading, carried on or not.
            for first in page.iter().filter(|p| p.row == 0) {
                assert!(matches!(first.line, HelpLine::Heading(..)), "{first:?}");
            }
        }
        let more = pages
            .iter()
            .flatten()
            .filter(|p| p.line == HelpLine::Heading(0, true));
        assert_eq!(more.count(), 1, "section 0 carries on into a second column");
    }

    #[test]
    fn a_large_window_shows_it_all_on_one_page_and_a_small_one_pages_it() {
        let text = Text::debug();
        let sheet = sheet(&[5, 14, 8, 8, 5]);
        let large = HelpLayout::new(&text, FRect::new(0.0, 0.0, 1920.0, 1080.0), &sheet);
        assert_eq!(large.pages.len(), 1);
        assert!(
            large.rect.w <= 1920.0 && large.rect.h <= 1080.0,
            "{:?}",
            large.rect
        );
        let small = HelpLayout::new(&text, FRect::new(0.0, 0.0, 400.0, 300.0), &sheet);
        assert!(small.pages.len() > 1);
        assert!(small.rect.h <= 300.0, "{:?}", small.rect);
        assert_eq!(
            small.page(99),
            small.pages.len() - 1,
            "past the last, the last"
        );
        let (cx, cy) = (small.rect.x + 4.0, small.rect.y + 4.0);
        assert!(small.inside(cx, cy));
        assert!(!small.inside(small.rect.x - 4.0, cy));
    }
}
