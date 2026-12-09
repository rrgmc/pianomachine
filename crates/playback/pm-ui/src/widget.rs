//! The widgets the screens are built from: buttons, switches, choices of several, steppers,
//! chips, and a panel that opens at the side, in one set of colors.
//!
//! **Sizes are in points**, turned into pixels by a [`Scale`] made from the window's display
//! scale, so a widget is as big on a Retina screen as on any other. On a touch screen
//! ([`Scale::touch`]) nothing to press is smaller than [`Scale::TOUCH_TARGET`] points.
//!
//! Widgets are laid out into a [`Layer`] with no drawing: each is a rectangle, what it shows, and
//! what a click on it means (`H`, the screen's own hit type). The same layer draws and answers
//! [`Layer::hit`], so a click is found from the layout that draws it and is tested without a
//! window. The helpers ([`Layer::stepper`], [`Layer::choice`] and the rest) lay out a widget made
//! of several pieces, each piece a widget of its own.
//!
//! A widget's picture is a [`Picture`]: this crate's [`Glyph`]s, or an app's own type of them
//! (`Layer<H, P>`).
//!
//! Nothing here holds words: every label arrives worded.

use sdl3::pixels::Color;
use sdl3::render::{FPoint, FRect, WindowCanvas};

use crate::color::Rgb;
use crate::glyph::{Glyph, Picture};
use crate::shapes::{Shapes, fcolor};
use crate::text::Text;

/// Points to pixels, and whether the screen is touched rather than clicked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale {
    /// Pixels per point: the window's display scale, 2 on a Retina screen.
    pub px: f32,
    /// Whether the screen is a touch screen, a tablet's: what is pressed is at least
    /// [`Scale::TOUCH_TARGET`] points, and the panel buttons are pictures only.
    pub touch: bool,
}

impl Default for Scale {
    fn default() -> Self {
        Self {
            px: 1.0,
            touch: false,
        }
    }
}

impl Scale {
    /// The least a finger can press reliably, in points: Apple's guideline.
    pub const TOUCH_TARGET: f32 = 44.0;
    /// The least a mouse presses comfortably, in points.
    pub const MOUSE_TARGET: f32 = 30.0;

    /// A scale of `px` pixels per point, at least 1; `touch` for a touch screen.
    #[must_use]
    pub fn new(px: f32, touch: bool) -> Self {
        Self {
            px: if px.is_finite() { px.max(1.0) } else { 1.0 },
            touch,
        }
    }

    /// `points` in pixels.
    #[must_use]
    pub fn pt(&self, points: f32) -> f32 {
        points * self.px
    }

    /// The height of a button, in pixels: the touch target on a touch screen.
    #[must_use]
    pub fn target(&self) -> f32 {
        self.pt(if self.touch {
            Self::TOUCH_TARGET
        } else {
            Self::MOUSE_TARGET
        })
    }

    /// The room between widgets, in pixels.
    #[must_use]
    pub fn gap(&self) -> f32 {
        self.pt(if self.touch { 8.0 } else { 6.0 })
    }
}

/// The colors of the widgets: a night stage with quiet panels and one amber accent. Constants, as
/// there is one look; an app adds the colors of its own meanings beside them.
pub mod theme {
    use crate::color::Rgb;

    /// Behind everything.
    pub const STAGE: Rgb = (16, 18, 24);
    /// A panel, the title row and the bottom bar.
    pub const PANEL: Rgb = (25, 28, 37);
    /// A button on a panel, a chosen tab.
    pub const RAISED: Rgb = (34, 38, 50);
    /// Between things: borders, rules, an empty track.
    pub const LINE: Rgb = (44, 49, 64);
    /// A choice chosen in a choice of several.
    pub const CHOSEN: Rgb = (58, 64, 80);
    /// Writing.
    pub const INK: Rgb = (232, 234, 240);
    /// Writing that matters less: subtitles, buttons at rest.
    pub const DIM: Rgb = (141, 147, 163);
    /// The accent: what is on, what is played, the main button.
    pub const ACCENT: Rgb = (245, 179, 1);
    /// Writing on the accent.
    pub const ON_ACCENT: Rgb = (17, 17, 17);
    /// A notice's background and border, warm.
    pub const NOTICE: Rgb = (42, 36, 18);
    /// A notice's border.
    pub const NOTICE_LINE: Rgb = (92, 74, 18);
    /// Something that went wrong.
    pub const PROBLEM: Rgb = (240, 140, 90);
}

/// How a button looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// No background until it is on or the mouse is over it: the title row's buttons and tabs.
    Plain,
    /// As [`Style::Plain`], but while on its words, picture and border are in the accent: a
    /// second, stronger on, for a button with three states.
    PlainAccent,
    /// As [`Style::PlainAccent`], in this color rather than the accent: a third state.
    PlainTint(Rgb),
    /// A rounded pill with a border, lit in the accent while on.
    Chip,
    /// As [`Style::Chip`], with [`chip_more_width`] kept free at its right end for a picture
    /// laid over it as a widget of its own, hit apart: a chip with a menu.
    ChipMore,
    /// As [`Style::Chip`], dimmed: a button that does nothing now, kept in its place so the
    /// buttons beside it do not move.
    ChipDisabled,
    /// A small rounded box, filled in ink while on: the parts' Solo and lane buttons.
    Mini,
    /// As [`Style::Mini`], barely rounded: a cell of the Parts panel's grid picker, which stands
    /// for a lane of the stage and so is drawn as square as the lane is.
    Cell,
    /// A round button on a raised fill: the bottom bar's.
    Round,
    /// A round button in the accent: play.
    Primary,
    /// One choice of several, side by side on a shared track: filled while chosen.
    Segment,
    /// As [`Style::Segment`], filled in this color while chosen, its words and picture in the ink
    /// that reads on it: a part's role.
    SegmentTint(Rgb),
}

/// Where text sits in its rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// At the left.
    Left,
    /// In the middle.
    Center,
    /// At the right.
    Right,
}

/// Which of the font's sizes text is drawn in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    /// The font's full size: titles.
    Large,
    /// [`Text::small`]: everything else.
    Small,
    /// [`Text::tiny`]: a word that has to fit a small button.
    Tiny,
}

impl Size {
    fn of(self, text: &Text) -> &Text {
        match self {
            Self::Large => text,
            Self::Small => text.small(),
            Self::Tiny => text.tiny(),
        }
    }
}

/// What a widget shows; `P` its pictures.
#[derive(Debug, Clone, PartialEq)]
pub enum Kind<P = Glyph> {
    /// A rounded fill: a group's background, a panel, a track.
    Fill {
        /// Its color.
        color: Rgb,
        /// The corners' radius, in pixels.
        radius: f32,
    },
    /// A rounded outline.
    Outline {
        /// Its color.
        color: Rgb,
        /// The corners' radius, in pixels.
        radius: f32,
    },
    /// Text, on one line, cut short with an ellipsis when it does not fit.
    Label {
        /// The words.
        text: String,
        /// Which size.
        size: Size,
        /// Its color.
        color: Rgb,
        /// Where it sits.
        align: Align,
    },
    /// A picture on its own.
    Picture {
        /// Which.
        glyph: P,
        /// Its color.
        color: Rgb,
    },
    /// Something to press: a label, a picture, or both, the picture first.
    Button {
        /// The words; empty for a picture alone.
        label: String,
        /// The picture, if any.
        glyph: Option<P>,
        /// How it looks.
        style: Style,
        /// Whether it is on, chosen or lit.
        on: bool,
    },
    /// An on/off switch: a track with a knob, the knob right and the track lit while on.
    Switch {
        /// Whether it is on.
        on: bool,
    },
    /// A disc: a light.
    Dot {
        /// Its color.
        color: Rgb,
    },
    /// Bars side by side, standing from the foot: a chart of how busy something is over time.
    Bars {
        /// Each bar's height, from 0 (none) to 1 (the widget's height), left to right.
        heights: Vec<f32>,
        /// Their color.
        color: Rgb,
        /// A line across them at a place from 0 (the left) to 1 (the right), in its color.
        mark: Option<(f32, Rgb)>,
    },
    /// A 2D saturation (left to right) by brightness/value (bottom to top) color field for `hue`,
    /// with a circular marker at `(sat, val)`.
    ColorField {
        /// Hue in `0.0..360.0`.
        hue: f32,
        /// Saturation in `0.0..=1.0`.
        sat: f32,
        /// Value/brightness in `0.0..=1.0`.
        val: f32,
    },
    /// A horizontal rainbow hue spectrum (`0.0..360.0`), with a circular handle at `hue`.
    HueBar {
        /// Hue in `0.0..360.0`.
        hue: f32,
    },
}

/// One widget: where it is, what it shows, and what a click on it means.
#[derive(Debug, Clone, PartialEq)]
pub struct Widget<H, P = Glyph> {
    /// Where, in pixels.
    pub rect: FRect,
    /// What it shows.
    pub kind: Kind<P>,
    /// What a click on it means; `None` for one that only shows.
    pub hit: Option<H>,
}

/// Widgets laid out, in the order they are drawn: a later one is over an earlier one.
#[derive(Debug, Clone, PartialEq)]
pub struct Layer<H, P = Glyph> {
    /// The widgets.
    pub widgets: Vec<Widget<H, P>>,
    /// The scale they were laid out at.
    pub scale: Scale,
}

/// Whether `(x, y)` is in `rect`.
#[must_use]
pub fn inside(rect: FRect, x: f32, y: f32) -> bool {
    x >= rect.x && x < rect.x + rect.w && y >= rect.y && y < rect.y + rect.h
}

/// The width a button needs for `label`, and a picture if it `has_glyph`, at `scale`, in pixels,
/// its text in `text`'s small size.
#[must_use]
pub fn button_width(text: &Text, scale: Scale, label: &str, has_glyph: bool) -> f32 {
    let pad = scale.pt(12.0);
    let glyph_w = if has_glyph { glyph_side(scale) } else { 0.0 };
    let between = if has_glyph && !label.is_empty() {
        scale.pt(7.0)
    } else {
        0.0
    };
    let label_w = if label.is_empty() {
        0.0
    } else {
        text.small().width(label)
    };
    if label.is_empty() {
        // A picture alone is square.
        return scale.target();
    }
    pad * 2.0 + glyph_w + between + label_w
}

/// The width a [`Style::ChipMore`] keeps at its right end for its menu's picture, in pixels:
/// what [`button_width`] gives it more than a chip of its words.
#[must_use]
pub fn chip_more_width(scale: Scale) -> f32 {
    glyph_side(scale) + scale.pt(6.0)
}

/// The side of a picture on a button, in pixels.
#[must_use]
pub fn glyph_side(scale: Scale) -> f32 {
    scale.pt(18.0)
}

/// A stepper's button, in pixels: wider where a finger works it.
fn stepper_side(scale: Scale) -> f32 {
    if scale.touch {
        scale.pt(40.0)
    } else {
        scale.pt(30.0)
    }
}

/// The room a stepper keeps for its value, in points: a longer value takes its own width.
const STEPPER_VALUE: f32 = 56.0;

/// The width a [`Layer::stepper`] showing `value` takes, in pixels: its two buttons, the room its
/// value keeps and the gaps between them. A layout asks before it decides how many steppers fit a
/// line.
#[must_use]
pub fn stepper_width(scale: Scale, text: &Text, value: &str) -> f32 {
    let value_w = text.small().width(value).max(scale.pt(STEPPER_VALUE));
    stepper_side(scale) * 2.0 + value_w + scale.pt(6.0) * 2.0
}

impl<H: Copy, P: Picture> Layer<H, P> {
    /// An empty layer at `scale`.
    #[must_use]
    pub fn new(scale: Scale) -> Self {
        Self {
            widgets: Vec::new(),
            scale,
        }
    }

    /// Moves every widget down by `dy` pixels (up, for a negative one).
    pub fn shift(&mut self, dy: f32) {
        for widget in &mut self.widgets {
            widget.rect.y += dy;
        }
    }

    /// Adds a widget.
    pub fn push(&mut self, rect: FRect, kind: Kind<P>, hit: Option<H>) {
        self.widgets.push(Widget { rect, kind, hit });
    }

    /// Adds a button.
    pub fn button(
        &mut self,
        rect: FRect,
        (label, glyph): (&str, Option<P>),
        style: Style,
        on: bool,
        hit: H,
    ) {
        self.push(
            rect,
            Kind::Button {
                label: label.to_owned(),
                glyph,
                style,
                on,
            },
            Some(hit),
        );
    }

    /// Adds a label.
    pub fn label(&mut self, rect: FRect, text: &str, size: Size, color: Rgb, align: Align) {
        self.push(
            rect,
            Kind::Label {
                text: text.to_owned(),
                size,
                color,
                align,
            },
            None,
        );
    }

    /// Adds a rounded fill.
    pub fn fill(&mut self, rect: FRect, color: Rgb, radius: f32) {
        self.push(rect, Kind::Fill { color, radius }, None);
    }

    /// Adds an on/off switch, [`Layer::switch_size`] at the right of `row`, centered in it.
    pub fn switch(&mut self, row: FRect, on: bool, hit: H) {
        let (w, h) = self.switch_size();
        let rect = FRect::new(row.x + row.w - w, row.y + (row.h - h) / 2.0, w, h);
        self.push(rect, Kind::Switch { on }, Some(hit));
    }

    /// A switch's width and height, in pixels.
    #[must_use]
    pub fn switch_size(&self) -> (f32, f32) {
        let s = self.scale;
        if s.touch {
            (s.pt(51.0), s.pt(31.0))
        } else {
            (s.pt(42.0), s.pt(24.0))
        }
    }

    /// Adds a stepper at the right of `row`: a minus button, `value`, and a plus button; returns
    /// its left edge.
    pub fn stepper(&mut self, text: &Text, row: FRect, value: &str, (minus, plus): (H, H)) -> f32 {
        let s = self.scale;
        let side = stepper_side(s);
        let value_w = text.small().width(value).max(s.pt(STEPPER_VALUE));
        let gap = s.pt(6.0);
        let w = side * 2.0 + value_w + gap * 2.0;
        let x = row.x + row.w - w;
        let y = row.y + (row.h - side) / 2.0;
        let rect = |x| FRect::new(x, y, side, side);
        self.button(
            rect(x),
            ("", Some(Glyph::Minus.into())),
            Style::Mini,
            false,
            minus,
        );
        self.label(
            FRect::new(x + side + gap, y, value_w, side),
            value,
            Size::Small,
            theme::INK,
            Align::Center,
        );
        self.button(
            rect(x + w - side),
            ("", Some(Glyph::Plus.into())),
            Style::Mini,
            false,
            plus,
        );
        x
    }

    /// The width a choice of `options` takes, in pixels.
    #[must_use]
    pub fn choice_width(&self, text: &Text, options: &[String]) -> f32 {
        let items: Vec<(&str, Option<P>)> = options.iter().map(|o| (o.as_str(), None)).collect();
        self.segments_width(text, &items)
    }

    /// The width a choice of `items`, each its words and a picture, takes, in pixels.
    #[must_use]
    pub fn segments_width(&self, text: &Text, items: &[(&str, Option<P>)]) -> f32 {
        let inner: f32 = items
            .iter()
            .map(|&item| self.segment_need(text, item))
            .sum();
        inner + self.scale.pt(4.0)
    }

    /// How wide one option of a choice needs to be: its picture, its words and its padding.
    fn segment_need(&self, text: &Text, (label, glyph): (&str, Option<P>)) -> f32 {
        let s = self.scale;
        let pad = s.pt(9.0);
        let words = if label.is_empty() {
            0.0
        } else {
            text.small().width(label)
        };
        let picture = glyph.map_or(0.0, |_| glyph_side(s));
        let between = if glyph.is_some() && !label.is_empty() {
            s.pt(7.0)
        } else {
            0.0
        };
        words + picture + between + 2.0 * pad
    }

    /// Adds a choice of several in `rect`, side by side on a track, `chosen` filled; each option
    /// as wide as its words need, the rest shared out, so the track fills `rect`. `accent` gives
    /// an option the accent while chosen.
    pub fn choice(
        &mut self,
        text: &Text,
        rect: FRect,
        (options, chosen): (&[String], Option<usize>),
        accent: impl Fn(usize) -> bool,
        hit: impl Fn(usize) -> H,
    ) {
        let items: Vec<(&str, Option<P>)> = options.iter().map(|o| (o.as_str(), None)).collect();
        let tint = |i| accent(i).then_some(theme::ACCENT);
        self.segments(text, rect, (&items, chosen), tint, hit);
    }

    /// As [`Layer::choice`], each option its words, a picture, or both; `tint` gives an option
    /// the color it is filled with while chosen.
    pub fn segments(
        &mut self,
        text: &Text,
        rect: FRect,
        (items, chosen): (&[(&str, Option<P>)], Option<usize>),
        tint: impl Fn(usize) -> Option<Rgb>,
        hit: impl Fn(usize) -> H,
    ) {
        let s = self.scale;
        let inset = s.pt(2.0);
        let radius = s.pt(8.0);
        self.fill(rect, theme::RAISED, radius);
        let needs: Vec<f32> = items
            .iter()
            .map(|&item| self.segment_need(text, item))
            .collect();
        let total: f32 = needs.iter().sum();
        let room = rect.w - 2.0 * inset;
        // What is left over is shared out evenly; too little, and each shrinks in proportion.
        let extra = ((room - total) / items.len().max(1) as f32).max(0.0);
        let squeeze = if total > room { room / total } else { 1.0 };
        let mut x = rect.x + inset;
        for (i, (&item, need)) in items.iter().zip(&needs).enumerate() {
            let w = need * squeeze + extra;
            let style = tint(i).map_or(Style::Segment, Style::SegmentTint);
            self.button(
                FRect::new(x, rect.y + inset, w, rect.h - 2.0 * inset),
                item,
                style,
                chosen == Some(i),
                hit(i),
            );
            x += w;
        }
    }

    /// What a click at `(x, y)` means: the topmost widget there that takes clicks.
    #[must_use]
    pub fn hit(&self, x: f32, y: f32) -> Option<H> {
        self.widgets
            .iter()
            .rev()
            .filter(|w| w.hit.is_some())
            .find(|w| inside(w.rect, x, y))
            .and_then(|w| w.hit)
    }

    /// Whether `(x, y)` is on any widget, taking clicks or not.
    #[must_use]
    pub fn covers(&self, x: f32, y: f32) -> bool {
        self.widgets.iter().any(|w| inside(w.rect, x, y))
    }

    /// Draws every widget, with `text`; `pointer`, where the mouse is, lights the button under it.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        pointer: Option<(f32, f32)>,
    ) -> Result<(), sdl3::Error> {
        let over = pointer.and_then(|(x, y)| {
            self.widgets
                .iter()
                .rposition(|w| w.hit.is_some() && inside(w.rect, x, y))
        });
        // Every widget's shapes into one pen, and its words gathered to be drawn after them:
        // SDL's OpenGL ES renderer joins draws in a row into one call to the driver only while
        // they share a texture, so a button's fill and then its words broke the run at every
        // button. A shape that would lie over words already gathered draws what is gathered
        // first, so widgets laid over others still cover them.
        let mut pen = Shapes::default();
        let mut words: Vec<Words<'_>> = Vec::new();
        for (i, widget) in self.widgets.iter().enumerate() {
            let shaped = !matches!(widget.kind, Kind::Label { .. });
            if shaped && words.iter().any(|w| overlaps(w.room, widget.rect)) {
                pen.draw(canvas)?;
                draw_words(canvas, &mut words)?;
            }
            let hover = over == Some(i);
            if let Some(w) = widget_shapes(&mut pen, text, self.scale, widget, hover) {
                words.push(w);
            }
        }
        pen.draw(canvas)?;
        draw_words(canvas, &mut words)
    }
}

/// A widget's words, gathered by [`Layer::draw`] to be drawn after the shapes.
struct Words<'a> {
    font: &'a Text,
    words: &'a str,
    room: FRect,
    color: Rgb,
    align: Align,
}

/// Draws `words` and forgets them.
fn draw_words(canvas: &mut WindowCanvas, words: &mut Vec<Words<'_>>) -> Result<(), sdl3::Error> {
    let drawn = words
        .iter()
        .try_for_each(|w| draw_label(canvas, w.font, w.words, w.room, w.color, w.align));
    words.clear();
    drawn
}

/// Whether `a` and `b` share any area; touching edges do not.
fn overlaps(a: FRect, b: FRect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

/// Adds one widget's shapes to `pen`, and returns its words, to be drawn after; `hover` while
/// the mouse is over it.
fn widget_shapes<'a, H, P: Picture>(
    pen: &mut Shapes,
    text: &'a Text,
    scale: Scale,
    widget: &'a Widget<H, P>,
    hover: bool,
) -> Option<Words<'a>> {
    let r = widget.rect;
    match &widget.kind {
        Kind::Fill { color, radius } => pen.rounded(r, *radius, *color),
        Kind::Outline { color, radius } => {
            pen.rounded_outline(r, *radius, scale.pt(1.0), *color);
        }
        Kind::Label {
            text: words,
            size,
            color,
            align,
        } => {
            return Some(Words {
                font: size.of(text),
                words,
                room: r,
                color: *color,
                align: *align,
            });
        }
        Kind::Picture { glyph, color } => {
            let side = r.w.min(r.h);
            let square = FRect::new(
                r.x + (r.w - side) / 2.0,
                r.y + (r.h - side) / 2.0,
                side,
                side,
            );
            glyph.draw(pen, square, *color);
        }
        Kind::Button {
            label,
            glyph,
            style,
            on,
        } => {
            return button_shapes(pen, text, scale, r, (label, *glyph), *style, (*on, hover));
        }
        Kind::Switch { on } => {
            let track = if *on { theme::ACCENT } else { theme::LINE };
            pen.rounded(r, r.h / 2.0, track);
            let inset = scale.pt(3.0);
            let knob = r.h - 2.0 * inset;
            let x = if *on {
                r.x + r.w - inset - knob
            } else {
                r.x + inset
            };
            pen.circle(
                (x + knob / 2.0, r.y + r.h / 2.0),
                knob / 2.0,
                (255, 255, 255),
            );
        }
        Kind::Dot { color } => {
            pen.circle(
                (r.x + r.w / 2.0, r.y + r.h / 2.0),
                r.w.min(r.h) / 2.0,
                *color,
            );
        }
        Kind::Bars {
            heights,
            color,
            mark,
        } => bars_shapes(pen, r, heights, *color, *mark),
        Kind::ColorField { hue, sat, val } => draw_color_field(pen, scale, r, *hue, *sat, *val),
        Kind::HueBar { hue } => draw_hue_bar(pen, scale, r, *hue),
    }
    None
}

/// Draws an HSV saturation–value gradient across `r` for `hue` with a contrasting reticle at
/// `(sat, val)`.
fn draw_color_field(pen: &mut Shapes, scale: Scale, r: FRect, hue: f32, sat: f32, val: f32) {
    // An 8x8 bilinear mesh keeps every vertex opaque (no blend-mode changes) and interpolates the
    // bilinear HSV surface to sub-channel accuracy in a single GPU draw call.
    const STEPS: usize = 8;
    for row in 0..STEPS {
        let v0 = 1.0 - row as f32 / STEPS as f32;
        let v1 = 1.0 - (row + 1) as f32 / STEPS as f32;
        let y0 = r.y + row as f32 / STEPS as f32 * r.h;
        let y1 = r.y + (row + 1) as f32 / STEPS as f32 * r.h;
        for col in 0..STEPS {
            let s0 = col as f32 / STEPS as f32;
            let s1 = (col + 1) as f32 / STEPS as f32;
            let x0 = r.x + s0 * r.w;
            let x1 = r.x + s1 * r.w;
            let c00 = fcolor(crate::color::hsv_to_rgb(hue, s0, v0));
            let c10 = fcolor(crate::color::hsv_to_rgb(hue, s1, v0));
            let c11 = fcolor(crate::color::hsv_to_rgb(hue, s1, v1));
            let c01 = fcolor(crate::color::hsv_to_rgb(hue, s0, v1));
            pen.quad_gradient(
                [
                    FPoint::new(x0, y0),
                    FPoint::new(x1, y0),
                    FPoint::new(x1, y1),
                    FPoint::new(x0, y1),
                ],
                [c00, c10, c11, c01],
            );
        }
    }
    pen.rounded_outline(r, scale.pt(2.0), scale.pt(1.0), theme::LINE);
    let cx = r.x + sat.clamp(0.0, 1.0) * r.w;
    let cy = r.y + (1.0 - val.clamp(0.0, 1.0)) * r.h;
    let picked = crate::color::hsv_to_rgb(hue, sat, val);
    pen.circle((cx, cy), scale.pt(7.0), (20, 20, 24));
    pen.circle((cx, cy), scale.pt(5.5), (255, 255, 255));
    pen.circle((cx, cy), scale.pt(3.8), picked);
}

/// Draws a full 0°–360° rainbow hue bar across `r` with a circular handle at `hue`.
fn draw_hue_bar(pen: &mut Shapes, scale: Scale, r: FRect, hue: f32) {
    const STOPS: [Rgb; 7] = [
        (255, 0, 0),
        (255, 255, 0),
        (0, 255, 0),
        (0, 255, 255),
        (0, 0, 255),
        (255, 0, 255),
        (255, 0, 0),
    ];
    let seg_w = r.w / 6.0;
    for i in 0..6 {
        let x0 = r.x + i as f32 * seg_w;
        let x1 = r.x + (i + 1) as f32 * seg_w;
        let left = fcolor(STOPS[i]);
        let right = fcolor(STOPS[i + 1]);
        pen.quad_gradient(
            [
                FPoint::new(x0, r.y),
                FPoint::new(x1, r.y),
                FPoint::new(x1, r.y + r.h),
                FPoint::new(x0, r.y + r.h),
            ],
            [left, right, right, left],
        );
    }
    pen.rounded_outline(r, scale.pt(2.0), scale.pt(1.0), theme::LINE);
    let t = (hue.rem_euclid(360.0) / 360.0).clamp(0.0, 1.0);
    let cx = r.x + t * r.w;
    let cy = r.y + r.h / 2.0;
    let pure = crate::color::hsv_to_rgb(hue, 1.0, 1.0);
    let radius = (r.h * 0.5).max(scale.pt(7.0));
    pen.circle((cx, cy), radius + scale.pt(1.5), (20, 20, 24));
    pen.circle((cx, cy), radius, (255, 255, 255));
    pen.circle((cx, cy), (radius - scale.pt(2.0)).max(scale.pt(2.0)), pure);
}

/// Draws `heights` as bars across `r`, side by side, each standing from its foot as high as its
/// height (0 to 1) says, in `color`; and the mark, a line at its place from 0 to 1 in its color.
fn bars_shapes(pen: &mut Shapes, r: FRect, heights: &[f32], color: Rgb, mark: Option<(f32, Rgb)>) {
    let bin_w = r.w / heights.len().max(1) as f32;
    // Each bar from where the last one ended, so no seams show between them.
    for (at, height) in heights.iter().copied().enumerate() {
        if height <= 0.0 {
            continue;
        }
        let x = (r.x + at as f32 * bin_w).round();
        let w = (r.x + (at + 1) as f32 * bin_w).round() - x;
        let h = (r.h * height.min(1.0)).round().max(1.0);
        pen.rect(FRect::new(x, r.y + r.h - h, w, h), color);
    }
    if let Some((at, ink)) = mark {
        let x = r.x + at.clamp(0.0, 1.0) * (r.w - 1.0);
        pen.rect(FRect::new(x, r.y, 1.5, r.h), ink);
    }
}

/// Adds a button in `r` to `pen`, and returns its words, to be drawn after.
fn button_shapes<'a, P: Picture>(
    pen: &mut Shapes,
    text: &'a Text,
    scale: Scale,
    r: FRect,
    (label, glyph): (&'a str, Option<P>),
    style: Style,
    (on, hover): (bool, bool),
) -> Option<Words<'a>> {
    let radius = match style {
        Style::Round | Style::Primary => r.h.min(r.w) / 2.0,
        Style::Chip | Style::ChipMore | Style::ChipDisabled => r.h / 2.0,
        Style::Mini | Style::Segment | Style::SegmentTint(_) => scale.pt(7.0),
        Style::Cell => scale.pt(3.0),
        Style::Plain | Style::PlainAccent | Style::PlainTint(_) => scale.pt(8.0),
    };
    let lift = |c: Rgb| {
        if hover {
            crate::color::tint(c, 0.08)
        } else {
            c
        }
    };
    let (fill, ink, edge) = match (style, on) {
        (Style::Plain, true) => (Some(theme::RAISED), theme::INK, None),
        (Style::PlainAccent, true) => (Some(theme::RAISED), theme::ACCENT, Some(theme::ACCENT)),
        (Style::PlainTint(tint), true) => (Some(theme::RAISED), tint, Some(tint)),
        (Style::Plain | Style::PlainAccent | Style::PlainTint(_), false) => (
            hover.then_some(theme::RAISED),
            if hover { theme::INK } else { theme::DIM },
            None,
        ),
        (Style::Chip | Style::ChipMore, true) => (
            Some(lift(theme::RAISED)),
            theme::ACCENT,
            Some(theme::ACCENT),
        ),
        (Style::Chip | Style::ChipMore, false) => {
            (Some(lift(theme::RAISED)), theme::INK, Some(theme::LINE))
        }
        (Style::ChipDisabled, _) => (None, theme::LINE, Some(theme::LINE)),
        (Style::Mini | Style::Cell, true) => (Some(theme::INK), theme::ON_ACCENT, Some(theme::INK)),
        (Style::Mini | Style::Cell, false) => (
            hover.then_some(theme::RAISED),
            theme::DIM,
            Some(theme::LINE),
        ),
        (Style::Round, _) => (Some(lift(theme::RAISED)), theme::INK, None),
        (Style::Primary, _) => (Some(lift(theme::ACCENT)), theme::ON_ACCENT, None),
        (Style::Segment, true) => (Some(theme::CHOSEN), theme::INK, None),
        (Style::SegmentTint(color), true) => (Some(color), crate::color::text_on(color), None),
        (Style::Segment | Style::SegmentTint(_), false) => (
            hover.then_some(theme::CHOSEN),
            if hover { theme::INK } else { theme::DIM },
            None,
        ),
    };
    if let Some(fill) = fill {
        pen.rounded(r, radius, fill);
    }
    if let Some(edge) = edge {
        pen.rounded_outline(r, radius, scale.pt(1.0), edge);
    }
    let small = text.small();
    let side = if style == Style::Primary {
        (r.h * 0.42).min(glyph_side(scale) * 1.2)
    } else {
        // A picture alone fills more of a small button, so it reads at a glance.
        glyph_side(scale).min(r.h * if label.is_empty() { 0.8 } else { 0.6 })
    };
    let between = scale.pt(7.0);
    let label_w = small.width(label);
    let content = glyph.map_or(0.0, |_| side)
        + if glyph.is_some() && !label.is_empty() {
            between
        } else {
            0.0
        }
        + label_w;
    // Centered; a label too long for its button starts at the left and is cut. A picture alone
    // is always centered: the room it wants is most of a small square button, and holding it off
    // the left edge pushed it over the right one, cutting it.
    let pad = scale.pt(6.0);
    // The room at the right a menu's picture takes, kept out of the face's.
    let face = match style {
        Style::ChipMore => FRect::new(r.x, r.y, (r.w - chip_more_width(scale)).max(0.0), r.h),
        _ => r,
    };
    let mut x = content_x(face, content, pad, label.is_empty());
    if let Some(glyph) = glyph {
        glyph.draw(
            pen,
            FRect::new(x, r.y + (r.h - side) / 2.0, side, side),
            ink,
        );
        x += side + between;
    }
    (!label.is_empty()).then(|| Words {
        font: small,
        words: label,
        room: FRect::new(x, r.y, (face.x + face.w - pad - x).max(0.0), r.h),
        color: ink,
        align: Align::Left,
    })
}

/// Where a button's content starts: centered in `r`, but a face carrying words that is too long
/// for its button starts at `pad` from the left and is cut short there. A picture alone is
/// centered however little room is left, since it is never cut short.
fn content_x(r: FRect, content: f32, pad: f32, picture_alone: bool) -> f32 {
    let centered = r.x + (r.w - content) / 2.0;
    if picture_alone {
        centered
    } else {
        centered.max(r.x + pad)
    }
}

/// Draws `words` in `font` on one line in `r`, centered up and down, cut short with an ellipsis
/// when it does not fit.
pub fn draw_label(
    canvas: &mut WindowCanvas,
    font: &Text,
    words: &str,
    r: FRect,
    color: Rgb,
    align: Align,
) -> Result<(), sdl3::Error> {
    let shown = fit(font, words, r.w);
    let w = font.width(&shown);
    let x = match align {
        Align::Left => r.x,
        Align::Center => r.x + (r.w - w) / 2.0,
        Align::Right => r.x + r.w - w,
    };
    let y = r.y + (r.h - font.line_height()) / 2.0;
    font.draw(canvas, &shown, x, y, Color::RGB(color.0, color.1, color.2))
}

/// `words` cut short with an ellipsis to fit `width` in `font`; whole when they fit.
#[must_use]
pub fn fit(font: &Text, words: &str, width: f32) -> String {
    if font.width(words) <= width {
        return words.to_owned();
    }
    // The debug font draws ASCII only.
    let ellipsis = if font.turns() { "\u{2026}" } else { "..." };
    let chars: Vec<char> = words.chars().collect();
    // The longest start that fits with the ellipsis, found by halving.
    let (mut lo, mut hi) = (0, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let tried: String = chars[..mid].iter().collect::<String>() + ellipsis;
        if font.width(&tried) <= width {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    if lo == 0 {
        return String::new();
    }
    chars[..lo].iter().collect::<String>().trim_end().to_owned() + ellipsis
}

/// `words` broken into lines that each fit `width` in `font`, at the spaces, so nothing is cut
/// off; a word wider than a line on its own (a folder's path) is broken where the line ends. One
/// line, whole, when they fit; none when there are no words.
#[must_use]
pub fn wrap(font: &Text, words: &str, width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in words.split_whitespace() {
        let joined = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        if font.width(&joined) <= width {
            line = joined;
            continue;
        }
        if !line.is_empty() {
            lines.push(std::mem::take(&mut line));
        }
        // The word alone: what does not fit goes on lines of its own, at least a letter each.
        let mut rest = word;
        while rest.chars().nth(1).is_some() && font.width(rest) > width {
            let chars: Vec<(usize, char)> = rest.char_indices().collect();
            let fits = (1..chars.len())
                .rev()
                .find(|&n| font.width(&rest[..chars[n].0]) <= width)
                .unwrap_or(1);
            let cut = chars[fits].0;
            lines.push(rest[..cut].to_owned());
            rest = &rest[cut..];
        }
        line = rest.to_owned();
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// `hints`, a row of separate hints such as "Enter play  Esc quit" set apart by two spaces or
/// more, broken into lines that each fit `width` in `font`: between two hints, never inside one,
/// so a key is never parted from what it does. Hints on one line keep the gap they had. A hint
/// wider than a line on its own is cut short with an ellipsis ([`fit`]). One line, whole, when
/// they fit; none when there are no hints.
#[must_use]
pub fn wrap_hints(font: &Text, hints: &str, width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut rest = hints.trim();
    while !rest.is_empty() {
        // The next hint ends at the next gap of two spaces or more, or at the end.
        let end = rest.find("  ").unwrap_or(rest.len());
        let hint = &rest[..end];
        let after = &rest[end..];
        let next = after.trim_start();
        let gap = &after[..after.len() - next.len()];
        let joined = format!("{line}{hint}");
        if line.is_empty() || font.width(&joined) <= width {
            line = joined;
        } else {
            lines.push(fit(font, line.trim_end(), width));
            line = hint.to_owned();
        }
        line.push_str(gap);
        rest = next;
    }
    if !line.is_empty() {
        lines.push(fit(font, line.trim_end(), width));
    }
    lines
}

/// Draws `text` in SDL's debug font `scale` times its size, its top left at `(x, y)` in the
/// current viewport's pixels, in the draw color already set.
///
/// SDL3 multiplies the viewport's origin and the clip rectangle by the render scale, so a plain
/// `set_scale` inside a viewport that does not start at the window's corner draws the text
/// `origin × (scale − 1)` pixels away from where it was meant. This draws with no viewport, in
/// the window's pixels, and keeps the clip where it was.
pub fn draw_debug_text_scaled(
    canvas: &mut WindowCanvas,
    text: &str,
    x: f32,
    y: f32,
    scale: f32,
) -> Result<(), sdl3::Error> {
    with_debug_scale(canvas, scale, |canvas, (ox, oy)| {
        canvas.draw_debug_text(text, FPoint::new((ox + x) / scale, (oy + y) / scale))
    })
}

/// Runs `draw` with the render scale at `scale`, no viewport and the clip where it was, handing
/// it the viewport's origin, in the window's pixels; see [`draw_debug_text_scaled`].
fn with_debug_scale(
    canvas: &mut WindowCanvas,
    scale: f32,
    draw: impl FnOnce(&mut WindowCanvas, (f32, f32)) -> Result<(), sdl3::Error>,
) -> Result<(), sdl3::Error> {
    use sdl3::rect::Rect;
    use sdl3::render::ClippingRect;

    let viewport = canvas.viewport();
    let clip = canvas.clip_rect();
    let (ox, oy) = (viewport.x() as f32, viewport.y() as f32);
    let moved = ox != 0.0 || oy != 0.0;
    // A clip in the viewport's pixels, as one in the scaled window's.
    let scaled = |r: Rect| {
        let left = ((ox + r.x() as f32) / scale).floor();
        let top = ((oy + r.y() as f32) / scale).floor();
        let right = ((ox + r.x() as f32 + r.width() as f32) / scale).ceil();
        let bottom = ((oy + r.y() as f32 + r.height() as f32) / scale).ceil();
        Rect::new(
            left as i32,
            top as i32,
            (right - left).max(1.0) as u32,
            (bottom - top).max(1.0) as u32,
        )
    };
    if moved {
        canvas.set_viewport(None);
    }
    match clip {
        ClippingRect::Some(r) => canvas.set_clip_rect(scaled(r)),
        // The viewport clipped what was drawn in it; the clip stands in for it.
        ClippingRect::None if moved => {
            canvas.set_clip_rect(scaled(Rect::new(0, 0, viewport.width(), viewport.height())))
        }
        _ => {}
    }
    canvas.set_scale(scale, scale)?;
    let drawn = draw(canvas, (ox, oy));
    canvas.set_scale(1.0, 1.0)?;
    if moved {
        canvas.set_viewport(viewport);
    }
    canvas.set_clip_rect(clip);
    drawn
}

/// Debug-font text gathered to be drawn after the shapes under it, all at once.
///
/// SDL's OpenGL ES renderer joins draws in a row that share a texture, a blend mode, a viewport
/// and a clip into one call to the driver. A note's name drawn right after the note breaks that
/// run twice (the font's texture, and the scale and viewport [`draw_debug_text_scaled`] sets), so
/// a stage of notes each named made hundreds of driver calls a frame. Gathered, the shapes are
/// one run and the names another per scale. Its buffers are kept between frames, as
/// [`crate::shapes::kept_vertices`]'.
#[derive(Debug)]
pub struct DebugTexts {
    /// Every text, one after another.
    text: String,
    items: Vec<DebugText>,
}

#[derive(Debug, Clone, Copy)]
struct DebugText {
    /// Where the text ends in [`DebugTexts::text`]; it starts where the one before ends.
    end: usize,
    x: f32,
    y: f32,
    scale: f32,
    color: Color,
}

thread_local! {
    static DEBUG_TEXTS: std::cell::Cell<(String, Vec<DebugText>)> =
        const { std::cell::Cell::new((String::new(), Vec::new())) };
}

impl Default for DebugTexts {
    fn default() -> Self {
        let (mut text, mut items) = DEBUG_TEXTS.take();
        text.clear();
        items.clear();
        Self { text, items }
    }
}

impl Drop for DebugTexts {
    fn drop(&mut self) {
        let kept = DEBUG_TEXTS.take();
        DEBUG_TEXTS.set(if kept.0.capacity() > self.text.capacity() {
            kept
        } else {
            (
                std::mem::take(&mut self.text),
                std::mem::take(&mut self.items),
            )
        });
    }
}

impl DebugTexts {
    /// Adds `text`, its top left at `(x, y)` in the current viewport's pixels, `scale` times the
    /// font's size, in `color`.
    pub fn push(&mut self, text: &str, x: f32, y: f32, scale: f32, color: Color) {
        self.text.push_str(text);
        self.items.push(DebugText {
            end: self.text.len(),
            x,
            y,
            scale,
            color,
        });
    }

    /// Draws what was added, one scale after another, and forgets it. Texts of one scale keep
    /// their order; texts that overlap across scales may not.
    pub fn draw(&mut self, canvas: &mut WindowCanvas) -> Result<(), sdl3::Error> {
        let mut drawn = Ok(());
        let mut scales: Vec<f32> = Vec::new();
        for item in &self.items {
            if !scales.contains(&item.scale) {
                scales.push(item.scale);
            }
        }
        for scale in scales {
            let texts = self.items.iter().enumerate().filter_map(|(i, item)| {
                let start = if i == 0 { 0 } else { self.items[i - 1].end };
                (item.scale == scale).then(|| (&self.text[start..item.end], item))
            });
            let result = with_debug_scale(canvas, scale, |canvas, (ox, oy)| {
                for (text, item) in texts {
                    canvas.set_draw_color(item.color);
                    canvas.draw_debug_text(
                        text,
                        FPoint::new((ox + item.x) / scale, (oy + item.y) / scale),
                    )?;
                }
                Ok(())
            });
            drawn = drawn.and(result);
        }
        self.text.clear();
        self.items.clear();
        drawn
    }
}

/// Fills a one-pixel outline just inside `r`, as [`WindowCanvas::draw_rect`] draws it, but as
/// triangles: lines are a draw call of their own in SDL's OpenGL ES renderer, so an outline
/// between two fills split them into three calls.
pub fn outline_rect(canvas: &mut WindowCanvas, r: FRect) -> Result<(), sdl3::Error> {
    if r.w <= 2.0 || r.h <= 2.0 {
        return canvas.fill_rect(r);
    }
    canvas.fill_rects(&[
        FRect::new(r.x, r.y, r.w, 1.0),
        FRect::new(r.x, r.y + r.h - 1.0, r.w, 1.0),
        FRect::new(r.x, r.y + 1.0, 1.0, r.h - 2.0),
        FRect::new(r.x + r.w - 1.0, r.y + 1.0, 1.0, r.h - 2.0),
    ])
}

/// A panel that opens at the side of the window: where it lies, its header, and the room under
/// the header for what it holds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SidePanel {
    /// The whole panel, in pixels.
    pub rect: FRect,
    /// Its header: the title at the left, buttons at the right.
    pub header: FRect,
    /// Under the header, inside the panel's padding.
    pub body: FRect,
    /// Whether it lies over what is beside it, rather than taking its room: drawn with a shadow.
    pub over: bool,
    /// Whether it ends above the foot of the room it was given, as a card with its bottom
    /// corner rounded, so what it lies over shows under it.
    pub card: bool,
}

impl SidePanel {
    /// A panel `width` pixels wide at the right of `area`; `over` lays it over the area's right
    /// edge rather than beside it.
    #[must_use]
    pub fn at_right(area: FRect, width: f32, scale: Scale, over: bool) -> Self {
        let width = width.min(area.w);
        let rect = FRect::new(area.x + area.w - width, area.y, width, area.h);
        let pad = scale.pt(14.0);
        let header_h = scale.target();
        let header = FRect::new(
            rect.x + pad,
            rect.y + pad / 2.0,
            rect.w - 2.0 * pad,
            header_h,
        );
        let top = header.y + header.h + scale.pt(6.0);
        let body = FRect::new(
            rect.x + pad,
            top,
            rect.w - 2.0 * pad,
            (rect.y + rect.h - pad - top).max(0.0),
        );
        Self {
            rect,
            header,
            body,
            over,
            card: false,
        }
    }

    /// The panel ended under what it holds, `content_h` pixels of it, when it lies over what is
    /// beside it and that is shorter than its body: a card, under which the notes show. A panel
    /// beside the notes, or one whose rows fill it, is kept as it is.
    #[must_use]
    pub fn fit(self, content_h: f32, scale: Scale) -> Self {
        if !self.over || content_h >= self.body.h {
            return self;
        }
        let content_h = content_h.max(0.0);
        let bottom = self.body.y + content_h + scale.pt(14.0);
        Self {
            rect: FRect::new(self.rect.x, self.rect.y, self.rect.w, bottom - self.rect.y),
            body: FRect::new(self.body.x, self.body.y, self.body.w, content_h),
            card: true,
            ..self
        }
    }

    /// Fills `rect` in `color`, its bottom-left corner rounded by `radius` when the panel is a
    /// card: a rounded fill, its other corners squared by two more.
    fn card_fill<H: Copy, P: Picture>(
        &self,
        layer: &mut Layer<H, P>,
        rect: FRect,
        color: Rgb,
        radius: f32,
    ) {
        if !self.card {
            layer.fill(rect, color, 0.0);
            return;
        }
        let r = radius.min(rect.h / 2.0).min(rect.w / 2.0);
        layer.fill(rect, color, r);
        layer.fill(FRect::new(rect.x, rect.y, rect.w, rect.h - r), color, 0.0);
        layer.fill(
            FRect::new(rect.x + r, rect.y, rect.w - r, rect.h),
            color,
            0.0,
        );
    }

    /// Lays out the panel's background and its title into `layer`.
    pub fn lay_out<H: Copy, P: Picture>(&self, layer: &mut Layer<H, P>, title: &str, title_w: f32) {
        let s = layer.scale;
        let radius = s.pt(12.0);
        let rect = self.rect;
        if self.over {
            // A shadow to the left, and under a card, so the panel reads as lying over the notes:
            // the widest first, each narrower one darker, so it deepens toward the panel.
            for i in (1..=4).rev() {
                let step = s.pt(5.0) * i as f32;
                let shade = 1 + i * 3;
                let below = if self.card { step } else { 0.0 };
                self.card_fill(
                    layer,
                    FRect::new(rect.x - step, rect.y, rect.w + step, rect.h + below),
                    (shade as u8, shade as u8, (shade + 4) as u8),
                    radius + step,
                );
            }
        }
        // The line along its edge: at the left, and round the foot of a card.
        let line = s.pt(1.0);
        let below = if self.card { line } else { 0.0 };
        self.card_fill(
            layer,
            FRect::new(rect.x - line, rect.y, rect.w + line, rect.h + below),
            theme::LINE,
            radius + line,
        );
        self.card_fill(layer, rect, theme::PANEL, radius);
        layer.label(
            FRect::new(self.header.x, self.header.y, title_w, self.header.h),
            title,
            Size::Large,
            theme::INK,
            Align::Left,
        );
    }

    /// The room between the header's picture buttons: the usual gap with a mouse, and two points
    /// on a touch screen. There each picture is already in a target a finger's size, wide enough
    /// to keep it apart from the next one, and five of them with the usual gap between left a
    /// slim panel's name too little room: "Partes" was cut to "Part…" on an iPad. Two points
    /// keep two lit buttons side by side from running together.
    #[must_use]
    pub fn button_gap(scale: Scale) -> f32 {
        if scale.touch {
            scale.pt(2.0)
        } else {
            scale.gap()
        }
    }

    /// Lays out the header's pin button, its words `label` (Pin or Pinned), ending a gap before
    /// `right`, lit while the panel is pinned beside the notes rather than over them. Returns
    /// where it starts, for what comes before it.
    pub fn pin<H: Copy, P: Picture>(
        &self,
        layer: &mut Layer<H, P>,
        text: &Text,
        label: &str,
        right: f32,
        hit: H,
    ) -> f32 {
        let s = layer.scale;
        let w = button_width(text, s, label, true);
        let x = right - s.gap() - w;
        layer.button(
            FRect::new(x, self.header.y, w, s.target()),
            (label, Some(Glyph::Pin.into())),
            Style::Chip,
            !self.over,
            hit,
        );
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_alone_stays_centered_in_a_button_too_small_to_pad_it() {
        // A small square button: the picture wants more than the button's room less its padding.
        let r = FRect::new(100.0, 0.0, 22.0, 22.0);
        let (content, pad) = (17.6, 6.0);
        let x = content_x(r, content, pad, true);
        assert!(
            (x - (r.x + (r.w - content) / 2.0)).abs() < 0.01,
            "the picture is centered"
        );
        assert!(
            x + content <= r.x + r.w + 0.01,
            "and ends inside the button"
        );
        // Words too long for the button still start at the left, and are cut there.
        let x = content_x(r, 40.0, pad, false);
        assert!((x - (r.x + pad)).abs() < 0.01, "words start at the left");
        // Words that fit are centered, as before.
        let x = content_x(r, 4.0, pad, false);
        assert!(
            (x - (r.x + 9.0)).abs() < 0.01,
            "and a short face is centered"
        );
    }

    #[test]
    fn wrapped_words_keep_every_word_on_lines_that_fit() {
        let font = Text::debug();
        let words = "Downloading Colombo GM GS2, the recommended bank: 25% of 200 MB";
        let width = font.width("Downloading Colombo GM");
        let lines = wrap(&font, words, width);
        assert!(lines.len() > 1, "{lines:?}");
        assert!(lines.iter().all(|l| font.width(l) <= width), "{lines:?}");
        assert_eq!(lines.join(" "), words, "nothing is lost");
        assert!(
            lines.last().is_some_and(|l| l.ends_with("25% of 200 MB")),
            "{lines:?}"
        );
        // Words that fit stay one line, as they were; no words, no line.
        assert_eq!(wrap(&font, "No songs yet", 1000.0), vec!["No songs yet"]);
        assert!(wrap(&font, "  ", 1000.0).is_empty());
    }

    #[test]
    fn hints_wrap_between_two_hints_never_inside_one() {
        let font = Text::debug();
        let hints = "18 songs    Enter play  Ctrl+Shift+O a folder  Esc quit  Ctrl+L language";
        let width = font.width("18 songs    Enter play  Ctrl+Shift");
        let lines = wrap_hints(&font, hints, width);
        assert_eq!(
            lines,
            [
                "18 songs    Enter play",
                "Ctrl+Shift+O a folder  Esc quit",
                "Ctrl+L language"
            ]
        );
        assert!(lines.iter().all(|l| font.width(l) <= width), "{lines:?}");
        // Hints that fit stay one line, gaps and all; no hints, no line.
        assert_eq!(wrap_hints(&font, hints, 10_000.0), [hints]);
        assert!(wrap_hints(&font, "   ", 1000.0).is_empty());
        // A hint wider than a line on its own is cut short, on a line of its own.
        let cut = wrap_hints(
            &font,
            "Enter play  Ctrl+Shift+O a folder",
            font.width("Enter play"),
        );
        assert_eq!(cut.len(), 2, "{cut:?}");
        assert_eq!(cut[0], "Enter play");
        assert!(
            cut[1].starts_with("Ctrl") && cut[1].ends_with("..."),
            "{cut:?}"
        );
    }

    #[test]
    fn a_word_wider_than_a_line_is_broken_where_the_line_ends() {
        let font = Text::debug();
        let path = "C:/Users/someone/AppData/Roaming/PianoMachine/packages";
        let width = font.width("C:/Users/some");
        let lines = wrap(&font, &format!("put packages in {path}, or"), width);
        assert!(lines.iter().all(|l| font.width(l) <= width), "{lines:?}");
        assert_eq!(
            lines.concat().replace(' ', ""),
            format!("putpackagesin{path},or")
        );
        // Even a line too narrow for one letter takes a letter, and ends.
        assert_eq!(wrap(&font, "ab", 1.0), vec!["a", "b"]);
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Hit {
        A,
        B,
        Option(usize),
    }

    #[test]
    fn a_point_is_as_many_pixels_as_the_display_scale() {
        let retina = Scale::new(2.0, false);
        assert!((retina.pt(10.0) - 20.0).abs() < f32::EPSILON);
        assert!((Scale::new(0.5, false).px - 1.0).abs() < f32::EPSILON);
        assert!((Scale::new(f32::NAN, false).px - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn a_touch_screen_presses_nothing_smaller_than_the_touch_target() {
        let touch = Scale::new(2.0, true);
        assert!((touch.target() - 88.0).abs() < f32::EPSILON);
        assert!(Scale::new(2.0, false).target() < touch.target());
        let text = Text::debug();
        let mut layer: Layer<Hit> = Layer::new(touch);
        layer.stepper(
            &text,
            FRect::new(0.0, 0.0, 600.0, 88.0),
            "100%",
            (Hit::A, Hit::B),
        );
        for widget in layer.widgets.iter().filter(|w| w.hit.is_some()) {
            assert!(widget.rect.h >= touch.pt(40.0), "{widget:?}");
        }
    }

    #[test]
    fn a_click_finds_the_topmost_widget_that_takes_it() {
        let mut layer: Layer<Hit> = Layer::new(Scale::default());
        layer.button(
            FRect::new(0.0, 0.0, 100.0, 30.0),
            ("A", None),
            Style::Chip,
            false,
            Hit::A,
        );
        layer.button(
            FRect::new(50.0, 0.0, 100.0, 30.0),
            ("B", None),
            Style::Chip,
            false,
            Hit::B,
        );
        layer.label(
            FRect::new(0.0, 0.0, 200.0, 30.0),
            "over",
            Size::Small,
            theme::INK,
            Align::Left,
        );
        assert_eq!(layer.hit(10.0, 10.0), Some(Hit::A));
        assert_eq!(layer.hit(60.0, 10.0), Some(Hit::B));
        assert_eq!(layer.hit(160.0, 10.0), None);
        assert!(layer.covers(160.0, 10.0));
        assert!(!layer.covers(260.0, 10.0));
    }

    #[test]
    fn a_choice_fills_its_track_and_each_option_takes_its_click() {
        let text = Text::debug();
        let mut layer: Layer<Hit> = Layer::new(Scale::default());
        let options: Vec<String> = ["I play", "Shown", "Heard", "Off"].map(String::from).into();
        let track = FRect::new(0.0, 0.0, 400.0, 30.0);
        layer.choice(&text, track, (&options, Some(1)), |i| i == 0, Hit::Option);
        let buttons: Vec<&Widget<Hit>> = layer.widgets.iter().filter(|w| w.hit.is_some()).collect();
        assert_eq!(buttons.len(), 4);
        let last = buttons[3].rect;
        assert!((last.x + last.w - 398.0).abs() < 0.01, "{last:?}");
        for (i, button) in buttons.iter().enumerate() {
            let r = button.rect;
            assert_eq!(layer.hit(r.x + r.w / 2.0, 15.0), Some(Hit::Option(i)));
        }
        assert!(matches!(
            buttons[1].kind,
            Kind::Button {
                on: true,
                style: Style::Segment,
                ..
            }
        ));
        assert!(matches!(
            buttons[0].kind,
            Kind::Button {
                on: false,
                style: Style::SegmentTint(theme::ACCENT),
                ..
            }
        ));
    }

    #[test]
    fn a_choice_too_wide_for_its_track_shrinks_to_fit() {
        let text = Text::debug();
        let mut layer: Layer<Hit> = Layer::new(Scale::default());
        let options: Vec<String> = ["Pitch", "Part"].map(String::from).into();
        let track = FRect::new(10.0, 0.0, 60.0, 30.0);
        layer.choice(&text, track, (&options, None), |_| false, Hit::Option);
        let last = layer.widgets.last().unwrap().rect;
        assert!(last.x + last.w <= 70.0 + 0.01, "{last:?}");
    }

    #[test]
    fn words_too_long_are_cut_with_an_ellipsis() {
        let text = Text::debug();
        // The debug font: 8 pixels a character at scale 1.
        let w = text.width("A");
        assert_eq!(fit(&text, "Short", 100.0 * w), "Short");
        let cut = fit(&text, "Electric Guitar (clean)", 10.0 * w);
        assert!(cut.ends_with("..."), "{cut}");
        assert!(text.width(&cut) <= 10.0 * w);
        assert_eq!(fit(&text, "Long", 1.0), "");
    }

    #[test]
    fn a_side_panel_lies_at_the_right_with_its_header_above_its_body() {
        let scale = Scale::new(2.0, true);
        let panel = SidePanel::at_right(FRect::new(0.0, 100.0, 2000.0, 1000.0), 800.0, scale, true);
        assert!((panel.rect.x - 1200.0).abs() < 0.01);
        assert!(panel.body.y >= panel.header.y + panel.header.h);
        assert!(panel.body.x + panel.body.w <= panel.rect.x + panel.rect.w);
        assert!((panel.header.h - scale.target()).abs() < 0.01);
    }

    #[test]
    fn only_a_panel_over_the_notes_ends_under_what_it_holds() {
        let scale = Scale::new(1.0, false);
        let area = FRect::new(0.0, 50.0, 1000.0, 800.0);
        let over = SidePanel::at_right(area, 300.0, scale, true);
        let card = over.fit(200.0, scale);
        assert!(card.card);
        assert!((card.body.h - 200.0).abs() < 0.01);
        assert!(card.rect.y + card.rect.h < area.y + area.h);
        assert!(card.body.y + card.body.h < card.rect.y + card.rect.h);
        assert_eq!(over.fit(5000.0, scale), over);
        let beside = SidePanel::at_right(area, 300.0, scale, false);
        assert_eq!(beside.fit(200.0, scale), beside);
    }
}
