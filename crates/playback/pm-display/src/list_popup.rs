//! A list hung under the button that opened it, to pick one of several named values: a lane's
//! settings, a part's lane, the chord part. See [the
//! decision](../../../docs/decisions/interface.md#a-choice-of-more-than-two-values-opens-a-list).
//!
//! [`ListPopup`] lays the list out with no drawing, into a [`Layer`], so a click is answered by
//! the layout that is drawn, as every panel's is. Each row has a column for a check mark at its
//! left, kept on every row so the words line up, then what goes before the words ([`Lead`]: a
//! lane's [`badge`], a part's number, a picture of a shape the lanes stand in), the words, a dim
//! detail at the right and a "›" where the row opens another list. A list taller than the room
//! it is given shows what fits and scrolls.
//!
//! [`badge`] draws a lane's letter, the one way a lane's letter is ever drawn: see [the
//! decision](../../../docs/decisions/display.md#the-lanes-are-lettered-a-to-f-and-a-lane-keeps-its-letter).

use sdl3::render::{FRect, WindowCanvas};

use crate::color::{Rgb, mix, text_on};
use crate::lane::Letter;
use crate::text::Text;
use crate::ui::{self, Align, Glyph, Kind, Layer, Mode, Scale, Size, Style, theme};

/// What goes before an item's words.
#[derive(Debug, Clone, PartialEq)]
pub enum Lead {
    /// Nothing: the words start after the check mark's column (and the leads' column, when other
    /// items have one).
    None,
    /// A lane's letter badge.
    Badge(Letter),
    /// A lane not made yet, the one *New lane* makes: its letter's badge as an outline in its
    /// color with a plus in it, so it is not read as a lane there is.
    New(Letter),
    /// A part's number on a square in its color, as the parts' rows draw it.
    Number {
        /// The number shown, from 1.
        number: usize,
        /// The square's color.
        color: Rgb,
    },
    /// A picture on a square in a color, as a part's number is: what a lane of chords or of
    /// lyrics shows, where a part would have its number.
    Glyph {
        /// The picture, drawn in the ink that reads on `color`.
        glyph: Glyph,
        /// The square's color.
        color: Rgb,
    },
    /// A small picture of lanes' boxes, as a shape of [the layout](crate::Layout) stands them:
    /// each box given in unit rects (0 to 1 across the picture), filled in its letter's color
    /// with the letter on it where it fits, a thin gap between.
    Shape(Vec<(Letter, FRect)>),
}

/// One row of a [`ListPopup`].
#[derive(Debug, Clone, PartialEq)]
pub enum ListItem<H> {
    /// Dim, small words over the items after it, naming them; takes no click.
    Heading(String),
    /// A thin line across the list, setting the items after it apart from those before;
    /// takes no click.
    Separator,
    /// A value to pick, or a row opening another list.
    Item {
        /// What it says.
        words: String,
        /// Dim words at the right of the row, such as what a setting is set to.
        detail: Option<String>,
        /// What goes before the words.
        lead: Lead,
        /// Whether it is the value chosen now: a check mark at its left.
        checked: bool,
        /// Whether it can be picked; a disabled item is drawn dim and takes no click.
        enabled: bool,
        /// Whether picking it opens another list: a "›" at its right.
        more: bool,
        /// What a click on it hits.
        hit: H,
    },
}

impl<H> ListItem<H> {
    /// An item saying `words` and hitting `hit`, enabled, unchecked, with nothing before or
    /// after its words; the methods below change one of those.
    #[must_use]
    pub fn item(words: impl Into<String>, hit: H) -> Self {
        Self::Item {
            words: words.into(),
            detail: None,
            lead: Lead::None,
            checked: false,
            enabled: true,
            more: false,
            hit,
        }
    }

    /// A heading saying `words`.
    #[must_use]
    pub fn heading(words: impl Into<String>) -> Self {
        Self::Heading(words.into())
    }

    /// A line setting the items after it apart.
    #[must_use]
    pub fn separator() -> Self {
        Self::Separator
    }

    /// The item checked when `on`; a heading is left as it is.
    #[must_use]
    pub fn checked(mut self, on: bool) -> Self {
        if let Self::Item { checked, .. } = &mut self {
            *checked = on;
        }
        self
    }

    /// The item enabled only when `on`; a heading is left as it is.
    #[must_use]
    pub fn enabled(mut self, on: bool) -> Self {
        if let Self::Item { enabled, .. } = &mut self {
            *enabled = on;
        }
        self
    }

    /// The item with `lead` before its words; a heading is left as it is.
    #[must_use]
    pub fn lead(mut self, lead: Lead) -> Self {
        if let Self::Item { lead: before, .. } = &mut self {
            *before = lead;
        }
        self
    }

    /// The item with `words` dim at its right; a heading is left as it is.
    #[must_use]
    pub fn detail(mut self, words: impl Into<String>) -> Self {
        if let Self::Item { detail, .. } = &mut self {
            *detail = Some(words.into());
        }
        self
    }

    /// The item marked as opening another list; a heading is left as it is.
    #[must_use]
    pub fn more(mut self) -> Self {
        if let Self::Item { more, .. } = &mut self {
            *more = true;
        }
        self
    }
}

/// A list laid out under the button that opened it.
#[derive(Debug, Clone)]
pub struct ListPopup<H> {
    /// Where the box lies.
    pub rect: FRect,
    /// Where its rows show, inside the box: they are drawn clipped to it, and answer clicks only
    /// there.
    pub body: FRect,
    /// The box: its shadow, fill and edge, drawn unclipped.
    pub frame: Layer<H>,
    /// The rows, scrolled, drawn clipped to [`ListPopup::body`].
    pub layer: Layer<H>,
    /// What a click off the box hits: the list closed, and nothing else done.
    pub close: H,
    /// How far the rows are scrolled up, in pixels: what was asked, clamped to
    /// [`ListPopup::max_scroll`].
    pub scroll: f32,
    /// How tall the rows are together.
    content_h: f32,
}

/// The sizes a list is laid out in, in pixels.
struct Metrics {
    /// An item's height: the touch target on a touch screen or a television, compact with a
    /// mouse.
    row_h: f32,
    /// A heading's height.
    heading_h: f32,
    /// A separator's height: its line, with room above and under it.
    separator_h: f32,
    /// Above the first row and under the last, inside the box.
    pad_y: f32,
    /// Between the anchor and the box.
    apart: f32,
    /// Between the box's edge and a row's lit backdrop.
    inset: f32,
    /// Between a row's backdrop and what is on it.
    row_pad: f32,
    /// Between the things on a row.
    gap: f32,
    /// The check mark's column.
    check_w: f32,
    /// A lead's side: a badge's, a number square's height.
    lead_side: f32,
    /// The "›"'s side.
    chevron: f32,
}

impl Metrics {
    fn new(text: &Text, scale: Scale) -> Self {
        let s = scale;
        let row_h = match s.mode {
            Mode::Mouse => (text.small().line_height() + s.pt(10.0)).max(s.pt(26.0)),
            Mode::Touch | Mode::Tv => s.target(),
        };
        Self {
            row_h,
            heading_h: (text.tiny().line_height() + s.pt(8.0)).max(s.pt(20.0)),
            separator_h: s.pt(9.0),
            pad_y: s.pt(6.0),
            apart: s.pt(4.0),
            inset: s.pt(4.0),
            row_pad: s.pt(8.0),
            gap: s.pt(8.0),
            check_w: s.pt(16.0),
            lead_side: (row_h - s.pt(8.0)).min(s.pt(22.0)),
            chevron: s.pt(14.0),
        }
    }

    /// The room on each side of a row's content, from the box's edge.
    fn side(&self) -> f32 {
        self.inset + self.row_pad
    }

    /// How wide `lead` is drawn.
    fn lead_w(&self, text: &Text, scale: Scale, lead: &Lead) -> f32 {
        match lead {
            Lead::None => 0.0,
            Lead::Badge(_) | Lead::New(_) | Lead::Glyph { .. } => self.lead_side,
            Lead::Number { number, .. } => self
                .lead_side
                .max(text.small().width(&number.to_string()) + scale.pt(6.0)),
            Lead::Shape(_) => self.lead_side * SHAPE_ASPECT,
        }
    }

    fn height<H>(&self, item: &ListItem<H>) -> f32 {
        match item {
            ListItem::Heading(_) => self.heading_h,
            ListItem::Separator => self.separator_h,
            ListItem::Item { .. } => self.row_h,
        }
    }
}

/// How much wider than tall a [`Lead::Shape`]'s picture is: about a stage's shape.
pub(crate) const SHAPE_ASPECT: f32 = 1.5;

/// Lays out a [`Lead::Shape`]'s picture of `boxes`, each a unit rect, over `rect`: each box
/// filled in `fill` of its letter's color, its letter in `ink` where it fits, a thin gap between.
pub(crate) fn lay_shape<H: Copy>(
    layer: &mut Layer<H>,
    text: &Text,
    rect: FRect,
    boxes: &[(Letter, FRect)],
    (fill, ink): (impl Fn(Rgb) -> Rgb, Rgb),
) {
    let s = layer.scale;
    let half = s.pt(1.0);
    let tiny = text.tiny();
    for &(letter, unit) in boxes {
        let r = FRect::new(
            rect.x + unit.x * rect.w + half,
            rect.y + unit.y * rect.h + half,
            (unit.w * rect.w - 2.0 * half).max(0.0),
            (unit.h * rect.h - 2.0 * half).max(0.0),
        );
        layer.fill(r, fill(letter.color()), s.pt(2.0));
        let c = letter.char().to_string();
        if tiny.width(&c) <= r.w && tiny.line_height() <= r.h + s.pt(2.0) {
            layer.label(r, &c, Size::Tiny, ink, Align::Center);
        }
    }
}

/// The text size a badge `side` pixels high writes its letter in: as large as fits, so a small
/// chip still reads.
#[must_use]
pub fn badge_size(scale: Scale, side: f32) -> Size {
    if side >= scale.pt(30.0) {
        Size::Large
    } else if side >= scale.pt(17.0) {
        Size::Small
    } else {
        Size::Tiny
    }
}

/// Lays out a lane's letter badge in `rect`: a rounded square, the largest `rect` holds and
/// centered in it, filled in [`Letter::color`], the letter centered on it in [`Letter::INK`].
/// Never bare text: A to F are note names too, and the filled square makes it read as a lane.
pub fn badge<H: Copy>(layer: &mut Layer<H>, rect: FRect, letter: Letter) {
    lay_badge(layer, rect, letter, letter.color(), Letter::INK);
}

/// [`badge`] in `fill` and `ink`, for a badge drawn dim: a disabled item's, or a part's chip
/// while its notes fall off its lane.
pub(crate) fn lay_badge<H: Copy>(
    layer: &mut Layer<H>,
    rect: FRect,
    letter: Letter,
    fill: Rgb,
    ink: Rgb,
) {
    let side = rect.w.min(rect.h).max(0.0);
    let square = FRect::new(
        rect.x + (rect.w - side) / 2.0,
        rect.y + (rect.h - side) / 2.0,
        side,
        side,
    );
    layer.fill(square, fill, side * 0.22);
    let size = badge_size(layer.scale, side);
    layer.label(square, &letter.char().to_string(), size, ink, Align::Center);
}

/// Lays out the badge of a lane not made yet in `rect`: [`badge`]'s rounded square as an outline
/// in `color`, its letter's, with a plus in it in the same color, so *New lane* is not read as a
/// lane there is.
pub fn new_badge<H: Copy>(layer: &mut Layer<H>, rect: FRect, letter: Letter) {
    lay_new_badge(layer, rect, letter.color());
}

/// [`new_badge`] in `color`, for one drawn dim.
pub(crate) fn lay_new_badge<H: Copy>(layer: &mut Layer<H>, rect: FRect, color: Rgb) {
    let side = rect.w.min(rect.h).max(0.0);
    let square = FRect::new(
        rect.x + (rect.w - side) / 2.0,
        rect.y + (rect.h - side) / 2.0,
        side,
        side,
    );
    layer.push(
        square,
        Kind::Outline {
            color,
            radius: side * 0.22,
        },
        None,
    );
    let inset = side * 0.2;
    layer.push(
        FRect::new(
            square.x + inset,
            square.y + inset,
            side - 2.0 * inset,
            side - 2.0 * inset,
        ),
        Kind::Picture {
            glyph: Glyph::Plus,
            color,
        },
        None,
    );
}

/// `color` faded toward the box's fill, for what is drawn on a disabled item.
fn faded(color: Rgb) -> Rgb {
    mix(color, theme::RAISED, 0.55)
}

impl<H: Copy> ListPopup<H> {
    /// Lays out `items` in a box hung under `anchor` (flipped above it when the room under it is
    /// short), kept inside `within`, as wide as its widest row and at least as wide as `anchor`,
    /// at most as tall as `within`, and its rows scrolled up by `scroll` (clamped to
    /// [`ListPopup::max_scroll`]). A click off the box hits `close`.
    #[must_use]
    pub fn new(
        text: &Text,
        scale: Scale,
        anchor: FRect,
        within: FRect,
        items: &[ListItem<H>],
        close: H,
        scroll: f32,
    ) -> Self {
        let s = scale;
        let m = Metrics::new(text, s);
        let small = text.small();
        // The leads' column: as wide as the widest lead, kept on every item once one has a lead,
        // so the words line up.
        let lead_col = items
            .iter()
            .map(|item| match item {
                ListItem::Item { lead, .. } => m.lead_w(text, s, lead),
                ListItem::Heading(_) | ListItem::Separator => 0.0,
            })
            .fold(0.0, f32::max);
        let words_x = m.check_w
            + m.gap
            + if lead_col > 0.0 {
                lead_col + m.gap
            } else {
                0.0
            };
        let inner_w = items
            .iter()
            .map(|item| match item {
                ListItem::Heading(words) => text.tiny().width(words),
                ListItem::Separator => 0.0,
                ListItem::Item {
                    words,
                    detail,
                    more,
                    ..
                } => {
                    words_x
                        + small.width(words)
                        + detail
                            .as_deref()
                            .map_or(0.0, |d| 2.0 * m.gap + small.width(d))
                        + if *more { m.gap + m.chevron } else { 0.0 }
                }
            })
            .fold(0.0, f32::max);
        let content_h: f32 = items.iter().map(|item| m.height(item)).sum();

        let w = (inner_w + 2.0 * m.side())
            .max(anchor.w)
            .min(within.w)
            .max(0.0);
        let (y, h) = place(&m, anchor, within, content_h + 2.0 * m.pad_y);
        let x = anchor.x.min(within.x + within.w - w).max(within.x);
        let rect = FRect::new(x, y, w, h);
        let body = FRect::new(
            rect.x,
            rect.y + m.pad_y,
            rect.w,
            (rect.h - 2.0 * m.pad_y).max(0.0),
        );
        let max_scroll = (content_h - body.h).max(0.0);
        let scroll = if scroll.is_finite() {
            scroll.clamp(0.0, max_scroll)
        } else {
            0.0
        };

        let mut frame = Layer::new(s, ui::THEME);
        lay_frame(&mut frame, rect);

        let mut layer = Layer::new(s, ui::THEME);
        let mut top = body.y - scroll;
        for item in items {
            let row_h = m.height(item);
            let row = FRect::new(rect.x + m.inset, top, rect.w - 2.0 * m.inset, row_h);
            top += row_h;
            if row.y + row.h <= body.y || row.y >= body.y + body.h {
                continue;
            }
            let left = row.x + m.row_pad;
            let right = row.x + row.w - m.row_pad;
            match item {
                ListItem::Heading(words) => {
                    layer.label(
                        FRect::new(left, row.y, (right - left).max(0.0), row.h),
                        words,
                        Size::Tiny,
                        theme::DIM,
                        Align::Left,
                    );
                }
                ListItem::Separator => {
                    let line = s.pt(1.0).max(1.0);
                    layer.fill(
                        FRect::new(
                            left,
                            row.y + (row.h - line) / 2.0,
                            (right - left).max(0.0),
                            line,
                        ),
                        theme::LINE,
                        0.0,
                    );
                }
                ListItem::Item {
                    words,
                    detail,
                    lead,
                    checked,
                    enabled,
                    more,
                    hit,
                } => {
                    let ink = |c: Rgb| if *enabled { c } else { faded(c) };
                    if *enabled {
                        // The row's backdrop, lit under the pointer, and what takes its click.
                        layer.button(row, ("", None), Style::Segment, false, *hit);
                    }
                    let mid = row.y + row.h / 2.0;
                    if *checked {
                        let side = m.check_w;
                        layer.push(
                            FRect::new(left, mid - side / 2.0, side, side),
                            Kind::Picture {
                                glyph: Glyph::Check,
                                color: ink(theme::ACCENT),
                            },
                            None,
                        );
                    }
                    let lead_x = left + m.check_w + m.gap;
                    let lead_w = m.lead_w(text, s, lead);
                    let lead_rect =
                        FRect::new(lead_x, mid - m.lead_side / 2.0, lead_w, m.lead_side);
                    match lead {
                        Lead::None => {}
                        &Lead::Badge(letter) => lay_badge(
                            &mut layer,
                            lead_rect,
                            letter,
                            ink(letter.color()),
                            ink(Letter::INK),
                        ),
                        &Lead::New(letter) => {
                            lay_new_badge(&mut layer, lead_rect, ink(letter.color()));
                        }
                        &Lead::Number { number, color } => {
                            layer.fill(lead_rect, ink(color), s.pt(4.0));
                            layer.label(
                                lead_rect,
                                &number.to_string(),
                                Size::Small,
                                ink(text_on(color)),
                                Align::Center,
                            );
                        }
                        &Lead::Glyph { glyph, color } => {
                            layer.fill(lead_rect, ink(color), s.pt(4.0));
                            let inset = lead_rect.h * 0.16;
                            layer.push(
                                FRect::new(
                                    lead_rect.x + inset,
                                    lead_rect.y + inset,
                                    lead_rect.w - 2.0 * inset,
                                    lead_rect.h - 2.0 * inset,
                                ),
                                Kind::Picture {
                                    glyph,
                                    color: ink(text_on(color)),
                                },
                                None,
                            );
                        }
                        Lead::Shape(boxes) => {
                            lay_shape(&mut layer, text, lead_rect, boxes, (ink, ink(Letter::INK)));
                        }
                    }
                    let mut end = right;
                    if *more {
                        let side = m.chevron;
                        layer.push(
                            FRect::new(end - side, mid - side / 2.0, side, side),
                            Kind::Picture {
                                glyph: Glyph::ChevronRight,
                                color: ink(theme::DIM),
                            },
                            None,
                        );
                        end -= side + m.gap;
                    }
                    let start = left + words_x;
                    if let Some(detail) = detail {
                        // As wide as its words; in a box cut short, whatever the item's own
                        // words leave, and at least half the room.
                        let room = (end - start).max(0.0);
                        let left_over = room - small.width(words) - 2.0 * m.gap;
                        let detail_w = small.width(detail).min(left_over.max(room / 2.0));
                        layer.label(
                            FRect::new(end - detail_w, row.y, detail_w, row.h),
                            detail,
                            Size::Small,
                            ink(theme::DIM),
                            Align::Right,
                        );
                        end -= detail_w + 2.0 * m.gap;
                    }
                    layer.label(
                        FRect::new(start, row.y, (end - start).max(0.0), row.h),
                        words,
                        Size::Small,
                        ink(theme::INK),
                        Align::Left,
                    );
                }
            }
        }

        Self {
            rect,
            body,
            frame,
            layer,
            close,
            scroll,
            content_h,
        }
    }

    /// How far the rows can scroll up: how much taller they are than [`ListPopup::body`].
    #[must_use]
    pub fn max_scroll(&self) -> f32 {
        (self.content_h - self.body.h).max(0.0)
    }

    /// What a click at `(x, y)` hits: an item's hit inside the box (`None` on a heading, a
    /// disabled item or the box's own padding), and [`ListPopup::close`] anywhere off it.
    #[must_use]
    pub fn hit(&self, x: f32, y: f32) -> Option<H> {
        if !ui::inside(self.rect, x, y) {
            return Some(self.close);
        }
        if !ui::inside(self.body, x, y) {
            return None;
        }
        self.layer.hit(x, y)
    }

    /// Whether `(x, y)` lies on the box, so nothing under it takes the pointer.
    #[must_use]
    pub fn covers(&self, x: f32, y: f32) -> bool {
        ui::inside(self.rect, x, y)
    }

    /// Draws the list; `pointer`, where the mouse is, lights the item under it.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        pointer: Option<(f32, f32)>,
    ) -> Result<(), sdl3::Error> {
        self.frame.draw(canvas, text, None)?;
        let previous = canvas.clip_rect();
        let (x, y) = (self.body.x.floor(), self.body.y.floor());
        canvas.set_clip_rect(sdl3::rect::Rect::new(
            x as i32,
            y as i32,
            ((self.body.x + self.body.w).ceil() - x).max(1.0) as u32,
            ((self.body.y + self.body.h).ceil() - y).max(1.0) as u32,
        ));
        let pointer = pointer.filter(|&(x, y)| ui::inside(self.body, x, y));
        let drawn = self.layer.draw(canvas, text, pointer);
        canvas.set_clip_rect(previous);
        drawn
    }
}

/// Where a box `full_h` high goes, and how high it is: under `anchor` when it fits there, above
/// it when it fits there instead; else on the roomier side, cut to that room, so long as that
/// shows a few rows; else over the anchor, kept inside `within`.
fn place(m: &Metrics, anchor: FRect, within: FRect, full_h: f32) -> (f32, f32) {
    let gap = m.apart;
    let bottom = within.y + within.h;
    let under = anchor.y + anchor.h + gap;
    let room_under = (bottom - under).max(0.0);
    let room_over = (anchor.y - gap - within.y).max(0.0);
    if full_h <= room_under {
        return (under, full_h);
    }
    if full_h <= room_over {
        return (anchor.y - gap - full_h, full_h);
    }
    let least = full_h.min(within.h).min(2.0 * m.pad_y + 4.0 * m.row_h);
    if room_under >= room_over && room_under >= least {
        (under, room_under)
    } else if room_over > room_under && room_over >= least {
        (anchor.y - gap - room_over, room_over)
    } else {
        let h = full_h.min(within.h).max(0.0);
        (under.min(bottom - h).max(within.y), h)
    }
}

/// Lays out the box at `rect`: a soft shadow under it, the raised fill and its edge, as the
/// panels' other popups have.
fn lay_frame<H: Copy>(layer: &mut Layer<H>, rect: FRect) {
    let s = layer.scale;
    let radius = s.pt(10.0);
    for i in (1..=3u8).rev() {
        let step = s.pt(3.0) * f32::from(i);
        let shade = 2 + i * 3;
        layer.fill(
            FRect::new(
                rect.x - step,
                rect.y - step / 2.0,
                rect.w + 2.0 * step,
                rect.h + 2.0 * step,
            ),
            (shade, shade, shade + 4),
            radius + step,
        );
    }
    layer.fill(rect, theme::RAISED, radius);
    layer.push(
        rect,
        Kind::Outline {
            color: theme::LINE,
            radius,
        },
        None,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Hit {
        Close,
        Pick(usize),
    }

    fn items(n: usize) -> Vec<ListItem<Hit>> {
        (0..n)
            .map(|i| ListItem::item(format!("Item {i}"), Hit::Pick(i)))
            .collect()
    }

    fn within() -> FRect {
        FRect::new(0.0, 0.0, 800.0, 600.0)
    }

    fn list(scale: Scale, anchor: FRect, items: &[ListItem<Hit>], scroll: f32) -> ListPopup<Hit> {
        ListPopup::new(
            &crate::text::debug(),
            scale,
            anchor,
            within(),
            items,
            Hit::Close,
            scroll,
        )
    }

    fn center(r: FRect) -> (f32, f32) {
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    /// The rect of each row that takes a click, top to bottom.
    fn rows(popup: &ListPopup<Hit>) -> Vec<FRect> {
        popup
            .layer
            .widgets
            .iter()
            .filter(|w| w.hit.is_some())
            .map(|w| w.rect)
            .collect()
    }

    fn inside_of(outer: FRect, inner: FRect) -> bool {
        inner.x >= outer.x
            && inner.y >= outer.y
            && inner.x + inner.w <= outer.x + outer.w + 0.01
            && inner.y + inner.h <= outer.y + outer.h + 0.01
    }

    #[test]
    fn it_hangs_under_its_anchor_aligned_to_its_left() {
        let anchor = FRect::new(100.0, 50.0, 60.0, 30.0);
        let popup = list(Scale::mouse(1.0), anchor, &items(3), 0.0);
        assert!(popup.rect.y >= anchor.y + anchor.h);
        assert!(popup.rect.y - (anchor.y + anchor.h) < 10.0);
        assert!((popup.rect.x - anchor.x).abs() < 0.01);
        assert_eq!(popup.max_scroll(), 0.0);
    }

    #[test]
    fn it_flips_above_its_anchor_when_the_room_under_it_is_short() {
        let anchor = FRect::new(100.0, 540.0, 60.0, 30.0);
        let popup = list(Scale::mouse(1.0), anchor, &items(3), 0.0);
        assert!(popup.rect.y + popup.rect.h <= anchor.y);
        assert!(inside_of(within(), popup.rect));
    }

    #[test]
    fn it_stays_inside_the_room_it_is_given() {
        // An anchor at the right edge: the box moves left to stay in, rather than run off.
        let anchor = FRect::new(780.0, 10.0, 20.0, 20.0);
        let long = [ListItem::item(
            "A rather long item that needs room",
            Hit::Pick(0),
        )];
        let popup = list(Scale::mouse(1.0), anchor, &long, 0.0);
        assert!(inside_of(within(), popup.rect), "{:?}", popup.rect);
        // Words wider than the room: the box is cut to it.
        let longest = [ListItem::item("x".repeat(400), Hit::Pick(0))];
        let popup = list(Scale::mouse(1.0), anchor, &longest, 0.0);
        assert!((popup.rect.w - within().w).abs() < 0.01);
        assert!(inside_of(within(), popup.rect));
        // Many rows: no taller than the room, wherever the anchor is.
        for y in [0.0, 280.0, 580.0] {
            let anchor = FRect::new(10.0, y, 20.0, 20.0);
            let popup = list(Scale::mouse(1.0), anchor, &items(80), 0.0);
            assert!(inside_of(within(), popup.rect), "{y}: {:?}", popup.rect);
            assert!(popup.max_scroll() > 0.0);
        }
    }

    #[test]
    fn it_is_as_wide_as_its_widest_row_and_at_least_its_anchor() {
        let text = crate::text::debug();
        let anchor = FRect::new(10.0, 10.0, 40.0, 20.0);
        let short = [ListItem::item("Ab", Hit::Pick(0))];
        let long = [
            ListItem::item("Ab", Hit::Pick(0)),
            ListItem::item("A much longer item", Hit::Pick(1)),
        ];
        let narrow = list(Scale::mouse(1.0), anchor, &short, 0.0);
        let wide = list(Scale::mouse(1.0), anchor, &long, 0.0);
        let grew = wide.rect.w - narrow.rect.w;
        let longer = text.small().width("A much longer item") - text.small().width("Ab");
        assert!((grew - longer).abs() < 0.01, "{grew} vs {longer}");
        let broad = FRect::new(10.0, 10.0, 500.0, 20.0);
        assert!((list(Scale::mouse(1.0), broad, &short, 0.0).rect.w - 500.0).abs() < 0.01);
        // A detail and a "›" take room of their own.
        let more = [ListItem::item("Ab", Hit::Pick(0)).detail("Detail").more()];
        assert!(list(Scale::mouse(1.0), anchor, &more, 0.0).rect.w > narrow.rect.w);
    }

    #[test]
    fn a_click_picks_an_item_but_not_a_heading_a_disabled_item_or_the_padding() {
        let items = [
            ListItem::heading("Lanes"),
            ListItem::item("First", Hit::Pick(0)).lead(Lead::Badge(Letter::A)),
            ListItem::item("Second", Hit::Pick(1)).enabled(false),
            ListItem::item("Third", Hit::Pick(2)).checked(true),
        ];
        let anchor = FRect::new(100.0, 50.0, 60.0, 30.0);
        let popup = list(Scale::mouse(1.0), anchor, &items, 0.0);
        let picked = rows(&popup);
        assert_eq!(picked.len(), 2);
        let (x, y) = center(picked[0]);
        assert_eq!(popup.hit(x, y), Some(Hit::Pick(0)));
        let (x, y) = center(picked[1]);
        assert_eq!(popup.hit(x, y), Some(Hit::Pick(2)));
        // The heading: above the first item; the disabled item: between the two.
        let x = popup.rect.x + popup.rect.w / 2.0;
        assert_eq!(popup.hit(x, picked[0].y - 2.0), None);
        assert_eq!(popup.hit(x, picked[0].y + picked[0].h + 2.0), None);
        // The box's padding, and off it.
        assert_eq!(popup.hit(x, popup.rect.y + 1.0), None);
        assert!(popup.covers(x, popup.rect.y + 1.0));
        assert_eq!(popup.hit(5.0, 5.0), Some(Hit::Close));
        assert!(!popup.covers(5.0, 5.0));
    }

    #[test]
    fn scrolling_is_clamped_and_moves_the_rows() {
        let anchor = FRect::new(10.0, 0.0, 40.0, 20.0);
        let all = items(80);
        let top = list(Scale::mouse(1.0), anchor, &all, 0.0);
        let max = top.max_scroll();
        assert!(max > 0.0);
        assert_eq!(list(Scale::mouse(1.0), anchor, &all, -50.0).scroll, 0.0);
        assert_eq!(list(Scale::mouse(1.0), anchor, &all, f32::NAN).scroll, 0.0);
        let end = list(Scale::mouse(1.0), anchor, &all, max + 500.0);
        assert!((end.scroll - max).abs() < 0.01);
        // Scrolled to the end, the last item is the last row, and the first takes no click.
        let last = *rows(&end).last().unwrap();
        let (x, y) = center(last);
        assert_eq!(end.hit(x, y), Some(Hit::Pick(79)));
        assert!(rows(&end).iter().all(|r| r.y + r.h > end.body.y));
        let (x, y) = center(rows(&top)[0]);
        assert_eq!(top.hit(x, y), Some(Hit::Pick(0)));
        assert_ne!(end.hit(x, y), Some(Hit::Pick(0)));
    }

    #[test]
    fn a_row_is_a_finger_high_on_a_touch_screen_and_compact_with_a_mouse() {
        let anchor = FRect::new(10.0, 10.0, 40.0, 20.0);
        for px in [1.0, 2.0, 3.0] {
            let touch = Scale::touch(px);
            let popup = list(touch, anchor, &items(3), 0.0);
            for row in rows(&popup) {
                assert!(row.h >= touch.target(), "{px}: {}", row.h);
            }
            let mouse = Scale::mouse(px);
            let popup = list(mouse, anchor, &items(3), 0.0);
            for row in rows(&popup) {
                assert!(row.h < touch.target(), "{px}: {}", row.h);
            }
        }
    }

    #[test]
    fn the_words_line_up_whether_checked_or_led_or_not() {
        let items = [
            ListItem::item("One", Hit::Pick(0)).checked(true),
            ListItem::item("Two", Hit::Pick(1)).lead(Lead::Badge(Letter::A)),
            ListItem::item("Three", Hit::Pick(2)),
        ];
        let anchor = FRect::new(10.0, 10.0, 40.0, 20.0);
        let popup = list(Scale::mouse(1.0), anchor, &items, 0.0);
        let starts: Vec<f32> = popup
            .layer
            .widgets
            .iter()
            .filter_map(|w| match &w.kind {
                Kind::Label { text, .. } if ["One", "Two", "Three"].contains(&text.as_str()) => {
                    Some(w.rect.x)
                }
                _ => None,
            })
            .collect();
        assert_eq!(starts.len(), 3);
        assert!(starts.iter().all(|&x| (x - starts[0]).abs() < 0.01));
    }

    #[test]
    fn a_shape_lead_is_a_picture_of_its_boxes_in_their_letters_colors() {
        let text = crate::text::debug();
        let s = Scale::mouse(1.0);
        let (a, b) = (Letter::A, Letter::from_index(1).unwrap());
        let shape = Lead::Shape(vec![
            (a, FRect::new(0.0, 0.0, 0.5, 1.0)),
            (b, FRect::new(0.5, 0.0, 0.5, 1.0)),
        ]);
        let items = [
            ListItem::item("Side by side", Hit::Pick(0)).lead(shape.clone()),
            ListItem::item("Plain", Hit::Pick(1)),
        ];
        let anchor = FRect::new(10.0, 10.0, 40.0, 20.0);
        let popup = list(s, anchor, &items, 0.0);
        // Wider than a badge, as tall: the words of every item start after it.
        let m = Metrics::new(&text, s);
        let lead_w = m.lead_w(&text, s, &shape);
        assert!((lead_w - m.lead_side * SHAPE_ASPECT).abs() < 0.01);
        assert!(lead_w > m.lead_w(&text, s, &Lead::Badge(a)));
        let fills: Vec<(FRect, Rgb)> = popup
            .layer
            .widgets
            .iter()
            .filter_map(|w| match w.kind {
                Kind::Fill { color, .. } if [a.color(), b.color()].contains(&color) => {
                    Some((w.rect, color))
                }
                _ => None,
            })
            .collect();
        assert_eq!(fills.len(), 2);
        let (left, right) = (fills[0].0, fills[1].0);
        assert_eq!((fills[0].1, fills[1].1), (a.color(), b.color()));
        assert!(left.x + left.w < right.x, "a thin gap between");
        assert!((left.h - right.h).abs() < 0.01 && (left.y - right.y).abs() < 0.01);
        let picture_w = right.x + right.w - left.x;
        assert!(picture_w <= lead_w && picture_w > lead_w - 4.0);
        let starts: Vec<f32> = popup
            .layer
            .widgets
            .iter()
            .filter_map(|w| match &w.kind {
                Kind::Label { text, .. } if text == "Side by side" || text == "Plain" => {
                    Some(w.rect.x)
                }
                _ => None,
            })
            .collect();
        assert_eq!(starts.len(), 2);
        assert!((starts[0] - starts[1]).abs() < 0.01);
        assert!(starts[0] >= right.x + right.w);
    }

    #[test]
    fn a_badge_is_its_letter_on_its_color_never_bare() {
        let mut layer: Layer<Hit> = Layer::new(Scale::mouse(1.0), ui::THEME);
        let letter = Letter::from_index(2).unwrap();
        badge(&mut layer, FRect::new(0.0, 0.0, 30.0, 20.0), letter);
        let fill = layer
            .widgets
            .iter()
            .find_map(|w| match w.kind {
                Kind::Fill { color, .. } => Some((w.rect, color)),
                _ => None,
            })
            .unwrap();
        // Square, centered in the rect given.
        assert_eq!(fill.0.w, fill.0.h);
        assert!((fill.0.x - 5.0).abs() < 0.01);
        assert_eq!(fill.1, letter.color());
        let label = layer
            .widgets
            .iter()
            .find_map(|w| match &w.kind {
                Kind::Label { text, color, .. } => Some((text.clone(), *color)),
                _ => None,
            })
            .unwrap();
        assert_eq!(label, ("C".to_owned(), Letter::INK));
        // The letter's size follows the badge's: a small chip still writes it.
        let s = Scale::mouse(2.0);
        assert_eq!(badge_size(s, s.pt(12.0)), Size::Tiny);
        assert_eq!(badge_size(s, s.pt(20.0)), Size::Small);
        assert_eq!(badge_size(s, s.pt(40.0)), Size::Large);
    }
}
