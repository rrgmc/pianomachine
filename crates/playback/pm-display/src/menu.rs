//! The folding menu at the left of All parts and of the Stage, on a compact screen (the app's
//! compact layout): everything that is not the notes.
//!
//! **Folded, it is one button** at the left end of the bar, and the screen is the notes'.
//! **Unfolded, it lies over the notes** from the left edge, the song's title at its top and an item
//! a row, the screen showing lit; a tap beside it, or Esc, folds it again.
//!
//! Its items are [`Item::ALL`], in order: the three screens (Songs, All parts, Stage), then the
//! Lanes dialog and the panels that open over the notes, one at a time (View, Speed and loop,
//! Transpose, Metronome and count-in, MIDI and sound, Language, Updates, About). Where its rows do not fit under the title, as on a
//! phone in landscape, they stand in two columns, so nothing needs scrolling.

use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FRect, WindowCanvas};

use crate::Sheet;
use crate::text::Text;
use crate::ui::{Align, Glyph, Kind, Layer, Scale, Size, Style, theme};

/// An item of the menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    /// Back to the song list.
    Songs,
    /// The whole song in one lane.
    All,
    /// The Stage: the lanes of the parts the player chose.
    Stage,
    /// The Lanes dialog: the parts in their lanes, and each lane's settings and shape.
    Lanes,
    /// A panel over the notes.
    Sheet(Sheet),
    /// The admin page's QR card, shown when the home network is listened to.
    Page,
}

impl Item {
    /// Every item, in the menu's order.
    pub const ALL: [Self; 12] = [
        Self::Songs,
        Self::All,
        Self::Stage,
        Self::Lanes,
        Self::Sheet(Sheet::View),
        Self::Sheet(Sheet::SpeedLoop),
        Self::Sheet(Sheet::Transpose),
        Self::Sheet(Sheet::Metronome),
        Self::Sheet(Sheet::Sound),
        Self::Sheet(Sheet::Language),
        Self::Sheet(Sheet::Updates),
        Self::Sheet(Sheet::About),
    ];

    /// Its words, in `locale`.
    #[must_use]
    pub fn words(self, locale: sm_locale::Locale) -> String {
        crate::words::messages(locale)
            .msg(match self {
                Self::Songs => "menu-songs",
                Self::All => "menu-all",
                Self::Stage => "menu-stage",
                Self::Lanes => "menu-lanes",
                Self::Sheet(Sheet::View) => "menu-view",
                Self::Sheet(Sheet::SpeedLoop) => "menu-speed",
                Self::Sheet(Sheet::Transpose) => "menu-transpose",
                Self::Sheet(Sheet::Metronome) => "menu-metronome",
                Self::Sheet(Sheet::Sound) => "menu-sound",
                Self::Sheet(Sheet::Language) => "menu-language",
                Self::Sheet(Sheet::Updates) => "menu-updates",
                Self::Sheet(Sheet::About) => "menu-about",
                Self::Page => "browser-page",
            })
            .into_owned()
    }

    /// Its picture.
    fn glyph(self) -> Glyph {
        match self {
            Self::Songs => Glyph::Back,
            Self::All => Glyph::Every,
            Self::Stage => Glyph::Stage,
            Self::Lanes => Glyph::Lanes,
            Self::Sheet(Sheet::View) => Glyph::View,
            Self::Sheet(Sheet::SpeedLoop) => Glyph::Loop,
            Self::Sheet(Sheet::Transpose) => Glyph::Expand,
            Self::Sheet(Sheet::Metronome) => Glyph::Practice,
            Self::Sheet(Sheet::Sound | Sheet::Language | Sheet::Updates | Sheet::About) => {
                Glyph::Settings
            }
            Self::Page => Glyph::Qr,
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
    /// The items lit: the screen showing, and the dialog or panel open over it.
    pub current: [Option<Item>; 2],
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
    /// The language of its words.
    pub locale: sm_locale::Locale,
    /// Whether the admin page's QR card is offered in the menu: whenever the home network is
    /// listened to.
    pub page: bool,
    /// Whether Updates is in the menu: not in a copy that an app store updates.
    pub updates: bool,
    /// Whether About is in the menu: not while another app is controlled, whose licenses are read
    /// on its own screen.
    pub about: bool,
}

/// The widest the unfolded menu gets, in points, a column of it.
const MENU_MOST_PT: f32 = 300.0;
/// The share of the window's width the unfolded menu takes at most.
const MENU_MOST_SHARE: f32 = 0.82;
/// The veil over the notes beside the unfolded menu: they stay in sight, dimmed.
const VEIL: Color = Color::RGBA(6, 7, 10, 170);

/// Lays out the menu as `view` says, in its text `font`.
#[must_use]
pub fn lay_out(font: &Text, view: &MenuView) -> Layer<MenuHit> {
    let s = view.scale;
    let mut layer = Layer::new(s, crate::ui::THEME);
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
    let pad = s.pt(12.0);
    let t = s.target();
    let large = font.line_height();
    let small = font.small().line_height();
    let head = pad + large + view.artist.map_or(0.0, |_| small) + 2.0 * pad + s.pt(1.0);
    let step = t + s.pt(4.0);
    let mut items: Vec<Item> = Item::ALL.to_vec();
    items.retain(|&item| match item {
        Item::Sheet(Sheet::Updates) => view.updates,
        Item::Sheet(Sheet::About) => view.about,
        _ => true,
    });
    if view.page {
        items.push(Item::Page);
    }
    // Two columns where one does not fit over the button at the foot.
    let room = h - bottom - view.button.h - s.pt(8.0) - top - head;
    let columns: usize = if room < step * items.len() as f32 {
        2
    } else {
        1
    };
    let width = (left + s.pt(MENU_MOST_PT) * columns as f32).min(w * MENU_MOST_SHARE);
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
    let x = left + pad;
    let inner = (width - x - pad).max(1.0);
    // The title, where the song's name is read, under the room kept clear at the top.
    let mut y = top + pad;
    layer.label(
        FRect::new(x, y, inner, large),
        view.title,
        Size::Large,
        theme::INK,
        Align::Left,
    );
    y += large;
    if let Some(artist) = view.artist {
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
    let first = y;
    let per_column = items.len().div_ceil(columns);
    let column_w = (inner - pad * (columns - 1) as f32) / columns as f32;
    for (n, item) in items.into_iter().enumerate() {
        let x = x + (n / per_column) as f32 * (column_w + pad);
        let y = first + (n % per_column) as f32 * step;
        let inner = column_w;
        let row = FRect::new(x - s.pt(6.0), y, inner + s.pt(12.0), t);
        let on = view.current.contains(&Some(item));
        layer.push(
            row,
            Kind::Fill {
                color: if on { theme::CHOSEN } else { theme::PANEL },
                radius: s.pt(8.0),
            },
            Some(MenuHit::Item(item)),
        );
        let side = crate::ui::glyph_side(s);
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
            &item.words(view.locale),
            Size::Small,
            ink,
            Align::Left,
        );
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

#[cfg(test)]
mod tests {
    use super::*;

    fn items(updates: bool, about: bool) -> Vec<Item> {
        let layer = lay_out(
            &Text::debug(),
            &MenuView {
                open: true,
                current: [None, None],
                title: "Song",
                artist: None,
                button: FRect::new(0.0, 760.0, 40.0, 40.0),
                window: (400.0, 800.0),
                safe: (0.0, 0.0, 0.0),
                scale: Scale::touch(1.0),
                locale: sm_locale::Locale::English,
                page: false,
                updates,
                about,
            },
        );
        (layer.widgets.iter())
            .filter_map(|widget| match widget.hit {
                Some(MenuHit::Item(item)) => Some(item),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn updates_and_about_are_in_the_menu_only_where_they_answer() {
        let [updates, about] = [Sheet::Updates, Sheet::About].map(Item::Sheet);
        assert_eq!(items(true, true), Item::ALL);
        for (looks, own, gone) in [(false, true, updates), (true, false, about)] {
            let shown = items(looks, own);
            assert_eq!(shown.len(), Item::ALL.len() - 1);
            assert!(!shown.contains(&gone));
        }
    }
}
