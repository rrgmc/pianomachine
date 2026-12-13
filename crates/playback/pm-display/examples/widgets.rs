//! Draws every widget of `pm_display::ui` into a BMP, at a desktop's size and at a tablet's, to
//! look at them without the app: `cargo run -p pm-display --example widgets -- OUT.bmp [touch]`.

use anyhow::{Context, Result};
use pm_display::ui::{Align, Glyph, Kind, Layer, Scale, SidePanel, Size, Style, THEME, theme};
use pm_display::{Lead, Letter, ListItem, ListPopup, badge};
use sdl3::pixels::Color;
use sdl3::render::FRect;

#[derive(Debug, Clone, Copy)]
struct Hit;

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let out = args.next().context("usage: widgets OUT.bmp [touch]")?;
    let touch = args.next().as_deref() == Some("touch");
    let sdl = sdl3::init()?;
    let video = sdl.video()?;
    let window = video
        .window("widgets", 1180, 820)
        .high_pixel_density()
        .build()?;
    let px = window.display_scale().max(1.0);
    let scale = if touch {
        Scale::touch(px)
    } else {
        Scale::mouse(px)
    };
    let (text, _) = pm_display::text::system(20.0 * px);
    let mut canvas = window.into_canvas();
    let (w, h) = canvas.output_size()?;
    let (w, h) = (w as f32, h as f32);
    let c = theme::STAGE;
    canvas.set_draw_color(Color::RGB(c.0, c.1, c.2));
    canvas.clear();

    let mut layer: Layer<Hit> = Layer::new(scale, THEME);
    let t = scale.target();
    let g = scale.gap();
    let mut y = scale.pt(20.0);
    let x0 = scale.pt(20.0);
    // The title row's buttons.
    let mut x = x0;
    for (label, glyph, on) in [
        ("Songs", Glyph::Back, false),
        ("Parts", Glyph::Parts, true),
        ("Practice", Glyph::Practice, false),
        ("View", Glyph::View, false),
        ("Settings", Glyph::Settings, false),
    ] {
        let label = if touch && label != "Songs" { "" } else { label };
        let bw = pm_display::ui::button_width(&text, scale, label, Some(glyph));
        layer.button(
            FRect::new(x, y, bw, t),
            (label, Some(glyph)),
            Style::Plain,
            on,
            Hit,
        );
        x += bw + g;
    }
    y += t + g * 2.0;
    // The bottom bar's.
    let mut x = x0;
    let round = if touch {
        scale.pt(46.0)
    } else {
        scale.pt(40.0)
    };
    let big = if touch {
        scale.pt(56.0)
    } else {
        scale.pt(48.0)
    };
    layer.button(
        FRect::new(x, y + (big - round) / 2.0, round, round),
        ("", Some(Glyph::Restart)),
        Style::Round,
        false,
        Hit,
    );
    x += round + g;
    layer.button(
        FRect::new(x, y, big, big),
        ("", Some(Glyph::Play)),
        Style::Primary,
        false,
        Hit,
    );
    x += big + g;
    layer.button(
        FRect::new(x, y, big, big),
        ("", Some(Glyph::Pause)),
        Style::Primary,
        false,
        Hit,
    );
    x += big + g;
    for (label, on) in [("Loop 0:26-0:45", true), ("100%", false)] {
        let bw = pm_display::ui::button_width(&text, scale, label, None);
        layer.button(
            FRect::new(x, y + (big - t) / 2.0, bw, t),
            (label, None),
            Style::Chip,
            on,
            Hit,
        );
        x += bw + g;
    }
    y += big + g * 2.0;
    // Every glyph.
    let mut x = x0;
    for glyph in [
        Glyph::Back,
        Glyph::Parts,
        Glyph::Practice,
        Glyph::View,
        Glyph::Settings,
        Glyph::Restart,
        Glyph::Rotate,
        Glyph::Loop,
        Glyph::Search,
        Glyph::Play,
        Glyph::Pause,
        Glyph::Close,
        Glyph::Minus,
        Glyph::Plus,
        Glyph::Star,
        Glyph::StarFilled,
        Glyph::Pin,
        Glyph::Heard,
        Glyph::Off,
        Glyph::Solo,
    ] {
        layer.push(
            FRect::new(x, y, scale.pt(24.0), scale.pt(24.0)),
            Kind::Picture {
                glyph,
                color: theme::INK,
            },
            None,
        );
        x += scale.pt(32.0);
    }
    y += scale.pt(36.0);
    // A choice of roles, a stepper, switches, minis.
    let roles: Vec<String> = ["I play", "Shown", "Heard", "Off"].map(String::from).into();
    let row_w = scale.pt(360.0);
    layer.choice(
        &text,
        FRect::new(x0, y, row_w, t),
        (&roles, Some(0)),
        |i| i == 0,
        |_| Hit,
    );
    layer.choice(
        &text,
        FRect::new(x0 + row_w + g * 3.0, y, row_w, t),
        (&roles, Some(2)),
        |i| i == 0,
        |_| Hit,
    );
    y += t + g * 2.0;
    let row = FRect::new(x0, y, row_w, t);
    layer.fill(row, theme::PANEL, scale.pt(10.0));
    layer.label(row, "  Speed", Size::Small, theme::INK, Align::Left);
    layer.stepper(&text, row, "100%", (Hit, Hit));
    let row2 = FRect::new(x0 + row_w + g * 3.0, y, row_w, t);
    layer.fill(row2, theme::PANEL, scale.pt(10.0));
    layer.label(row2, "  Metronome", Size::Small, theme::INK, Align::Left);
    layer.switch(row2, true, Hit);
    y += t + g * 2.0;
    let row3 = FRect::new(x0, y, row_w, t);
    layer.label(row3, "Count-in", Size::Small, theme::INK, Align::Left);
    layer.switch(row3, false, Hit);
    let mut x = x0 + row_w + g * 3.0;
    for (label, on) in [("Solo", false), ("Solo", true), ("Lane 2", false)] {
        let bw = pm_display::ui::button_width(&text, scale, label, None);
        layer.button(
            FRect::new(x, y + (t - scale.pt(28.0)) / 2.0, bw, scale.pt(28.0)),
            (label, None),
            Style::Mini,
            on,
            Hit,
        );
        x += bw + g;
    }
    y += t + g * 2.0;
    layer.label(
        FRect::new(x0, y, row_w * 2.0, t),
        "A long part name cut short with an ellipsis because it does not fit",
        Size::Small,
        theme::DIM,
        Align::Left,
    );
    y += t + g * 2.0;
    // Lane badges, from a chip's size to a label's.
    let mut x = x0;
    for (letter, side) in Letter::ALL
        .into_iter()
        .zip([12.0, 16.0, 18.0, 22.0, 28.0, 34.0])
    {
        let side = scale.pt(side);
        badge(&mut layer, FRect::new(x, y, side, side), letter);
        x += side + g;
    }
    y += scale.pt(34.0) + g * 2.0;
    // A list open under the chip that opened it.
    let chip = FRect::new(x0, y, scale.pt(120.0), t);
    layer.button(chip, ("Lane B", None), Style::Chip, true, Hit);
    let letter = |i| Letter::from_index(i).unwrap_or(Letter::A);
    let items = [
        ListItem::heading("Lanes"),
        ListItem::item("No lane", Hit),
        ListItem::item("Right hand", Hit)
            .lead(Lead::Badge(letter(0)))
            .detail("Notes"),
        ListItem::item("Left hand", Hit)
            .lead(Lead::Badge(letter(1)))
            .checked(true),
        ListItem::item("Chords", Hit)
            .lead(Lead::Badge(letter(2)))
            .detail("Chart · Guitar")
            .enabled(false),
        ListItem::item("New lane", Hit).lead(Lead::Badge(letter(3))),
        ListItem::heading("Parts"),
        ListItem::item("Piano", Hit).lead(Lead::Number {
            number: 1,
            color: (80, 140, 220),
        }),
        ListItem::item("Drawn as", Hit).detail("Guitar").more(),
    ];
    let list = ListPopup::new(
        &text,
        scale,
        chip,
        FRect::new(0.0, 0.0, w * 0.6, h),
        &items,
        Hit,
        0.0,
    );
    // A panel at the side.
    let panel = SidePanel::at_right(
        FRect::new(0.0, 0.0, w, h),
        scale.pt(if touch { 400.0 } else { 360.0 }),
        scale,
        touch,
    );
    let mut over: Layer<Hit> = Layer::new(scale, THEME);
    panel.lay_out(&mut over, "Practice", panel.header.w / 2.0);
    over.button(
        FRect::new(panel.header.x + panel.header.w - t, panel.header.y, t, t),
        ("", Some(Glyph::Close)),
        Style::Plain,
        false,
        Hit,
    );
    let row = FRect::new(panel.body.x, panel.body.y, panel.body.w, t);
    over.fill(row, theme::STAGE, scale.pt(10.0));
    over.label(row, "  Transpose", Size::Small, theme::INK, Align::Left);
    over.stepper(&text, row, "+2", (Hit, Hit));
    layer.draw(&mut canvas, &text, None)?;
    over.draw(&mut canvas, &text, None)?;
    let row = rows_of(&list);
    list.draw(&mut canvas, &text, row)?;
    let surface = canvas.read_pixels(None)?;
    surface.save_bmp(&out)?;
    Ok(())
}

/// The middle of the list's first row that takes a click, as if the pointer were on it, to show a
/// row lit.
fn rows_of(list: &ListPopup<Hit>) -> Option<(f32, f32)> {
    let row = list.layer.widgets.iter().find(|w| w.hit.is_some())?.rect;
    Some((row.x + row.w / 2.0, row.y + row.h / 2.0))
}
