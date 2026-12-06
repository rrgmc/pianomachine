//! The folding menu at the left of All (and of the lanes, to come): everything that is not the
//! notes.
//!
//! **Folded, it is one button** at the left end of the bar, and the screen is the notes'.
//! **Unfolded, it lies over the notes** from the left edge, the song's title at its top and an item
//! a row, the screen showing lit; a tap beside it, or Esc, folds it again.
//!
//! Its items are [`Item::ALL`], in order: Songs and All now. The rest of the menu (Parts, Speed and
//! loop, Transpose, Metronome and count-in, MIDI and sound) is added as items there, each with its
//! picture and its words; the menu lays out whatever the list holds, and scrolls nothing yet, as
//! seven rows of a finger's size fit a phone in landscape under its title.

use pm_display::Text;
use pm_display::ui::{Align, Glyph, Kind, Layer, Scale, Size, Style, theme};
use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FRect, WindowCanvas};

use pm_machine_core::words::say;

/// An item of the menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    /// Back to the song list.
    Songs,
    /// The whole song in one lane.
    All,
}

impl Item {
    /// Every item, in the menu's order.
    pub const ALL: [Self; 2] = [Self::Songs, Self::All];

    /// Its words.
    fn words(self) -> String {
        say(match self {
            Self::Songs => "pocket-menu-songs",
            Self::All => "pocket-menu-all",
        })
    }

    /// Its picture.
    fn glyph(self) -> Glyph {
        match self {
            Self::Songs => Glyph::Back,
            Self::All => Glyph::Every,
        }
    }
}

/// What a click on the menu hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuHit {
    /// The button that unfolds it, or folds it again.
    Toggle,
    /// An item.
    Item(Item),
    /// Beside the menu while it is unfolded: folds it.
    Beside,
    /// The menu itself, off its items: nothing.
    Inside,
}

/// What the menu shows.
pub struct MenuView<'a> {
    /// Whether it is unfolded.
    pub open: bool,
    /// The item of the screen showing, lit.
    pub current: Item,
    /// The song's title, at the top of the unfolded menu.
    pub title: &'a str,
    /// Its artist, under the title.
    pub artist: Option<&'a str>,
    /// The folded menu's button, in the window's pixels: at the left end of the bar.
    pub button: FRect,
    /// The window's size, in pixels.
    pub window: (f32, f32),
    /// The room kept clear at the left, top and bottom of the window, in pixels: the unfolded
    /// menu's background reaches the edges, its words stay inside.
    pub safe: (f32, f32, f32),
    /// Points to pixels, and whether the screen is touched.
    pub scale: Scale,
}

/// The widest the unfolded menu gets, in points.
const MENU_MOST_PT: f32 = 300.0;
/// The share of the window's width the unfolded menu takes at most.
const MENU_MOST_SHARE: f32 = 0.82;
/// The veil over the notes beside the unfolded menu: they stay in sight, dimmed.
const VEIL: Color = Color::RGBA(6, 7, 10, 170);

/// Lays out the menu as `view` says, in its text `font`.
#[must_use]
pub fn lay_out(font: &Text, view: &MenuView) -> Layer<MenuHit> {
    let s = view.scale;
    let mut layer = Layer::new(s);
    let toggle = |layer: &mut Layer<MenuHit>, rect: FRect, on: bool| {
        layer.button(
            rect,
            ("", Some(Glyph::Menu)),
            Style::Round,
            on,
            MenuHit::Toggle,
        );
    };
    if !view.open {
        toggle(&mut layer, view.button, false);
        return layer;
    }
    let (w, h) = view.window;
    let (left, top, bottom) = view.safe;
    let width = (left + s.pt(MENU_MOST_PT)).min(w * MENU_MOST_SHARE);
    // The notes beside it, under the veil [`draw`] lays: a tap there folds it.
    layer.push(
        FRect::new(width, 0.0, (w - width).max(0.0), h),
        Kind::Label {
            text: String::new(),
            size: Size::Small,
            color: theme::INK,
            align: Align::Left,
        },
        Some(MenuHit::Beside),
    );
    layer.push(
        FRect::new(0.0, 0.0, width, h),
        Kind::Fill {
            color: theme::PANEL,
            radius: 0.0,
        },
        Some(MenuHit::Inside),
    );
    layer.fill(
        FRect::new(width - s.pt(1.0), 0.0, s.pt(1.0), h),
        theme::LINE,
        0.0,
    );
    let pad = s.pt(12.0);
    let t = s.target();
    let x = left + pad;
    let inner = (width - x - pad).max(1.0);
    // The title, where the song's name is read, under the room kept clear at the top.
    let mut y = top + pad;
    let large = font.line_height();
    layer.label(
        FRect::new(x, y, inner, large),
        view.title,
        Size::Large,
        theme::INK,
        Align::Left,
    );
    y += large;
    if let Some(artist) = view.artist {
        let small = font.small().line_height();
        layer.label(
            FRect::new(x, y, inner, small),
            artist,
            Size::Small,
            theme::DIM,
            Align::Left,
        );
        y += small;
    }
    y += pad;
    layer.fill(FRect::new(x, y, inner, s.pt(1.0)), theme::LINE, 0.0);
    y += pad;
    for item in Item::ALL {
        let row = FRect::new(x - s.pt(6.0), y, inner + s.pt(12.0), t);
        let on = item == view.current;
        layer.push(
            row,
            Kind::Fill {
                color: if on { theme::RAISED } else { theme::PANEL },
                radius: s.pt(8.0),
            },
            Some(MenuHit::Item(item)),
        );
        let side = pm_display::ui::glyph_side(s);
        let ink = if on { theme::ACCENT } else { theme::INK };
        layer.push(
            FRect::new(x + s.pt(4.0), y + (t - side) / 2.0, side, side),
            Kind::Picture {
                glyph: item.glyph(),
                color: ink,
            },
            None,
        );
        let words_x = x + s.pt(4.0) + side + s.pt(12.0);
        layer.label(
            FRect::new(words_x, y, (x + inner - words_x).max(1.0), t),
            &item.words(),
            Size::Small,
            ink,
            Align::Left,
        );
        y += t + s.pt(4.0);
    }
    // The button that folds it again stays where it unfolded, over the menu.
    let button = FRect::new(
        view.button.x,
        view.button.y.min(h - bottom - view.button.h),
        view.button.w,
        view.button.h,
    );
    toggle(&mut layer, button, true);
    layer
}

/// Draws the menu laid out as `layer`, in a window `size` pixels, in its text `font`: unfolded
/// (`open`), over a veil that dims the notes; `pointer` lights the button under it.
pub fn draw(
    canvas: &mut WindowCanvas,
    font: &Text,
    (layer, open, size): (&Layer<MenuHit>, bool, (f32, f32)),
    pointer: Option<(f32, f32)>,
) -> Result<(), sdl3::Error> {
    if open {
        canvas.set_blend_mode(BlendMode::Blend);
        canvas.set_draw_color(VEIL);
        canvas.fill_rect(FRect::new(0.0, 0.0, size.0, size.1))?;
        canvas.set_blend_mode(BlendMode::None);
    }
    layer.draw(canvas, font, pointer)
}

/// What a click at `(x, y)` hit on the menu laid out as `layer`; `None` off it.
#[must_use]
pub fn hit(layer: &Layer<MenuHit>, x: f32, y: f32) -> Option<MenuHit> {
    layer.hit(x, y)
}
