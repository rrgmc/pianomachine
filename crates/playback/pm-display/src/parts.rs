//! The Parts panel: a row per part, with its role, Solo and the lane it falls on.
//!
//! **Each part has one of four roles** ([`Role`]), the four combinations of the play and mute
//! switches named for what the person wants: *I play* (played and muted: the notes fall and the
//! person plays them), *Shown* (played and heard: the notes fall as a guide), *Heard* (not
//! played, heard: accompaniment) and *Off* (neither), each with a picture ([`Role::glyph`]). Solo
//! is a button of its own, headphones, as it changes only what sounds. Every part has a lane
//! chip, the lane's number in its color, which a click opens the lane picker on; it shows even
//! where the song has a single lane. The chip of a part not played (Heard or Off) is faint, the
//! lane View would put it on, and a cell picked from it also turns the part's View on. A chip is struck with a cross, and its color dimmed, while what it
//! stands for is not drawn on that lane: a drum part played beside a melody falls in the drum
//! strip, and the lyrics on a lane a part played has go back to the row above the notes. A
//! click on the Lyrics line's row puts the cursor on it, as a click on a part's row does, and the
//! screen frames the lane the lyrics have. A song with lyrics has a Lyrics line before its parts, with View,
//! Default and Off ([`LyricsPlace`]) and a lane chip of its own: View puts the lyrics on a
//! lane, where they are drawn while no part played falls on it, Default leaves them to the View
//! panel's switch (**L**), which draws them in the row above the notes, and Off draws none.
//! A click on a lane chip, a part's or the Lyrics line's, opens the lane picker under it
//! ([`LaneOf`]): the lanes there are, laid out as the grid stands them, each cell in its
//! lane's color with its number on it and the one it stands on now ringed. A cell moves it
//! there, and a click anywhere else closes the picker and moves nothing.
//! Above the parts, and staying put while they scroll, is the grid bar: a chip drawing the shape
//! the lanes stand in, which opens the grid picker over the rows and stays open until the chip,
//! or a click off it, closes it. Only one picker is open at a time.
//! Under them Reset and
//! Rotate, and at the foot By channel. The header holds Show every part, the timelines button, Pin
//! and Close.
//!
//! **The panel fits its parts on the screen, down to a limit.** It takes the roomiest of three
//! layouts ([`Density`]) whose rows all fit: full (the name on one line, the roles under it),
//! compact (one line a part, the roles inline as pictures) and dense (a color strip, the name,
//! and one role picture that steps to the next). It widens a little in the denser two so the names
//! stay readable; past dense it scrolls. On a touch screen a row is never lower than the touch
//! target.
//!
//! [`PartsLayout::new`] lays it out with no drawing, so a click is found from the layout that
//! draws it.

use pm_locale::{Catalog, Locale};
use sdl3::render::{FRect, WindowCanvas};

use crate::color::{Rgb, behind_text, mix, text_on};
pub use crate::grid::GRID_SIDE;
use crate::grid::Grid;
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
    /// A cell of the lane picker: what the chip stands for, moved to that lane, from 0.
    LanePick {
        /// Whose chip the picker is open under.
        of: LaneOf,
        /// The lane the cell stands for, from 0.
        lane: u8,
    },
    /// Anywhere else while the lane picker is open: the picker closed, and nothing else done.
    LaneClose,
    /// The grid chip, over the parts: the picker opened under it, or closed again.
    GridOpen,
    /// Anywhere else while the picker is open: the picker closed, and nothing else done.
    GridClose,
    /// A cell of the grid picker, by where it lies rather than by a shape: the app fills the
    /// shape through a cell with no lane on it, and ends it just before one with a lane on
    /// it (`App::grid_cell`).
    Grid {
        /// Which row it is on, from 1.
        row: u8,
        /// Which cell of that row it is on, from 1.
        col: u8,
    },
    /// A row's height stepped in the grid picker: its share of the height, by
    /// [`SHARE_STEP`](crate::grid::SHARE_STEP)
    /// percent, taller where `taller`.
    RowHeight {
        /// Which row, from 1.
        row: u8,
        /// Whether it grows rather than shrinks.
        taller: bool,
    },
    /// The grid picker's Even: every row as tall as the others.
    RowsEven,
    /// The grid picker's Equal boxes switch: every lane a box of the same width, or as wide as
    /// its keys ask ([`Grid::equal`]).
    EqualBoxes,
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

/// Whose lane chip the lane picker is open under: the grid of the lanes there are, each
/// cell in its lane's color, opened by a click on a chip and closed by picking a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaneOf {
    /// A part, by its number.
    Part(usize),
    /// The Lyrics line.
    Lyrics,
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

/// What the Parts panel shows.
#[derive(Debug, Clone, Copy)]
pub struct PartsView<'a> {
    /// The parts, in order.
    pub parts: &'a [PartLine],
    /// The Lyrics line before them; `None` for a song without lyrics.
    pub lyrics: Option<LyricsLine>,
    /// The part the cursor is on.
    pub cursor: Option<usize>,
    /// Whether Reset waits for a second click.
    pub reset_armed: bool,
    /// Whether the parts are by channel; `None` for a loose file, which has no curated parts.
    pub by_channel: Option<bool>,
    /// How many lanes there are.
    pub lanes: u8,
    /// The shape the lanes stand in: the lanes on each row, from the top. Drawn on the grid
    /// chip, and picked on [the grid picker](PartsHit::Grid).
    pub grid: Grid,
    /// Whether the grid picker is open under its chip, over the rows.
    pub grid_open: bool,
    /// Whose lane chip has the lane picker open under it, over the rows; `None` with none
    /// open. Only one picker is ever open: the grid's wins, then the lane's, then the color's.
    pub lane_open: Option<LaneOf>,
    /// The part whose color picker is open under its number, over the rows; `None` with none open.
    pub color_open: Option<ColorOpen>,
    /// Each part's timeline, by part number, and how far into the song the mark across them
    /// is, from 0 to 1: drawn in each part's color under its name (G). `None` draws none.
    pub timelines: Option<(&'a [[f32; TIMELINE_BINS]], f32)>,
    /// The slim panel (the header's width button): the lanes, each part's name with a button that
    /// opens its controls on a line under it, and the buttons under them as pictures.
    pub slim: bool,
    /// The parts whose controls the slim panel shows on a line under them.
    pub opened: &'a [usize],
}

/// A picker open under its chip, over the rows: the grid's, or a lane chip's.
#[derive(Debug, Clone)]
pub struct Picker {
    /// Where it lies.
    pub rect: FRect,
    /// What is on it.
    pub layer: Layer<PartsHit>,
    /// What a click off it hits: that picker closed, and nothing else done.
    pub close: PartsHit,
}

/// The Parts panel laid out.
#[derive(Debug, Clone)]
pub struct PartsLayout {
    /// The panel's frame and header, drawn unclipped.
    pub chrome: Layer<PartsHit>,
    /// The grid bar under the header, drawn unclipped: it stays put while the rows scroll.
    pub head: Layer<PartsHit>,
    /// The picker open under its chip, the grid's or a lane chip's, drawn over the rows.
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
    /// The note after the name of the part that plays the sung line.
    notes: Vec<FRect>,
}

/// The color of the note marking the part that plays the sung line.
const NOTE_INK: Rgb = (240, 150, 200);

/// A row's height in `density`, in pixels.
fn row_h(scale: Scale, density: Density) -> f32 {
    let s = scale;
    match (density, s.touch) {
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
    match (density, scale.touch) {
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
        let points = match (density, scale.touch) {
            // The slim widths hold the chevron at the front of each row too (14 points and 6 after).
            _ if slim && scale.touch => 340.0,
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
        let count = (view.parts.len() + usize::from(view.lyrics.is_some())) as f32;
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
        lanes_h(scale) + rows + scale.pt(8.0) + scale.target() + by_channel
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
        let mut rows = Layer::new(s);
        let mut head = Layer::new(s);
        let mut kinds = Vec::new();
        let mut notes = Vec::new();
        let (x, w) = (panel.body.x, panel.body.w);
        // The grid bar is laid out apart from the rows, under the header: it stays where it is
        // while they scroll, so the shape the lanes stand in is always one click away.
        let bar_h = lanes_h(s);
        let chip = grid_bar(&mut head, words, (x, panel.body.y, w), view);
        // A scroll kept from when the rows were longer is let go.
        let content_h = (Self::content_height(s, density, view) - bar_h).max(0.0);
        let room = (panel.body.h - bar_h).max(0.0);
        let scroll = scroll.min((content_h - room).max(0.0));
        let top = panel.body.y + bar_h - scroll;
        let mut y = top;
        if let Some(lyrics) = view.lyrics {
            let rect = FRect::new(x, y, w, row_h(s, density));
            let lay = RowLayout {
                text,
                words,
                scale: s,
                density,
                lanes: view.lanes,
                timelines: view.timelines,
                slim: view.slim,
                opened: view.opened,
            };
            lay.lyrics_row(&mut rows, &mut kinds, rect, lyrics);
            y += rect.h + row_gap(s, density);
        }
        for (index, part) in view.parts.iter().enumerate() {
            let open = view.slim && view.opened.contains(&index);
            let extra = if open { opened_h(s) } else { 0.0 };
            let rect = FRect::new(x, y, w, row_h(s, density) + extra);
            let lay = RowLayout {
                text,
                words,
                scale: s,
                density,
                lanes: view.lanes,
                timelines: view.timelines,
                slim: view.slim,
                opened: view.opened,
            };
            lay.row(
                &mut rows,
                (&mut kinds, &mut notes),
                rect,
                (index, part),
                view.cursor,
            );
            y += rect.h + row_gap(s, density);
        }
        // Under the rows: Reset and Rotate (disabled with one lane); the views are on the Lanes
        // panel. Show every part is in the header, where it is reached in one click however far
        // the rows are scrolled.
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
        for (i, (label, glyph, on, hit)) in buttons.iter().enumerate() {
            let bx = x + i as f32 * (each + s.gap());
            let face = if view.slim {
                ("", Some(*glyph))
            } else {
                (label.as_str(), None)
            };
            let rect = FRect::new(bx, y, each, button_h);
            if *hit == PartsHit::Rotate && view.lanes < 2 {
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
        // Over the notes, the panel ends under its rows, the bar above them counted in.
        let panel = panel.fit(bar_h + (y - top), s);
        let mut chrome = Layer::new(s);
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
        // The rows show under the bar, and are clipped to what is left of the body.
        let body = FRect::new(
            panel.body.x,
            panel.body.y + bar_h,
            panel.body.w,
            (panel.body.h - bar_h).max(0.0),
        );
        Self {
            chrome,
            head,
            picker: if view.grid_open {
                Some(picker((text, words), s, chip, panel.rect, view))
            } else if let Some(of) = view.lane_open {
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
        self.chrome
            .hit(x, y)
            .or_else(|| self.head.hit(x, y))
            .or_else(|| {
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
        self.head.draw(canvas, text, pointer)?;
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
            for &rect in &self.notes {
                pictures::note(canvas, rect, NOTE_INK)?;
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

/// How tall the grid bar at the top is, with the room under it: a line, whatever shape the
/// lanes stand in, since the picker itself opens over the rows rather than in the bar.
fn lanes_h(scale: Scale) -> f32 {
    scale.target() + 2.0 * scale.pt(6.0) + scale.pt(10.0)
}

/// The side of the chip's own little grid, in pixels: the shape the lanes stand in, drawn small
/// enough to sit on a line.
fn chip_cell(scale: Scale) -> f32 {
    scale.pt(if scale.touch { 7.0 } else { 5.0 })
}

/// The gap between two of the chip's cells, in pixels.
fn chip_gap(scale: Scale) -> f32 {
    scale.pt(2.0)
}

/// The side of the chip's little grid, in pixels.
fn chip_side(scale: Scale) -> f32 {
    let cells = f32::from(GRID_SIDE);
    cells * chip_cell(scale) + (cells - 1.0) * chip_gap(scale)
}

/// The room around the picker's cells inside the popup, in pixels.
fn picker_pad(scale: Scale) -> f32 {
    scale.pt(10.0)
}

/// The side of one of the picker's cells, in pixels: a bigger one on a touch screen, where a cell
/// is tapped rather than clicked. Not the whole [touch target](Scale::target), which would make
/// the picker 138 points a side and take the room of a part's row from the list; a tap short of a
/// cell lands in [the gap](grid_gap) and does nothing, which is the miss to have.
fn grid_cell(scale: Scale) -> f32 {
    if scale.touch {
        scale.pt(32.0)
    } else {
        scale.pt(16.0)
    }
}

/// The gap between two of the picker's cells, in pixels: a wider one on a touch screen, so a tap
/// between two cells picks neither rather than the wrong one.
fn grid_gap(scale: Scale) -> f32 {
    scale.pt(if scale.touch { 5.0 } else { 3.0 })
}

/// The picker's own side, in pixels: [`GRID_SIDE`] cells with the gaps between them.
fn grid_side(scale: Scale) -> f32 {
    let cells = f32::from(GRID_SIDE);
    cells * grid_cell(scale) + (cells - 1.0) * grid_gap(scale)
}

/// Lays the grid bar out at the top of the panel, at `y` across `x` to `x + w`: its label at the
/// left, and at the right the chip, the shape the lanes stand in drawn small. The chip opens
/// [the picker](picker) under it. Returns the chip, to hang the picker from.
fn grid_bar(
    layer: &mut Layer<PartsHit>,
    words: &Catalog,
    (x, y, w): (f32, f32, f32),
    view: &PartsView,
) -> FRect {
    let s = layer.scale;
    let h = lanes_h(s) - s.pt(10.0);
    layer.fill(FRect::new(x, y, w, h), theme::STAGE, s.pt(10.0));
    let inner = FRect::new(
        x + s.pt(12.0),
        y + s.pt(6.0),
        w - s.pt(24.0),
        h - 2.0 * s.pt(6.0),
    );
    let t = s.target();
    let chip = FRect::new(inner.x + inner.w - t, inner.y + (inner.h - t) / 2.0, t, t);
    // Outlined at rest, as the parts' own small buttons are, so it reads as something to press.
    layer.button(chip, ("", None), Style::Mini, false, PartsHit::GridOpen);
    // The shape itself, drawn on the chip: the cells a lane stands on lit, the rest the line's
    // color, so the bar says at a glance how the lanes stand without taking the picker's room.
    let (cell, gap, side) = (chip_cell(s), chip_gap(s), chip_side(s));
    let (left, top) = (
        chip.x + (chip.w - side) / 2.0,
        chip.y + (chip.h - side) / 2.0,
    );
    for row in 0..GRID_SIDE {
        for col in 0..GRID_SIDE {
            let rect = FRect::new(
                left + f32::from(col) * (cell + gap),
                top + f32::from(row) * (cell + gap),
                cell,
                cell,
            );
            let color = if view.grid.on((row, col)) {
                theme::ACCENT
            } else {
                theme::LINE
            };
            layer.fill(rect, color, s.pt(1.0));
        }
    }
    let line = FRect::new(
        inner.x,
        inner.y + (inner.h - t) / 2.0,
        (chip.x - s.gap() - inner.x).max(0.0),
        t,
    );
    layer.label(
        line,
        &words.msg("panel-grid"),
        Size::Small,
        theme::INK,
        Align::Left,
    );
    chip
}

/// The width of [a switch](Layer::switch), as a layer not yet made would draw it at `scale`.
fn layer_switch_w(scale: Scale) -> f32 {
    Layer::<PartsHit>::new(scale).switch_size().0
}

/// Lays the grid picker out under `chip`, inside `panel`: a cell a lane, the whole of it over
/// the rows, so the bar itself stays a line however small the panel is. Under the cells, where
/// the lanes stand on more than one row, each row's height in percent with a stepper, and Even.
/// Returns where it lies and what is on it; a click on a cell or a stepper edits the shape and
/// leaves the picker open, and the chip, or a click anywhere off it, closes it.
fn picker(
    (text, words): (&Text, &Catalog),
    scale: Scale,
    chip: FRect,
    panel: FRect,
    view: &PartsView,
) -> Picker {
    let s = scale;
    let (cell, gap, side) = (grid_cell(s), grid_gap(s), grid_side(s));
    let pad = picker_pad(s);
    // The rows' heights, one line a row and Even under them, only where there are rows to share.
    let shares = view.grid.shares();
    let heights = shares.len() >= 2;
    let names: Vec<String> = (1..=shares.len())
        .map(|row| {
            words
                .msg_with("panel-grid-row", &[("row", row.into())])
                .into_owned()
        })
        .collect();
    let even = words.msg("panel-grid-even");
    let boxes = words.msg("panel-grid-equal");
    let line_h = s.target();
    // The Equal boxes switch is always there, on a line of its own under everything else.
    let boxes_w = text.small().width(&boxes) + s.gap() + layer_switch_w(s);
    let (inner_w, inner_h) = if heights {
        let name_w = names
            .iter()
            .map(|name| text.small().width(name))
            .fold(0.0, f32::max);
        let lines = (shares.len() + 2) as f32;
        (
            side.max(name_w + s.gap() + ui::stepper_width(s, text, "100%"))
                .max(boxes_w),
            side + pad + lines * line_h,
        )
    } else {
        (side.max(boxes_w), side + pad + line_h)
    };
    let (box_w, box_h) = (inner_w + 2.0 * pad, inner_h + 2.0 * pad);
    // Hung from the chip's right edge, and kept inside the panel: it opens downward, over the
    // rows, which is where the room is. Wider than the panel, it stands at the panel's right.
    let right = panel.x + panel.w - box_w;
    let x = (chip.x + chip.w - box_w).clamp((panel.x + s.pt(6.0)).min(right), right);
    let y = chip.y + chip.h + s.pt(4.0);
    let rect = FRect::new(x, y, box_w, box_h);
    let mut layer = Layer::new(s);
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
    for row in 0..GRID_SIDE {
        for col in 0..GRID_SIDE {
            let at = FRect::new(
                rect.x + pad + f32::from(col) * (cell + gap),
                rect.y + pad + f32::from(row) * (cell + gap),
                cell,
                cell,
            );
            layer.button(
                at,
                ("", None),
                Style::Cell,
                view.grid.on((row, col)),
                PartsHit::Grid {
                    row: row + 1,
                    col: col + 1,
                },
            );
        }
    }
    if heights {
        let mut top = rect.y + pad + side + pad;
        let x = rect.x + pad;
        for (row, (share, name)) in shares.iter().zip(&names).enumerate() {
            let line = FRect::new(x, top, inner_w, line_h);
            layer.label(line, name, Size::Small, theme::INK, Align::Left);
            let row = row as u8 + 1;
            layer.stepper(
                text,
                line,
                &format!("{share}%"),
                (
                    PartsHit::RowHeight { row, taller: false },
                    PartsHit::RowHeight { row, taller: true },
                ),
            );
            top += line_h;
        }
        let button_h = (line_h - s.pt(6.0)).max(s.pt(16.0));
        layer.button(
            FRect::new(x, top + (line_h - button_h) / 2.0, inner_w, button_h),
            (&even, None),
            Style::Mini,
            view.grid.even(),
            PartsHit::RowsEven,
        );
    }
    let line = FRect::new(rect.x + pad, rect.y + box_h - pad - line_h, inner_w, line_h);
    layer.label(line, &boxes, Size::Small, theme::INK, Align::Left);
    layer.switch(line, view.grid.equal(), PartsHit::EqualBoxes);
    Picker {
        rect,
        layer,
        close: PartsHit::GridClose,
    }
}

/// The side of one of the lane picker's cells, in pixels: roomier than [a cell of the grid
/// picker](grid_cell), which carries no number.
fn lane_cell(scale: Scale) -> f32 {
    scale.pt(if scale.touch { 36.0 } else { 24.0 })
}

/// Lays the lane picker out under the chip of `of`, inside `panel`: the lanes there are, as
/// the grid stands them, each cell in its lane's color with its number on it and the lane it
/// is on now outlined. `None` while the chip is scrolled out of the rows, which is where it is
/// hung from; a click on a cell moves what the chip stands for to that lane and closes the
/// picker, as does a click anywhere off it.
fn lane_picker(
    scale: Scale,
    rows: &Layer<PartsHit>,
    panel: FRect,
    view: &PartsView,
    of: LaneOf,
) -> Option<Picker> {
    let s = scale;
    let (open, now) = match of {
        LaneOf::Part(part) => (PartsHit::Lane(part), view.parts.get(part)?.lane),
        LaneOf::Lyrics => (PartsHit::LyricsLane, view.lyrics?.lane),
    };
    // Hung from the chip itself, which scrolls with its row: the picker is laid out where the
    // chip came to lie, so the two never drift apart.
    let chip = rows
        .widgets
        .iter()
        .find(|w| w.hit == Some(open))
        .map(|w| w.rect)?;
    let (cell, gap, pad) = (lane_cell(s), grid_gap(s), picker_pad(s));
    // The shape the lanes stand in, made to hold the ones there are: the picker is a cell a
    // lane, so it cannot be short of one or draw a cell for a lane there is not.
    let grid = view.grid.holding(view.lanes);
    let down = grid.rows().len() as u8;
    let side = |cells: u8| f32::from(cells) * cell + f32::from(cells - 1) * gap + 2.0 * pad;
    let (w, h) = (side(grid.across()), side(down));
    // Kept inside the panel, and opened upward where the chip is too far down for it: a row near
    // the foot of the list is as pickable as one at the head. Wider than the panel itself, which
    // the slim panel can be, it stands at the panel's right and reaches out over the notes, as
    // the grid picker does.
    let right = panel.x + panel.w - w;
    let x = (chip.x + chip.w - w).clamp((panel.x + s.pt(6.0)).min(right), right);
    let under = chip.y + chip.h + s.pt(4.0);
    let y = if under + h <= panel.y + panel.h - s.pt(6.0) {
        under
    } else {
        (chip.y - s.pt(4.0) - h).max(panel.y + s.pt(6.0))
    };
    let rect = FRect::new(x, y, w, h);
    let mut layer = Layer::new(s);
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
    // Each lane where the grid stands it: a row of its own width, filled from the left, so the
    // picker is the shape the player picked rather than a rectangle of its own.
    let cells = grid
        .rows()
        .iter()
        .enumerate()
        .flat_map(|(row, &wide)| (0..wide).map(move |place| (row as u8, place)));
    for (lane, (row, place)) in (0..view.lanes).zip(cells) {
        let at = FRect::new(
            rect.x + pad + f32::from(place) * (cell + gap),
            rect.y + pad + f32::from(row) * (cell + gap),
            cell,
            cell,
        );
        let color = Screen::lane_color(lane, view.lanes);
        let radius = s.pt(6.0);
        layer.push(
            at,
            Kind::Fill { color, radius },
            Some(PartsHit::LanePick { of, lane }),
        );
        layer.label(
            at,
            &(u32::from(lane) + 1).to_string(),
            Size::Small,
            text_on(color),
            Align::Center,
        );
        // The lane it stands on now is ringed rather than filled differently: the colors are
        // the cells' own, and are what the player reads them by.
        if lane == now {
            layer.push(
                at,
                Kind::Outline {
                    color: theme::INK,
                    radius,
                },
                None,
            );
        }
    }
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
    let w = s.pt(if s.touch { 260.0 } else { 220.0 });
    let inner_w = w - 2.0 * pad;
    let field_h = s.pt(if s.touch { 150.0 } else { 130.0 });
    let hue_h = s.pt(if s.touch { 28.0 } else { 18.0 });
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
    let mut layer = Layer::new(s);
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
    lanes: u8,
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
        (kinds, notes): (&mut Vec<(FRect, PartKind)>, &mut Vec<FRect>),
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
            // line up whether or not a part is played.
            let chip_w = ch * 0.8;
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
        let chip_w = ch * 0.8;
        right -= chip_w + s.pt(4.0);
        if lyrics.place == LyricsPlace::Lane {
            let chip = FRect::new(right, control_y, chip_w, ch);
            self.lane_chip(
                layer,
                chip,
                (lyrics.lane, lyrics.off_lane),
                PartsHit::LyricsLane,
            );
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
        if !self.slim && !s.touch {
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

    /// Lays out part `index`'s lane chip in `chip`, on every row: full while the part is
    /// played (Play or View), and faint while it is not, so the place to click is still seen.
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
            self.faint_chip(layer, chip, part.lane, PartsHit::Lane(index));
        }
    }

    /// Lays out the chip of a part not played in `chip`: the lane's color, faint, with a thin
    /// outline in it and the number of the lane View would put the part on, dimmed.
    fn faint_chip(&self, layer: &mut Layer<PartsHit>, chip: FRect, lane: u8, hit: PartsHit) {
        let s = self.scale;
        let radius = s.pt(6.0);
        let color = Screen::lane_color(lane, self.lanes);
        let fill = mix(color, theme::STAGE, 0.85);
        layer.push(
            chip,
            Kind::Fill {
                color: fill,
                radius,
            },
            Some(hit),
        );
        layer.push(
            chip,
            Kind::Outline {
                color: mix(color, theme::STAGE, 0.55),
                radius,
            },
            None,
        );
        let label = (u32::from(lane) + 1).to_string();
        layer.label(chip, &label, Size::Small, theme::DIM, Align::Center);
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
        let color = Screen::lane_color(lane, self.lanes);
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
        // The lane chip's room is kept on every row, so the names line up. It shows the
        // lane's number on the lane's color, even where the song has a single lane: the
        // chip is how a part's lane is read, and a part that shows none reads as having no
        // lane at all.
        let chip_w = ch * 0.8;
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
        (kinds, notes): (&mut Vec<(FRect, PartKind)>, &mut Vec<FRect>),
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
        if !self.slim && !s.touch {
            let side = (small_line * 0.9).max(s.pt(12.0)).min(line.h);
            kinds.push((
                FRect::new(left, line.y + (line.h - side) / 2.0, side, side),
                part.kind,
            ));
            left += side + s.pt(6.0);
        }
        let note_side = (small_line * 0.8).max(s.pt(10.0));
        let note_room = if part.sings {
            note_side + s.pt(4.0)
        } else {
            0.0
        };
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
        if part.sings {
            let after = left + self.text.small().width(&name) + s.pt(4.0);
            notes.push(FRect::new(
                after,
                line.y + (line.h - note_side) / 2.0,
                note_side,
                note_side,
            ));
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
            cursor: Some(0),
            reset_armed: false,
            by_channel: Some(false),
            lanes: 2,
            grid: Grid::of(2, 0),
            grid_open: false,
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
            (Scale::new(1.0, touch), Locale::English),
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
                (Scale::new(1.0, touch), locale),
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

    /// Every widget of the panel, the bar and the picker open on it.
    fn widgets(layout: &PartsLayout) -> Vec<&ui::Widget<PartsHit>> {
        layout
            .rows
            .widgets
            .iter()
            .chain(&layout.chrome.widgets)
            .chain(&layout.head.widgets)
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

    /// The picker's cells, in the order they are laid out; none while it is closed.
    fn cells(layout: &PartsLayout) -> Vec<&ui::Widget<PartsHit>> {
        layout
            .picker
            .iter()
            .flat_map(|p| &p.layer.widgets)
            .filter(|w| matches!(w.hit, Some(PartsHit::Grid { .. })))
            .collect()
    }

    /// The picker's cells that are on, as (row, col) from 1, in the order they are laid out.
    fn cells_on(layout: &PartsLayout) -> Vec<(u8, u8)> {
        cells(layout)
            .into_iter()
            .filter_map(|w| match (w.hit, &w.kind) {
                (Some(PartsHit::Grid { row, col }), Kind::Button { on: true, .. }) => {
                    Some((row, col))
                }
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_grid_pickers_cells_are_tapped_on_a_touch_screen() {
        let lines = parts(6);
        for slim in [false, true] {
            let scale = Scale::new(1.0, true);
            let layout = PartsLayout::new(
                &Text::debug(),
                (scale, Locale::English),
                FRect::new(0.0, 0.0, 820.0, 1180.0),
                &PartsView {
                    lanes: 4,
                    grid: Grid::of(4, 2),
                    slim,
                    grid_open: true,
                    ..view(&lines)
                },
                false,
                0.0,
            );
            let cells: Vec<FRect> = cells(&layout).into_iter().map(|w| w.rect).collect();
            assert_eq!(
                cells.len(),
                usize::from(GRID_SIDE * GRID_SIDE),
                "slim {slim}"
            );
            for cell in &cells {
                let least = scale.pt(Scale::MOUSE_TARGET);
                assert!(
                    cell.w >= least && cell.h >= least,
                    "slim {slim}: a cell is tapped, so it stays big enough to hit"
                );
                assert!(
                    cell.x >= layout.body.x
                        && cell.x + cell.w <= layout.body.x + layout.body.w + 0.5,
                    "slim {slim}: the picker stays in the panel's body"
                );
            }
        }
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
            (Scale::new(1.0, true), Locale::English),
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
            (Scale::new(1.0, true), Locale::English),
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

    #[test]
    fn the_grid_bar_stays_above_the_rows_while_they_scroll() {
        let list = parts(40);
        let still = lay_out(&list, false, 720.0, 0.0);
        let scrolled = lay_out(&list, false, 720.0, 200.0);
        assert!(scrolled.max_scroll() > 0.0, "the rows scroll");
        let (a, b) = (
            rect_of(&still, PartsHit::GridOpen),
            rect_of(&scrolled, PartsHit::GridOpen),
        );
        assert_eq!(a, b, "the chip stays where it is while the rows scroll");
        assert!(
            a.y + a.h <= still.body.y + 0.5,
            "the bar is above the rows, which are clipped to the body"
        );
        assert_eq!(
            click(&scrolled, PartsHit::GridOpen),
            Some(PartsHit::GridOpen),
            "and is in reach however far they are scrolled"
        );
    }

    #[test]
    fn the_grid_picker_opens_from_the_chip_and_a_click_off_it_closes_it() {
        let list = parts(6);
        let shut = lay_out(&list, false, 720.0, 0.0);
        assert!(cells(&shut).is_empty(), "closed, the picker takes no room");
        let open = PartsLayout::new(
            &Text::debug(),
            (Scale::new(1.0, false), Locale::English),
            FRect::new(0.0, 0.0, 1280.0, 720.0),
            &PartsView {
                grid_open: true,
                ..view(&list)
            },
            false,
            0.0,
        );
        assert_eq!(cells(&open).len(), usize::from(GRID_SIDE * GRID_SIDE));
        let rect = &open.picker.as_ref().expect("open").rect;
        let chip = rect_of(&open, PartsHit::GridOpen);
        assert!(rect.y >= chip.y + chip.h, "it hangs under the chip");
        assert!(
            rect.x >= open.panel.rect.x && rect.x + rect.w <= open.panel.rect.x + open.panel.rect.w,
            "and stays in the panel"
        );
        let row = rect_of(&open, PartsHit::Select(0));
        assert_eq!(
            open.hit(row.x + row.w / 2.0, row.y + row.h / 2.0),
            Some(PartsHit::GridClose),
            "a click off it closes it rather than reaching the rows under it"
        );
        assert_eq!(
            click(&open, PartsHit::GridOpen),
            Some(PartsHit::GridClose),
            "the chip under it is covered by the picker, which the click closes"
        );
    }

    #[test]
    fn the_grid_picker_lights_a_cell_a_lane() {
        let lines = parts(4);
        let lay_out = |lanes: u8, grid: Grid| {
            PartsLayout::new(
                &Text::debug(),
                (Scale::new(1.0, false), Locale::English),
                FRect::new(0.0, 0.0, 1280.0, 720.0),
                &PartsView {
                    lanes,
                    grid,
                    grid_open: true,
                    ..view(&lines)
                },
                false,
                0.0,
            )
        };
        let four = lay_out(4, Grid::of(4, 2));
        assert_eq!(
            cells(&four).len(),
            usize::from(GRID_SIDE * GRID_SIDE),
            "every cell is there to pick, whatever the shape"
        );
        assert_eq!(cells_on(&four), [(1, 1), (1, 2), (2, 1), (2, 2)]);
        let cell = PartsHit::Grid { row: 2, col: 3 };
        assert_eq!(
            click(&four, cell),
            Some(cell),
            "a cell answers where it lies"
        );
        assert_eq!(
            cells_on(&lay_out(5, Grid::of(5, 3))),
            [(1, 1), (1, 2), (1, 3), (2, 1), (2, 2)],
            "a short last row leaves its own cells off"
        );
        assert_eq!(
            cells_on(&lay_out(3, Grid::of(3, 0))),
            [(1, 1), (1, 2), (1, 3)],
            "every lane on one row"
        );
        assert_eq!(
            cells_on(&lay_out(1, Grid::default())),
            [(1, 1)],
            "one lane, one cell"
        );
    }

    #[test]
    fn the_grid_picker_steps_each_rows_height_where_there_are_rows() {
        let lines = parts(4);
        let lay_out = |lanes: u8, grid: Grid| {
            PartsLayout::new(
                &Text::debug(),
                (Scale::new(1.0, false), Locale::English),
                FRect::new(0.0, 0.0, 1280.0, 720.0),
                &PartsView {
                    lanes,
                    grid,
                    grid_open: true,
                    ..view(&lines)
                },
                false,
                0.0,
            )
        };
        let heights = |layout: &PartsLayout| -> Vec<PartsHit> {
            layout
                .picker
                .iter()
                .flat_map(|p| &p.layer.widgets)
                .filter_map(|w| w.hit)
                .filter(|hit| matches!(hit, PartsHit::RowHeight { .. } | PartsHit::RowsEven))
                .collect()
        };
        assert!(
            heights(&lay_out(3, Grid::of(3, 0))).is_empty(),
            "one row is the whole height"
        );
        let switch = |layout: &PartsLayout| {
            layout
                .picker
                .iter()
                .flat_map(|p| &p.layer.widgets)
                .find(|w| w.hit == Some(PartsHit::EqualBoxes))
                .map(|w| matches!(w.kind, Kind::Switch { on: true }))
        };
        assert_eq!(
            switch(&lay_out(3, Grid::of(3, 0))),
            Some(false),
            "Equal boxes is offered on one row too, off at first"
        );
        assert_eq!(
            switch(&lay_out(4, Grid::of(4, 2).with_equal(true))),
            Some(true)
        );
        let two = lay_out(4, Grid::of(4, 2).with_shares(&[70, 30]));
        assert_eq!(
            heights(&two),
            [
                PartsHit::RowHeight {
                    row: 1,
                    taller: false
                },
                PartsHit::RowHeight {
                    row: 1,
                    taller: true
                },
                PartsHit::RowHeight {
                    row: 2,
                    taller: false
                },
                PartsHit::RowHeight {
                    row: 2,
                    taller: true
                },
                PartsHit::RowsEven,
            ]
        );
        let said: Vec<String> = two
            .picker
            .iter()
            .flat_map(|p| &p.layer.widgets)
            .filter_map(|w| match &w.kind {
                Kind::Label { text, .. } if text.ends_with('%') => Some(text.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(said, ["70%", "30%"], "each row says its share");
        for hit in heights(&two) {
            assert_eq!(click(&two, hit), Some(hit), "{hit:?} answers where it lies");
        }
        let rect = two.picker.as_ref().expect("open").rect;
        assert!(
            rect.x + rect.w <= two.panel.rect.x + two.panel.rect.w,
            "it stays in the panel"
        );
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
    fn the_lane_picker_stands_the_lanes_as_the_grid_does_each_in_its_own_color() {
        let lines = parts(4);
        let layout = PartsLayout::new(
            &Text::debug(),
            (Scale::new(1.0, false), Locale::English),
            FRect::new(0.0, 0.0, 1280.0, 720.0),
            &PartsView {
                lanes: 5,
                grid: Grid::of(9, 3),
                lane_open: Some(LaneOf::Part(1)),
                ..view(&lines)
            },
            false,
            0.0,
        );
        let cells = lane_cells(&layout);
        assert_eq!(
            cells.len(),
            5,
            "a cell a lane, and none for a lane there is not"
        );
        for (of, lane, _, kind) in &cells {
            assert_eq!(
                *of,
                LaneOf::Part(1),
                "every cell moves what the open chip stands for"
            );
            assert!(
                matches!(kind, Kind::Fill { color, .. } if *color == Screen::lane_color(*lane, 5)),
                "lane {} is drawn in its own color, as it is on the stage",
                lane + 1
            );
        }
        // Three to a row, as the grid stands them: the fourth cell begins the second row under
        // the first.
        assert!(
            cells[3].2.y > cells[0].2.y,
            "the fourth lane wraps onto a row of its own"
        );
        assert!(
            (cells[3].2.x - cells[0].2.x).abs() < 0.5,
            "and stands under the first"
        );
        // The part is on lane 1, which is ringed rather than filled differently.
        let ringed = layout
            .picker
            .iter()
            .flat_map(|p| &p.layer.widgets)
            .any(|w| {
                matches!(w.kind, Kind::Outline { .. })
                    && (w.rect.x - cells[0].2.x).abs() < 0.5
                    && (w.rect.y - cells[0].2.y).abs() < 0.5
            });
        assert!(ringed, "the lane it is on now is ringed");
    }

    #[test]
    fn the_lane_picker_answers_a_cell_and_closes_on_a_click_off_it() {
        let lines = parts(4);
        let layout = PartsLayout::new(
            &Text::debug(),
            (Scale::new(1.0, false), Locale::English),
            FRect::new(0.0, 0.0, 1280.0, 720.0),
            &PartsView {
                lanes: 3,
                lane_open: Some(LaneOf::Part(1)),
                ..view(&lines)
            },
            false,
            0.0,
        );
        let cell = PartsHit::LanePick {
            of: LaneOf::Part(1),
            lane: 2,
        };
        assert_eq!(
            click(&layout, cell),
            Some(cell),
            "a cell answers where it lies"
        );
        let chip = rect_of(&layout, PartsHit::Lane(1));
        assert_eq!(
            layout.hit(chip.x + chip.w / 2.0, chip.y + chip.h / 2.0),
            Some(PartsHit::LaneClose),
            "the chip under it is covered by the picker, which the click closes"
        );
        let shut = PartsLayout::new(
            &Text::debug(),
            (Scale::new(1.0, false), Locale::English),
            FRect::new(0.0, 0.0, 1280.0, 720.0),
            &PartsView {
                lanes: 3,
                ..view(&lines)
            },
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
        // Enough parts for the compact rows, and the slim panel beside them: the chip is on
        // every row in every layout, so the picker opens from every one.
        for (lines, slim, touch) in [
            (parts(4), false, false),
            (parts(30), false, false),
            (parts(4), true, false),
            (parts(30), true, true),
        ] {
            let lay_out = |open: Option<LaneOf>| {
                PartsLayout::new(
                    &Text::debug(),
                    (Scale::new(1.0, touch), Locale::English),
                    FRect::new(0.0, 0.0, 1280.0, 900.0),
                    &PartsView {
                        lanes: 9,
                        grid: Grid::of(9, 3),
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
                9,
                "{density:?}, slim {slim}: every lane is there to pick"
            );
            let rect = open.picker.as_ref().expect("open").rect;
            let panel = open.panel.rect;
            assert!(
                rect.x + rect.w <= panel.x + panel.w && rect.y >= panel.y,
                "{density:?}, slim {slim}: the picker stands on the panel, not past its edge"
            );
            assert_eq!(
                open.hit(
                    cells[8].2.x + cells[8].2.w / 2.0,
                    cells[8].2.y + cells[8].2.h / 2.0
                ),
                Some(PartsHit::LanePick {
                    of: LaneOf::Part(1),
                    lane: 8,
                }),
                "{density:?}, slim {slim}: and its cells answer"
            );
        }
    }

    #[test]
    fn the_lane_picker_hangs_from_its_chip_and_stays_on_the_panel() {
        let lines: Vec<PartLine> = (0..10).map(|n| part(n, true, false)).collect();
        let lay_out = |part: usize, scroll: f32, height: f32, touch: bool| {
            PartsLayout::new(
                &Text::debug(),
                (Scale::new(1.0, touch), Locale::English),
                FRect::new(0.0, 0.0, 1280.0, height),
                &PartsView {
                    lanes: 9,
                    grid: Grid::of(9, 3),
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
        // Scrolled to the foot, the last part's row is the lowest in the body.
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
        assert!(row.h >= Scale::new(1.0, true).target());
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
            (Scale::new(1.0, false), Locale::English),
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
            PartsHit::GridOpen,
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
            reset.h < Scale::new(1.0, false).target(),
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
                (Scale::new(1.0, touch), Locale::English),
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
                (Scale::new(1.0, false), Locale::English),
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
        // Full and compact: the three places, and the lane chip with View chosen.
        for count in [3, 16] {
            assert_eq!(hits(on, false, count), [Some(true); 5], "{count} parts");
            for line in [by_default, off] {
                assert_eq!(
                    hits(line, false, count),
                    [Some(true), Some(true), Some(true), None, Some(true)],
                    "{count} parts, no lane chip but with View"
                );
            }
        }
        // Slim: one button, stepping to the next place, and the lane chip with View chosen;
        // the row itself always puts the cursor on the line.
        assert_eq!(
            hits(on, true, 3),
            [None, Some(true), None, Some(true), Some(true)]
        );
        assert_eq!(
            hits(by_default, true, 3),
            [None, None, Some(true), None, Some(true)]
        );
        assert_eq!(
            hits(off, true, 3),
            [Some(true), None, None, None, Some(true)]
        );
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
                (Scale::new(1.0, false), Locale::English),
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
                PartsHit::GridOpen,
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
            // The picker's own cells, open under the chip.
            let open = PartsLayout::new(
                &Text::debug(),
                (Scale::new(1.0, false), Locale::English),
                FRect::new(0.0, 0.0, 1280.0, 720.0),
                &PartsView {
                    grid_open: true,
                    ..view(&list)
                },
                false,
                0.0,
            );
            for hit in [
                PartsHit::Grid { row: 1, col: 1 },
                PartsHit::Grid { row: 3, col: 3 },
            ] {
                assert_eq!(click(&open, hit), Some(hit), "{count} parts: {hit:?}");
            }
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
        let lay = |lanes| {
            PartsLayout::new(
                &Text::debug(),
                (Scale::new(1.0, false), Locale::English),
                FRect::new(0.0, 0.0, 1280.0, 720.0),
                &PartsView {
                    lanes,
                    ..view(&list)
                },
                false,
                0.0,
            )
        };
        let two = lay(2);
        let (reset, rotate) = (
            rect_of(&two, PartsHit::Reset),
            rect_of(&two, PartsHit::Rotate),
        );
        assert!(reset.y == rotate.y, "on one line");
        assert!(reset.x < rotate.x);
        let one = lay(1);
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
            (Scale::new(1.0, false), Locale::English),
            FRect::new(0.0, 0.0, 1280.0, 720.0),
            &PartsView {
                lanes: 1,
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
    fn the_lanes_lead_the_panel_and_by_channel_ends_it() {
        let list = parts(6);
        let layout = lay_out(&list, false, 720.0, 0.0);
        let lanes = rect_of(&layout, PartsHit::GridOpen);
        let first = rect_of(&layout, PartsHit::Select(0));
        let reset = rect_of(&layout, PartsHit::Reset);
        let by_channel = rect_of(&layout, PartsHit::ByChannel);
        assert!(lanes.y < first.y, "the lanes are above the parts");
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
                (Scale::new(1.0, false), Locale::English),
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
                (Scale::new(1.0, false), Locale::English),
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
            (Scale::new(1.0, false), Locale::English),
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
            (Scale::new(1.0, false), Locale::English),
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
