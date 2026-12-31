//! The Licenses page: what the app carries that others made, and the license each comes under,
//! which asks that its text goes with every copy. It covers either screen while it is open.
//!
//! A row for each text, closed, with the names it is for; one is open at a time, its text under
//! its row, which stays at the top while the text scrolls. The texts together are some 300 KB:
//! only the open one is broken into lines, once for a width, and only the lines in sight are laid
//! out and drawn.
//!
//! `tools/licenses/licenses.py` collects the texts into `assets/licenses.txt`, and CI checks that
//! they are up to date. The recommended sound bank, which the app downloads and does not carry,
//! is credited here in the app's own words.

use sdl3::render::{FRect, WindowCanvas};
use sm_locale::Locale;

use crate::text::Text;
use crate::ui::{self, Align, Glyph, Kind, Layer, Scale, Size, Style, theme};

/// The texts: parts divided by [`SEPARATOR`], each a line of names, an empty line and the text.
/// The app's own is the first.
const TEXTS: &str = include_str!("../assets/licenses.txt");
/// What stands between two parts of [`TEXTS`].
const SEPARATOR: &str = "\n\n%%\n\n";
/// How many names a row shows before it only counts the rest.
const NAMES_SHOWN: usize = 3;
/// A line at least this long was broken to fit a page, so the next line goes on with it.
const FULL_LINE: usize = 55;
/// A paragraph at least this wide may be one broken to fit a narrower page than that.
const NARROW_PAGE: usize = 45;
/// The widest the page's column gets, in points, so a line stays easy to read on a wide window.
const WIDTH_PT: f32 = 760.0;
/// How many lines of an open text an arrow key moves.
const STEP_LINES: f32 = 3.0;

/// What a click on the page hits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LicensesHit {
    /// Closes the page.
    Close,
    /// Opens a row's text, by the row's place, or closes it.
    Entry(usize),
}

/// One row: a text and what it is for.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    /// The row's words: the first names, and how many more.
    title: String,
    /// Every name, when the title does not say them all.
    names: Option<String>,
    /// The text, its lines whole ([`unwrapped`]).
    text: String,
}

impl Entry {
    fn new(names: &str, text: &str) -> Self {
        let all: Vec<&str> = names.split(", ").collect();
        let shown = all.len().min(NAMES_SHOWN);
        let more = all.len() - shown;
        let title = all[..shown].join(", ");
        Self {
            title: match more {
                0 => title,
                _ => format!("{title} +{more}"),
            },
            names: (more > 0).then(|| names.to_owned()),
            text: unwrapped(text),
        }
    }
}

/// The words that change with the width: broken into lines once, and kept until the width, the
/// text's size or the open row changes.
#[derive(Debug, Clone, Default, PartialEq)]
struct Lines {
    /// The width, the line height and the open row they were broken for.
    of: Option<(f32, f32, Option<usize>)>,
    /// What the page is, over the first row.
    about: Vec<String>,
    /// The open row's names and text, and how many of its first lines are the names.
    open: Vec<String>,
    names: usize,
}

/// The page, as the app holds it while it is open.
#[derive(Debug, Clone)]
pub struct LicensesPage {
    title: String,
    about: String,
    entries: Vec<Entry>,
    /// The row whose text is open.
    open: Option<usize>,
    /// The row the arrow keys are on, once one was pressed.
    cursor: Option<usize>,
    /// How far the rows are scrolled up, in pixels.
    scroll: f32,
    lines: Lines,
}

/// Where the page's pieces are, in the window's pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Place {
    scale: Scale,
    header: FRect,
    /// Where the rows show, under the header.
    body: FRect,
    row_h: f32,
    gap: f32,
    pad: f32,
    line_h: f32,
}

impl Place {
    fn new(text: &Text, scale: Scale, room: FRect) -> Self {
        let pad = scale.pt(14.0);
        let width = scale.pt(WIDTH_PT).min(room.w);
        let x = room.x + ((room.w - width) / 2.0).floor();
        let inner = (width - 2.0 * pad).max(1.0);
        let header = FRect::new(x + pad, room.y + pad / 2.0, inner, scale.target());
        let top = header.y + header.h + scale.pt(6.0);
        Self {
            scale,
            header,
            body: FRect::new(x + pad, top, inner, (room.y + room.h - top).max(1.0)),
            row_h: scale
                .target()
                .max(text.small().line_height() + scale.pt(12.0)),
            gap: scale.pt(6.0),
            pad,
            line_h: text.small().line_height(),
        }
    }
}

impl LicensesPage {
    /// The page in `locale`, every row closed. `keys` puts the arrows' mark on the first row at
    /// once, for a television's remote.
    #[must_use]
    pub fn new(locale: Locale, keys: bool) -> Self {
        let words = crate::words::messages(locale);
        let w = |id: &str| words.msg(id).into_owned();
        let mut entries: Vec<Entry> = parts()
            .map(|(names, text)| Entry::new(names, text))
            .collect();
        // The bank the app downloads, after the app itself.
        entries.insert(
            1.min(entries.len()),
            Entry {
                title: w("licenses-bank"),
                names: None,
                text: [
                    "licenses-bank-author",
                    "licenses-bank-license",
                    "licenses-bank-address",
                    "licenses-bank-apart",
                ]
                .map(w)
                .join("\n"),
            },
        );
        Self {
            title: w("licenses-title"),
            about: w("licenses-about"),
            entries,
            open: None,
            cursor: keys.then_some(0),
            scroll: 0.0,
            lines: Lines::default(),
        }
    }

    /// Breaks the words into lines for the page in `room`, unless they are, and holds the scroll
    /// to the rows. Everything that asks where a piece of the page is goes through here.
    fn settle(&mut self, text: &Text, scale: Scale, room: FRect) -> Place {
        let at = Place::new(text, scale, room);
        let width = at.body.w - 2.0 * at.pad;
        let of = Some((width, at.line_h, self.open));
        if self.lines.of != of {
            let small = text.small();
            let mut open = Vec::new();
            let mut names = 0;
            if let Some(entry) = self.open.and_then(|i| self.entries.get(i)) {
                if let Some(all) = &entry.names {
                    open.extend(ui::wrap(small, all, width));
                    names = open.len();
                    open.push(String::new());
                }
                for line in entry.text.lines() {
                    match line.is_empty() {
                        true => open.push(String::new()),
                        false => open.extend(ui::wrap(small, line, width)),
                    }
                }
            }
            self.lines = Lines {
                of,
                about: ui::wrap(small, &self.about, at.body.w),
                open,
                names,
            };
        }
        self.scroll = self.scroll.clamp(0.0, self.most(&at));
        at
    }

    /// The top of row `index`, from the top of all the rows.
    fn top_of(&self, at: &Place, index: usize) -> f32 {
        let about = self.lines.about.len() as f32 * at.line_h + at.pad;
        let text = match self.open {
            Some(open) if open < index => self.text_h(at),
            _ => 0.0,
        };
        about + index as f32 * (at.row_h + at.gap) + text
    }

    /// The height of the open row's text under it.
    fn text_h(&self, at: &Place) -> f32 {
        self.lines.open.len() as f32 * at.line_h + at.pad
    }

    /// The height of all the rows, with room under the last.
    fn content_h(&self, at: &Place) -> f32 {
        self.top_of(at, self.entries.len()) + at.pad
    }

    /// The furthest the rows scroll.
    fn most(&self, at: &Place) -> f32 {
        (self.content_h(at) - at.body.h).max(0.0)
    }

    /// Where row `index` is drawn, from the top of the body: the open one stays at the top while
    /// its text scrolls under it.
    fn row_y(&self, at: &Place, index: usize) -> f32 {
        let y = self.top_of(at, index) - self.scroll;
        if self.open == Some(index) {
            y.max(0.0_f32.min(y + self.text_h(at)))
        } else {
            y
        }
    }

    /// The page laid out in `room`: its frame, and the rows and lines in sight.
    fn lay_out(
        &mut self,
        text: &Text,
        scale: Scale,
        room: FRect,
    ) -> (Place, Layer<LicensesHit>, Layer<LicensesHit>) {
        let at = self.settle(text, scale, room);
        let s = scale;
        let mut chrome = Layer::new(s, ui::THEME);
        let side = s.target();
        chrome.label(
            FRect::new(
                at.header.x,
                at.header.y,
                at.header.w - side - s.gap(),
                at.header.h,
            ),
            &self.title,
            Size::Large,
            theme::INK,
            Align::Left,
        );
        chrome.button(
            FRect::new(at.header.x + at.header.w - side, at.header.y, side, side),
            ("", Some(Glyph::Close)),
            Style::Plain,
            false,
            LicensesHit::Close,
        );
        let most = self.most(&at);
        if most > 0.0 {
            let track = at.body.h - at.pad;
            let h = (track * at.body.h / self.content_h(&at)).max(s.pt(24.0));
            let y = at.body.y + (track - h) * self.scroll / most;
            let w = s.pt(4.0);
            let x = at.body.x + at.body.w + (at.pad - w) / 2.0;
            chrome.fill(FRect::new(x, y, w, h), theme::LINE, w / 2.0);
        }

        let mut rows = Layer::new(s, ui::THEME);
        let (x, w) = (at.body.x, at.body.w);
        let seen = |y: f32, h: f32| y + h > 0.0 && y < at.body.h;
        for (i, line) in self.lines.about.iter().enumerate() {
            let y = i as f32 * at.line_h - self.scroll;
            if seen(y, at.line_h) {
                let rect = FRect::new(x, at.body.y + y, w, at.line_h);
                rows.label(rect, line, Size::Small, theme::DIM, Align::Left);
            }
        }
        // The open text first, so its row covers the lines that scroll under it.
        if let Some(open) = self.open {
            let y = self.top_of(&at, open) - self.scroll;
            let h = at.row_h + self.text_h(&at);
            if seen(y, h) {
                let rect = FRect::new(x, at.body.y + y, w, h);
                rows.fill(rect, theme::STAGE, s.pt(10.0));
            }
            let top = y + at.row_h;
            // Straight to the first line in sight: a text has hundreds.
            let first = ((-top / at.line_h).floor().max(0.0)) as usize;
            for (i, line) in self.lines.open.iter().enumerate().skip(first) {
                let y = top + i as f32 * at.line_h;
                if y >= at.body.h {
                    break;
                }
                let rect = FRect::new(x + at.pad, at.body.y + y, w - 2.0 * at.pad, at.line_h);
                let color = match i < self.lines.names {
                    true => theme::ACCENT,
                    false => theme::INK,
                };
                // Already broken to the width: pushed as it is, with nothing to cut.
                rows.push(
                    rect,
                    Kind::Label {
                        text: line.clone(),
                        size: Size::Small,
                        color,
                        align: Align::Left,
                    },
                    None,
                );
            }
        }
        for (i, entry) in self.entries.iter().enumerate() {
            let y = self.row_y(&at, i);
            if !seen(y, at.row_h) {
                continue;
            }
            let rect = FRect::new(x, at.body.y + y, w, at.row_h);
            let open = self.open == Some(i);
            if open {
                // Square, over the text's corners and the lines that pass behind.
                rows.fill(rect, theme::PANEL, 0.0);
            }
            rows.push(
                rect,
                Kind::Fill {
                    color: theme::STAGE,
                    radius: s.pt(10.0),
                },
                Some(LicensesHit::Entry(i)),
            );
            let mark = s.pt(14.0);
            rows.push(
                FRect::new(
                    rect.x + at.pad,
                    rect.y + (at.row_h - mark) / 2.0,
                    mark,
                    mark,
                ),
                Kind::Picture {
                    glyph: match open {
                        true => Glyph::ChevronDown,
                        false => Glyph::ChevronRight,
                    },
                    color: if open { theme::INK } else { theme::DIM },
                },
                None,
            );
            let words = rect.x + at.pad + mark + s.pt(8.0);
            rows.label(
                FRect::new(words, rect.y, rect.x + rect.w - at.pad - words, at.row_h),
                &entry.title,
                Size::Small,
                if open { theme::ACCENT } else { theme::INK },
                Align::Left,
            );
        }
        (at, chrome, rows)
    }

    /// Draws the page in `room`, the window less its safe area, over a window cleared to the
    /// page's own color.
    pub fn draw(
        &mut self,
        canvas: &mut WindowCanvas,
        text: &Text,
        scale: Scale,
        room: FRect,
        pointer: Option<(f32, f32)>,
    ) -> Result<(), sdl3::Error> {
        let (at, chrome, rows) = self.lay_out(text, scale, room);
        canvas.set_draw_color(crate::view::rgb(theme::PANEL));
        canvas.clear();
        chrome.draw(canvas, text, pointer)?;
        let previous = canvas.clip_rect();
        canvas.set_clip_rect(sdl3::rect::Rect::new(
            at.body.x as i32,
            at.body.y as i32,
            at.body.w.max(1.0) as u32,
            at.body.h.max(1.0) as u32,
        ));
        let drawn = rows
            .draw(canvas, text, pointer)
            .and_then(|()| match self.cursor {
                Some(row) => {
                    let inset = scale.pt(5.0);
                    let y = at.body.y + self.row_y(&at, row);
                    let ring = FRect::new(
                        at.body.x + inset,
                        y + inset,
                        at.body.w - 2.0 * inset,
                        at.row_h - 2.0 * inset,
                    );
                    crate::highlight::draw(canvas, ring, scale, false)
                }
                None => Ok(()),
            });
        canvas.set_clip_rect(previous);
        drawn
    }

    /// What a click at `(x, y)` hits, with the page in `room`.
    pub fn hit(
        &mut self,
        text: &Text,
        scale: Scale,
        room: FRect,
        (x, y): (f32, f32),
    ) -> Option<LicensesHit> {
        let (at, chrome, rows) = self.lay_out(text, scale, room);
        match ui::inside(at.body, x, y) {
            true => rows.hit(x, y),
            false => chrome.hit(x, y),
        }
    }

    /// Opens row `index`, closing the one open, or closes it; the row stays where it is in sight.
    pub fn toggle(&mut self, text: &Text, scale: Scale, room: FRect, index: usize) {
        let at = self.settle(text, scale, room);
        let y = self.row_y(&at, index);
        self.open = (self.open != Some(index)).then_some(index);
        let at = self.settle(text, scale, room);
        self.scroll = self.top_of(&at, index) - y;
        self.settle(text, scale, room);
    }

    /// Scrolls the rows down by `pixels`, held to them as the page is drawn next.
    pub fn scroll_by(&mut self, pixels: f32) {
        self.scroll += pixels;
    }

    /// Scrolls by a page, `down` or up.
    pub fn page(&mut self, text: &Text, scale: Scale, room: FRect, down: bool) {
        let at = self.settle(text, scale, room);
        let by = (at.body.h - at.row_h - at.line_h).max(at.line_h);
        self.scroll_by(if down { by } else { -by });
        self.settle(text, scale, room);
    }

    /// Scrolls to the first row, or to the `last`.
    pub fn to_end(&mut self, last: bool) {
        self.scroll = if last { f32::MAX } else { 0.0 };
        if self.cursor.is_some() {
            self.cursor = Some(if last { self.entries.len() - 1 } else { 0 });
        }
    }

    /// An arrow key, `down` or up: through the open text while the mark is on its row and there is
    /// more of it that way, else to the next row.
    pub fn step(&mut self, text: &Text, scale: Scale, room: FRect, down: bool) {
        let at = self.settle(text, scale, room);
        let Some(row) = self.cursor else {
            let first = (0..self.entries.len()).find(|&i| self.row_y(&at, i) >= 0.0);
            self.cursor = first.or(Some(0));
            return;
        };
        let y = self.top_of(&at, row) - self.scroll;
        let more = self.open == Some(row)
            && if down {
                y + at.row_h + self.text_h(&at) > at.body.h
            } else {
                y < 0.0
            };
        if more {
            let by = STEP_LINES * at.line_h;
            self.scroll_by(if down { by } else { -by });
        } else {
            let last = self.entries.len() - 1;
            let next = if down {
                (row + 1).min(last)
            } else {
                row.saturating_sub(1)
            };
            self.cursor = Some(next);
            // Up from the first row shows what the page says over it.
            let top = if next == 0 {
                0.0
            } else {
                self.top_of(&at, next)
            };
            let bottom = self.top_of(&at, next) + at.row_h + at.gap;
            self.scroll = self.scroll.min(top).max(bottom - at.body.h);
        }
        self.settle(text, scale, room);
    }

    /// The row the arrow keys are on, for Enter to open or close.
    #[must_use]
    pub fn marked(&self) -> Option<usize> {
        self.cursor
    }
}

/// The names each text is for, such as "SDL_ttf", and the text.
fn parts() -> impl Iterator<Item = (&'static str, &'static str)> {
    TEXTS
        .split(SEPARATOR)
        .filter_map(|part| part.split_once("\n\n"))
}

/// The text without the line breaks that only fit it to a page, so that it fits a phone too: its
/// paragraphs, an empty line between them.
fn unwrapped(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(unboxed).collect();
    let paragraphs = lines.split(|line| line.is_empty());
    let paragraphs: Vec<String> = (paragraphs.filter(|lines| !lines.is_empty()))
        .map(joined)
        .collect();
    paragraphs.join("\n\n")
}

/// A paragraph's `lines`, those joined that were broken only to fit a page.
fn joined(lines: &[&str]) -> String {
    let widest = lines.iter().map(|line| length(line)).max().unwrap_or(0);
    let mut result = String::new();
    for (i, line) in lines.iter().enumerate() {
        result.push_str(line);
        if let Some(next) = lines.get(i + 1) {
            result.push(if page_break(line, next, widest) {
                ' '
            } else {
                '\n'
            });
        }
    }
    result
}

/// The line without the frame of asterisks that a text draws around a notice.
fn unboxed(line: &str) -> &str {
    let line = line.trim();
    if line.starts_with('*') && line.ends_with('*') {
        line.trim_matches('*').trim()
    } else {
        line
    }
}

/// Whether `line` was broken only to fit a page, so `next` goes on with it: it is long, or the
/// first word of `next` had no room in a paragraph as wide as `widest`.
fn page_break(line: &str, next: &str, widest: usize) -> bool {
    let word = next.split_whitespace().next().unwrap_or_default();
    let starts_a_notice = word.eq_ignore_ascii_case("copyright");
    length(line) >= FULL_LINE
        || (widest >= NARROW_PAGE && !starts_a_notice && length(line) + 1 + length(word) > widest)
}

/// How many characters `line` has.
fn length(line: &str) -> usize {
    line.chars().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: FRect = FRect {
        x: 0.0,
        y: 20.0,
        w: 400.0,
        h: 700.0,
    };

    fn page() -> (Text, Scale, LicensesPage) {
        let page = LicensesPage::new(Locale::English, false);
        (Text::debug(), Scale::touch(1.0), page)
    }

    fn row(layer: &Layer<LicensesHit>, index: usize) -> Option<FRect> {
        crate::highlight::rect_of(&[layer], LicensesHit::Entry(index))
    }

    #[test]
    fn every_part_has_names_and_a_text() {
        assert_eq!(parts().count(), TEXTS.split(SEPARATOR).count());
        for (names, text) in parts() {
            assert!(!names.is_empty() && !names.contains('\n'), "{names}");
            assert!(text.trim().len() > 100, "{names}");
        }
    }

    #[test]
    fn what_the_app_carries_is_there_and_no_text_is_the_gpl() {
        let names: Vec<&str> = parts().flat_map(|(names, _)| names.split(", ")).collect();
        assert_eq!(names[0], "PianoMachine", "the app's own first");
        for name in [
            "GeneralUser GS (sound bank)",
            "DejaVu Sans (font)",
            "SDL",
            "SDL_ttf",
            "FreeType",
            "Rust standard library",
            "rustysynth",
        ] {
            assert!(names.contains(&name), "{name}");
        }
        assert!(!TEXTS.contains("GNU GENERAL PUBLIC LICENSE"));
    }

    #[test]
    fn the_downloaded_bank_is_credited_after_the_app_in_every_language() {
        for &locale in Locale::ALL {
            let page = LicensesPage::new(locale, false);
            let bank = &page.entries[1];
            assert!(bank.title.contains("ColomboGMGS2"), "{}", bank.title);
            for fact in ["W.D. Tharinda Perera", "CC BY-SA 4.0"] {
                assert!(bank.text.contains(fact), "{fact}");
            }
        }
    }

    #[test]
    fn only_page_breaks_go() {
        let long = "x".repeat(FULL_LINE);
        assert_eq!(
            unwrapped(&format!(
                "MIT License\n\nCopyright A\nCopyright B\n\n{long}\n  end.\nNext"
            )),
            format!("MIT License\n\nCopyright A\nCopyright B\n\n{long} end.\nNext")
        );
        assert_eq!(
            unwrapped(
                "Permission is granted, to any\n\
                 person obtaining a copy of this software and its\nfiles."
            ),
            "Permission is granted, to any\n\
             person obtaining a copy of this software and its files.",
            "a narrow page: a word that had no room goes on, one that had room starts a line"
        );
    }

    #[test]
    fn a_frame_of_asterisks_goes_and_a_list_marked_with_them_stays() {
        assert_eq!(
            unwrapped("*****\n*   *\n*  6. Notice   *\n*****\n* one\n* two"),
            "6. Notice\n\n* one\n* two"
        );
    }

    #[test]
    fn a_long_list_of_names_is_counted_in_its_row_and_whole_when_open() {
        let entry = Entry::new("a, b, c, d, e", "text");
        assert_eq!(entry.title, "a, b, c +2");
        assert_eq!(entry.names.as_deref(), Some("a, b, c, d, e"));
        assert_eq!(Entry::new("a, b, c", "text").title, "a, b, c");
        assert_eq!(Entry::new("a, b, c", "text").names, None);
    }

    #[test]
    fn a_row_opens_in_its_place_one_at_a_time_and_closes() {
        let (text, scale, mut page) = page();
        page.scroll_by(600.0);
        let (_, _, rows) = page.lay_out(&text, scale, ROOM);
        let index = (0..page.entries.len())
            .find(|&i| row(&rows, i).is_some_and(|r| r.y > 300.0))
            .expect("a row in the middle");
        let before = row(&rows, index).expect("in sight").y;
        for open in [index, index + 2] {
            let (_, _, rows) = page.lay_out(&text, scale, ROOM);
            let Some(at) = row(&rows, open) else { continue };
            let hit = page.hit(&text, scale, ROOM, (200.0, at.y + at.h / 2.0));
            assert_eq!(hit, Some(LicensesHit::Entry(open)));
        }
        page.toggle(&text, scale, ROOM, index);
        assert_eq!(page.open, Some(index));
        let (_, _, rows) = page.lay_out(&text, scale, ROOM);
        assert!((row(&rows, index).expect("still in sight").y - before).abs() < 1.0);
        page.toggle(&text, scale, ROOM, index);
        assert_eq!(page.open, None);
    }

    #[test]
    fn only_the_lines_in_sight_are_laid_out_and_the_open_row_stays_over_them() {
        let (text, scale, mut page) = page();
        let longest = (0..page.entries.len())
            .max_by_key(|&i| page.entries[i].text.len())
            .expect("a text");
        page.toggle(&text, scale, ROOM, longest);
        let (_, _, rows) = page.lay_out(&text, scale, ROOM);
        let at = row(&rows, longest).expect("in sight");
        page.scroll_by(at.y + 2000.0);
        let (place, _, rows) = page.lay_out(&text, scale, ROOM);
        assert!(page.lines.open.len() > 200, "a text of many lines");
        assert!(rows.widgets.len() < 100, "{}", rows.widgets.len());
        assert_eq!(row(&rows, longest).map(|r| r.y), Some(place.body.y));
        // Scrolled past every row, it is held to the last.
        page.scroll_by(f32::MAX);
        let (place, _, rows) = page.lay_out(&text, scale, ROOM);
        let last = row(&rows, page.entries.len() - 1).expect("the last row");
        assert!(last.y + last.h <= place.body.y + place.body.h);
    }

    #[test]
    fn the_arrows_go_through_the_rows_and_an_open_text() {
        let (text, scale, mut page) = page();
        page.step(&text, scale, ROOM, true);
        assert_eq!(page.marked(), Some(0), "the first press shows the mark");
        for wanted in [1, 2, 3] {
            page.step(&text, scale, ROOM, true);
            assert_eq!(page.marked(), Some(wanted));
        }
        page.toggle(&text, scale, ROOM, 3);
        let mut presses = 0;
        while page.marked() == Some(3) {
            page.step(&text, scale, ROOM, true);
            presses += 1;
            assert!(presses < 200, "stuck in a text");
        }
        assert_eq!(page.marked(), Some(4));
        let (place, _, rows) = page.lay_out(&text, scale, ROOM);
        let next = row(&rows, 4).expect("the marked row is in sight");
        assert!(next.y + next.h <= place.body.y + place.body.h);
        page.to_end(true);
        assert_eq!(page.marked(), Some(page.entries.len() - 1));
        page.to_end(false);
        page.step(&text, scale, ROOM, false);
        assert_eq!((page.marked(), page.scroll), (Some(0), 0.0));
    }

    #[test]
    fn the_x_closes_the_page() {
        let (text, scale, mut page) = page();
        let (at, _, _) = page.lay_out(&text, scale, ROOM);
        let x = (at.header.x + at.header.w - 5.0, at.header.y + 5.0);
        assert_eq!(page.hit(&text, scale, ROOM, x), Some(LicensesHit::Close));
    }
}
