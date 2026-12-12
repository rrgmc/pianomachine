//! The Parts panel: a row per part, with its role, Solo and the lane it falls on.
//!
//! **Each part has one of four roles** ([`Role`]), the four combinations of the play and mute
//! switches named for what the person wants: *I play* (played and muted: the notes fall and the
//! person plays them), *Shown* (played and heard: the notes fall as a guide), *Heard* (not
//! played, heard: accompaniment) and *Off* (neither), each with a picture ([`Role::glyph`]). Solo
//! is a button of its own, headphones, as it changes only what sounds. Every part has a lane
//! chip, the lane's number (1–16) in its color, which a click opens the 4 × 4 lane picker on.
//! The chip of a part not played (Heard or Off) is a plain patch in the roles bar's background,
//! and a cell picked from it also turns the part's View on. A chip is struck with a cross, and
//! its color dimmed, while what it stands for is not drawn on that lane: a drum part played
//! beside a melody falls in the drum strip, and the lyrics on a lane a part played has go back
//! to the row above the notes. A song with lyrics has a Lyrics line before its parts, with View,
//! Default and Off ([`LyricsPlace`]) and a lane chip of its own; a song with a chord chart has a
//! Chords line after Lyrics, with View and Off and a lane chip of its own.
//! A click on any lane chip opens the full 4 × 4 lane picker under it ([`LaneOf`]): all 16 cells
//! in reading order, occupied cells bright in their lane colors, empty cells dimmed, and the cell
//! it currently stands on ringed. Picking a cell moves it there (and turns View on if inactive);
//! a click anywhere else closes the picker and moves nothing.
//! Under the parts are Reset and Rotate, and at the foot By channel. The header holds the
//! timelines button, Open every (slim), Pin, Slim and Close.
//!
//! **The panel fits its parts on the screen, down to a limit.** It takes the roomiest of two
//! layouts ([`Density`]) whose rows all fit: full (the name on one line, the roles under it) and
//! compact (one line a part, the roles inline as pictures). It widens a little in compact so the
//! names stay readable; past compact it scrolls. On a touch screen a row is never lower than the
//! touch target.
//!
//! [`PartsLayout::new`] lays it out with no drawing, so a click is found from the layout that
//! draws it.

use sdl3::render::{FRect, WindowCanvas};
use sm_locale::{Catalog, Locale};

use crate::color::{Rgb, behind_text, mix, text_on};
pub use crate::grid::GRID_SIDE;
use crate::pictures;
use crate::screen::{PartKind, PartLine, Screen, TIMELINE_BINS};
use crate::text::Text;
use crate::ui::{self, Align, Glyph, Kind, Layer, Scale, SidePanel, Size, Style, theme};
use crate::view::falling_fill;

/// What a part is for the person: which of the play and mute switches are on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Played and muted: the notes fall, and the person plays them.
    Play,
    /// Played and heard: the notes fall as a guide.
    Shown,
    /// Heard, not played: accompaniment.
    Heard,
    /// Neither played nor heard.
    Off,
}

impl Role {
    /// Every role, in the order the panel shows them.
    pub const ALL: [Self; 4] = [Self::Play, Self::Shown, Self::Heard, Self::Off];

    /// The role of a part `played` and `muted`.
    #[must_use]
    pub fn of(played: bool, muted: bool) -> Self {
        match (played, muted) {
            (true, true) => Self::Play,
            (true, false) => Self::Shown,
            (false, false) => Self::Heard,
            (false, true) => Self::Off,
        }
    }

    /// Whether a part in this role is played, and whether it is muted.
    #[must_use]
    pub fn switches(self) -> (bool, bool) {
        match self {
            Self::Play => (true, true),
            Self::Shown => (true, false),
            Self::Heard => (false, false),
            Self::Off => (false, true),
        }
    }

    /// The key of its name in this crate's catalog.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Play => "parts-role-play",
            Self::Shown => "parts-role-shown",
            Self::Heard => "parts-role-heard",
            Self::Off => "parts-role-off",
        }
    }

    /// Its picture: a play triangle, an eye, a loudspeaker, a circle struck through.
    #[must_use]
    pub fn glyph(self) -> Glyph {
        match self {
            Self::Play => Glyph::Play,
            Self::Shown => Glyph::View,
            Self::Heard => Glyph::Heard,
            Self::Off => Glyph::Off,
        }
    }

    /// The color it is lit in while chosen: the accent for the part played, its own for Shown
    /// and Off; `None` for Heard, which is lit as any choice is.
    pub(crate) fn tint(self) -> Option<Rgb> {
        match self {
            Self::Play => Some(theme::ACCENT),
            Self::Shown => Some(theme::SHOWN),
            Self::Heard => None,
            Self::Off => Some(theme::OFF),
        }
    }
}

/// What a click on the Parts panel hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartsHit {
    /// The header's close button.
    Close,
    /// The header's pin button: the panel beside the notes or over them.
    Pin,
    /// The header's timelines button: each part's timeline under its name, or none (G).
    Timelines,
    /// The header's width button: the slim panel, or back to the whole one.
    Slim,
    /// A part's role picked.
    Role(usize, Role),
    /// The Lyrics line's View, Default or Off; View again, while it is chosen, steps their
    /// lane, as a part's View does.
    Lyrics(LyricsPlace),
    /// The Lyrics line's lane chip: [the lane picker](LaneOf) opened under it, or closed
    /// again.
    LyricsLane,
    /// Anywhere else on the Lyrics line: the cursor to it, framing its lane on the screen.
    SelectLyrics,
    /// The Chords (chart) line's View (`true`) or Off (`false`); View again while shown steps its
    /// lane.
    Chart(bool),
    /// The Chords (chart) line's lane chip: [the lane picker](LaneOf) opened under it, or closed
    /// again.
    ChartLane,
    /// Anywhere else on the Chords (chart) line: the cursor to it, framing its lane on the screen.
    SelectChart,
    /// A part's Solo.
    Solo(usize),
    /// A part's controls opened on a line under it in the slim panel, or closed. A right-click
    /// or a long press on the same button turns the part's Solo on and off instead, which is
    /// the app's doing: the panel reports the one hit.
    Open(usize),
    /// Every part's controls opened in the slim panel, or every part closed once all are open.
    OpenEvery,
    /// A part's lane chip: [the lane picker](LaneOf) opened under it, or closed again.
    Lane(usize),
    /// A cell of the 4 × 4 lane picker: what the chip stands for, moved to that cell, from 0.
    LanePick {
        /// Whose chip the picker is open under.
        of: LaneOf,
        /// The cell the picker chose, from 0 (0..16).
        lane: u8,
    },
    /// Anywhere else while the lane picker is open: the picker closed, and nothing else done.
    LaneClose,
    /// A part's number: it is picked out on every lane, and the cursor goes to it. A right-click
    /// or long press opens [the part color picker](ColorOpen) under it.
    Number(usize),
    /// Inside the part color picker's saturation–value field: click or drag to pick saturation and
    /// brightness.
    ColorField(usize),
    /// Inside the part color picker's rainbow hue bar: click or drag to pick hue.
    ColorHue(usize),
    /// A quick swatch or the Default button of the part color picker: `Some(rgb)` sets the part's
    /// color, `None` returns it to its automatic kind color.
    ColorPick {
        /// The part, by its number.
        part: usize,
        /// The color picked, or `None` for the part's automatic color.
        color: Option<Rgb>,
    },
    /// Anywhere else while the color picker is open: the picker closed, and nothing else done.
    ColorClose,
    /// Anywhere else on a part's row: the cursor to it.
    Select(usize),
    /// The parts by channel or curated, for a packaged song.
    ByChannel,
    /// Every part back as the song opened.
    Reset,
    /// Every part to the next lane, the last lane's to the first, as Alt+`]`.
    Rotate,
}

/// Whose lane chip the 4 × 4 lane picker is open under, opened by a click on a chip and closed by
/// picking a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaneOf {
    /// A part, by its number.
    Part(usize),
    /// The Lyrics line.
    Lyrics,
    /// The Chords (chart) line.
    Chart,
}

/// The part whose color picker is open under its number: an HSV saturation–value field, a rainbow
/// hue bar, quick-pick swatches, a live `#RRGGBB` preview, and a Default button.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorOpen {
    /// The part, by its number.
    pub part: usize,
    /// Hue in `0.0..360.0`.
    pub hue: f32,
    /// Saturation in `0.0..=1.0`.
    pub sat: f32,
    /// Value/brightness in `0.0..=1.0`.
    pub val: f32,
    /// Its current RGB color, shown in the preview swatch and hex readout.
    pub color: Rgb,
    /// Whether the player overrode its automatic color, enabling the Default button.
    pub custom: bool,
}

/// How much room a part's row takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Density {
    /// The name on a line of its own, the roles under it.
    Full,
    /// One line a part, the roles inline as pictures.
    Compact,
}

impl Density {
    /// Every density, roomiest first.
    pub const ALL: [Self; 2] = [Self::Full, Self::Compact];
}

/// Where the Lyrics line puts a song's lyrics: what its three buttons choose between.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LyricsPlace {
    /// A lane of their own (View): alone on it, the lyrics are drawn there, whatever the View
    /// panel's switch says.
    Lane,
    /// Where the View panel's switch (**L**) puts them: the row above the notes while it shows
    /// lyrics, nowhere while it hides them.
    #[default]
    Default,
    /// Nowhere, whatever the View panel's switch says.
    Off,
}

impl LyricsPlace {
    /// Every place, in the order the line shows them.
    pub const ALL: [Self; 3] = [Self::Lane, Self::Default, Self::Off];

    /// The key of its name in this crate's catalog.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Lane => "parts-role-shown",
            Self::Default => "parts-lyrics-default",
            Self::Off => "parts-role-off",
        }
    }

    /// Its picture: an eye for the lane of their own, the row above the notes, a circle struck
    /// through for off.
    #[must_use]
    pub fn glyph(self) -> Glyph {
        match self {
            Self::Lane => Glyph::View,
            Self::Default => Glyph::Above,
            Self::Off => Glyph::Off,
        }
    }

    /// The color it is lit in while chosen, as a part's role is; `None` is lit as any choice is.
    fn tint(self) -> Option<Rgb> {
        match self {
            Self::Lane => Some(theme::SHOWN),
            Self::Default => None,
            Self::Off => Some(theme::OFF),
        }
    }

    /// The next place, the last back to the first: what the slim panel's one button steps to.
    #[must_use]
    pub fn next(self) -> Self {
        match self {
            Self::Lane => Self::Default,
            Self::Default => Self::Off,
            Self::Off => Self::Lane,
        }
    }
}

/// The Lyrics line before the parts, for a song with lyrics.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LyricsLine {
    /// Where the lyrics go.
    pub place: LyricsPlace,
    /// Whether the lyrics are drawn as things stand: under [`LyricsPlace::Default`] the View
    /// panel's switch (**L**) decides it.
    pub shown: bool,
    /// Whether, with [`LyricsPlace::Lane`] chosen, a part played falls on their lane, so they
    /// are drawn in the row above the notes instead and the chip is struck.
    pub off_lane: bool,
    /// Whether the cursor is on the line rather than on a part: its row is lit, and the screen
    /// frames its lane.
    pub cursor: bool,
    /// The lane it is on, from 0: alone there, the lyrics are drawn on it.
    pub lane: u8,
    /// Whether a syllable is being sung now, lighting the light beside its name, as a part's
    /// light is lit by its notes; `None` with the lights off.
    pub sounding: Option<bool>,
}

/// The Chords (chart) line before the parts, for a song with a chord chart.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChartLine {
    /// Whether the song's chord chart is shown on its own lane.
    pub shown: bool,
    /// Whether the cursor is on the line rather than on a part: its row is lit, and the screen
    /// frames its lane while shown.
    pub cursor: bool,
    /// The lane it is on, from 0 (0..16).
    pub lane: u8,
}

/// What the Parts panel shows.
#[derive(Debug, Clone, Copy)]
pub struct PartsView<'a> {
    /// The parts, in order.
    pub parts: &'a [PartLine],
    /// The Lyrics line before them; `None` for a song without lyrics.
    pub lyrics: Option<LyricsLine>,
    /// The Chords (chart) line after Lyrics; `None` for a song without a chord chart.
    pub chart: Option<ChartLine>,
    /// The part the cursor is on.
    pub cursor: Option<usize>,
    /// Whether Reset waits for a second click.
    pub reset_armed: bool,
    /// Whether the parts are by channel; `None` for a loose file, which has no curated parts.
    pub by_channel: Option<bool>,
    /// Bitmask of occupied cells in the 4 × 4 grid (bit `i` is cell `i` in `0..16`): bright in
    /// the lane picker and decides whether Rotate is enabled (`count_ones() >= 2`).
    pub occupied: u16,
    /// Whose lane chip has the 4 × 4 lane picker open under it, over the rows; `None` with none
    /// open. Only one picker is ever open: the lane's wins over the color's.
    pub lane_open: Option<LaneOf>,
    /// The part whose color picker is open under its number, over the rows; `None` with none open.
    pub color_open: Option<ColorOpen>,
    /// Each part's timeline, by part number, and how far into the song the mark across them
    /// is, from 0 to 1: drawn in each part's color under its name (G). `None` draws none.
    pub timelines: Option<(&'a [[f32; TIMELINE_BINS]], f32)>,
    /// The slim panel (the header's width button): each part's name with its lane chip and a
    /// button that opens its controls on a line under it, and the buttons under them as pictures.
    pub slim: bool,
    /// The parts whose controls the slim panel shows on a line under them.
    pub opened: &'a [usize],
}

/// A picker open under its chip, over the rows: a lane chip's or a part number's color picker.
#[derive(Debug, Clone)]
pub struct Picker {
    /// Where it lies.
    pub rect: FRect,
    /// What is on it.
    pub layer: Layer<PartsHit>,
    /// What a click off it hits: that picker closed, and nothing else done.
    pub close: PartsHit,
}

/// Where a row's kind pictures go, and its sung or chord marks (true for a chord mark).
type Marks<'a> = (&'a mut Vec<(FRect, PartKind)>, &'a mut Vec<(FRect, bool)>);

/// The Parts panel laid out.
#[derive(Debug, Clone)]
pub struct PartsLayout {
    /// The panel's frame and header, drawn unclipped.
    pub chrome: Layer<PartsHit>,
    /// The picker open under its chip, drawn over the rows.
    pub picker: Option<Picker>,
    /// The rows and the buttons under them, drawn clipped to [`PartsLayout::body`].
    pub rows: Layer<PartsHit>,
    /// Where the panel lies.
    pub panel: SidePanel,
    /// Where the rows show.
    pub body: FRect,
    /// How tall the rows are together.
    pub content_h: f32,
    /// The layout that fit.
    pub density: Density,
    /// Each part's kind picture, where it is drawn.
    kinds: Vec<(FRect, PartKind)>,
    /// The marks after the names: a note after the part that plays the sung line (`false`),
    /// a chord after the song's chord part (`true`).
    notes: Vec<(FRect, bool)>,
}

/// The color of the note marking the part that plays the sung line.
const NOTE_INK: Rgb = (240, 150, 200);
/// The color of the chord marking the song's chord part: the chords' blue.
const CHORD_INK: Rgb = crate::color_guide::CHORD_BLUE;

/// A row's height in `density`, in pixels.
fn row_h(scale: Scale, density: Density) -> f32 {
    let s = scale;
    match (density, s.is_touch()) {
        (Density::Full, false) => s.pt(84.0),
        (Density::Full, true) => s.pt(106.0),
        (Density::Compact, false) => s.pt(34.0),
        (Density::Compact, true) => s.target(),
    }
}

/// The room between two rows in `density`, in pixels.
fn row_gap(scale: Scale, density: Density) -> f32 {
    scale.pt(match density {
        Density::Full => 6.0,
        Density::Compact => 3.0,
    })
}

/// How much taller a part opened in the slim panel is: the line its controls take.
fn opened_h(scale: Scale) -> f32 {
    control_h(scale, Density::Compact) + scale.pt(8.0)
}

/// A small control's height: the roles, Solo and the lane chip.
fn control_h(scale: Scale, density: Density) -> f32 {
    match (density, scale.is_touch()) {
        (Density::Full, false) => scale.pt(28.0),
        (Density::Full, true) => scale.pt(40.0),
        (_, false) => scale.pt(22.0),
        (_, true) => scale.pt(34.0),
    }
}

impl PartsLayout {
    /// The panel's width in `density`, `slim` or not, in a window `width` pixels wide.
    #[must_use]
    pub fn width(scale: Scale, (density, slim): (Density, bool), width: f32) -> f32 {
        let points = match (density, scale.is_touch()) {
            // The slim widths hold the chevron at the front of each row too (14 points and 6 after).
            _ if slim && scale.is_touch() => 340.0,
            _ if slim => 290.0,
            (Density::Full, false) => 360.0,
            (Density::Full, true) => 400.0,
            (_, false) => 460.0,
            (_, true) => 480.0,
        };
        scale.pt(points).min(width * 0.6)
    }

    /// The roomiest density whose rows all fit a body `height` pixels high, with `view`'s parts.
    #[must_use]
    pub fn density(scale: Scale, height: f32, view: &PartsView) -> Density {
        let header = SidePanel::at_right(FRect::new(0.0, 0.0, 100.0, height), 100.0, scale, false);
        let room = header.body.h;
        // The slim panel has no second line for the roles. Past compact the list scrolls: the
        // four roles are the panel, and a layout that hid them behind one button saved a little
        // height and cost what the panel is for.
        let mut chosen = None;
        for d in Density::ALL {
            if view.slim && d == Density::Full {
                continue;
            }
            chosen = Some(d);
            if Self::content_height(scale, d, view) <= room {
                break;
            }
        }
        chosen.unwrap_or(Density::Compact)
    }

    /// The width the panel takes in a window `size`, between bars `height` apart.
    #[must_use]
    pub fn width_for(scale: Scale, (width, height): (f32, f32), view: &PartsView) -> f32 {
        let density = Self::density(scale, height, view);
        Self::width(scale, (density, view.slim), width)
    }

    /// How tall everything under the header is in `density`.
    fn content_height(scale: Scale, density: Density, view: &PartsView) -> f32 {
        let count = (view.parts.len()
            + usize::from(view.lyrics.is_some())
            + usize::from(view.chart.is_some())) as f32;
        let rows = count * (row_h(scale, density) + row_gap(scale, density))
            + (0..view.parts.len())
                .filter(|&i| view.slim && view.opened.contains(&i))
                .count() as f32
                * opened_h(scale);
        let by_channel = if view.by_channel.is_some() && !view.slim {
            scale.target() + scale.pt(12.0) + scale.pt(10.0)
        } else {
            0.0
        };
        rows + scale.pt(8.0) + scale.target() + by_channel
    }

    /// Lays out the panel at the right of `area`, `over` the stage or beside it, scrolled down by
    /// `scroll` pixels.
    #[must_use]
    pub fn new(
        text: &Text,
        (scale, locale): (Scale, Locale),
        area: FRect,
        view: &PartsView,
        over: bool,
        scroll: f32,
    ) -> Self {
        let s = scale;
        let words = crate::words::messages(locale);
        let density = Self::density(s, area.h, view);
        let width = Self::width(s, (density, view.slim), area.w);
        let panel = SidePanel::at_right(area, width, s, over);
        let t = s.target();
        let mut rows = Layer::new(s, crate::ui::THEME);
        let mut kinds = Vec::new();
        let mut notes = Vec::new();
        let (x, w) = (panel.body.x, panel.body.w);
        // A scroll kept from when the rows were longer is let go.
        let content_h = Self::content_height(s, density, view).max(0.0);
        let room = panel.body.h.max(0.0);
        let scroll = scroll.min((content_h - room).max(0.0));
        let top = panel.body.y - scroll;
        let mut y = top;
        let lay = RowLayout {
            text,
            words,
            scale: s,
            density,
            timelines: view.timelines,
            slim: view.slim,
            opened: view.opened,
        };
        if let Some(lyrics) = view.lyrics {
            let rect = FRect::new(x, y, w, row_h(s, density));
            lay.lyrics_row(&mut rows, &mut kinds, rect, lyrics);
            y += rect.h + row_gap(s, density);
        }
        if let Some(chart) = view.chart {
            let rect = FRect::new(x, y, w, row_h(s, density));
            lay.chart_row(&mut rows, &mut kinds, rect, chart);
            y += rect.h + row_gap(s, density);
        }
        for (index, part) in view.parts.iter().enumerate() {
            let open = view.slim && view.opened.contains(&index);
            let extra = if open { opened_h(s) } else { 0.0 };
            let rect = FRect::new(x, y, w, row_h(s, density) + extra);
            lay.row(
                &mut rows,
                (&mut kinds, &mut notes),
                rect,
                (index, part),
                view.cursor,
            );
            y += rect.h + row_gap(s, density);
        }
        // Under the rows: Reset and Rotate (disabled with fewer than two active lanes); the views
        // and layout controls are on the Lanes panel.
        y += s.pt(8.0) - row_gap(s, density);
        let reset = words
            .msg(if view.reset_armed {
                "parts-reset-sure"
            } else {
                "parts-reset"
            })
            .into_owned();
        // In the slim panel, their pictures alone, as low as the rows' own buttons.
        let button_h = if view.slim {
            control_h(s, Density::Compact)
        } else {
            t
        };
        let rotate = words.msg("parts-rotate").into_owned();
        let buttons = [
            (reset, Glyph::Restart, view.reset_armed, PartsHit::Reset),
            (rotate, Glyph::Rotate, false, PartsHit::Rotate),
        ];
        let gaps = (buttons.len() - 1) as f32 * s.gap();
        let each = (w - gaps) / buttons.len() as f32;
        let can_rotate = view.occupied.count_ones() >= 2;
        for (i, (label, glyph, on, hit)) in buttons.iter().enumerate() {
            let bx = x + i as f32 * (each + s.gap());
            let face = if view.slim {
                ("", Some(*glyph))
            } else {
                (label.as_str(), None)
            };
            let rect = FRect::new(bx, y, each, button_h);
            if *hit == PartsHit::Rotate && !can_rotate {
                // Nothing to rotate, but kept, so the line does not change as lanes come and go.
                rows.push(
                    rect,
                    Kind::Button {
                        label: face.0.to_owned(),
                        glyph: face.1,
                        style: Style::ChipDisabled,
                        on: false,
                    },
                    None,
                );
            } else {
                rows.button(rect, face, Style::Chip, *on, *hit);
            }
        }
        y += button_h;
        // At the foot, as it is seldom changed: the parts by channel.
        if let Some(on) = view.by_channel.filter(|_| !view.slim) {
            y += s.pt(10.0);
            let h = t + s.pt(12.0);
            let group = FRect::new(x, y, w, h);
            rows.fill(group, theme::STAGE, s.pt(10.0));
            let pad = s.pt(12.0);
            let inner = FRect::new(x + pad, y, w - 2.0 * pad, h);
            rows.switch(inner, on, PartsHit::ByChannel);
            let small = text.small();
            let line = small.line_height();
            let words_w = inner.w - rows.switch_size().0 - s.gap();
            rows.label(
                FRect::new(inner.x, y + h / 2.0 - line, words_w, line),
                &words.msg("parts-by-channel"),
                Size::Small,
                theme::INK,
                Align::Left,
            );
            rows.label(
                FRect::new(inner.x, y + h / 2.0, words_w, line),
                &words.msg("parts-by-channel-hint"),
                Size::Small,
                theme::DIM,
                Align::Left,
            );
            y += h;
        }
        // Over the notes, the panel ends under its rows.
        let panel = panel.fit(y - top, s);
        let mut chrome = Layer::new(s, crate::ui::THEME);
        let title = words.msg("frame-parts");
        let header = panel.header;
        // Every button of the header is a picture: the timelines, open every (slim only), the pin,
        // the width and Close; set close together on a touch screen, so the name has room.
        let gap = SidePanel::button_gap(s);
        let count = if view.slim { 5.0f32 } else { 4.0 };
        let buttons_w = count.mul_add(t, count * gap);
        let title_w = (text.width(&title) + gap).min((header.w - buttons_w).max(0.0));
        panel.lay_out(&mut chrome, &title, title_w);
        let right = header.x + header.w - t;
        chrome.button(
            FRect::new(right, header.y, t, t),
            ("", Some(Glyph::Close)),
            Style::Plain,
            false,
            PartsHit::Close,
        );
        // Beside Close, the panel slim or whole: arrows toward the edge it shrinks to, or away.
        let right = right - gap - t;
        chrome.button(
            FRect::new(right, header.y, t, t),
            (
                "",
                Some(if view.slim {
                    Glyph::Wider
                } else {
                    Glyph::Narrower
                }),
            ),
            Style::Plain,
            false,
            PartsHit::Slim,
        );
        // The pin, its picture alone, lit while pinned.
        let pin_x = right - gap - t;
        chrome.button(
            FRect::new(pin_x, header.y, t, t),
            ("", Some(Glyph::Pin)),
            Style::Plain,
            !over,
            PartsHit::Pin,
        );
        // The slim panel opens or closes every part's controls at once, beside the pin as on the
        // Lanes panel: the picture says what a click does, lit while all are open.
        let mut next_x = pin_x - gap - t;
        if view.slim {
            let all_open = all_opened(view);
            chrome.button(
                FRect::new(next_x, header.y, t, t),
                (
                    "",
                    Some(if all_open {
                        Glyph::Collapse
                    } else {
                        Glyph::Expand
                    }),
                ),
                Style::Plain,
                all_open,
                PartsHit::OpenEvery,
            );
            next_x -= gap + t;
        }
        // The timelines, for a touch screen with no G key; lit while they are shown.
        let timelines = FRect::new(next_x, header.y, t, t);
        chrome.button(
            timelines,
            ("", Some(Glyph::Timelines)),
            Style::Plain,
            view.timelines.is_some(),
            PartsHit::Timelines,
        );
        let body = panel.body;
        Self {
            chrome,
            picker: if let Some(of) = view.lane_open {
                lane_picker(s, &rows, panel.rect, view, of)
            } else {
                view.color_open
                    .and_then(|open| color_picker(text, s, &rows, panel.rect, open, words))
            },
            rows,
            panel,
            body,
            content_h: y - top,
            density,
            kinds,
            notes,
        }
    }

    /// The farthest the rows scroll, in pixels.
    #[must_use]
    pub fn max_scroll(&self) -> f32 {
        (self.content_h - self.body.h).max(0.0)
    }

    /// The scroll that brings part `part`'s row into view from `scroll`.
    #[must_use]
    pub fn scroll_to(&self, part: usize, scroll: f32) -> f32 {
        let Some(row) = self
            .rows
            .widgets
            .iter()
            .find(|w| w.hit == Some(PartsHit::Select(part)))
            .map(|w| w.rect)
        else {
            return scroll;
        };
        let top = row.y + scroll - self.body.y;
        let bottom = top + row.h;
        if top < scroll {
            top
        } else if bottom > scroll + self.body.h {
            (bottom - self.body.h).min(self.max_scroll())
        } else {
            scroll
        }
    }

    /// What a click at `(x, y)` hit; `None` off the panel's buttons and rows.
    ///
    /// While a picker is open it takes the click: on a cell, the shape or the lane; anywhere
    /// else on the panel, [its own close](Picker::close), so a click off it closes it and does
    /// nothing more.
    #[must_use]
    pub fn hit(&self, x: f32, y: f32) -> Option<PartsHit> {
        if let Some(picker) = &self.picker {
            return if ui::inside(picker.rect, x, y) {
                picker.layer.hit(x, y)
            } else {
                Some(picker.close)
            };
        }
        self.chrome.hit(x, y).or_else(|| {
            ui::inside(self.body, x, y)
                .then(|| self.rows.hit(x, y))
                .flatten()
        })
    }

    /// Whether `(x, y)` is on the panel, or on the picker open over the notes beside it.
    #[must_use]
    pub fn covers(&self, x: f32, y: f32) -> bool {
        ui::inside(self.panel.rect, x, y)
            || self
                .picker
                .as_ref()
                .is_some_and(|picker| ui::inside(picker.rect, x, y))
    }

    /// Maps `(x, y)` onto the open color picker's saturation–value field, returning `(sat, val)` in
    /// `0.0..=1.0`; `None` when no color picker is open.
    #[must_use]
    pub fn color_field_at(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        let r = self
            .picker
            .as_ref()?
            .layer
            .widgets
            .iter()
            .find(|w| matches!(w.hit, Some(PartsHit::ColorField(_))))?
            .rect;
        let sat = ((x - r.x) / r.w.max(1.0)).clamp(0.0, 1.0);
        let val = (1.0 - (y - r.y) / r.h.max(1.0)).clamp(0.0, 1.0);
        Some((sat, val))
    }

    /// Maps `x` onto the open color picker's hue bar, returning hue in `0.0..360.0`; `None` when
    /// no color picker is open.
    #[must_use]
    pub fn color_hue_at(&self, x: f32) -> Option<f32> {
        let r = self
            .picker
            .as_ref()?
            .layer
            .widgets
            .iter()
            .find(|w| matches!(w.hit, Some(PartsHit::ColorHue(_))))?
            .rect;
        let t = ((x - r.x) / r.w.max(1.0)).clamp(0.0, 1.0);
        // Cap just below 360 so dragging to the far right keeps the handle at the right end.
        Some((t * 360.0).min(359.99))
    }

    /// Draws the panel; `pointer`, where the mouse is, lights the button under it.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        pointer: Option<(f32, f32)>,
    ) -> Result<(), sdl3::Error> {
        self.chrome.draw(canvas, text, pointer)?;
        let previous = canvas.clip_rect();
        canvas.set_clip_rect(sdl3::rect::Rect::new(
            self.body.x as i32,
            self.body.y as i32,
            self.body.w.max(1.0) as u32,
            self.body.h.max(1.0) as u32,
        ));
        let drawn = (|| {
            self.rows.draw(canvas, text, pointer)?;
            for &(rect, kind) in &self.kinds {
                pictures::kind(canvas, rect, kind, theme::DIM)?;
            }
            for &(rect, chord) in &self.notes {
                if chord {
                    pictures::kind(canvas, rect, PartKind::Chords, CHORD_INK)?;
                } else {
                    pictures::note(canvas, rect, NOTE_INK)?;
                }
            }
            Ok(())
        })();
        canvas.set_clip_rect(previous);
        drawn?;
        // Last of all, so it lies over the rows it opens across.
        if let Some(picker) = &self.picker {
            picker.layer.draw(canvas, text, pointer)?;
        }
        Ok(())
    }
}

/// Whether every part's controls are open on a line under it in `view`, and there is a part.
#[must_use]
pub fn all_opened(view: &PartsView) -> bool {
    !view.parts.is_empty() && (0..view.parts.len()).all(|i| view.opened.contains(&i))
}

/// The room around the picker's cells inside the popup, in pixels.
pub(crate) fn picker_pad(scale: Scale) -> f32 {
    scale.pt(10.0)
}

/// The gap between two of the picker's cells, in pixels: a wider one on a touch screen, so a tap
/// between two cells picks neither rather than the wrong one.
pub(crate) fn grid_gap(scale: Scale) -> f32 {
    scale.pt(if scale.is_touch() { 5.0 } else { 3.0 })
}

/// The side of one of the 4 × 4 lane picker's cells, in pixels: big enough for two-digit numbers
/// (`10`–`16`) and comfortable tapping on touch screens.
pub(crate) fn lane_cell(scale: Scale) -> f32 {
    scale.pt(if scale.is_touch() { 36.0 } else { 24.0 })
}

/// Lays out the full 4 × 4 reference lane picker popup under `chip`, clamped inside `bounds`:
/// cells `0..16` numbered `1..16`, occupied cells bright in their lane color, empty cells dimmed
/// toward the stage, and `chosen` (when active) outlined in white. Shared by Parts and Lanes.
pub(crate) fn lay_out_lane_grid<H: Copy>(
    scale: Scale,
    chip: FRect,
    bounds: FRect,
    occupied: u16,
    chosen: Option<u8>,
    make_hit: impl Fn(u8) -> H,
) -> (FRect, Layer<H>) {
    let s = scale;
    let (cell, gap, pad) = (lane_cell(s), grid_gap(s), picker_pad(s));
    let n = f32::from(GRID_SIDE);
    let side = n * cell + (n - 1.0) * gap + 2.0 * pad;
    let right = bounds.x + bounds.w - side;
    let x = (chip.x + chip.w - side).clamp((bounds.x + s.pt(6.0)).min(right), right);
    let under = chip.y + chip.h + s.pt(4.0);
    let y = if under + side <= bounds.y + bounds.h - s.pt(6.0) {
        under
    } else {
        (chip.y - s.pt(4.0) - side).max(bounds.y + s.pt(6.0))
    };
    let rect = FRect::new(x, y, side, side);
    let mut layer = Layer::new(s, crate::ui::THEME);
    let radius = s.pt(10.0);
    layer.fill(rect, theme::RAISED, radius);
    layer.push(
        rect,
        Kind::Outline {
            color: theme::LINE,
            radius,
        },
        None,
    );
    let cell_radius = s.pt(6.0);
    for row in 0..GRID_SIDE {
        for col in 0..GRID_SIDE {
            let lane = row * GRID_SIDE + col;
            let at = FRect::new(
                rect.x + pad + f32::from(col) * (cell + gap),
                rect.y + pad + f32::from(row) * (cell + gap),
                cell,
                cell,
            );
            let base = Screen::lane_color(lane, Screen::MAX_LANES);
            let is_occupied = (occupied & (1u16 << lane)) != 0;
            let fill = if is_occupied {
                base
            } else {
                mix(base, theme::STAGE, 0.72)
            };
            let ink = if is_occupied {
                text_on(fill)
            } else {
                theme::DIM
            };
            layer.push(
                at,
                Kind::Fill {
                    color: fill,
                    radius: cell_radius,
                },
                Some(make_hit(lane)),
            );
            layer.label(
                at,
                &(u32::from(lane) + 1).to_string(),
                Size::Small,
                ink,
                Align::Center,
            );
            if chosen == Some(lane) {
                layer.push(
                    at,
                    Kind::Outline {
                        color: theme::INK,
                        radius: cell_radius,
                    },
                    None,
                );
            }
        }
    }
    (rect, layer)
}

/// Lays the full 4 × 4 lane picker out under the chip of `of`, inside `panel`: `None` while the
/// chip is scrolled out of the rows.
fn lane_picker(
    scale: Scale,
    rows: &Layer<PartsHit>,
    panel: FRect,
    view: &PartsView,
    of: LaneOf,
) -> Option<Picker> {
    let (open, chosen) = match of {
        LaneOf::Part(part) => {
            let line = view.parts.get(part)?;
            (PartsHit::Lane(part), line.played.then_some(line.lane))
        }
        LaneOf::Lyrics => {
            let lyrics = view.lyrics?;
            (
                PartsHit::LyricsLane,
                (lyrics.place == LyricsPlace::Lane).then_some(lyrics.lane),
            )
        }
        LaneOf::Chart => {
            let chart = view.chart?;
            (PartsHit::ChartLane, chart.shown.then_some(chart.lane))
        }
    };
    let chip = rows
        .widgets
        .iter()
        .find(|w| w.hit == Some(open))
        .map(|w| w.rect)?;
    let (rect, layer) = lay_out_lane_grid(scale, chip, panel, view.occupied, chosen, |lane| {
        PartsHit::LanePick { of, lane }
    });
    Some(Picker {
        rect,
        layer,
        close: PartsHit::LaneClose,
    })
}

/// Lays the part color picker out under `open.part`'s number square, inside `panel`:
/// - a 2D saturation–value gradient field for `open.hue`
/// - a full-spectrum rainbow hue bar
/// - a row of nine quick-pick preset swatches
/// - a footer with the live preview swatch, `#RRGGBB` hex code, and a Default button
///
/// `None` while the part's number is scrolled out of the rows.
fn color_picker(
    text: &Text,
    scale: Scale,
    rows: &Layer<PartsHit>,
    panel: FRect,
    open: ColorOpen,
    words: &Catalog,
) -> Option<Picker> {
    let s = scale;
    let square = rows
        .widgets
        .iter()
        .find(|w| w.hit == Some(PartsHit::Number(open.part)))
        .map(|w| w.rect)?;
    let pad = picker_pad(s);
    let gap = s.pt(8.0);
    let w = s.pt(if s.is_touch() { 260.0 } else { 220.0 });
    let inner_w = w - 2.0 * pad;
    let field_h = s.pt(if s.is_touch() { 150.0 } else { 130.0 });
    let hue_h = s.pt(if s.is_touch() { 28.0 } else { 18.0 });
    let palette = crate::color::PART_PALETTE;
    let swatch_gap = s.pt(4.0);
    let swatch_side = ((inner_w - (palette.len() - 1) as f32 * swatch_gap) / palette.len() as f32)
        .max(s.pt(12.0));
    let footer_h = control_h(s, Density::Compact);
    let h = pad + field_h + gap + hue_h + gap + swatch_side + gap + footer_h + pad;
    // Aligned to the number square's left edge, kept inside the panel (or at the panel's left edge
    // if narrower). Opened upward where the number is near the foot of the list.
    let min_x = panel.x + s.pt(6.0);
    let max_x = (panel.x + panel.w - w - s.pt(6.0)).max(min_x);
    let x = square.x.clamp(min_x, max_x);
    let under = square.y + square.h + s.pt(4.0);
    let y = if under + h <= panel.y + panel.h - s.pt(6.0) {
        under
    } else {
        (square.y - s.pt(4.0) - h).max(panel.y + s.pt(6.0))
    };
    let rect = FRect::new(x, y, w, h);
    let mut layer = Layer::new(s, crate::ui::THEME);
    let radius = s.pt(10.0);
    layer.fill(rect, theme::RAISED, radius);
    layer.push(
        rect,
        Kind::Outline {
            color: theme::LINE,
            radius,
        },
        None,
    );

    let mut cy = rect.y + pad;
    // 1. 2D saturation–value field.
    let field_rect = FRect::new(rect.x + pad, cy, inner_w, field_h);
    layer.push(
        field_rect,
        Kind::ColorField {
            hue: open.hue,
            sat: open.sat,
            val: open.val,
        },
        Some(PartsHit::ColorField(open.part)),
    );
    cy += field_h + gap;

    // 2. Rainbow hue bar.
    let hue_rect = FRect::new(rect.x + pad, cy, inner_w, hue_h);
    layer.push(
        hue_rect,
        Kind::HueBar { hue: open.hue },
        Some(PartsHit::ColorHue(open.part)),
    );
    cy += hue_h + gap;

    // 3. Quick-pick preset swatches.
    let swatch_radius = s.pt(4.0);
    for (i, &color) in palette.iter().enumerate() {
        let at = FRect::new(
            rect.x + pad + i as f32 * (swatch_side + swatch_gap),
            cy,
            swatch_side,
            swatch_side,
        );
        layer.push(
            at,
            Kind::Fill {
                color,
                radius: swatch_radius,
            },
            Some(PartsHit::ColorPick {
                part: open.part,
                color: Some(color),
            }),
        );
        if color == open.color {
            layer.push(
                at,
                Kind::Outline {
                    color: theme::INK,
                    radius: swatch_radius,
                },
                None,
            );
        }
    }
    cy += swatch_side + gap;

    // 4. Footer: live preview swatch + #RRGGBB hex label + Default button.
    let preview = FRect::new(rect.x + pad, cy, footer_h, footer_h);
    let preview_radius = s.pt(5.0);
    layer.push(
        preview,
        Kind::Fill {
            color: open.color,
            radius: preview_radius,
        },
        None,
    );
    layer.push(
        preview,
        Kind::Outline {
            color: theme::LINE,
            radius: preview_radius,
        },
        None,
    );
    let reset_label = words.msg("parts-color-default");
    let reset_w = (text.small().width(&reset_label) + s.pt(18.0)).min(inner_w * 0.48);
    let reset_rect = FRect::new(rect.x + pad + inner_w - reset_w, cy, reset_w, footer_h);
    let hex_x = preview.x + preview.w + s.pt(8.0);
    let hex_w = (reset_rect.x - s.pt(6.0) - hex_x).max(0.0);
    let (r, g, b) = open.color;
    let hex = format!("#{r:02X}{g:02X}{b:02X}");
    layer.label(
        FRect::new(hex_x, cy, hex_w, footer_h),
        &hex,
        Size::Small,
        theme::INK,
        Align::Left,
    );
    if open.custom {
        layer.button(
            reset_rect,
            (&reset_label, None),
            Style::Chip,
            false,
            PartsHit::ColorPick {
                part: open.part,
                color: None,
            },
        );
    } else {
        layer.push(
            reset_rect,
            Kind::Button {
                label: reset_label.into_owned(),
                glyph: None,
                style: Style::ChipDisabled,
                on: false,
            },
            None,
        );
    }
    Some(Picker {
        rect,
        layer,
        close: PartsHit::ColorClose,
    })
}

/// What a row is laid out with.
#[derive(Clone, Copy)]
struct RowLayout<'a> {
    text: &'a Text,
    words: &'a Catalog,
    scale: Scale,
    density: Density,
    /// Each part's timeline, by part number, and the mark across them, drawn under the names.
    timelines: Option<(&'a [[f32; TIMELINE_BINS]], f32)>,
    /// The slim panel: the lane chip on every row, and the roles and Solo only on the parts
    /// opened.
    slim: bool,
    /// The parts whose controls show on a line under them, in the slim panel.
    opened: &'a [usize],
}

impl RowLayout<'_> {
    /// Lays out part `index`'s row in `rect`; its pictures go in `kinds` and `notes`.
    fn row(
        &self,
        layer: &mut Layer<PartsHit>,
        (kinds, notes): Marks<'_>,
        rect: FRect,
        (index, part): (usize, &PartLine),
        cursor: Option<usize>,
    ) {
        let s = self.scale;
        let d = self.density;
        let radius = s.pt(10.0);
        // The whole row selects the part; what is on it is laid over. The cursor's row is lit and
        // outlined in the accent, as the song browser's chosen row is.
        let here = cursor == Some(index);
        layer.push(
            rect,
            Kind::Fill {
                color: if here { theme::CHOSEN } else { theme::STAGE },
                radius,
            },
            Some(PartsHit::Select(index)),
        );
        if here {
            layer.push(
                rect,
                Kind::Outline {
                    color: theme::ACCENT,
                    radius,
                },
                None,
            );
        }
        let pad = s.pt(if d == Density::Full { 10.0 } else { 8.0 });
        let ch = control_h(s, d);
        let line_h = if d == Density::Full {
            s.pt(28.0).max(ch)
        } else {
            row_h(s, d)
        };
        let line = FRect::new(
            rect.x + pad,
            rect.y + if d == Density::Full { pad } else { 0.0 },
            rect.w - 2.0 * pad,
            line_h,
        );
        let control_y = line.y + (line.h - ch) / 2.0;
        // From the right: Solo, the lane chip, and in the denser two the roles. The slim panel
        // has one button there, drawn as the part's role so the row says what the part is doing,
        // which opens its controls on a line under the name; the lane chip is at its left,
        // where a click sets the lane without opening anything.
        let mut right = line.x + line.w;
        let open = self.slim && self.opened.contains(&index);
        if self.slim {
            let role = Role::of(part.played, part.muted);
            layer.button(
                FRect::new(right - ch, control_y, ch, ch),
                ("", Some(role.glyph())),
                role.tint().map_or(Style::Segment, Style::SegmentTint),
                true,
                PartsHit::Open(index),
            );
            right -= ch + s.pt(4.0);
            // The chip's room is kept on every row, as it is in the whole panel, so the names
            // line up whether or not a part is played. Square so two-digit cells (10–16) fit.
            let chip_w = ch;
            right -= chip_w;
            self.part_chip(
                layer,
                FRect::new(right, control_y, chip_w, ch),
                (index, part),
            );
            right -= s.pt(6.0);
        }
        if open {
            // On their own line under the name: the four roles as pictures, and Solo at the
            // right. The lane chip stays on the row above, where it is always in reach.
            let ch = control_h(s, Density::Compact);
            let y = line.y + line.h;
            let end = line.x + line.w;
            layer.button(
                FRect::new(end - ch, y, ch, ch),
                ("", Some(Glyph::Solo)),
                Style::Mini,
                part.solo,
                PartsHit::Solo(index),
            );
            let items: Vec<(&str, Option<Glyph>)> =
                Role::ALL.iter().map(|r| ("", Some(r.glyph()))).collect();
            let w = layer.segments_width(self.text, &items);
            Self::roles(
                layer,
                self.text,
                FRect::new(end - ch - s.pt(6.0) - w, y, w, ch),
                &items,
                (Role::of(part.played, part.muted), index),
            );
        } else if !self.slim {
            layer.button(
                FRect::new(right - ch, control_y, ch, ch),
                ("", Some(Glyph::Solo)),
                Style::Mini,
                part.solo,
                PartsHit::Solo(index),
            );
            right -= ch;
            right = self.controls(layer, (right, control_y), (index, part));
        }
        self.left_side(
            layer,
            (kinds, notes),
            (rect, line, pad, right),
            (index, part),
        );
    }

    /// Lays out the Lyrics line in `rect`: as a part's row, a square where the part's number is,
    /// the light, the picture and the name, and
    /// from the right the room Solo takes on a part's row, its lane chip (with View chosen),
    /// and View, Default and Off, inline in the denser layout and under the name in the full one.
    /// The slim panel has one button where a part's button opening its controls is: the place
    /// chosen, lit while it is not Off, stepping to the next.
    fn lyrics_row(
        &self,
        layer: &mut Layer<PartsHit>,
        kinds: &mut Vec<(FRect, PartKind)>,
        rect: FRect,
        lyrics: LyricsLine,
    ) {
        let s = self.scale;
        let d = self.density;
        let radius = s.pt(10.0);
        // The whole row puts the cursor on the line, as a part's row does; the cursor's row is
        // lit and outlined in the accent.
        layer.push(
            rect,
            Kind::Fill {
                color: if lyrics.cursor {
                    theme::CHOSEN
                } else {
                    theme::STAGE
                },
                radius,
            },
            Some(PartsHit::SelectLyrics),
        );
        if lyrics.cursor {
            layer.push(
                rect,
                Kind::Outline {
                    color: theme::ACCENT,
                    radius,
                },
                None,
            );
        }
        let pad = s.pt(if d == Density::Full { 10.0 } else { 8.0 });
        let ch = control_h(s, d);
        let line_h = if d == Density::Full {
            s.pt(28.0).max(ch)
        } else {
            row_h(s, d)
        };
        let line = FRect::new(
            rect.x + pad,
            rect.y + if d == Density::Full { pad } else { 0.0 },
            rect.w - 2.0 * pad,
            line_h,
        );
        let control_y = line.y + (line.h - ch) / 2.0;
        let mut right = line.x + line.w;
        let choices = LyricsPlace::ALL;
        let chosen = choices.iter().position(|&p| p == lyrics.place);
        let segments =
            |layer: &mut Layer<PartsHit>, rect: FRect, items: &[(&str, Option<Glyph>)]| {
                layer.segments(
                    self.text,
                    rect,
                    (items, chosen),
                    |i| choices[i].tint(),
                    |i| PartsHit::Lyrics(choices[i]),
                );
            };
        if self.slim {
            layer.button(
                FRect::new(right - ch, control_y, ch, ch),
                ("", Some(lyrics.place.glyph())),
                Style::Mini,
                lyrics.place != LyricsPlace::Off,
                PartsHit::Lyrics(lyrics.place.next()),
            );
            right -= ch + s.pt(6.0);
        } else {
            // Where a part's Solo is, so the lane chips line up.
            right -= ch;
        }
        let chip_w = ch;
        right -= chip_w + s.pt(4.0);
        let chip = FRect::new(right, control_y, chip_w, ch);
        if lyrics.place == LyricsPlace::Lane {
            self.lane_chip(
                layer,
                chip,
                (lyrics.lane, lyrics.off_lane),
                PartsHit::LyricsLane,
            );
        } else {
            self.faint_chip(layer, chip, PartsHit::LyricsLane);
        }
        if !self.slim && d == Density::Compact {
            let items: Vec<(&str, Option<Glyph>)> =
                choices.iter().map(|p| ("", Some(p.glyph()))).collect();
            let w = layer.segments_width(self.text, &items);
            right -= w + s.pt(6.0);
            segments(layer, FRect::new(right, control_y, w, ch), &items);
        }
        // From the left, as a part's row: the square where its number is (empty, as the line is
        // no part), the light, the picture, then the name.
        let side = s.pt(if d == Density::Full { 28.0 } else { 22.0 });
        // In the slim panel the parts' rows start with their chevron; the line has none, as it
        // opens nothing, but keeps its room so the squares line up.
        let start = if self.slim {
            line.x + s.pt(14.0).min(line.h) + s.pt(6.0)
        } else {
            line.x
        };
        let square = FRect::new(start, line.y + (line.h - side) / 2.0, side, side);
        layer.push(
            square,
            Kind::Fill {
                color: theme::RAISED,
                radius: s.pt(6.0),
            },
            None,
        );
        let mut left = square.x + side + s.pt(8.0);
        if let Some(sounding) = lyrics.sounding {
            let side = s.pt(8.0);
            let dot = FRect::new(left, line.y + (line.h - side) / 2.0, side, side);
            let color = if sounding {
                theme::CONNECTED
            } else {
                theme::LINE
            };
            layer.push(dot, Kind::Dot { color }, None);
            left += side + s.pt(6.0);
        }
        // The picture goes where a part's does, and is left out where a part's is.
        if !self.slim && !s.is_touch() {
            let small_line = self.text.small().line_height();
            let side = (small_line * 0.9).max(s.pt(12.0)).min(line.h);
            kinds.push((
                FRect::new(left, line.y + (line.h - side) / 2.0, side, side),
                PartKind::Lyrics,
            ));
            left += side + s.pt(6.0);
        }
        let name_w = (right - s.pt(6.0) - left).max(0.0);
        let ink = if lyrics.shown { theme::INK } else { theme::DIM };
        let name = ui::fit(self.text.small(), &self.words.msg("parts-lyrics"), name_w);
        layer.label(
            FRect::new(left, line.y, name_w, line.h),
            &name,
            Size::Small,
            ink,
            Align::Left,
        );
        if !self.slim && d == Density::Full {
            let names: Vec<String> = choices
                .iter()
                .map(|p| self.words.msg(p.key()).into_owned())
                .collect();
            let items: Vec<(&str, Option<Glyph>)> = choices
                .iter()
                .zip(&names)
                .map(|(p, name)| (name.as_str(), Some(p.glyph())))
                .collect();
            // Three quarters of the width the four roles of a part take, under its first three.
            let roles_y = rect.y + rect.h - pad - ch;
            segments(
                layer,
                FRect::new(line.x, roles_y, line.w * 0.75, ch),
                &items,
            );
        }
    }

    /// Lays out the Chords (chart) line in `rect`: mirrors [`RowLayout::lyrics_row`] with View
    /// and Off choices and a lane chip (faint when Off, colored with its cell number when View).
    fn chart_row(
        &self,
        layer: &mut Layer<PartsHit>,
        kinds: &mut Vec<(FRect, PartKind)>,
        rect: FRect,
        chart: ChartLine,
    ) {
        let s = self.scale;
        let d = self.density;
        let radius = s.pt(10.0);
        layer.push(
            rect,
            Kind::Fill {
                color: if chart.cursor {
                    theme::CHOSEN
                } else {
                    theme::STAGE
                },
                radius,
            },
            Some(PartsHit::SelectChart),
        );
        if chart.cursor {
            layer.push(
                rect,
                Kind::Outline {
                    color: theme::ACCENT,
                    radius,
                },
                None,
            );
        }
        let pad = s.pt(if d == Density::Full { 10.0 } else { 8.0 });
        let ch = control_h(s, d);
        let line_h = if d == Density::Full {
            s.pt(28.0).max(ch)
        } else {
            row_h(s, d)
        };
        let line = FRect::new(
            rect.x + pad,
            rect.y + if d == Density::Full { pad } else { 0.0 },
            rect.w - 2.0 * pad,
            line_h,
        );
        let control_y = line.y + (line.h - ch) / 2.0;
        let mut right = line.x + line.w;
        let choices = [true, false];
        let chosen = Some(usize::from(!chart.shown));
        let tint = |on: bool| {
            if on {
                Some(theme::SHOWN)
            } else {
                Some(theme::OFF)
            }
        };
        let glyph = |on: bool| if on { Glyph::View } else { Glyph::Off };
        let key = |on: bool| {
            if on {
                "parts-role-shown"
            } else {
                "parts-role-off"
            }
        };
        let segments =
            |layer: &mut Layer<PartsHit>, rect: FRect, items: &[(&str, Option<Glyph>)]| {
                layer.segments(
                    self.text,
                    rect,
                    (items, chosen),
                    |i| tint(choices[i]),
                    |i| PartsHit::Chart(choices[i]),
                );
            };
        if self.slim {
            layer.button(
                FRect::new(right - ch, control_y, ch, ch),
                ("", Some(glyph(chart.shown))),
                if chart.shown {
                    Style::SegmentTint(theme::SHOWN)
                } else {
                    Style::SegmentTint(theme::OFF)
                },
                true,
                PartsHit::Chart(!chart.shown),
            );
            right -= ch + s.pt(6.0);
        } else {
            // Where a part's Solo is, so the lane chips line up.
            right -= ch;
        }
        let chip_w = ch;
        right -= chip_w + s.pt(4.0);
        let chip = FRect::new(right, control_y, chip_w, ch);
        if chart.shown {
            self.lane_chip(layer, chip, (chart.lane, false), PartsHit::ChartLane);
        } else {
            self.faint_chip(layer, chip, PartsHit::ChartLane);
        }
        if !self.slim && d == Density::Compact {
            let items: Vec<(&str, Option<Glyph>)> =
                choices.iter().map(|&on| ("", Some(glyph(on)))).collect();
            let w = layer.segments_width(self.text, &items);
            right -= w + s.pt(6.0);
            segments(layer, FRect::new(right, control_y, w, ch), &items);
        }
        let side = s.pt(if d == Density::Full { 28.0 } else { 22.0 });
        let start = if self.slim {
            line.x + s.pt(14.0).min(line.h) + s.pt(6.0)
        } else {
            line.x
        };
        let square = FRect::new(start, line.y + (line.h - side) / 2.0, side, side);
        layer.push(
            square,
            Kind::Fill {
                color: theme::RAISED,
                radius: s.pt(6.0),
            },
            None,
        );
        let mut left = square.x + side + s.pt(8.0);
        if !self.slim && !s.is_touch() {
            let small_line = self.text.small().line_height();
            let side = (small_line * 0.9).max(s.pt(12.0)).min(line.h);
            kinds.push((
                FRect::new(left, line.y + (line.h - side) / 2.0, side, side),
                PartKind::Chords,
            ));
            left += side + s.pt(6.0);
        }
        let name_w = (right - s.pt(6.0) - left).max(0.0);
        let ink = if chart.shown { theme::INK } else { theme::DIM };
        let name = ui::fit(self.text.small(), &self.words.msg("parts-chords"), name_w);
        layer.label(
            FRect::new(left, line.y, name_w, line.h),
            &name,
            Size::Small,
            ink,
            Align::Left,
        );
        if !self.slim && d == Density::Full {
            let names: Vec<String> = choices
                .iter()
                .map(|&on| self.words.msg(key(on)).into_owned())
                .collect();
            let items: Vec<(&str, Option<Glyph>)> = choices
                .iter()
                .zip(&names)
                .map(|(&on, name)| (name.as_str(), Some(glyph(on))))
                .collect();
            let roles_y = rect.y + rect.h - pad - ch;
            segments(layer, FRect::new(line.x, roles_y, line.w * 0.5, ch), &items);
        }
    }

    /// Lays out part `index`'s lane chip in `chip`, on every row: full while the part is
    /// played (Play or View), and a plain patch while it is not, so the place to click is still seen.
    /// A click opens the lane picker either way; a cell picked for a part not played also
    /// turns its View on.
    fn part_chip(
        &self,
        layer: &mut Layer<PartsHit>,
        chip: FRect,
        (index, part): (usize, &PartLine),
    ) {
        if part.played {
            self.lane_chip(
                layer,
                chip,
                (part.lane, part.off_lane),
                PartsHit::Lane(index),
            );
        } else {
            self.faint_chip(layer, chip, PartsHit::Lane(index));
        }
    }

    /// Lays out the chip of a part not played in `chip`: a plain patch in the roles bar's
    /// background, with no color, number or outline, so it marks where to click without
    /// reading as a lane in use.
    fn faint_chip(&self, layer: &mut Layer<PartsHit>, chip: FRect, hit: PartsHit) {
        layer.push(
            chip,
            Kind::Fill {
                color: theme::RAISED,
                radius: self.scale.pt(6.0),
            },
            Some(hit),
        );
    }

    /// Lays out a lane chip in `chip`: the lane's number, from 1, on the lane's color, or
    /// a plain button where the lanes have no colors of their own. `off` strikes it with a
    /// cross and dims its color: what the chip stands for is not drawn on that lane, as a drum
    /// part played beside a melody falls in the drum strip and the lyrics on a lane a part
    /// played has go back to the row above the notes.
    fn lane_chip(
        &self,
        layer: &mut Layer<PartsHit>,
        chip: FRect,
        (lane, off): (u8, bool),
        hit: PartsHit,
    ) {
        let s = self.scale;
        let label = (u32::from(lane) + 1).to_string();
        let color = Screen::lane_color(lane, Screen::MAX_LANES);
        // Struck, the color is darkened well past the cross's red, so the number under it
        // still reads: the two never share an ink.
        let fill = if off {
            mix(color, theme::STAGE, 0.7)
        } else {
            color
        };
        layer.push(
            chip,
            Kind::Fill {
                color: fill,
                radius: s.pt(6.0),
            },
            Some(hit),
        );
        layer.label(chip, &label, Size::Small, text_on(fill), Align::Center);
        if off {
            layer.push(
                chip,
                Kind::Picture {
                    glyph: Glyph::Close,
                    color: theme::OFF,
                },
                None,
            );
        }
    }

    /// Lays out part `index`'s lane chip and, in the denser two layouts, its roles, leftward
    /// from `right`; returns where they end.
    fn controls(
        &self,
        layer: &mut Layer<PartsHit>,
        (mut right, control_y): (f32, f32),
        (index, part): (usize, &PartLine),
    ) -> f32 {
        let s = self.scale;
        let d = self.density;
        let ch = control_h(s, d);
        let role = Role::of(part.played, part.muted);
        // The lane chip's room is kept on every row, so the names line up. Square so two-digit
        // cell numbers (10–16) fit cleanly.
        let chip_w = ch;
        right -= chip_w + s.pt(4.0);
        self.part_chip(
            layer,
            FRect::new(right, control_y, chip_w, ch),
            (index, part),
        );
        if d == Density::Compact {
            let items: Vec<(&str, Option<Glyph>)> =
                Role::ALL.iter().map(|r| ("", Some(r.glyph()))).collect();
            let w = layer.segments_width(self.text, &items);
            right -= w + s.pt(6.0);
            Self::roles(
                layer,
                self.text,
                FRect::new(right, control_y, w, ch),
                &items,
                (role, index),
            );
        }
        right
    }

    /// Lays out part `index`'s row from the left of `line` up to `right`, its timeline under the
    /// name when shown, and in the full layout its roles on the line under.
    fn left_side(
        &self,
        layer: &mut Layer<PartsHit>,
        (kinds, notes): Marks<'_>,
        (rect, line, pad, right): (FRect, FRect, f32, f32),
        (index, part): (usize, &PartLine),
    ) {
        let s = self.scale;
        let d = self.density;
        let ch = control_h(s, d);
        let role = Role::of(part.played, part.muted);
        // From the left: the number on the part's color, the light, the kind, the name, and the
        // sung line's note.
        // The part's notes' own color, so the panel and the notes match.
        let color = part.color.map(falling_fill);
        let swatch = color.unwrap_or(theme::RAISED);
        let mut left = line.x;
        // The slim panel first has a chevron saying the row opens, as a lane's card does on the
        // Lanes panel: right while closed, down while its controls are open under the name. A
        // click on it opens or closes them as the role button does.
        if self.slim {
            let open = self.opened.contains(&index);
            let chev_side = s.pt(14.0).min(line.h);
            // The picture is drawn square in the middle of its rect, so the whole height is its.
            layer.push(
                FRect::new(left, line.y, chev_side, line.h),
                Kind::Picture {
                    glyph: if open {
                        Glyph::ChevronDown
                    } else {
                        Glyph::ChevronRight
                    },
                    color: if open { theme::INK } else { theme::DIM },
                },
                Some(PartsHit::Open(index)),
            );
            left += chev_side + s.pt(6.0);
        }
        let side = s.pt(if d == Density::Full { 28.0 } else { 22.0 });
        let square = FRect::new(left, line.y + (line.h - side) / 2.0, side, side);
        layer.push(
            square,
            Kind::Fill {
                color: swatch,
                radius: s.pt(6.0),
            },
            Some(PartsHit::Number(index)),
        );
        layer.label(
            square,
            &(index + 1).to_string(),
            Size::Small,
            text_on(swatch),
            Align::Center,
        );
        left += side + s.pt(8.0);
        let small_line = self.text.small().line_height();
        if let Some(sounding) = part.sounding {
            let side = s.pt(8.0);
            let dot = FRect::new(left, line.y + (line.h - side) / 2.0, side, side);
            let color = if sounding {
                theme::CONNECTED
            } else {
                theme::LINE
            };
            layer.push(dot, Kind::Dot { color }, None);
            left += side + s.pt(6.0);
        }
        // Solo has no button of its own in the slim panel: a small pair of headphones beside the
        // light says a part is soloed, and the line under its name is where it is turned off.
        if self.slim && part.solo {
            let side = s.pt(12.0).min(line.h);
            layer.push(
                FRect::new(left, line.y + (line.h - side) / 2.0, side, side),
                Kind::Picture {
                    glyph: Glyph::Solo,
                    color: theme::ACCENT,
                },
                None,
            );
            left += side + s.pt(4.0);
        }
        // On the whole panel's layouts under a mouse: the picture tells the parts apart at a
        // glance, so the name gives up its room. On a touch screen, where the panel is narrower
        // than the room its bigger buttons take, and in the slim panel, the name keeps it.
        if !self.slim && !s.is_touch() {
            let side = (small_line * 0.9).max(s.pt(12.0)).min(line.h);
            kinds.push((
                FRect::new(left, line.y + (line.h - side) / 2.0, side, side),
                part.kind,
            ));
            left += side + s.pt(6.0);
        }
        let note_side = (small_line * 0.8).max(s.pt(10.0));
        let marks = usize::from(part.sings) + usize::from(part.chords);
        let note_room = marks as f32 * (note_side + s.pt(4.0));
        let name_w = (right - s.pt(6.0) - left - note_room).max(0.0);
        let ink = if role == Role::Off {
            theme::DIM
        } else {
            theme::INK
        };
        // The timeline, in the color the part's notes fall in, the same as its number's square
        // (dimmer for a part off), under the name from where it starts to the buttons. Every row's starts and ends at the same place, so
        // the parts' timelines line up.
        if let Some((all, at)) = self.timelines {
            // Low in the line, the tallest bar under the top of the name's letters.
            let inset = s.pt(3.0);
            let h = (line.h - 2.0 * inset) * 0.7;
            let bins = all.get(index).copied().unwrap_or([0.0; TIMELINE_BINS]);
            // A part with no color of its own keeps a faint gray, out of the name's way.
            let color = match (color, role == Role::Off) {
                (Some(fill), false) => fill,
                (Some(fill), true) => mix(theme::STAGE, fill, 0.5),
                (None, false) => mix(theme::STAGE, theme::DIM, 0.28),
                (None, true) => mix(theme::STAGE, theme::DIM, 0.14),
            };
            // The name is drawn over the bars, so the color is dimmed toward the panel until the
            // name reads over it: a pale part color, mint or peach, would swallow the letters.
            let color = behind_text(color, theme::STAGE, ink);
            layer.push(
                FRect::new(
                    left,
                    line.y + line.h - inset - h,
                    (right - s.pt(6.0) - left).max(0.0),
                    h,
                ),
                Kind::Bars {
                    heights: bins.to_vec(),
                    color,
                    mark: Some((at, mix(theme::STAGE, theme::INK, 0.55))),
                },
                None,
            );
        }
        let name = ui::fit(self.text.small(), &part.name, name_w);
        layer.label(
            FRect::new(left, line.y, name_w, line.h),
            &name,
            Size::Small,
            ink,
            Align::Left,
        );
        let mut after = left + self.text.small().width(&name) + s.pt(4.0);
        for (on, chord) in [(part.sings, false), (part.chords, true)] {
            if on {
                notes.push((
                    FRect::new(
                        after,
                        line.y + (line.h - note_side) / 2.0,
                        note_side,
                        note_side,
                    ),
                    chord,
                ));
                after += note_side + s.pt(4.0);
            }
        }
        if self.slim {
            return;
        }
        if d == Density::Full {
            let roles_y = rect.y + rect.h - pad - ch;
            let names: Vec<String> = Role::ALL
                .iter()
                .map(|r| self.words.msg(r.key()).into_owned())
                .collect();
            let items: Vec<(&str, Option<Glyph>)> = Role::ALL
                .iter()
                .zip(&names)
                .map(|(r, name)| (name.as_str(), Some(r.glyph())))
                .collect();
            Self::roles(
                layer,
                self.text,
                FRect::new(line.x, roles_y, line.w, ch),
                &items,
                (role, index),
            );
        }
    }

    /// The four roles as a choice of `items` in `rect`, part `index`'s `role` chosen, each lit in
    /// its own color.
    fn roles(
        layer: &mut Layer<PartsHit>,
        text: &Text,
        rect: FRect,
        items: &[(&str, Option<Glyph>)],
        (role, index): (Role, usize),
    ) {
        let chosen = Role::ALL.iter().position(|&r| r == role);
        layer.segments(
            text,
            rect,
            (items, chosen),
            |i| Role::ALL[i].tint(),
            |i| PartsHit::Role(index, Role::ALL[i]),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(n: usize, played: bool, muted: bool) -> PartLine {
        PartLine {
            name: format!("Part {n}"),
            key: None,
            played,
            muted,
            solo: false,
            lane: 0,
            off_lane: false,
            color: Some((200, 100, 100)),
            icon_color: (200, 100, 100),
            sounding: Some(false),
            sings: n == 2,
            chords: false,
            kind: PartKind::Keys,
        }
    }

    fn parts(count: usize) -> Vec<PartLine> {
        (0..count).map(|n| part(n, n == 1, n == 1)).collect()
    }

    fn view(parts: &[PartLine]) -> PartsView<'_> {
        PartsView {
            parts,
            lyrics: None,
            chart: None,
            cursor: Some(0),
            reset_armed: false,
            by_channel: Some(false),
            occupied: 0b11,
            lane_open: None,
            color_open: None,
            timelines: None,
            slim: false,
            opened: &[],
        }
    }

    fn lay_out(parts: &[PartLine], touch: bool, height: f32, scroll: f32) -> PartsLayout {
        PartsLayout::new(
            &Text::debug(),
            (
                if touch {
                    Scale::touch(1.0)
                } else {
                    Scale::mouse(1.0)
                },
                Locale::English,
            ),
            FRect::new(0.0, 0.0, 1280.0, height),
            &view(parts),
            touch,
            scroll,
        )
    }

    /// The room the header leaves the panel's name: its label's width.
    fn title_room(layout: &PartsLayout) -> f32 {
        layout
            .chrome
            .widgets
            .iter()
            .find(|w| {
                matches!(
                    &w.kind,
                    Kind::Label {
                        size: Size::Large,
                        ..
                    }
                )
            })
            .map(|w| w.rect.w)
            .expect("the panel's name")
    }

    #[test]
    fn the_slim_panel_s_name_has_as_much_room_on_a_touch_screen_as_with_a_mouse() {
        // Five buttons a finger's size, with the usual gap between them, left "Partes" cut to
        // "Part…" on an iPad. The debug font is wider than any name, so the room is all it gets.
        let parts = parts(3);
        let room = |touch: bool, locale: Locale| {
            let view = PartsView {
                slim: true,
                ..view(&parts)
            };
            title_room(&PartsLayout::new(
                &Text::debug(),
                (
                    if touch {
                        Scale::touch(1.0)
                    } else {
                        Scale::mouse(1.0)
                    },
                    locale,
                ),
                FRect::new(0.0, 0.0, 1180.0, 700.0),
                &view,
                false,
                0.0,
            ))
        };
        for locale in Locale::ALL.iter().copied() {
            let (touch, mouse) = (room(true, locale), room(false, locale));
            assert!(touch >= mouse - 0.01, "{locale:?}: {touch} < {mouse}");
            assert!(touch >= 80.0, "{locale:?}: {touch}");
        }
    }

    /// Every widget of the panel and the picker open on it.
    fn widgets(layout: &PartsLayout) -> Vec<&ui::Widget<PartsHit>> {
        layout
            .rows
            .widgets
            .iter()
            .chain(&layout.chrome.widgets)
            .chain(layout.picker.iter().flat_map(|p| &p.layer.widgets))
            .collect()
    }

    fn rect_of(layout: &PartsLayout, hit: PartsHit) -> FRect {
        widgets(layout)
            .into_iter()
            .rev()
            .find(|w| w.hit == Some(hit))
            .map(|w| w.rect)
            .unwrap_or_else(|| panic!("no {hit:?}"))
    }

    fn click(layout: &PartsLayout, hit: PartsHit) -> Option<PartsHit> {
        let r = rect_of(layout, hit);
        layout.hit(r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    #[test]
    fn on_a_touch_screen_the_whole_panel_leaves_the_kind_pictures_out() {
        let list = parts(6);
        assert!(
            !lay_out(&list, false, 1180.0, 0.0).kinds.is_empty(),
            "under a mouse the picture tells the parts apart"
        );
        assert!(
            lay_out(&list, true, 1180.0, 0.0).kinds.is_empty(),
            "on a touch screen the room goes to the name"
        );
    }

    #[test]
    fn the_slim_row_opens_a_part_from_a_button_drawn_as_its_role() {
        let mut list = parts(4);
        list[1].solo = true;
        let slim = PartsView {
            slim: true,
            opened: &[],
            ..view(&list)
        };
        let shut = PartsLayout::new(
            &Text::debug(),
            (Scale::touch(1.0), Locale::English),
            FRect::new(0.0, 0.0, 820.0, 1180.0),
            &slim,
            true,
            0.0,
        );
        let open = PartsHit::Open(1);
        assert_eq!(click(&shut, open), Some(open), "the button opens the part");
        let chip = rect_of(&shut, PartsHit::Lane(1));
        let of_open = |kind: fn(&Kind) -> bool| {
            shut.rows
                .widgets
                .iter()
                .find(|w| w.hit == Some(open) && kind(&w.kind))
                .map(|w| (w.rect, w.kind.clone()))
        };
        let (button, _) = of_open(|k| matches!(k, Kind::Button { .. })).expect("the button");
        assert!(chip.x + chip.w <= button.x, "the chip is left of it");
        // At the front, a chevron says the row opens, as a lane's card does; it opens it too.
        let (chevron, pointing) =
            of_open(|k| matches!(k, Kind::Picture { .. })).expect("the chevron");
        let number = rect_of(&shut, PartsHit::Number(1));
        assert!(chevron.x + chevron.w <= number.x, "before the number");
        assert!(
            matches!(
                pointing,
                Kind::Picture {
                    glyph: Glyph::ChevronRight,
                    ..
                }
            ),
            "pointing right while shut"
        );
        // Part 1 is the one played and muted: I play, so the button wears its picture.
        let worn = of_open(|k| matches!(k, Kind::Button { .. })).map(|(_, kind)| kind);
        assert!(
            matches!(
                worn,
                Some(Kind::Button {
                    glyph: Some(glyph),
                    ..
                }) if glyph == Role::Play.glyph()
            ),
            "and is drawn as the part's role"
        );
        // A click on the name, left of the controls, puts the cursor on the part.
        let row = rect_of(&shut, PartsHit::Select(1));
        assert_eq!(
            shut.hit(chip.x - 20.0, row.y + row.h / 2.0),
            Some(PartsHit::Select(1)),
            "a click on the name selects the part"
        );
        let solos = shut
            .rows
            .widgets
            .iter()
            .filter(|w| {
                matches!(
                    w.kind,
                    Kind::Picture {
                        glyph: Glyph::Solo,
                        ..
                    }
                )
            })
            .count();
        assert_eq!(solos, 1, "the part soloed is marked, and only it");
        assert!(
            shut.panel.rect.w <= lay_out(&list, true, 1180.0, 0.0).panel.rect.w,
            "and the panel is no wider for them"
        );
    }

    #[test]
    fn a_part_opened_in_the_slim_panel_shows_its_roles_and_solo() {
        let list = parts(4);
        let layout = PartsLayout::new(
            &Text::debug(),
            (Scale::touch(1.0), Locale::English),
            FRect::new(0.0, 0.0, 820.0, 1180.0),
            &PartsView {
                slim: true,
                opened: &[1],
                ..view(&list)
            },
            true,
            0.0,
        );
        let row = rect_of(&layout, PartsHit::Open(1));
        for role in Role::ALL {
            let hit = PartsHit::Role(1, role);
            assert_eq!(click(&layout, hit), Some(hit), "{role:?} is on the line");
            assert!(
                rect_of(&layout, hit).y >= row.y + row.h,
                "{role:?} is under the row"
            );
        }
        let solo = PartsHit::Solo(1);
        assert_eq!(click(&layout, solo), Some(solo), "and Solo with them");
        let roles = rect_of(&layout, PartsHit::Role(1, Role::Off));
        let solo = rect_of(&layout, solo);
        assert!(roles.x + roles.w <= solo.x, "Solo ends the line");
    }

    /// The lane picker's cells, as (what they move, the lane they stand for, where they lie,
    /// how they are drawn), in the order they are laid out.
    fn lane_cells(layout: &PartsLayout) -> Vec<(LaneOf, u8, FRect, Kind)> {
        layout
            .picker
            .iter()
            .flat_map(|p| &p.layer.widgets)
            .filter_map(|w| match w.hit {
                Some(PartsHit::LanePick { of, lane }) => Some((of, lane, w.rect, w.kind.clone())),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_lane_picker_always_shows_the_full_4x4_grid_with_occupied_cells_bright() {
        let lines = parts(4);
        let occupied = (1u16 << 0) | (1u16 << 5);
        let layout = PartsLayout::new(
            &Text::debug(),
            (Scale::mouse(1.0), Locale::English),
            FRect::new(0.0, 0.0, 1280.0, 720.0),
            &PartsView {
                occupied,
                lane_open: Some(LaneOf::Part(1)),
                ..view(&lines)
            },
            false,
            0.0,
        );
        let cells = lane_cells(&layout);
        assert_eq!(
            cells.len(),
            usize::from(GRID_SIDE * GRID_SIDE),
            "all 16 cells of the 4 × 4 reference grid"
        );
        for (of, lane, _, kind) in &cells {
            assert_eq!(
                *of,
                LaneOf::Part(1),
                "every cell moves what the open chip stands for"
            );
            let base = Screen::lane_color(*lane, Screen::MAX_LANES);
            let expected = if (occupied & (1u16 << *lane)) != 0 {
                base
            } else {
                mix(base, theme::STAGE, 0.72)
            };
            assert!(
                matches!(kind, Kind::Fill { color, .. } if *color == expected),
                "cell {} color mismatch",
                lane + 1
            );
        }
        // Four to a row: the fifth cell begins the second row under the first.
        assert!(
            cells[4].2.y > cells[0].2.y,
            "cell 5 wraps onto the second row"
        );
        assert!(
            (cells[4].2.x - cells[0].2.x).abs() < 0.5,
            "and stands under cell 1"
        );
        // The part is played on cell 1, which is ringed.
        let ringed = layout
            .picker
            .iter()
            .flat_map(|p| &p.layer.widgets)
            .any(|w| {
                matches!(w.kind, Kind::Outline { .. })
                    && (w.rect.x - cells[0].2.x).abs() < 0.5
                    && (w.rect.y - cells[0].2.y).abs() < 0.5
            });
        assert!(ringed, "the cell it stands on now is ringed");
    }

    #[test]
    fn the_lane_picker_answers_a_cell_and_closes_on_a_click_off_it() {
        let lines = parts(4);
        let layout = PartsLayout::new(
            &Text::debug(),
            (Scale::mouse(1.0), Locale::English),
            FRect::new(0.0, 0.0, 1280.0, 720.0),
            &PartsView {
                lane_open: Some(LaneOf::Part(1)),
                ..view(&lines)
            },
            false,
            0.0,
        );
        let cell = PartsHit::LanePick {
            of: LaneOf::Part(1),
            lane: 15,
        };
        assert_eq!(
            click(&layout, cell),
            Some(cell),
            "cell 16 answers where it lies"
        );
        let chip = rect_of(&layout, PartsHit::Lane(1));
        assert_eq!(
            layout.hit(chip.x + chip.w / 2.0, chip.y + chip.h / 2.0),
            Some(PartsHit::LaneClose),
            "the chip under it is covered by the picker, which the click closes"
        );
        let shut = PartsLayout::new(
            &Text::debug(),
            (Scale::mouse(1.0), Locale::English),
            FRect::new(0.0, 0.0, 1280.0, 720.0),
            &view(&lines),
            false,
            0.0,
        );
        assert!(
            lane_cells(&shut).is_empty(),
            "closed, the picker takes no room"
        );
        assert_eq!(
            click(&shut, PartsHit::Lane(1)),
            Some(PartsHit::Lane(1)),
            "and the chip is there to open it"
        );
    }

    #[test]
    fn every_layout_opens_the_lane_picker_from_its_chip() {
        for (lines, slim, touch) in [
            (parts(4), false, false),
            (parts(30), false, false),
            (parts(4), true, false),
            (parts(30), true, true),
        ] {
            let lay_out = |open: Option<LaneOf>| {
                PartsLayout::new(
                    &Text::debug(),
                    (
                        if touch {
                            Scale::touch(1.0)
                        } else {
                            Scale::mouse(1.0)
                        },
                        Locale::English,
                    ),
                    FRect::new(0.0, 0.0, 1280.0, 900.0),
                    &PartsView {
                        slim,
                        lane_open: open,
                        ..view(&lines)
                    },
                    false,
                    0.0,
                )
            };
            let shut = lay_out(None);
            let density = shut.density;
            let chip = rect_of(&shut, PartsHit::Lane(1));
            assert_eq!(
                shut.hit(chip.x + chip.w / 2.0, chip.y + chip.h / 2.0),
                Some(PartsHit::Lane(1)),
                "{density:?}, slim {slim}: the chip opens the picker"
            );
            // Part 0 is neither played nor shown: its chip is there all the same, faint.
            let faint = rect_of(&shut, PartsHit::Lane(0));
            assert_eq!(
                shut.hit(faint.x + faint.w / 2.0, faint.y + faint.h / 2.0),
                Some(PartsHit::Lane(0)),
                "{density:?}, slim {slim}: a part not played has a chip too"
            );
            let open = lay_out(Some(LaneOf::Part(1)));
            let cells = lane_cells(&open);
            assert_eq!(
                cells.len(),
                16,
                "{density:?}, slim {slim}: all 16 cells are there to pick"
            );
            let rect = open.picker.as_ref().expect("open").rect;
            let panel = open.panel.rect;
            assert!(
                rect.x + rect.w <= panel.x + panel.w && rect.y >= panel.y,
                "{density:?}, slim {slim}: the picker stands on the panel, not past its edge"
            );
            assert_eq!(
                open.hit(
                    cells[15].2.x + cells[15].2.w / 2.0,
                    cells[15].2.y + cells[15].2.h / 2.0
                ),
                Some(PartsHit::LanePick {
                    of: LaneOf::Part(1),
                    lane: 15,
                }),
                "{density:?}, slim {slim}: and cell 16 answers"
            );
        }
    }

    #[test]
    fn the_lane_picker_hangs_from_its_chip_and_stays_on_the_panel() {
        let lines: Vec<PartLine> = (0..10).map(|n| part(n, true, false)).collect();
        let lay_out = |part: usize, scroll: f32, height: f32, touch: bool| {
            PartsLayout::new(
                &Text::debug(),
                (
                    if touch {
                        Scale::touch(1.0)
                    } else {
                        Scale::mouse(1.0)
                    },
                    Locale::English,
                ),
                FRect::new(0.0, 0.0, 1280.0, height),
                &PartsView {
                    lane_open: Some(LaneOf::Part(part)),
                    ..view(&lines)
                },
                false,
                scroll,
            )
        };
        let head = lay_out(0, 0.0, 520.0, false);
        let chip = rect_of(&head, PartsHit::Lane(0));
        let rect = head.picker.as_ref().expect("open").rect;
        assert!(
            rect.y >= chip.y + chip.h,
            "a chip near the head opens the picker under it"
        );
        let foot = lay_out(9, 10_000.0, 440.0, true);
        let chip = rect_of(&foot, PartsHit::Lane(9));
        let rect = foot.picker.as_ref().expect("open").rect;
        assert!(
            rect.y + rect.h <= chip.y,
            "and a chip near the foot opens it above, where the room is"
        );
        let panel = foot.panel.rect;
        assert!(
            rect.y >= panel.y && rect.y + rect.h <= panel.y + panel.h,
            "either way it stays on the panel"
        );
    }

    #[test]
    fn the_roles_are_the_four_switch_combinations() {
        for role in Role::ALL {
            let (played, muted) = role.switches();
            assert_eq!(Role::of(played, muted), role);
        }
    }

    #[test]
    fn the_panel_takes_the_roomiest_layout_that_fits() {
        let few = parts(4);
        let many = parts(12);
        let crowd = parts(40);
        assert_eq!(lay_out(&few, false, 720.0, 0.0).density, Density::Full);
        assert_eq!(lay_out(&many, false, 720.0, 0.0).density, Density::Compact);
        let compact = lay_out(&crowd, false, 720.0, 0.0);
        assert_eq!(compact.density, Density::Compact, "compact is the last");
        assert!(compact.max_scroll() > 0.0, "past compact it scrolls");
        assert_eq!(
            click(&compact, PartsHit::Role(0, Role::Play)),
            Some(PartsHit::Role(0, Role::Play)),
            "with any number of parts the four roles stay"
        );
        let full = lay_out(&few, false, 720.0, 0.0);
        assert!(
            compact.panel.rect.w > full.panel.rect.w,
            "the compact layout is wider"
        );
    }

    #[test]
    fn on_a_touch_screen_a_row_is_never_below_the_touch_target() {
        let crowd = parts(24);
        let layout = lay_out(&crowd, true, 760.0, 0.0);
        let row = rect_of(&layout, PartsHit::Select(3));
        assert!(row.h >= Scale::touch(1.0).target());
    }

    #[test]
    fn on_a_touch_screen_many_parts_keep_their_roles_and_scroll() {
        let crowd = parts(24);
        let layout = lay_out(&crowd, true, 760.0, 0.0);
        assert_eq!(layout.density, Density::Compact, "compact is the last");
        assert!(layout.max_scroll() > 0.0, "it scrolls");
        assert_eq!(
            click(&layout, PartsHit::Role(0, Role::Play)),
            Some(PartsHit::Role(0, Role::Play))
        );
    }

    #[test]
    fn the_slim_panel_opens_parts_controls_on_a_line_under_them() {
        let list = parts(6);
        let slim = PartsView {
            slim: true,
            opened: &[2, 4],
            ..view(&list)
        };
        let layout = PartsLayout::new(
            &Text::debug(),
            (Scale::mouse(1.0), Locale::English),
            FRect::new(0.0, 0.0, 1280.0, 720.0),
            &slim,
            true,
            0.0,
        );
        let has = |hit| widgets(&layout).into_iter().any(|w| w.hit == Some(hit));
        for hit in [
            PartsHit::Open(1),
            PartsHit::OpenEvery,
            PartsHit::Solo(2),
            PartsHit::Role(2, Role::Off),
            PartsHit::Solo(4),
            PartsHit::Select(0),
            PartsHit::Reset,
            PartsHit::Rotate,
            PartsHit::Pin,
            PartsHit::Timelines,
            PartsHit::Slim,
            PartsHit::Close,
        ] {
            assert!(has(hit), "{hit:?} kept");
        }
        assert!(has(PartsHit::Lane(1)), "a played part's chip is on its row");
        assert!(
            has(PartsHit::Lane(0)),
            "and a faint one on a part not played"
        );
        for hit in [
            PartsHit::Solo(1),
            PartsHit::Role(0, Role::Play),
            PartsHit::ByChannel,
        ] {
            assert!(!has(hit), "{hit:?} gone");
        }
        assert!(layout.kinds.is_empty(), "no kind pictures");
        let reset = rect_of(&layout, PartsHit::Reset);
        assert!(
            reset.h < Scale::mouse(1.0).target(),
            "the buttons under the rows are low"
        );
        let lights = layout
            .rows
            .widgets
            .iter()
            .filter(|w| matches!(w.kind, Kind::Dot { .. }))
            .count();
        assert_eq!(lights, list.len(), "every part keeps its light");
        let whole = lay_out(&list, false, 720.0, 0.0);
        assert!(layout.panel.rect.w < whole.panel.rect.w, "narrower");
        // An opened part's controls fit on the line under its name, with a mouse and on a touch
        // screen, and its row is taller.
        for touch in [false, true] {
            let layout = PartsLayout::new(
                &Text::debug(),
                (
                    if touch {
                        Scale::touch(1.0)
                    } else {
                        Scale::mouse(1.0)
                    },
                    Locale::English,
                ),
                FRect::new(0.0, 0.0, 1280.0, 720.0),
                &slim,
                true,
                0.0,
            );
            let row = rect_of(&layout, PartsHit::Select(2));
            // The button that opens the part ends its row, the lane chip at its left.
            let open = rect_of(&layout, PartsHit::Open(2));
            assert!(
                open.x >= row.x && open.x + open.w <= row.x + row.w,
                "touch {touch}: {open:?} is inside {row:?}"
            );
            // The roles and Solo are what the line under the name holds.
            let role = rect_of(&layout, PartsHit::Role(2, Role::Off));
            let solo = rect_of(&layout, PartsHit::Solo(2));
            assert!(role.y >= open.y + open.h, "the roles are under the row");
            assert!(solo.y >= open.y + open.h, "and Solo with them");
            assert!(
                role.x >= row.x && solo.x + solo.w <= row.x + row.w,
                "touch {touch}: the line fits the panel"
            );
            assert!(row.h > rect_of(&layout, PartsHit::Select(1)).h, "taller");
        }
    }

    #[test]
    fn the_lyrics_line_comes_first_with_its_switch_and_lane() {
        let hits = |lyrics: LyricsLine, slim: bool, count: usize| {
            let list = parts(count);
            let shown = PartsView {
                lyrics: Some(lyrics),
                slim,
                ..view(&list)
            };
            let layout = PartsLayout::new(
                &Text::debug(),
                (Scale::mouse(1.0), Locale::English),
                FRect::new(0.0, 0.0, 1280.0, 720.0),
                &shown,
                true,
                0.0,
            );
            let at = |hit: PartsHit| {
                layout
                    .rows
                    .widgets
                    .iter()
                    .find(|w| w.hit == Some(hit))
                    .map(|w| w.rect)
            };
            let first_part = at(PartsHit::Select(0)).expect("a part's row");
            [
                PartsHit::Lyrics(LyricsPlace::Lane),
                PartsHit::Lyrics(LyricsPlace::Default),
                PartsHit::Lyrics(LyricsPlace::Off),
                PartsHit::LyricsLane,
                PartsHit::SelectLyrics,
            ]
            .map(|hit| {
                at(hit).map(|rect| {
                    assert!(rect.y < first_part.y, "{hit:?} before the parts");
                    layout.hit(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0) == Some(hit)
                })
            })
        };
        let on = LyricsLine {
            place: LyricsPlace::Lane,
            shown: true,
            off_lane: false,
            cursor: false,
            lane: 1,
            sounding: Some(true),
        };
        let by_default = LyricsLine {
            place: LyricsPlace::Default,
            ..on
        };
        let off = LyricsLine {
            place: LyricsPlace::Off,
            shown: false,
            off_lane: false,
            cursor: false,
            lane: 1,
            sounding: None,
        };
        // Full and compact: the three places and the lane chip (colored when View, faint otherwise).
        for count in [3, 16] {
            for line in [on, by_default, off] {
                assert_eq!(hits(line, false, count), [Some(true); 5], "{count} parts");
            }
        }
        // Slim: one button stepping to the next place, and the lane chip always present.
        assert_eq!(
            hits(on, true, 3),
            [None, Some(true), None, Some(true), Some(true)]
        );
        assert_eq!(
            hits(by_default, true, 3),
            [None, None, Some(true), Some(true), Some(true)]
        );
        assert_eq!(
            hits(off, true, 3),
            [Some(true), None, None, Some(true), Some(true)]
        );
    }

    #[test]
    fn the_chords_line_sits_before_the_parts_with_view_off_and_lane_chip() {
        let list = parts(4);
        for (shown, slim) in [(true, false), (false, false), (true, true), (false, true)] {
            let layout = PartsLayout::new(
                &Text::debug(),
                (Scale::mouse(1.0), Locale::English),
                FRect::new(0.0, 0.0, 1280.0, 720.0),
                &PartsView {
                    chart: Some(ChartLine {
                        shown,
                        cursor: false,
                        lane: 5,
                    }),
                    slim,
                    ..view(&list)
                },
                false,
                0.0,
            );
            let first_part = rect_of(&layout, PartsHit::Select(0));
            let row = rect_of(&layout, PartsHit::SelectChart);
            assert!(row.y < first_part.y, "Chords row sits before parts");
            assert_eq!(
                click(&layout, PartsHit::ChartLane),
                Some(PartsHit::ChartLane)
            );
            if slim {
                assert_eq!(
                    click(&layout, PartsHit::Chart(!shown)),
                    Some(PartsHit::Chart(!shown))
                );
            } else {
                assert_eq!(
                    click(&layout, PartsHit::Chart(true)),
                    Some(PartsHit::Chart(true))
                );
                assert_eq!(
                    click(&layout, PartsHit::Chart(false)),
                    Some(PartsHit::Chart(false))
                );
            }
        }
    }

    #[test]
    fn the_slim_panel_opens_every_part_at_once_from_the_header() {
        let list = parts(3);
        let glyph_of = |opened: &[usize], slim: bool| {
            let shown = PartsView {
                slim,
                opened,
                ..view(&list)
            };
            let layout = PartsLayout::new(
                &Text::debug(),
                (Scale::mouse(1.0), Locale::English),
                FRect::new(0.0, 0.0, 1280.0, 720.0),
                &shown,
                true,
                0.0,
            );
            let in_chrome = |hit| {
                layout
                    .chrome
                    .widgets
                    .iter()
                    .find(|w| w.hit == Some(hit))
                    .map(|w| (w.rect, w.kind.clone()))
            };
            let every = in_chrome(PartsHit::OpenEvery);
            let pin = in_chrome(PartsHit::Pin).map(|(rect, _)| rect);
            let in_rows = layout
                .rows
                .widgets
                .iter()
                .any(|w| w.hit == Some(PartsHit::OpenEvery));
            (every, pin, in_rows)
        };
        let (every, pin, in_rows) = glyph_of(&[0, 2], true);
        let (rect, kind) = every.expect("the slim panel has the button");
        assert!(!in_rows, "not under the rows");
        let pin = pin.expect("pin");
        assert_eq!(rect.y, pin.y, "in the header, as on the Lanes panel");
        assert!(rect.x < pin.x, "before the pin");
        assert!(
            format!("{kind:?}").contains("Expand"),
            "opens while one is closed"
        );
        let (every, _, _) = glyph_of(&[2, 0, 1], true);
        let (_, kind) = every.expect("still there");
        assert!(
            format!("{kind:?}").contains("Collapse"),
            "closes once all are open"
        );
        assert!(glyph_of(&[], false).0.is_none(), "the whole panel has none");
    }

    #[test]
    fn every_control_of_every_layout_finds_its_click() {
        for count in [6, 16, 40] {
            let list = parts(count);
            let layout = lay_out(&list, false, 720.0, 0.0);
            let mut hits = vec![
                PartsHit::Close,
                PartsHit::Solo(1),
                PartsHit::Lane(1),
                PartsHit::Select(0),
                PartsHit::Pin,
                PartsHit::Slim,
                PartsHit::Timelines,
            ];
            hits.extend([PartsHit::Role(0, Role::Play), PartsHit::Role(1, Role::Off)]);
            for hit in hits {
                assert_eq!(click(&layout, hit), Some(hit), "{count} parts: {hit:?}");
            }
            let pin = widgets(&layout)
                .into_iter()
                .find(|w| w.hit == Some(PartsHit::Pin))
                .expect("pin button");
            assert!(
                matches!(
                    &pin.kind,
                    ui::Kind::Button {
                        label,
                        glyph: Some(Glyph::Pin),
                        ..
                    } if label.is_empty()
                ),
                "pin button is icon-only"
            );
            assert!(
                (pin.rect.w - pin.rect.h).abs() < 0.01,
                "pin button is square"
            );
            assert!(
                layout
                    .rows
                    .widgets
                    .iter()
                    .any(|w| w.hit == Some(PartsHit::Lane(0))),
                "a part not played has a lane chip too, a faint one"
            );
        }
    }

    #[test]
    fn rotate_sits_beside_reset_and_does_nothing_with_one_lane() {
        let list = parts(6);
        let lay = |occupied| {
            PartsLayout::new(
                &Text::debug(),
                (Scale::mouse(1.0), Locale::English),
                FRect::new(0.0, 0.0, 1280.0, 720.0),
                &PartsView {
                    occupied,
                    ..view(&list)
                },
                false,
                0.0,
            )
        };
        let two = lay(0b11);
        let (reset, rotate) = (
            rect_of(&two, PartsHit::Reset),
            rect_of(&two, PartsHit::Rotate),
        );
        assert!(reset.y == rotate.y, "on one line");
        assert!(reset.x < rotate.x);
        let one = lay(0b01);
        assert!(
            !one.rows
                .widgets
                .iter()
                .any(|w| w.hit == Some(PartsHit::Rotate)),
            "nothing to rotate with one lane"
        );
        assert_eq!(
            rect_of(&one, PartsHit::Reset).w,
            reset.w,
            "Reset keeps its width, Rotate kept disabled"
        );
    }

    #[test]
    fn with_one_lane_every_part_still_has_its_lane_chip() {
        let list = parts(6);
        let layout = PartsLayout::new(
            &Text::debug(),
            (Scale::mouse(1.0), Locale::English),
            FRect::new(0.0, 0.0, 1280.0, 720.0),
            &PartsView {
                occupied: 0b01,
                ..view(&list)
            },
            false,
            0.0,
        );
        let chips: Vec<_> = layout
            .rows
            .widgets
            .iter()
            .filter_map(|w| match w.hit {
                Some(PartsHit::Lane(part)) => Some(part),
                _ => None,
            })
            .collect();
        let every: Vec<usize> = (0..list.len()).collect();
        assert_eq!(
            chips, every,
            "a chip on every part, played or not, alone or not"
        );
    }

    #[test]
    fn the_parts_lead_the_panel_and_by_channel_ends_it() {
        let list = parts(6);
        let layout = lay_out(&list, false, 720.0, 0.0);
        let first = rect_of(&layout, PartsHit::Select(0));
        let reset = rect_of(&layout, PartsHit::Reset);
        let by_channel = rect_of(&layout, PartsHit::ByChannel);
        assert!(first.y < reset.y, "the parts sit above the buttons");
        assert!(by_channel.y > reset.y, "by channel is under the buttons");
        assert_eq!(
            click(&layout, PartsHit::ByChannel),
            Some(PartsHit::ByChannel)
        );
        let end = layout.body.y + layout.content_h;
        let bottom = by_channel.y + by_channel.h;
        assert!(
            bottom <= end + 0.01 && end - bottom < 20.0,
            "the content ends with it"
        );
    }

    #[test]
    fn with_timelines_a_row_has_its_timeline_under_its_name_and_keeps_its_buttons() {
        let busy = [[0.5; TIMELINE_BINS]; 40];
        for (count, slim) in [(4, false), (16, false), (40, false), (8, true)] {
            let list = parts(count);
            let layout = PartsLayout::new(
                &Text::debug(),
                (Scale::mouse(1.0), Locale::English),
                FRect::new(0.0, 0.0, 1280.0, 720.0),
                &PartsView {
                    timelines: Some((&busy, 0.25)),
                    slim,
                    ..view(&list)
                },
                false,
                0.0,
            );
            let widgets = &layout.rows.widgets;
            let bars: Vec<usize> = (0..widgets.len())
                .filter(|&i| matches!(widgets[i].kind, Kind::Bars { .. }))
                .collect();
            assert_eq!(bars.len(), count, "{count} parts, slim {slim}");
            if !slim {
                assert!(
                    widgets
                        .iter()
                        .any(|w| matches!(w.hit, Some(PartsHit::Role(..)))),
                    "{count} parts: the roles stay"
                );
                assert_eq!(click(&layout, PartsHit::Solo(0)), Some(PartsHit::Solo(0)));
            }
            // The number picks the part out on the screen rather than only picking its row.
            assert_eq!(
                click(&layout, PartsHit::Number(0)),
                Some(PartsHit::Number(0))
            );
            // Clear of every button, and drawn before the name over it.
            for &i in &bars {
                let r = widgets[i].rect;
                for w in widgets.iter().filter(|w| {
                    // The row itself, and in the slim panel the name that opens the part, lie
                    // under the timeline rather than beside it.
                    !matches!(w.hit, Some(PartsHit::Select(_) | PartsHit::Open(_)))
                        && (matches!(w.kind, Kind::Button { .. }) || w.hit.is_some())
                }) {
                    let apart = r.x + r.w <= w.rect.x
                        || w.rect.x + w.rect.w <= r.x
                        || r.y + r.h <= w.rect.y
                        || w.rect.y + w.rect.h <= r.y;
                    assert!(apart, "{count} parts: a timeline under {:?}", w.hit);
                }
                let name = widgets[i..]
                    .iter()
                    .position(|w| matches!(w.kind, Kind::Label { .. }));
                assert!(name.is_some(), "the name comes after its timeline");
            }
            // Every row's timeline spans the same width, so they line up.
            let first = widgets[bars[0]].rect;
            assert!(bars.iter().all(|&i| {
                let r = widgets[i].rect;
                (r.x - first.x).abs() < 0.5 && (r.w - first.w).abs() < 0.5
            }));
        }
    }

    #[test]
    fn the_buttons_under_the_rows_scroll_into_reach() {
        let crowd = parts(40);
        let top = lay_out(&crowd, false, 720.0, 0.0);
        let r = rect_of(&top, PartsHit::Reset);
        assert_ne!(
            top.hit(r.x + 1.0, r.y + 1.0),
            Some(PartsHit::Reset),
            "below the panel"
        );
        let bottom = lay_out(&crowd, false, 720.0, top.max_scroll());
        assert_eq!(click(&bottom, PartsHit::Reset), Some(PartsHit::Reset));
        let to_last = top.scroll_to(39, 0.0);
        assert!((to_last - top.max_scroll()).abs() < top.body.h);
        assert!(to_last > 0.0);
    }

    #[test]
    fn over_the_notes_a_short_panel_ends_under_its_rows() {
        let few = parts(3);
        let at = |over: bool, scroll: f32| {
            PartsLayout::new(
                &Text::debug(),
                (Scale::mouse(1.0), Locale::English),
                FRect::new(0.0, 0.0, 1280.0, 2000.0),
                &view(&few),
                over,
                scroll,
            )
        };
        let over = at(true, 0.0);
        assert!(over.panel.card);
        assert!(over.panel.rect.h < 2000.0);
        assert!((over.body.h - over.content_h).abs() < 0.01);
        // Under the card, a click is the notes'.
        let r = over.panel.rect;
        assert!(over.covers(r.x + 10.0, r.y + r.h - 1.0));
        assert!(!over.covers(r.x + 10.0, r.y + r.h + 10.0));
        let pinned = at(false, 0.0);
        assert!(!pinned.panel.card);
        assert!((pinned.panel.rect.h - 2000.0).abs() < 0.01);
        // A scroll kept from when the rows were longer is let go.
        let scrolled = at(true, 300.0);
        assert_eq!(click(&scrolled, PartsHit::Reset), Some(PartsHit::Reset));
        assert_eq!(
            rect_of(&scrolled, PartsHit::Reset),
            rect_of(&over, PartsHit::Reset)
        );
    }

    #[test]
    fn color_picker_offers_hsv_field_hue_bar_presets_and_default() {
        let list = parts(3);
        let picked_color = crate::color::PART_PALETTE[0];
        let (hue, sat, val) = crate::color::rgb_to_hsv(picked_color);
        let default_layout = PartsLayout::new(
            &Text::debug(),
            (Scale::mouse(1.0), Locale::English),
            FRect::new(0.0, 0.0, 1280.0, 720.0),
            &PartsView {
                color_open: Some(ColorOpen {
                    part: 1,
                    hue,
                    sat,
                    val,
                    color: picked_color,
                    custom: false,
                }),
                ..view(&list)
            },
            false,
            0.0,
        );
        let picker = default_layout.picker.as_ref().expect("color picker opened");
        assert_eq!(picker.close, PartsHit::ColorClose);
        // SV field and hue bar are present and map coordinates accurately.
        let field = picker
            .layer
            .widgets
            .iter()
            .find(|w| w.hit == Some(PartsHit::ColorField(1)))
            .expect("SV field present")
            .rect;
        assert_eq!(
            default_layout.hit(field.x + field.w / 2.0, field.y + field.h / 2.0),
            Some(PartsHit::ColorField(1))
        );
        let (s_mid, v_mid) = default_layout
            .color_field_at(field.x + field.w / 2.0, field.y + field.h / 2.0)
            .expect("SV coords");
        assert!((s_mid - 0.5).abs() < 0.01 && (v_mid - 0.5).abs() < 0.01);

        let hue_bar = picker
            .layer
            .widgets
            .iter()
            .find(|w| w.hit == Some(PartsHit::ColorHue(1)))
            .expect("hue bar present")
            .rect;
        assert_eq!(
            default_layout.hit(hue_bar.x + hue_bar.w / 2.0, hue_bar.y + hue_bar.h / 2.0),
            Some(PartsHit::ColorHue(1))
        );
        let h_mid = default_layout
            .color_hue_at(hue_bar.x + hue_bar.w / 2.0)
            .expect("hue value");
        assert!((h_mid - 180.0).abs() < 1.0);

        // Every quick-pick preset color is offered as a swatch.
        for &rgb in &crate::color::PART_PALETTE {
            let hit = PartsHit::ColorPick {
                part: 1,
                color: Some(rgb),
            };
            let swatch = picker
                .layer
                .widgets
                .iter()
                .find(|w| w.hit == Some(hit))
                .expect("swatch present")
                .rect;
            assert_eq!(
                default_layout.hit(swatch.x + swatch.w / 2.0, swatch.y + swatch.h / 2.0),
                Some(hit)
            );
        }
        // Default button is disabled while the part already uses its automatic color.
        assert!(
            !picker.layer.widgets.iter().any(|w| w.hit
                == Some(PartsHit::ColorPick {
                    part: 1,
                    color: None
                })),
            "Default disabled when not custom"
        );
        // Clicking outside the picker returns ColorClose.
        assert_eq!(
            default_layout.hit(picker.rect.x - 10.0, picker.rect.y),
            Some(PartsHit::ColorClose)
        );

        // With a custom color, the Default button is clickable.
        let custom_layout = PartsLayout::new(
            &Text::debug(),
            (Scale::mouse(1.0), Locale::English),
            FRect::new(0.0, 0.0, 1280.0, 720.0),
            &PartsView {
                color_open: Some(ColorOpen {
                    part: 1,
                    hue,
                    sat,
                    val,
                    color: picked_color,
                    custom: true,
                }),
                ..view(&list)
            },
            false,
            0.0,
        );
        let picker = custom_layout.picker.as_ref().expect("color picker opened");
        let reset = picker
            .layer
            .widgets
            .iter()
            .find(|w| {
                w.hit
                    == Some(PartsHit::ColorPick {
                        part: 1,
                        color: None,
                    })
            })
            .expect("Default button enabled when custom")
            .rect;
        assert_eq!(
            custom_layout.hit(reset.x + reset.w / 2.0, reset.y + reset.h / 2.0),
            Some(PartsHit::ColorPick {
                part: 1,
                color: None,
            })
        );
    }
}
