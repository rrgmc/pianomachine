//! A small list to pick one thing from, drawn over the middle of the screen: the MIDI ports.
//! It can show a QR code under its title, as large as the room allows, for a camera to read, or
//! a camera's picture there while it looks for one. A second code can stand beside the first
//! ([`QrBeside`]), each with words under it saying who reads it: side by side, or one over the
//! other where that leaves them larger, as on a phone held upright.
//!
//! Laid out by [`ChoiceLayout`], with no drawing, so a click is found from the same layout that
//! draws it. A list longer than the room scrolls to keep the selected line in view; the app only
//! keeps which line is selected.

use std::sync::Arc;

use sdl3::render::{FPoint, FRect, WindowCanvas};

use crate::camera_picture::CameraPicture;
use crate::text::Text;
use crate::ui::{Scale, Shapes, theme, wrap, wrap_hints};
use crate::view::rgb;
use sm_qr::QrMatrix;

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
    /// More lines marked as `current` is, where several can be chosen at once.
    pub marked: Vec<usize>,
    /// How to use it, dim at the bottom.
    pub hint: String,
    /// The lines a thin rule is drawn above, setting groups of lines apart.
    pub separators: Vec<usize>,
    /// The lines that title the group under them: drawn dim, never marked as selected. Whoever
    /// keeps the selection keeps it off them.
    pub headings: Vec<usize>,
    /// A QR code shown between the title and the lines: encoded once by whoever opened the list.
    pub qr: Option<Arc<QrMatrix>>,
    /// A camera's picture shown there instead, as large as the room allows in its own shape.
    pub picture: Option<Arc<CameraPicture>>,
    /// A second QR code beside `qr`, the two captioned: shown only with `qr`.
    pub beside: Option<Arc<QrBeside>>,
}

/// A second QR code beside a list's first, and the words under each: two links for two readers,
/// such as a browser and the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrBeside {
    /// The second code, after the list's own.
    pub qr: QrMatrix,
    /// The words under the list's code, then under this one.
    pub captions: [String; 2],
}

/// How two codes lie, laid out by [`pair_layout`].
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pair {
    /// One over the other, rather than side by side.
    stacked: bool,
    /// The width of each code's column, its caption wrapped to it.
    column_w: f32,
    /// The side of each code's white square: both alike, though their modules differ, so their
    /// captions line up. Each code is drawn in whole-pixel modules centered in it.
    side: f32,
    /// The height of the taller caption, every line of it.
    caption_h: f32,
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
    /// The width and height of the QR code or the picture drawn under the title; 0 with none.
    pub figure: (f32, f32),
    /// How two codes lie, when the list has a second.
    pair: Option<Pair>,
    /// The width the title and the hint are wrapped to, so drawing wraps them as laid out.
    wrap_w: f32,
    /// The height of the title, every line of it: a phone's width can need two or more.
    title_h: f32,
    /// The height of the hint, every line of it.
    hint_h: f32,
}

/// Room around the list's text.
const PAD: f32 = 12.0;
/// The widest the list gets, as a share of the window.
const SHARE: f32 = 0.8;

/// An area narrower than this many points, a phone's in portrait, gives the list [`NARROW_SHARE`].
const NARROW_PT: f32 = 600.0;

/// How much of a narrow area's width the list may take.
const NARROW_SHARE: f32 = 0.94;

impl ChoiceLayout {
    /// Lays `list` out over `area` (the falling area), its text in `text`, at `scale`: on a touch
    /// screen each line is at least the touch target high.
    pub fn new(text: &Text, area: FRect, list: &ChoiceList, scale: Scale) -> Self {
        let line_h = if scale.is_touch() {
            (text.line_height() + 6.0).max(scale.target())
        } else {
            text.line_height() + 6.0
        };
        let small = text.small();
        let widest = list
            .items
            .iter()
            .map(|item| text.width(item) + text.width("\u{2022} "))
            .chain([text.width(&list.title), small.width(&list.hint)])
            .fold(0.0, f32::max);
        // On a phone's width the list takes nearly all of it, as its lines would not fit in less.
        let share = if area.w < scale.pt(NARROW_PT) {
            NARROW_SHARE
        } else {
            SHARE
        };
        // The widest the text inside may be. A title or a hint wider than that makes the list this
        // wide and wraps, so wrapping to it is right for a list of any width.
        let room_w = (area.w * share - 2.0 * PAD).max(0.0);
        let title_lines = wrap(text, &list.title, room_w).len().max(1);
        let title_h = line_h + (title_lines - 1) as f32 * text.line_height();
        let hint_h =
            wrap_hints(small, &list.hint, room_w).len().max(1) as f32 * small.line_height();
        // Heading and hint around the lines.
        let chrome = title_h + hint_h + 3.0 * PAD;
        // A list with a code or a picture keeps its few lines and gives it the rest of the room.
        let lines = list.items.len().max(1) as f32 * line_h;
        let room_h = (area.h - chrome - lines - PAD).max(0.0);
        let pair = (list.beside.as_ref())
            .filter(|_| list.qr.is_some())
            .map(|beside| pair_layout(small, beside, room_w, room_h));
        let figure = if let Some(pair) = pair {
            let column_h = pair.side + pair.caption_h;
            if pair.stacked {
                (pair.column_w, 2.0 * column_h + PAD)
            } else {
                (2.0 * pair.column_w + PAD, column_h)
            }
        } else if let Some(qr) = &list.qr {
            let side = qr.drawn_side(room_h.min(room_w));
            (side, side)
        } else if let Some(picture) = &list.picture {
            let aspect = picture.aspect();
            let w = room_w.min(room_h / aspect);
            (w.floor(), (w * aspect).floor())
        } else {
            (0.0, 0.0)
        };
        let figure_block = if figure.1 > 0.0 { figure.1 + PAD } else { 0.0 };
        let w = (widest.max(figure.0) + 2.0 * PAD).min(area.w * share);
        let room = ((area.h - chrome - figure_block) / line_h).floor().max(1.0) as usize;
        let rows = list.items.len().min(room).max(1);
        let first = list
            .selected
            .saturating_sub(rows - 1)
            .min(list.items.len().saturating_sub(rows));
        let h = chrome + figure_block + rows as f32 * line_h;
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
            figure,
            pair,
            wrap_w: room_w,
            title_h,
            hint_h,
        }
    }

    /// Top of the QR code or the picture, under the title.
    fn figure_y(&self) -> f32 {
        self.rect.y + PAD + self.title_h + PAD / 2.0
    }

    /// Top of line `row` of the lines in view, under the QR code or the picture when there is one.
    fn row_y(&self, row: usize) -> f32 {
        let figure = if self.figure.1 > 0.0 {
            self.figure.1 + PAD
        } else {
            0.0
        };
        self.figure_y() + figure + row as f32 * self.line_h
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
        let mut pen = Shapes::default();
        pen.rounded(r, 12.0, theme::PANEL);
        pen.rounded_outline(r, 12.0, 1.0, theme::LINE);
        pen.draw(canvas)?;
        let previous = canvas.clip_rect();
        canvas.set_clip_rect(sdl3::rect::Rect::new(
            r.x as i32,
            r.y as i32,
            (r.w - PAD / 2.0).max(1.0) as u32,
            r.h as u32,
        ));
        for (i, line) in wrap(text, &list.title, self.wrap_w).iter().enumerate() {
            let y = r.y + PAD + i as f32 * text.line_height();
            text.draw(canvas, line, r.x + PAD, y, rgb(theme::INK))?;
        }
        let (figure_w, figure_h) = self.figure;
        let figure_x = r.x + (r.w - figure_w) / 2.0;
        if let (Some(qr), Some(beside), Some(pair)) = (&list.qr, &list.beside, self.pair) {
            let small = text.small();
            for (i, (code, caption)) in [&**qr, &beside.qr]
                .into_iter()
                .zip(&beside.captions)
                .enumerate()
            {
                let step = i as f32 * PAD;
                let (x, y) = if pair.stacked {
                    (
                        figure_x,
                        self.figure_y() + i as f32 * (pair.side + pair.caption_h) + step,
                    )
                } else {
                    (figure_x + i as f32 * pair.column_w + step, self.figure_y())
                };
                let (square_x, square_y) =
                    ((x + (pair.column_w - pair.side) / 2.0).round(), y.round());
                canvas.set_draw_color(sdl3::pixels::Color::RGB(0xFF, 0xFF, 0xFF));
                canvas.fill_rect(FRect::new(square_x, square_y, pair.side, pair.side))?;
                let inset = ((pair.side - code.drawn_side(pair.side)) / 2.0).floor();
                code.draw(canvas, square_x + inset, square_y + inset, pair.side)?;
                for (row, line) in wrap(small, caption, pair.column_w).iter().enumerate() {
                    let line_x = x + (pair.column_w - small.width(line)) / 2.0;
                    let line_y = y + pair.side + row as f32 * small.line_height();
                    small.draw(canvas, line, line_x, line_y, rgb(theme::INK))?;
                }
            }
        } else if let Some(qr) = list.qr.as_ref().filter(|_| figure_w > 0.0) {
            qr.draw(canvas, figure_x, self.figure_y(), figure_w)?;
        } else if let Some(picture) = list.picture.as_ref().filter(|_| figure_h > 0.0) {
            let rect = FRect::new(figure_x, self.figure_y(), figure_w, figure_h);
            picture.draw(canvas, rect)?;
        }
        let bullet = text.width("\u{2022} ");
        // Each line's words centered in its height.
        let text_y = (self.line_h - text.line_height()) / 2.0;
        for row in 0..self.rows {
            let i = self.first + row;
            let Some(item) = list.items.get(i) else {
                break;
            };
            let y = self.row_y(row);
            if row > 0 && list.separators.contains(&i) {
                canvas.set_draw_color(rgb(theme::LINE));
                canvas.draw_line(FPoint::new(r.x + PAD, y), FPoint::new(r.x + r.w - PAD, y))?;
            }
            if list.headings.contains(&i) {
                text.draw(canvas, item, r.x + PAD, y + text_y, rgb(theme::DIM))?;
                continue;
            }
            if i == list.selected {
                pen.rounded(
                    FRect::new(r.x + 4.0, y, r.w - 8.0, self.line_h),
                    8.0,
                    theme::RAISED,
                );
                pen.draw(canvas)?;
            }
            let chosen = list.current == Some(i) || list.marked.contains(&i);
            let ink = if chosen {
                rgb(theme::ACCENT)
            } else {
                rgb(theme::INK)
            };
            if chosen {
                text.draw(canvas, "\u{2022}", r.x + PAD, y + text_y, ink)?;
            }
            text.draw(canvas, item, r.x + PAD + bullet, y + text_y, ink)?;
        }
        let small = text.small();
        let hint_y = r.y + r.h - PAD - self.hint_h;
        for (i, line) in wrap_hints(small, &list.hint, self.wrap_w)
            .iter()
            .enumerate()
        {
            let y = hint_y + i as f32 * small.line_height();
            small.draw(canvas, line, r.x + PAD, y, rgb(theme::DIM))?;
        }
        canvas.set_clip_rect(previous);
        Ok(())
    }
}

/// How two codes lie in `room_w` by `room_h`: side by side or one over the other, whichever leaves
/// them larger (side by side when it is the same), each in a column as wide as the code or its
/// caption, the caption wrapped to it under the code.
fn pair_layout(small: &Text, beside: &QrBeside, room_w: f32, room_h: f32) -> Pair {
    let caption_h = |w: f32| {
        let lines = beside
            .captions
            .iter()
            .map(|c| wrap(small, c, w).len().max(1));
        lines.max().unwrap_or(1) as f32 * small.line_height()
    };
    let widest_caption = beside
        .captions
        .iter()
        .map(|c| small.width(c))
        .fold(0.0, f32::max);
    let side_of = |w: f32, h: f32| w.min(h).max(0.0).floor();
    let arrange = |stacked: bool| {
        // The most a column may take, then its caption's height at that width.
        let most_w = if stacked {
            room_w
        } else {
            ((room_w - PAD) / 2.0).max(0.0)
        };
        let most_h = |caption: f32| {
            if stacked {
                ((room_h - PAD) / 2.0 - caption).max(0.0)
            } else {
                (room_h - caption).max(0.0)
            }
        };
        let side = side_of(most_w, most_h(caption_h(most_w)));
        let column_w = side.max(widest_caption.min(most_w));
        Pair {
            stacked,
            column_w,
            side,
            caption_h: caption_h(column_w),
        }
    };
    let (beside_each, stacked) = (arrange(false), arrange(true));
    if stacked.side > beside_each.side {
        stacked
    } else {
        beside_each
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(items: usize, selected: usize) -> ChoiceList {
        ChoiceList {
            headings: Vec::new(),
            marked: Vec::new(),
            title: "MIDI output".into(),
            items: (0..items).map(|i| format!("Port {i}")).collect(),
            selected,
            current: Some(0),
            hint: "Up/Down  Enter  Esc".into(),
            separators: vec![1],
            qr: None,
            picture: None,
            beside: None,
        }
    }

    #[test]
    fn a_click_finds_the_line() {
        let text = Text::debug();
        let list = list(3, 0);
        let area = FRect::new(0.0, 80.0, 1280.0, 500.0);
        let layout = ChoiceLayout::new(&text, area, &list, Scale::default());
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
        let layout = ChoiceLayout::new(&text, area, &long, Scale::default());
        assert!(layout.rows < 40, "{}", layout.rows);
        assert!(layout.rect.h <= area.h, "{:?}", layout.rect);
        assert!((layout.first..layout.first + layout.rows).contains(&30));
        let x = layout.rect.x + 20.0;
        let last = layout.row_y(layout.rows - 1) + 2.0;
        assert_eq!(layout.hit(&long, x, last), ChoiceHit::Item(30));
    }

    #[test]
    fn a_code_takes_the_room_the_lines_leave_and_the_lines_sit_under_it() {
        let text = Text::debug();
        let qr = QrMatrix::encode("pianomachine://f/0123456789").unwrap();
        let shown = ChoiceList {
            qr: Some(Arc::new(qr)),
            ..list(1, 0)
        };
        let area = FRect::new(0.0, 80.0, 1280.0, 700.0);
        let layout = ChoiceLayout::new(&text, area, &shown, Scale::default());
        assert!(layout.figure.0 > 300.0, "{}", layout.figure.0);
        assert!(layout.rect.h <= area.h, "{:?}", layout.rect);
        assert!(layout.rect.w >= layout.figure.0, "{:?}", layout.rect);
        let x = layout.rect.x + 20.0;
        let on_code = layout.figure_y() + layout.figure.0 / 2.0;
        assert_eq!(layout.hit(&shown, x, on_code), ChoiceHit::Inside);
        let line = layout.row_y(0) + layout.line_h / 2.0;
        assert!(line > on_code + layout.figure.0 / 2.0);
        assert_eq!(layout.hit(&shown, x, line), ChoiceHit::Item(0));
    }

    #[test]
    fn a_picture_keeps_its_shape_and_the_lines_sit_under_it() {
        let text = Text::debug();
        let shown = ChoiceList {
            picture: Some(Arc::new(CameraPicture::waiting(640, 360))),
            ..list(1, 0)
        };
        let area = FRect::new(0.0, 80.0, 1280.0, 700.0);
        let layout = ChoiceLayout::new(&text, area, &shown, Scale::default());
        let (w, h) = layout.figure;
        assert!(w > 500.0, "{w}");
        assert!((h / w - 0.5625).abs() < 0.01, "{w}x{h}");
        assert!(layout.rect.h <= area.h, "{:?}", layout.rect);
        assert!(
            layout.row_y(0) >= layout.figure_y() + h,
            "the line under the picture"
        );
    }

    #[test]
    fn two_codes_lie_side_by_side_on_a_wide_screen_and_one_over_the_other_on_a_tall_one() {
        let text = Text::debug();
        let code = |link: &str| QrMatrix::encode(link).unwrap();
        let shown = ChoiceList {
            qr: Some(Arc::new(code("http://192.168.1.40:7370"))),
            beside: Some(Arc::new(QrBeside {
                qr: code("pianomachine://r/012345678901234567890123456"),
                captions: ["For a browser".into(), "For the app on a phone".into()],
            })),
            ..list(2, usize::MAX)
        };
        let wide = FRect::new(0.0, 80.0, 1280.0, 640.0);
        let tall = FRect::new(0.0, 80.0, 390.0, 760.0);
        for (area, stacked) in [(wide, false), (tall, true)] {
            let layout = ChoiceLayout::new(&text, area, &shown, Scale::default());
            let pair = layout.pair.expect("two codes");
            assert_eq!(pair.stacked, stacked, "{area:?}");
            assert!(pair.side > 120.0, "{area:?}: {}", pair.side);
            assert!(pair.column_w >= pair.side);
            assert!(layout.rect.h <= area.h, "{area:?}: {:?}", layout.rect);
            assert!(layout.rect.w <= area.w, "{area:?}: {:?}", layout.rect);
            assert!(layout.rect.w >= layout.figure.0, "{:?}", layout.rect);
            let x = layout.rect.x + 20.0;
            let line = layout.row_y(0) + layout.line_h / 2.0;
            assert!(line > layout.figure_y() + layout.figure.1);
            assert_eq!(layout.hit(&shown, x, line), ChoiceHit::Item(0));
        }
        let one = ChoiceList {
            beside: None,
            ..shown.clone()
        };
        let layout = ChoiceLayout::new(&text, wide, &one, Scale::default());
        assert_eq!(layout.pair, None, "a single code lies as it did");
    }

    /// A phone's received folder asked "Add the 78 songs of … to which folder?" past the list's
    /// right edge, cut off; it wraps instead, and the lines move down under it.
    #[test]
    fn a_title_wider_than_the_list_wraps_and_the_lines_sit_under_it() {
        let text = Text::debug();
        let short = list(2, 0);
        let long = ChoiceList {
            title: "Add the 78 songs of \u{201c}TODO Intl\u{201d} to which folder?".into(),
            ..list(2, 0)
        };
        // Narrower than the long title: a phone's width.
        let area = FRect::new(0.0, 80.0, text.width(&long.title) * 0.7, 700.0);
        let one = ChoiceLayout::new(&text, area, &short, Scale::default());
        let wrapped = ChoiceLayout::new(&text, area, &long, Scale::default());
        assert!(wrapped.rect.w <= area.w, "{:?}", wrapped.rect);
        assert!(
            wrapped.title_h > one.title_h,
            "{} lines' height",
            wrapped.title_h
        );
        let lines = wrap(&text, &long.title, wrapped.wrap_w);
        assert!(lines.len() >= 2, "{lines:?}");
        assert!(
            lines
                .iter()
                .all(|l| text.width(l) <= wrapped.rect.w - 2.0 * PAD),
            "{lines:?}"
        );
        assert!(wrapped.row_y(0) > one.row_y(0) - one.rect.y + wrapped.rect.y);
        let x = wrapped.rect.x + 20.0;
        let mid = wrapped.row_y(0) + wrapped.line_h / 2.0;
        assert_eq!(wrapped.hit(&long, x, mid), ChoiceHit::Item(0));
    }
}
