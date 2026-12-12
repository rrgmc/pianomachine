//! The Parts panel: the song's configuration, a row per part with its Solo, its Mute and the lane
//! it is on.
//!
//! **The Lanes panel is where a song is played; this panel is where its parts are set up** (see
//! [the decision](../../../docs/decisions/interface.md#the-lanes-panel-is-where-a-song-is-played-parts-is-its-configuration)).
//! Each row has the part's number on a square in its color (a click picks the part out on the
//! screen, a right-click or a long press opens [its color picker](ColorOpen)), its light, its kind
//! picture, its name with a note after the part playing the sung line and a chord after the song's
//! chord part, its timeline under the name (G), **Solo** and **Mute**, the part's own switches,
//! and its **lane chip**: the lane's letter badge while the part is on a lane, a dim "–" while it
//! is on none. A click on the chip opens [a list](PartsList::PartLane) of the lanes by letter and
//! name (a lane of chords or lyrics listed dimmed, since parts cannot go there), *No lane* and
//! *New lane* with the letter it would take; see [the
//! decision](../../../docs/decisions/parts.md#a-part-goes-on-a-lane-or-on-none-and-the-lane-says-who-plays-it).
//! Under the parts are By channel, the song's [chord part](PartsList::ChordPart) as a list, and
//! Reset. The header holds the timelines button, Open every (slim), Pin, Slim and Close.
//!
//! [`Role`] is no longer shown here: it stays for Pocket, whose Parts dialog still shows the four
//! roles until its own lanes follow the full app's.
//!
//! **The panel fits its parts on the screen, down to a limit.** It takes the roomiest of two
//! layouts ([`Density`]) whose rows all fit: full (Solo and Mute with their words on a line under
//! the name) and compact (one line a part, Solo and Mute as pictures). Past compact it scrolls. On
//! a touch screen a row is never lower than the touch target.
//!
//! [`PartsLayout::new`] lays it out with no drawing, so a click is found from the layout that
//! draws it.

use sdl3::render::{FRect, WindowCanvas};
use sm_locale::{Catalog, Locale};

use crate::color::{Rgb, behind_text, mix, text_on};
use crate::grid::GRID_SIDE;
use crate::lane::{LaneChoice, Letter, PutOn};
use crate::list_popup::{Lead, ListItem, ListPopup, badge, lay_badge};
use crate::pictures;
use crate::screen::{PartKind, PartLine, Screen, TIMELINE_BINS};
use crate::text::Text;
use crate::ui::{self, Align, Glyph, Kind, Layer, Scale, SidePanel, Size, Style, theme};
use crate::view::falling_fill;

/// What a part is for the person: which of the play and mute switches are on. The full app's
/// panels no longer show it; Pocket's Parts dialog does, until its lanes follow the full app's.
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
    /// and Off; `None` for Heard, which is lit as any choice is. Kept for the old Lanes panel
    /// until it is rewritten without roles.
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
    /// Every part's controls opened in the slim panel, or every part closed once all are open.
    OpenEvery,
    /// A part's own Solo: while any part is soloed, only the soloed parts sound.
    Solo(usize),
    /// A part's own Mute.
    Mute(usize),
    /// A part's controls opened on a line under it in the slim panel, or closed. A right-click
    /// or a long press on the row's button turns the part's Solo on and off instead, which is
    /// the app's doing: the panel reports the one hit.
    Open(usize),
    /// A part's lane chip: [its list](PartsList::PartLane) opened under it, or closed again.
    Lane(usize),
    /// An item of a lane chip's list: the part put on a lane, on none, or alone on a new one.
    PutPart {
        /// The part, by its number.
        part: usize,
        /// Where it goes.
        on: PutOn,
    },
    /// The Chord part button: [its list](PartsList::ChordPart) opened under it, or closed again.
    ChordPartOpen,
    /// An item of the chord part's list: a part by its number, or `None` for Auto.
    ChordPart(Option<usize>),
    /// Anywhere off an open list: the list closed, and nothing else done.
    ListClose,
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
}

/// The list open over the Parts panel, hung under the button that opened it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartsList {
    /// A part's lane chip's: each lane there is, *No lane* and *New lane*, answering
    /// [`PartsHit::PutPart`].
    PartLane(usize),
    /// The Chord part button's: Auto and each part that names chords, answering
    /// [`PartsHit::ChordPart`].
    ChordPart,
}

/// The song's chord part, as the Parts panel offers it: see [the
/// decision](../../../docs/decisions/display.md#one-part-can-be-the-songs-chord-part).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChordPartChoice {
    /// What its button says: the part chosen, or Auto with the part it finds (`Auto: 3 Guitar`).
    pub label: String,
    /// What its list offers, in order: Auto as `None`, then each part that names chords by its
    /// number, each with the words its item says. Where no choice is `None`, the list starts
    /// with a plain *Auto* of its own.
    pub choices: Vec<(Option<usize>, String)>,
    /// The part chosen; `None` for Auto.
    pub chosen: Option<usize>,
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
    /// The name on a line of its own, Solo and Mute with their words under it.
    Full,
    /// One line a part, Solo and Mute as pictures.
    Compact,
}

impl Density {
    /// Every density, roomiest first.
    pub const ALL: [Self; 2] = [Self::Full, Self::Compact];
}

/// What the Parts panel shows.
#[derive(Debug, Clone, Copy)]
pub struct PartsView<'a> {
    /// The parts, in order. A part is on lane `Letter::from_index(lane)` while `played`, and on
    /// none otherwise.
    pub parts: &'a [PartLine],
    /// The lanes there are, by letter, for the lane chips' list.
    pub lanes: &'a [LaneChoice],
    /// The letter a new lane takes; `None` with six lanes, which dims *New lane*.
    pub free: Option<Letter>,
    /// The part the cursor is on.
    pub cursor: Option<usize>,
    /// Whether Reset waits for a second click.
    pub reset_armed: bool,
    /// Whether the parts are by channel; `None` for a loose file, which has no curated parts.
    pub by_channel: Option<bool>,
    /// The song's chord part; `None` for a song with no part that names chords, which leaves
    /// its row out.
    pub chord_part: Option<&'a ChordPartChoice>,
    /// The list open over the rows, if any. Only one popup is ever open: the list wins over the
    /// color picker.
    pub list: Option<PartsList>,
    /// How far the open list's rows are scrolled, in pixels; clamped by the list.
    pub list_scroll: f32,
    /// The part whose color picker is open under its number, over the rows; `None` with none open.
    pub color_open: Option<ColorOpen>,
    /// Each part's timeline, by part number, and how far into the song the mark across them
    /// is, from 0 to 1: drawn in each part's color under its name (G). `None` draws none.
    pub timelines: Option<(&'a [[f32; TIMELINE_BINS]], f32)>,
    /// The slim panel (the header's width button): each part's name with its lane chip and a
    /// button that opens its Solo and Mute on a line under it, and Reset as a picture.
    pub slim: bool,
    /// The parts whose Solo and Mute the slim panel shows on a line under them.
    pub opened: &'a [usize],
}

/// The color picker open under a part's number, over the rows.
#[derive(Debug, Clone)]
pub struct Picker {
    /// Where it lies.
    pub rect: FRect,
    /// What is on it.
    pub layer: Layer<PartsHit>,
    /// What a click off it hits: the picker closed, and nothing else done.
    pub close: PartsHit,
}

/// Where a row's kind pictures go, and its sung or chord marks (true for a chord mark).
type Marks<'a> = (&'a mut Vec<(FRect, PartKind)>, &'a mut Vec<(FRect, bool)>);

/// The Parts panel laid out.
#[derive(Debug, Clone)]
pub struct PartsLayout {
    /// The panel's frame and header, drawn unclipped.
    pub chrome: Layer<PartsHit>,
    /// The color picker open under a part's number, drawn over the rows.
    pub picker: Option<Picker>,
    /// The list open under its button, drawn over everything; it takes every click while open.
    pub list: Option<ListPopup<PartsHit>>,
    /// The rows and what is under them, drawn clipped to [`PartsLayout::body`].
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
/// What a part's lane chip says while it is on no lane.
const NO_LANE: &str = "–";

/// The lane part `line` is on: its lane's letter while it is played, none otherwise.
fn lane_of(line: &PartLine) -> Option<Letter> {
    if line.played {
        Letter::from_index(usize::from(line.lane))
    } else {
        None
    }
}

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

/// How much taller a part opened in the slim panel is: the line its Solo and Mute take.
fn opened_h(scale: Scale) -> f32 {
    control_h(scale, Density::Compact) + scale.pt(8.0)
}

/// A small control's height: Solo, Mute and the lane chip.
fn control_h(scale: Scale, density: Density) -> f32 {
    match (density, scale.is_touch()) {
        (Density::Full, false) => scale.pt(28.0),
        (Density::Full, true) => scale.pt(40.0),
        (_, false) => scale.pt(22.0),
        (_, true) => scale.pt(34.0),
    }
}

/// A group's height at the panel's foot: By channel's, the chord part's.
fn group_h(scale: Scale) -> f32 {
    scale.target() + scale.pt(12.0)
}

/// The room between the groups at the foot, and under the last of them.
fn group_gap(scale: Scale) -> f32 {
    scale.pt(10.0)
}

/// Reset's height: the touch target, or as low as the rows' own buttons in the slim panel.
fn reset_h(scale: Scale, slim: bool) -> f32 {
    if slim {
        control_h(scale, Density::Compact)
    } else {
        scale.target()
    }
}

/// How tall everything under the rows is: By channel, the chord part and Reset.
fn foot_h(scale: Scale, view: &PartsView) -> f32 {
    let groups = usize::from(view.by_channel.is_some() && !view.slim)
        + usize::from(view.chord_part.is_some());
    groups as f32 * (group_h(scale) + group_gap(scale)) + reset_h(scale, view.slim)
}

impl PartsLayout {
    /// The panel's width, `slim` or not, in a window `width` pixels wide. It is the same in both
    /// densities, so the panel keeps its width as parts come and go.
    #[must_use]
    pub fn width(scale: Scale, (_, slim): (Density, bool), width: f32) -> f32 {
        let points = match (slim, scale.is_touch()) {
            // The slim widths hold the chevron at the front of each row too (14 points and 6 after).
            (true, true) => 340.0,
            (true, false) => 290.0,
            (false, false) => 360.0,
            (false, true) => 400.0,
        };
        scale.pt(points).min(width * 0.6)
    }

    /// The roomiest density whose rows all fit a body `height` pixels high, with `view`'s parts.
    #[must_use]
    pub fn density(scale: Scale, height: f32, view: &PartsView) -> Density {
        let header = SidePanel::at_right(FRect::new(0.0, 0.0, 100.0, height), 100.0, scale, false);
        let room = header.body.h;
        // The slim panel has no second line for Solo and Mute. Past compact the list scrolls.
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
        let rows = view.parts.len() as f32 * (row_h(scale, density) + row_gap(scale, density))
            + (0..view.parts.len())
                .filter(|&i| view.slim && view.opened.contains(&i))
                .count() as f32
                * opened_h(scale);
        rows + scale.pt(8.0) - row_gap(scale, density) + foot_h(scale, view)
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
        // Under the rows, as they are seldom changed: the parts by channel (not in the slim
        // panel), the song's chord part, and Reset last.
        y += s.pt(8.0) - row_gap(s, density);
        if let Some(on) = view.by_channel.filter(|_| !view.slim) {
            let switch_w = rows.switch_size().0;
            let inner = lay.group(
                &mut rows,
                FRect::new(x, y, w, group_h(s)),
                ("parts-by-channel", Some("parts-by-channel-hint")),
                switch_w,
            );
            rows.switch(inner, on, PartsHit::ByChannel);
            y += group_h(s) + group_gap(s);
        }
        if let Some(choice) = view.chord_part {
            let group = FRect::new(x, y, w, group_h(s));
            let label = choice.label.as_str();
            let inner_w = w - 2.0 * s.pt(12.0);
            let button_w = (ui::button_width(text, s, label, None) + s.pt(6.0))
                .max(s.pt(80.0))
                .min(inner_w * 0.55);
            let inner = lay.group(
                &mut rows,
                group,
                ("parts-chord-part", Some("parts-chord-part-hint")),
                button_w,
            );
            let fitted = ui::fit(text.small(), label, button_w - s.pt(14.0));
            rows.button(
                FRect::new(
                    inner.x + inner.w - button_w,
                    y + (group.h - t) / 2.0,
                    button_w,
                    t,
                ),
                (&fitted, None),
                Style::Chip,
                view.list == Some(PartsList::ChordPart),
                PartsHit::ChordPartOpen,
            );
            y += group_h(s) + group_gap(s);
        }
        let reset = words
            .msg(if view.reset_armed {
                "parts-reset-sure"
            } else {
                "parts-reset"
            })
            .into_owned();
        // In the slim panel, its picture alone, as low as the rows' own buttons.
        let face = if view.slim {
            ("", Some(Glyph::Restart))
        } else {
            (reset.as_str(), None)
        };
        let reset_rect = FRect::new(x, y, w, reset_h(s, view.slim));
        rows.button(
            reset_rect,
            face,
            Style::Chip,
            view.reset_armed,
            PartsHit::Reset,
        );
        y += reset_rect.h;
        // Over the notes, the panel ends under its rows.
        let panel = panel.fit(y - top, s);
        let chrome = lay_out_header(text, (s, words), &panel, view, over);
        let body = panel.body;
        // A list hangs from its button and may run past a short panel over the notes, so it
        // stays in the panel's column of the whole area rather than in the panel.
        let column = FRect::new(panel.rect.x, area.y, panel.rect.w, area.h);
        let list = view
            .list
            .and_then(|open| list_popup(text, (s, words), (&rows, body, column), view, open));
        let picker = if list.is_none() {
            view.color_open
                .and_then(|open| color_picker(text, s, &rows, panel.rect, open, words))
        } else {
            None
        };
        Self {
            chrome,
            picker,
            list,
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
    /// An open list takes the click first: on an item, its hit; anywhere off it,
    /// [`PartsHit::ListClose`]. Then the color picker likewise, with [`PartsHit::ColorClose`]
    /// off it, so a click off a popup closes it and does nothing more.
    #[must_use]
    pub fn hit(&self, x: f32, y: f32) -> Option<PartsHit> {
        if let Some(list) = &self.list {
            return list.hit(x, y);
        }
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

    /// Whether `(x, y)` is on the panel, or on a popup open over the notes beside it.
    #[must_use]
    pub fn covers(&self, x: f32, y: f32) -> bool {
        ui::inside(self.panel.rect, x, y)
            || self
                .picker
                .as_ref()
                .is_some_and(|picker| ui::inside(picker.rect, x, y))
            || self.list.as_ref().is_some_and(|list| list.covers(x, y))
    }

    /// The farthest the open list scrolls, in pixels; 0 with none open.
    #[must_use]
    pub fn list_max_scroll(&self) -> f32 {
        self.list.as_ref().map_or(0.0, ListPopup::max_scroll)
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
        // While a list is open, nothing under it is lit by the pointer.
        let under = if self.list.is_some() { None } else { pointer };
        self.chrome.draw(canvas, text, under)?;
        let previous = canvas.clip_rect();
        canvas.set_clip_rect(sdl3::rect::Rect::new(
            self.body.x as i32,
            self.body.y as i32,
            self.body.w.max(1.0) as u32,
            self.body.h.max(1.0) as u32,
        ));
        let drawn = (|| {
            self.rows.draw(canvas, text, under)?;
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
        // Last of all, so they lie over the rows they open across.
        if let Some(picker) = &self.picker {
            picker.layer.draw(canvas, text, pointer)?;
        }
        if let Some(list) = &self.list {
            list.draw(canvas, text, pointer)?;
        }
        Ok(())
    }
}

/// Lays out the panel's frame and header: its name, and as pictures the timelines, Open every
/// (slim only), the pin, the width and Close.
fn lay_out_header(
    text: &Text,
    (s, words): (Scale, &Catalog),
    panel: &SidePanel,
    view: &PartsView,
    over: bool,
) -> Layer<PartsHit> {
    let t = s.target();
    let mut chrome = Layer::new(s, crate::ui::THEME);
    let title = words.msg("frame-parts");
    let header = panel.header;
    // Set close together on a touch screen, so the name has room.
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
    chrome.button(
        FRect::new(next_x, header.y, t, t),
        ("", Some(Glyph::Timelines)),
        Style::Plain,
        view.timelines.is_some(),
        PartsHit::Timelines,
    );
    chrome
}

/// Whether every part's controls are open on a line under it in `view`, and there is a part.
#[must_use]
pub fn all_opened(view: &PartsView) -> bool {
    !view.parts.is_empty() && (0..view.parts.len()).all(|i| view.opened.contains(&i))
}

/// The items of part `part`'s lane chip's list: each lane there is, by its badge and label,
/// checked when the part is on it and dimmed when it takes no parts; *No lane*, checked when the
/// part is on none; *New lane* with the letter it would take, dimmed with six lanes or when the
/// part is alone on its lane already. `None` for a part there is not.
fn lane_items(words: &Catalog, view: &PartsView, part: usize) -> Option<Vec<ListItem<PartsHit>>> {
    let on = lane_of(view.parts.get(part)?);
    let put = |on| PartsHit::PutPart { part, on };
    let mut items: Vec<ListItem<PartsHit>> = view
        .lanes
        .iter()
        .map(|lane| {
            ListItem::item(lane.label.clone(), put(PutOn::Lane(lane.letter)))
                .lead(Lead::Badge(lane.letter))
                .checked(on == Some(lane.letter))
                .enabled(lane.shows.holds_parts())
        })
        .collect();
    items.push(ListItem::item(words.msg("parts-no-lane"), put(PutOn::None)).checked(on.is_none()));
    let alone = on.is_some_and(|letter| {
        view.parts
            .iter()
            .enumerate()
            .all(|(other, line)| other == part || lane_of(line) != Some(letter))
    });
    let new = ListItem::item(words.msg("parts-new-lane"), put(PutOn::New))
        .enabled(view.free.is_some() && !alone);
    items.push(match view.free {
        Some(free) => new.lead(Lead::Badge(free)),
        None => new,
    });
    Some(items)
}

/// The items of the chord part's list: Auto and each part that names chords, the chosen one
/// checked.
fn chord_part_items(words: &Catalog, choice: &ChordPartChoice) -> Vec<ListItem<PartsHit>> {
    let mut items = Vec::with_capacity(choice.choices.len() + 1);
    if !choice.choices.iter().any(|(part, _)| part.is_none()) {
        items.push(
            ListItem::item(
                words.msg("parts-chord-part-auto"),
                PartsHit::ChordPart(None),
            )
            .checked(choice.chosen.is_none()),
        );
    }
    items.extend(choice.choices.iter().map(|(part, name)| {
        ListItem::item(name.clone(), PartsHit::ChordPart(*part)).checked(*part == choice.chosen)
    }));
    items
}

/// Lays the list `open` out under the button that opens it, found in `rows`, kept inside
/// `within`: `None` while that button is scrolled out of `body`, or the list has nothing to
/// show.
fn list_popup(
    text: &Text,
    (s, words): (Scale, &Catalog),
    (rows, body, within): (&Layer<PartsHit>, FRect, FRect),
    view: &PartsView,
    open: PartsList,
) -> Option<ListPopup<PartsHit>> {
    let (anchor_hit, items) = match open {
        PartsList::PartLane(part) => (PartsHit::Lane(part), lane_items(words, view, part)?),
        PartsList::ChordPart => (
            PartsHit::ChordPartOpen,
            chord_part_items(words, view.chord_part?),
        ),
    };
    let anchor = rows
        .widgets
        .iter()
        .find(|w| w.hit == Some(anchor_hit))
        .map(|w| w.rect)?;
    if anchor.y + anchor.h <= body.y || anchor.y >= body.y + body.h {
        return None;
    }
    Some(ListPopup::new(
        text,
        s,
        anchor,
        within,
        &items,
        PartsHit::ListClose,
        view.list_scroll,
    ))
}

/// The room around a picker's contents inside its popup, in pixels: the color picker's, and the
/// 4 × 4 lane picker's.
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
/// toward the stage, and `chosen` (when active) outlined in white. Kept only for the old Lanes
/// panel, until it is rewritten without the 4 × 4 grid: the Parts panel no longer uses it.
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
    /// The slim panel: the lane chip on every row, and Solo and Mute only on the parts opened.
    slim: bool,
    /// The parts whose Solo and Mute show on a line under them, in the slim panel.
    opened: &'a [usize],
}

/// How the slim row's button is drawn, saying what the part sounds like now: headphones while
/// soloed, the struck circle in its color while muted, the loudspeaker otherwise.
fn sound_face(part: &PartLine) -> (Glyph, Style, bool) {
    if part.solo {
        (Glyph::Solo, Style::Mini, true)
    } else if part.muted {
        (Glyph::Off, Style::SegmentTint(theme::OFF), true)
    } else {
        (Glyph::Heard, Style::Mini, false)
    }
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
        let gap = s.pt(4.0);
        // From the right of the name's line: in the slim panel one button drawn as what the part
        // sounds like, which opens its Solo and Mute on a line under the name; the lane chip on
        // every row, so the names line up; and in the compact layout Solo and Mute before it.
        let mut right = line.x + line.w;
        if self.slim {
            let (glyph, style, on) = sound_face(part);
            layer.button(
                FRect::new(right - ch, control_y, ch, ch),
                ("", Some(glyph)),
                style,
                on,
                PartsHit::Open(index),
            );
            right -= ch + gap;
        }
        right -= ch;
        self.lane_chip(layer, FRect::new(right, control_y, ch, ch), (index, part));
        if !self.slim && d == Density::Compact {
            right -= gap + ch;
            let mute = FRect::new(right, control_y, ch, ch);
            right -= gap + ch;
            let solo = FRect::new(right, control_y, ch, ch);
            Self::sound_buttons(layer, (solo, mute), ("", ""), (index, part));
        }
        right -= s.pt(6.0);
        if self.slim && self.opened.contains(&index) {
            // On their own line under the name, at its right: Solo, then Mute. The lane chip
            // stays on the row above, where it is always in reach.
            let ch = control_h(s, Density::Compact);
            let y = line.y + line.h;
            let end = line.x + line.w;
            let mute = FRect::new(end - ch, y, ch, ch);
            let solo = FRect::new(end - 2.0 * ch - gap, y, ch, ch);
            Self::sound_buttons(layer, (solo, mute), ("", ""), (index, part));
        } else if !self.slim && d == Density::Full {
            // On the line under the name, from its left: Solo and Mute with their words.
            let y = rect.y + rect.h - pad - ch;
            let solo_words = self.words.msg("parts-solo");
            let mute_words = self.words.msg("parts-mute");
            let solo_w = ui::button_width(self.text, s, &solo_words, Some(Glyph::Solo));
            let mute_w = ui::button_width(self.text, s, &mute_words, Some(Glyph::Off));
            let solo = FRect::new(line.x, y, solo_w, ch);
            let mute = FRect::new(line.x + solo_w + s.gap(), y, mute_w, ch);
            Self::sound_buttons(
                layer,
                (solo, mute),
                (&solo_words, &mute_words),
                (index, part),
            );
        }
        self.left_side(layer, (kinds, notes), (line, right), (index, part));
    }

    /// Lays out part `index`'s Solo in `solo` and Mute in `mute`, saying `words` (empty for
    /// their pictures alone): Solo lit while on, Mute filled in the color of a part off.
    fn sound_buttons(
        layer: &mut Layer<PartsHit>,
        (solo, mute): (FRect, FRect),
        (solo_words, mute_words): (&str, &str),
        (index, part): (usize, &PartLine),
    ) {
        let plain = if solo_words.is_empty() {
            Style::Mini
        } else {
            Style::Chip
        };
        layer.button(
            solo,
            (solo_words, Some(Glyph::Solo)),
            plain,
            part.solo,
            PartsHit::Solo(index),
        );
        layer.button(
            mute,
            (mute_words, Some(Glyph::Off)),
            if part.muted {
                Style::SegmentTint(theme::OFF)
            } else {
                plain
            },
            part.muted,
            PartsHit::Mute(index),
        );
    }

    /// Lays out part `index`'s lane chip in `chip`: its lane's letter badge while it is on a
    /// lane, and a dim "–" on a plain patch while it is on none, so the place to click is still
    /// seen. A badge is dimmed and struck with a cross while the part's notes fall somewhere
    /// other than its lane, as a drum part played beside a melody falls in the drum strip.
    fn lane_chip(
        &self,
        layer: &mut Layer<PartsHit>,
        chip: FRect,
        (index, part): (usize, &PartLine),
    ) {
        let hit = PartsHit::Lane(index);
        match lane_of(part) {
            Some(letter) => {
                // What takes the click, lit under the pointer, with the badge over it.
                layer.button(chip, ("", None), Style::Plain, false, hit);
                if part.off_lane {
                    // Darkened well past the cross's red, so the letter under it still reads.
                    let fill = mix(letter.color(), theme::STAGE, 0.7);
                    lay_badge(layer, chip, letter, fill, text_on(fill));
                    layer.push(
                        chip,
                        Kind::Picture {
                            glyph: Glyph::Close,
                            color: theme::OFF,
                        },
                        None,
                    );
                } else {
                    badge(layer, chip, letter);
                }
            }
            None => {
                layer.push(
                    chip,
                    Kind::Fill {
                        color: theme::RAISED,
                        radius: self.scale.pt(6.0),
                    },
                    Some(hit),
                );
                layer.label(chip, NO_LANE, Size::Small, theme::DIM, Align::Center);
            }
        }
    }

    /// Lays out a group at the panel's foot in `group`: a darker box, its name and, under it, a
    /// dim line saying what it does (`keys`, catalog keys), at its left, leaving `control_w` at its
    /// right for its control. Returns the box less its padding, the control going at its right.
    fn group(
        &self,
        layer: &mut Layer<PartsHit>,
        group: FRect,
        (name, hint): (&str, Option<&str>),
        control_w: f32,
    ) -> FRect {
        let s = self.scale;
        layer.fill(group, theme::STAGE, s.pt(10.0));
        let pad = s.pt(12.0);
        let inner = FRect::new(group.x + pad, group.y, group.w - 2.0 * pad, group.h);
        let small = self.text.small();
        let line = small.line_height();
        let words_w = (inner.w - control_w - s.gap()).max(0.0);
        let mid = group.y + group.h / 2.0;
        let name_y = if hint.is_some() {
            mid - line
        } else {
            mid - line / 2.0
        };
        let name = ui::fit(small, &self.words.msg(name), words_w);
        layer.label(
            FRect::new(inner.x, name_y, words_w, line),
            &name,
            Size::Small,
            theme::INK,
            Align::Left,
        );
        if let Some(hint) = hint {
            let hint = ui::fit(small, &self.words.msg(hint), words_w);
            layer.label(
                FRect::new(inner.x, mid, words_w, line),
                &hint,
                Size::Small,
                theme::DIM,
                Align::Left,
            );
        }
        inner
    }

    /// Lays out part `index`'s name's line, `line`, from its left up to `right`: in the slim
    /// panel a chevron, then its number, light, kind, timeline when shown, name and marks.
    fn left_side(
        &self,
        layer: &mut Layer<PartsHit>,
        (kinds, notes): Marks<'_>,
        (line, right): (FRect, f32),
        (index, part): (usize, &PartLine),
    ) {
        let s = self.scale;
        let d = self.density;
        // The part's notes' own color, so the panel and the notes match.
        let color = part.color.map(falling_fill);
        let swatch = color.unwrap_or(theme::RAISED);
        let mut left = line.x;
        // The slim panel first has a chevron saying the row opens, as a lane's card does on the
        // Lanes panel: right while closed, down while its controls are open under the name. A
        // click on it opens or closes them as the row's button does.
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
        let name_w = (right - left - note_room).max(0.0);
        // A part muted is silent, so its name is dimmed.
        let ink = if part.muted { theme::DIM } else { theme::INK };
        // The timeline, in the color the part's notes fall in, the same as its number's square
        // (dimmer for a part muted), under the name from where it starts to the buttons. Every
        // row's starts and ends at the same place, so the parts' timelines line up.
        if let Some((all, at)) = self.timelines {
            // Low in the line, the tallest bar under the top of the name's letters.
            let inset = s.pt(3.0);
            let h = (line.h - 2.0 * inset) * 0.7;
            let bins = all.get(index).copied().unwrap_or([0.0; TIMELINE_BINS]);
            // A part with no color of its own keeps a faint gray, out of the name's way.
            let color = match (color, part.muted) {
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
                    (right - left).max(0.0),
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
    }
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use super::*;
    use crate::lane::LaneShows;

    /// Lane `index`'s letter.
    fn letter(index: usize) -> Letter {
        Letter::from_index(index).unwrap()
    }

    /// Part `n`, on lane `lane` (by letter index) or on none, muted or not.
    fn part(n: usize, lane: Option<usize>, muted: bool) -> PartLine {
        PartLine {
            name: format!("Part {n}"),
            key: None,
            played: lane.is_some(),
            muted,
            solo: false,
            lane: lane.unwrap_or(0) as u8,
            off_lane: false,
            color: Some((200, 100, 100)),
            icon_color: (200, 100, 100),
            sounding: Some(false),
            sings: n == 2,
            chords: n == 3,
            kind: PartKind::Keys,
        }
    }

    /// `count` parts: part 1 on lane A, part 2 on lane C, the rest on none.
    fn parts(count: usize) -> Vec<PartLine> {
        (0..count)
            .map(|n| match n {
                1 => part(n, Some(0), true),
                2 => part(n, Some(2), false),
                _ => part(n, None, false),
            })
            .collect()
    }

    /// Lane A of notes, named; B of chords; C of notes, unnamed.
    static LANES: LazyLock<Vec<LaneChoice>> = LazyLock::new(|| {
        vec![
            LaneChoice {
                letter: letter(0),
                name: "Right hand".into(),
                shows: LaneShows::Notes,
                label: "Right hand".into(),
            },
            LaneChoice {
                letter: letter(1),
                name: String::new(),
                shows: LaneShows::Chords,
                label: "Chart · Keys".into(),
            },
            LaneChoice {
                letter: letter(2),
                name: String::new(),
                shows: LaneShows::Notes,
                label: "Notes".into(),
            },
        ]
    });

    /// A chord part chosen by hand, Auto among the choices.
    static CHORDS: LazyLock<ChordPartChoice> = LazyLock::new(|| ChordPartChoice {
        label: "4 Part 3".into(),
        choices: vec![
            (None, "Auto: 4 Part 3".into()),
            (Some(3), "4 Part 3".into()),
            (Some(5), "6 Part 5".into()),
        ],
        chosen: Some(3),
    });

    fn view(parts: &[PartLine]) -> PartsView<'_> {
        PartsView {
            parts,
            lanes: &LANES,
            free: Some(letter(3)),
            cursor: Some(0),
            reset_armed: false,
            by_channel: Some(false),
            chord_part: Some(&CHORDS),
            list: None,
            list_scroll: 0.0,
            color_open: None,
            timelines: None,
            slim: false,
            opened: &[],
        }
    }

    fn scale(touch: bool) -> Scale {
        if touch {
            Scale::touch(1.0)
        } else {
            Scale::mouse(1.0)
        }
    }

    fn lay_out_view(view: &PartsView, touch: bool, height: f32, over: bool) -> PartsLayout {
        PartsLayout::new(
            &Text::debug(),
            (scale(touch), Locale::English),
            FRect::new(0.0, 0.0, 1280.0, height),
            view,
            over,
            0.0,
        )
    }

    fn lay_out(parts: &[PartLine], touch: bool, height: f32, scroll: f32) -> PartsLayout {
        PartsLayout::new(
            &Text::debug(),
            (scale(touch), Locale::English),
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

    /// Every widget of the panel and the popups open on it.
    fn widgets(layout: &PartsLayout) -> Vec<&ui::Widget<PartsHit>> {
        layout
            .rows
            .widgets
            .iter()
            .chain(&layout.chrome.widgets)
            .chain(layout.picker.iter().flat_map(|p| &p.layer.widgets))
            .chain(layout.list.iter().flat_map(|l| &l.layer.widgets))
            .collect()
    }

    fn find(layout: &PartsLayout, hit: PartsHit) -> Option<FRect> {
        widgets(layout)
            .into_iter()
            .rev()
            .find(|w| w.hit == Some(hit))
            .map(|w| w.rect)
    }

    fn rect_of(layout: &PartsLayout, hit: PartsHit) -> FRect {
        find(layout, hit).unwrap_or_else(|| panic!("no {hit:?}"))
    }

    fn center(r: FRect) -> (f32, f32) {
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    fn click(layout: &PartsLayout, hit: PartsHit) -> Option<PartsHit> {
        let (x, y) = center(rect_of(layout, hit));
        layout.hit(x, y)
    }

    /// The button widget carrying `hit`, as (its words, its picture, whether it is on).
    fn button(layout: &PartsLayout, hit: PartsHit) -> (String, Option<Glyph>, bool) {
        widgets(layout)
            .into_iter()
            .find_map(|w| match &w.kind {
                Kind::Button {
                    label, glyph, on, ..
                } if w.hit == Some(hit) => Some((label.clone(), *glyph, *on)),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no button {hit:?}"))
    }

    /// The open list's items, top to bottom: (their words, what a click on them hits, whether
    /// they are checked). A disabled item hits nothing.
    fn list_items(layout: &PartsLayout) -> Vec<(String, Option<PartsHit>, bool)> {
        let list = layout.list.as_ref().expect("a list open");
        let widgets = &list.layer.widgets;
        widgets
            .iter()
            .filter_map(|w| match &w.kind {
                Kind::Label {
                    text,
                    align: Align::Left,
                    ..
                } => Some((text.clone(), w.rect)),
                _ => None,
            })
            .map(|(words, row)| {
                let within = |r: FRect| {
                    let (_, y) = center(r);
                    y > row.y && y < row.y + row.h
                };
                let hit = widgets
                    .iter()
                    .find(|w| w.hit.is_some() && within(w.rect))
                    .and_then(|w| w.hit);
                let checked = widgets.iter().any(|w| {
                    matches!(
                        w.kind,
                        Kind::Picture {
                            glyph: Glyph::Check,
                            ..
                        }
                    ) && within(w.rect)
                });
                (words, hit, checked)
            })
            .collect()
    }

    fn put(part: usize, on: PutOn) -> Option<PartsHit> {
        Some(PartsHit::PutPart { part, on })
    }

    fn inside_of(outer: FRect, inner: FRect) -> bool {
        inner.x >= outer.x - 0.01
            && inner.y >= outer.y - 0.01
            && inner.x + inner.w <= outer.x + outer.w + 0.01
            && inner.y + inner.h <= outer.y + outer.h + 0.01
    }

    #[test]
    fn the_roles_are_the_four_switch_combinations() {
        for role in Role::ALL {
            let (played, muted) = role.switches();
            assert_eq!(Role::of(played, muted), role);
        }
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
                (scale(touch), locale),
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
    fn a_full_row_has_solo_and_mute_with_their_words_under_its_name_and_its_chip_beside_it() {
        let mut list = parts(4);
        list[0].solo = true;
        for touch in [false, true] {
            let layout = lay_out(&list, touch, 1180.0, 0.0);
            assert_eq!(layout.density, Density::Full, "touch {touch}");
            for index in 0..list.len() {
                for hit in [
                    PartsHit::Number(index),
                    PartsHit::Solo(index),
                    PartsHit::Mute(index),
                    PartsHit::Lane(index),
                    PartsHit::Select(index),
                ] {
                    assert_eq!(click(&layout, hit), Some(hit), "touch {touch}: {hit:?}");
                }
            }
            let number = rect_of(&layout, PartsHit::Number(1));
            let chip = rect_of(&layout, PartsHit::Lane(1));
            let solo = rect_of(&layout, PartsHit::Solo(1));
            let mute = rect_of(&layout, PartsHit::Mute(1));
            let row = rect_of(&layout, PartsHit::Select(1));
            assert!(
                chip.x > number.x,
                "the chip is on the name's line, at its right"
            );
            assert!((center(chip).1 - center(number).1).abs() < 0.5);
            assert!(chip.x + chip.w <= row.x + row.w);
            assert!(
                solo.y >= number.y + number.h,
                "Solo and Mute are under the name"
            );
            assert!((solo.y - mute.y).abs() < 0.01 && solo.x + solo.w <= mute.x);
            assert_eq!(
                button(&layout, PartsHit::Solo(1)),
                ("Solo".to_owned(), Some(Glyph::Solo), false)
            );
            assert_eq!(
                button(&layout, PartsHit::Mute(1)),
                ("Mute".to_owned(), Some(Glyph::Off), true),
                "lit while the part is muted"
            );
            assert!(button(&layout, PartsHit::Solo(0)).2, "lit while soloed");
            // No roles, no lane picker, no Rotate are left.
            assert!(!format!("{:?}", layout.rows.widgets).contains("Rotate"));
        }
    }

    #[test]
    fn a_compact_row_has_solo_mute_and_the_chip_in_a_line() {
        for touch in [false, true] {
            let list = parts(24);
            let layout = lay_out(&list, touch, 720.0, 0.0);
            assert_eq!(layout.density, Density::Compact, "touch {touch}");
            let solo = rect_of(&layout, PartsHit::Solo(2));
            let mute = rect_of(&layout, PartsHit::Mute(2));
            let chip = rect_of(&layout, PartsHit::Lane(2));
            let row = rect_of(&layout, PartsHit::Select(2));
            assert!(solo.x + solo.w <= mute.x && mute.x + mute.w <= chip.x);
            for r in [solo, mute, chip] {
                assert!((center(r).1 - center(row).1).abs() < 0.5, "touch {touch}");
                assert!(inside_of(row, r));
            }
            for hit in [
                PartsHit::Solo(2),
                PartsHit::Mute(2),
                PartsHit::Lane(2),
                PartsHit::Number(2),
            ] {
                assert_eq!(click(&layout, hit), Some(hit), "touch {touch}: {hit:?}");
            }
            // Their pictures alone.
            assert_eq!(button(&layout, PartsHit::Solo(2)).0, "");
            assert_eq!(button(&layout, PartsHit::Mute(2)).0, "");
        }
    }

    #[test]
    fn the_chip_is_the_lane_s_letter_badge_or_a_dim_dash() {
        let mut list = parts(4);
        list[2].off_lane = true;
        let layout = lay_out(&list, false, 720.0, 0.0);
        let label_in = |chip: FRect| {
            layout
                .rows
                .widgets
                .iter()
                .find_map(|w| match &w.kind {
                    Kind::Label { text, color, .. } if inside_of(chip, w.rect) => {
                        Some((text.clone(), *color))
                    }
                    _ => None,
                })
                .expect("words on the chip")
        };
        let fill_in = |chip: FRect| {
            layout.rows.widgets.iter().find_map(|w| match w.kind {
                Kind::Fill { color, .. } if inside_of(chip, w.rect) => Some(color),
                _ => None,
            })
        };
        let on_a = rect_of(&layout, PartsHit::Lane(1));
        assert_eq!(label_in(on_a), ("A".to_owned(), Letter::INK));
        assert_eq!(fill_in(on_a), Some(letter(0).color()));
        let none = rect_of(&layout, PartsHit::Lane(0));
        assert_eq!(label_in(none), (NO_LANE.to_owned(), theme::DIM));
        // Off its lane: dimmed and struck, the letter still on it.
        let off = rect_of(&layout, PartsHit::Lane(2));
        assert_eq!(label_in(off).0, "C");
        assert_ne!(fill_in(off), Some(letter(2).color()));
        assert!(layout.rows.widgets.iter().any(|w| matches!(
            w.kind,
            Kind::Picture {
                glyph: Glyph::Close,
                ..
            }
        ) && inside_of(off, w.rect)));
    }

    #[test]
    fn the_chip_s_list_offers_the_lanes_no_lane_and_new_lane() {
        let list = parts(4);
        let open = |part: usize| {
            lay_out_view(
                &PartsView {
                    list: Some(PartsList::PartLane(part)),
                    ..view(&list)
                },
                false,
                720.0,
                false,
            )
        };
        // Part 0 is on no lane.
        let layout = open(0);
        assert_eq!(
            list_items(&layout),
            vec![
                (
                    "Right hand".to_owned(),
                    put(0, PutOn::Lane(letter(0))),
                    false
                ),
                ("Chart · Keys".to_owned(), None, false),
                ("Notes".to_owned(), put(0, PutOn::Lane(letter(2))), false),
                ("No lane".to_owned(), put(0, PutOn::None), true),
                ("New lane".to_owned(), put(0, PutOn::New), false),
            ],
            "a lane of chords dimmed, No lane checked"
        );
        // Every lane and New lane lead with their badges: A, B, C, and D for the new one.
        let badges: Vec<String> = layout
            .list
            .as_ref()
            .unwrap()
            .layer
            .widgets
            .iter()
            .filter_map(|w| match &w.kind {
                Kind::Label {
                    text,
                    align: Align::Center,
                    ..
                } => Some(text.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(badges, ["A", "B", "C", "D"]);
        // A part on a lane: that lane checked.
        let items = list_items(&open(2));
        assert_eq!(
            items[2],
            ("Notes".to_owned(), put(2, PutOn::Lane(letter(2))), true)
        );
        assert!(!items[3].2, "No lane unchecked");
        // Each item answers its click.
        let layout = open(0);
        for hit in [
            put(0, PutOn::Lane(letter(0))),
            put(0, PutOn::None),
            put(0, PutOn::New),
        ] {
            let hit = hit.unwrap();
            assert_eq!(click(&layout, hit), Some(hit));
        }
        // The chip's list is laid only while asked for.
        assert!(lay_out(&list, false, 720.0, 0.0).list.is_none());
    }

    #[test]
    fn new_lane_is_dimmed_with_six_lanes_or_for_a_part_alone_on_its_lane() {
        let mut list = parts(4);
        let new_lane = |list: &[PartLine], part: usize, free: Option<Letter>| {
            let layout = lay_out_view(
                &PartsView {
                    list: Some(PartsList::PartLane(part)),
                    free,
                    ..view(list)
                },
                false,
                720.0,
                false,
            );
            list_items(&layout).last().cloned().unwrap()
        };
        let free = Some(letter(3));
        assert_eq!(new_lane(&list, 0, free).1, put(0, PutOn::New), "on no lane");
        assert_eq!(new_lane(&list, 1, free).1, None, "alone on A");
        assert_eq!(new_lane(&list, 0, None).1, None, "six lanes already");
        // With a second part on A, part 1 can leave it for a lane of its own.
        list[3] = part(3, Some(0), false);
        assert_eq!(new_lane(&list, 1, free).1, put(1, PutOn::New));
        // With six lanes, no letter leads it.
        let layout = lay_out_view(
            &PartsView {
                list: Some(PartsList::PartLane(0)),
                free: None,
                ..view(&list)
            },
            false,
            720.0,
            false,
        );
        let letters = layout
            .list
            .as_ref()
            .unwrap()
            .layer
            .widgets
            .iter()
            .filter(|w| {
                matches!(
                    w.kind,
                    Kind::Label {
                        align: Align::Center,
                        ..
                    }
                )
            })
            .count();
        assert_eq!(letters, LANES.len(), "only the lanes' badges");
    }

    #[test]
    fn the_chord_part_is_a_list_at_the_foot() {
        let list = parts(6);
        let layout = lay_out(&list, false, 720.0, 0.0);
        let (words, _, on) = button(&layout, PartsHit::ChordPartOpen);
        assert_eq!(words, CHORDS.label);
        assert!(!on, "unlit while its list is shut");
        assert_eq!(
            click(&layout, PartsHit::ChordPartOpen),
            Some(PartsHit::ChordPartOpen)
        );
        let open = lay_out_view(
            &PartsView {
                list: Some(PartsList::ChordPart),
                ..view(&list)
            },
            false,
            720.0,
            false,
        );
        assert!(button(&open, PartsHit::ChordPartOpen).2, "lit while open");
        assert_eq!(
            list_items(&open),
            vec![
                (
                    "Auto: 4 Part 3".to_owned(),
                    Some(PartsHit::ChordPart(None)),
                    false
                ),
                (
                    "4 Part 3".to_owned(),
                    Some(PartsHit::ChordPart(Some(3))),
                    true
                ),
                (
                    "6 Part 5".to_owned(),
                    Some(PartsHit::ChordPart(Some(5))),
                    false
                ),
            ]
        );
        // Choices with no Auto among them get one, checked while nothing is chosen.
        let bare = ChordPartChoice {
            label: "Auto".into(),
            choices: vec![(Some(5), "6 Part 5".into())],
            chosen: None,
        };
        let open = lay_out_view(
            &PartsView {
                list: Some(PartsList::ChordPart),
                chord_part: Some(&bare),
                ..view(&list)
            },
            false,
            720.0,
            false,
        );
        assert_eq!(
            list_items(&open),
            vec![
                ("Auto".to_owned(), Some(PartsHit::ChordPart(None)), true),
                (
                    "6 Part 5".to_owned(),
                    Some(PartsHit::ChordPart(Some(5))),
                    false
                ),
            ]
        );
        // A song with no part naming chords has no such row.
        let none = lay_out_view(
            &PartsView {
                chord_part: None,
                ..view(&list)
            },
            false,
            720.0,
            false,
        );
        assert!(find(&none, PartsHit::ChordPartOpen).is_none());
    }

    #[test]
    fn the_foot_is_by_channel_then_the_chord_part_then_reset() {
        let list = parts(6);
        let layout = lay_out(&list, false, 720.0, 0.0);
        let last_row = rect_of(&layout, PartsHit::Select(5));
        let by_channel = rect_of(&layout, PartsHit::ByChannel);
        let chord = rect_of(&layout, PartsHit::ChordPartOpen);
        let reset = rect_of(&layout, PartsHit::Reset);
        assert!(last_row.y + last_row.h <= by_channel.y);
        assert!(by_channel.y + by_channel.h <= chord.y);
        assert!(chord.y + chord.h <= reset.y);
        for hit in [
            PartsHit::ByChannel,
            PartsHit::ChordPartOpen,
            PartsHit::Reset,
        ] {
            assert_eq!(click(&layout, hit), Some(hit));
        }
        let end = layout.body.y + layout.content_h;
        assert!(
            (reset.y + reset.h - end).abs() < 0.01,
            "the content ends with Reset"
        );
        assert_eq!(button(&layout, PartsHit::Reset).0, "Reset");
        let armed = lay_out_view(
            &PartsView {
                reset_armed: true,
                ..view(&list)
            },
            false,
            720.0,
            false,
        );
        assert_eq!(
            button(&armed, PartsHit::Reset),
            ("Sure?".to_owned(), None, true)
        );
    }

    #[test]
    fn an_open_list_takes_every_click_and_stays_in_the_panel() {
        let list = parts(8);
        for touch in [false, true] {
            for part in [0, 7] {
                let layout = lay_out_view(
                    &PartsView {
                        list: Some(PartsList::PartLane(part)),
                        ..view(&list)
                    },
                    touch,
                    900.0,
                    false,
                );
                let popup = layout.list.as_ref().expect("the list");
                assert!(
                    inside_of(layout.panel.rect, popup.rect),
                    "touch {touch}, part {part}: {:?} in {:?}",
                    popup.rect,
                    layout.panel.rect
                );
                let chip = rect_of(&layout, PartsHit::Lane(part));
                let under = popup.rect.y >= chip.y + chip.h;
                let over = popup.rect.y + popup.rect.h <= chip.y;
                assert!(under || over, "hung from its chip");
                // Off the list, anything under it is closed instead: a row, the header, the
                // chip itself.
                for hit in [PartsHit::Close, PartsHit::Lane(part), PartsHit::Reset] {
                    let (x, y) = center(rect_of(&layout, hit));
                    if !popup.covers(x, y) {
                        assert_eq!(layout.hit(x, y), Some(PartsHit::ListClose), "{hit:?}");
                    }
                }
                assert!(layout.covers(center(popup.rect).0, center(popup.rect).1));
                assert!(layout.picker.is_none());
            }
        }
        // The last chip shown at the foot of a short panel: its list opens above it.
        let crowd = parts(14);
        let layout = lay_out_view(
            &PartsView {
                list: Some(PartsList::PartLane(13)),
                ..view(&crowd)
            },
            false,
            600.0,
            false,
        );
        let chip = rect_of(&layout, PartsHit::Lane(13));
        let popup = layout.list.as_ref().expect("the chip is in view");
        assert!(600.0 - (chip.y + chip.h) < popup.rect.h, "no room under it");
        assert!(popup.rect.y + popup.rect.h <= chip.y, "above its chip");
    }

    #[test]
    fn a_long_list_scrolls_and_a_chip_scrolled_away_opens_none() {
        let list = parts(30);
        let many = ChordPartChoice {
            label: "Auto".into(),
            choices: (0..30).map(|i| (Some(i), format!("Part {i}"))).collect(),
            chosen: None,
        };
        // The chord part's button is at the foot: scrolled to it, the list opens.
        let top = PartsLayout::new(
            &Text::debug(),
            (Scale::mouse(1.0), Locale::English),
            FRect::new(0.0, 0.0, 1280.0, 500.0),
            &PartsView {
                list: Some(PartsList::ChordPart),
                chord_part: Some(&many),
                by_channel: None,
                ..view(&list)
            },
            false,
            0.0,
        );
        assert!(top.list.is_none(), "its button is scrolled out of the rows");
        let scrolled = |list_scroll: f32| {
            PartsLayout::new(
                &Text::debug(),
                (Scale::mouse(1.0), Locale::English),
                FRect::new(0.0, 0.0, 1280.0, 500.0),
                &PartsView {
                    list: Some(PartsList::ChordPart),
                    chord_part: Some(&many),
                    by_channel: None,
                    list_scroll,
                    ..view(&list)
                },
                false,
                top.max_scroll(),
            )
        };
        let first = scrolled(0.0);
        assert!(first.list.is_some());
        let max = first.list_max_scroll();
        assert!(max > 0.0, "31 items are more than the room");
        let end = scrolled(max + 100.0);
        assert!(
            (end.list.as_ref().unwrap().scroll - max).abs() < 0.01,
            "clamped"
        );
        let last = PartsHit::ChordPart(Some(29));
        assert_eq!(click(&end, last), Some(last), "the last item in reach");
        let at_top = PartsHit::ChordPart(None);
        assert_eq!(click(&first, at_top), Some(at_top));
        assert!(
            find(&end, at_top).is_none_or(|r| end.hit(center(r).0, center(r).1) != Some(at_top)),
            "scrolled to its end, the first item is out of reach"
        );
    }

    #[test]
    fn on_a_touch_screen_rows_and_list_items_are_a_finger_high() {
        let list = parts(24);
        let layout = lay_out_view(
            &PartsView {
                list: Some(PartsList::PartLane(0)),
                ..view(&list)
            },
            true,
            760.0,
            false,
        );
        let s = Scale::touch(1.0);
        assert_eq!(layout.density, Density::Compact, "compact is the last");
        assert!(layout.max_scroll() > 0.0, "it scrolls");
        assert!(rect_of(&layout, PartsHit::Select(3)).h >= s.target());
        for hit in [PartsHit::Solo(3), PartsHit::Mute(3), PartsHit::Lane(3)] {
            let r = rect_of(&layout, hit);
            assert!(
                r.w >= s.pt(34.0) - 0.01 && r.h >= s.pt(34.0) - 0.01,
                "{hit:?}"
            );
        }
        let popup = layout.list.as_ref().unwrap();
        for w in popup.layer.widgets.iter().filter(|w| w.hit.is_some()) {
            assert!(w.rect.h >= s.target() - 0.01);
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
        assert_eq!(click(&compact, PartsHit::Mute(0)), Some(PartsHit::Mute(0)));
        let full = lay_out(&few, false, 720.0, 0.0);
        assert!(
            (compact.panel.rect.w - full.panel.rect.w).abs() < 0.01,
            "the panel keeps its width"
        );
    }

    #[test]
    fn the_slim_row_opens_a_part_from_a_button_drawn_as_its_sound() {
        let mut list = parts(4);
        list[0].solo = true;
        let slim = PartsView {
            slim: true,
            opened: &[],
            ..view(&list)
        };
        let shut = lay_out_view(&slim, true, 1180.0, true);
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
        let (button_rect, _) = of_open(|k| matches!(k, Kind::Button { .. })).expect("the button");
        assert!(chip.x + chip.w <= button_rect.x, "the chip is left of it");
        // At the front, a chevron says the row opens, as a lane's card does; it opens it too.
        let (chevron, pointing) =
            of_open(|k| matches!(k, Kind::Picture { .. })).expect("the chevron");
        let number = rect_of(&shut, PartsHit::Number(1));
        assert!(chevron.x + chevron.w <= number.x, "before the number");
        assert!(matches!(
            pointing,
            Kind::Picture {
                glyph: Glyph::ChevronRight,
                ..
            }
        ));
        // The button says what the part sounds like: soloed, muted, or heard.
        assert_eq!(button(&shut, PartsHit::Open(0)).1, Some(Glyph::Solo));
        assert_eq!(button(&shut, PartsHit::Open(1)).1, Some(Glyph::Off));
        assert_eq!(button(&shut, PartsHit::Open(2)).1, Some(Glyph::Heard));
        // Shut, a part has no Solo or Mute of its own, nor By channel.
        for hit in [PartsHit::Solo(1), PartsHit::Mute(1), PartsHit::ByChannel] {
            assert!(find(&shut, hit).is_none(), "{hit:?}");
        }
        assert!(shut.kinds.is_empty(), "no kind pictures");
        // A click on the name, left of the controls, puts the cursor on the part.
        let row = rect_of(&shut, PartsHit::Select(1));
        assert_eq!(
            shut.hit(chip.x - 20.0, row.y + row.h / 2.0),
            Some(PartsHit::Select(1))
        );
        assert!(shut.panel.rect.w < lay_out(&list, true, 1180.0, 0.0).panel.rect.w);
    }

    #[test]
    fn a_part_opened_in_the_slim_panel_holds_solo_and_mute_on_a_line_under_it() {
        let list = parts(6);
        for touch in [false, true] {
            let layout = lay_out_view(
                &PartsView {
                    slim: true,
                    opened: &[2, 4],
                    ..view(&list)
                },
                touch,
                720.0,
                true,
            );
            for part in [2, 4] {
                let row = rect_of(&layout, PartsHit::Select(part));
                let open = rect_of(&layout, PartsHit::Open(part));
                let solo = rect_of(&layout, PartsHit::Solo(part));
                let mute = rect_of(&layout, PartsHit::Mute(part));
                assert!(
                    solo.y >= open.y + open.h,
                    "touch {touch}: under the row's line"
                );
                assert!(solo.x + solo.w <= mute.x, "Solo, then Mute");
                assert!(inside_of(row, solo) && inside_of(row, mute));
                for hit in [PartsHit::Solo(part), PartsHit::Mute(part)] {
                    assert_eq!(click(&layout, hit), Some(hit));
                }
                assert!(row.h > rect_of(&layout, PartsHit::Select(1)).h, "taller");
            }
            assert!(
                find(&layout, PartsHit::Solo(1)).is_none(),
                "only the opened"
            );
            // The foot: the chord part, and Reset as a picture as low as the rows' buttons.
            assert!(find(&layout, PartsHit::ByChannel).is_none());
            assert_eq!(
                click(&layout, PartsHit::ChordPartOpen),
                Some(PartsHit::ChordPartOpen)
            );
            let reset = button(&layout, PartsHit::Reset);
            assert_eq!((reset.0.as_str(), reset.1), ("", Some(Glyph::Restart)));
            assert!(rect_of(&layout, PartsHit::Reset).h < Scale::touch(1.0).target());
            let lights = layout
                .rows
                .widgets
                .iter()
                .filter(|w| matches!(w.kind, Kind::Dot { .. }))
                .count();
            assert_eq!(lights, list.len(), "every part keeps its light");
        }
    }

    #[test]
    fn the_slim_panel_opens_every_part_at_once_from_the_header() {
        let list = parts(3);
        let glyph_of = |opened: &[usize], slim: bool| {
            let layout = lay_out_view(
                &PartsView {
                    slim,
                    opened,
                    ..view(&list)
                },
                false,
                720.0,
                true,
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
            (every, pin)
        };
        let (every, pin) = glyph_of(&[0, 2], true);
        let (rect, kind) = every.expect("the slim panel has the button");
        let pin = pin.expect("pin");
        assert_eq!(rect.y, pin.y, "in the header, as on the Lanes panel");
        assert!(rect.x < pin.x, "before the pin");
        assert!(format!("{kind:?}").contains("Expand"));
        let (every, _) = glyph_of(&[2, 0, 1], true);
        assert!(format!("{:?}", every.unwrap().1).contains("Collapse"));
        assert!(glyph_of(&[], false).0.is_none(), "the whole panel has none");
    }

    #[test]
    fn the_header_s_buttons_are_square_pictures() {
        let list = parts(6);
        let layout = lay_out(&list, false, 720.0, 0.0);
        for hit in [
            PartsHit::Close,
            PartsHit::Slim,
            PartsHit::Pin,
            PartsHit::Timelines,
        ] {
            assert_eq!(click(&layout, hit), Some(hit));
            let (label, glyph, _) = button(&layout, hit);
            assert!(label.is_empty() && glyph.is_some(), "{hit:?}");
            let r = rect_of(&layout, hit);
            assert!((r.w - r.h).abs() < 0.01, "{hit:?} is square");
        }
    }

    #[test]
    fn with_timelines_a_row_has_its_timeline_under_its_name_and_keeps_its_buttons() {
        let busy = [[0.5; TIMELINE_BINS]; 40];
        for (count, slim) in [(4, false), (16, false), (40, false), (8, true)] {
            let list = parts(count);
            let layout = lay_out_view(
                &PartsView {
                    timelines: Some((&busy, 0.25)),
                    slim,
                    ..view(&list)
                },
                false,
                720.0,
                false,
            );
            let widgets = &layout.rows.widgets;
            let bars: Vec<usize> = (0..widgets.len())
                .filter(|&i| matches!(widgets[i].kind, Kind::Bars { .. }))
                .collect();
            assert_eq!(bars.len(), count, "{count} parts, slim {slim}");
            if !slim {
                assert_eq!(click(&layout, PartsHit::Solo(0)), Some(PartsHit::Solo(0)));
                assert_eq!(click(&layout, PartsHit::Mute(0)), Some(PartsHit::Mute(0)));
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
        // A list may hang past the card, and the panel then covers it.
        let listed = PartsLayout::new(
            &Text::debug(),
            (Scale::mouse(1.0), Locale::English),
            FRect::new(0.0, 0.0, 1280.0, 2000.0),
            &PartsView {
                list: Some(PartsList::PartLane(2)),
                ..view(&few)
            },
            true,
            0.0,
        );
        let popup = listed.list.as_ref().unwrap().rect;
        let (x, y) = (popup.x + 2.0, popup.y + popup.h - 2.0);
        assert!(listed.covers(x, y));
    }

    #[test]
    fn color_picker_offers_hsv_field_hue_bar_presets_and_default() {
        let list = parts(3);
        let picked_color = crate::color::PART_PALETTE[0];
        let (hue, sat, val) = crate::color::rgb_to_hsv(picked_color);
        let open = |custom: bool| ColorOpen {
            part: 1,
            hue,
            sat,
            val,
            color: picked_color,
            custom,
        };
        let default_layout = lay_out_view(
            &PartsView {
                color_open: Some(open(false)),
                ..view(&list)
            },
            false,
            720.0,
            false,
        );
        let picker = default_layout.picker.as_ref().expect("color picker opened");
        assert_eq!(picker.close, PartsHit::ColorClose);
        // SV field and hue bar are present and map coordinates accurately.
        let field = rect_of(&default_layout, PartsHit::ColorField(1));
        let (x, y) = center(field);
        assert_eq!(default_layout.hit(x, y), Some(PartsHit::ColorField(1)));
        let (s_mid, v_mid) = default_layout.color_field_at(x, y).expect("SV coords");
        assert!((s_mid - 0.5).abs() < 0.01 && (v_mid - 0.5).abs() < 0.01);
        let hue_bar = rect_of(&default_layout, PartsHit::ColorHue(1));
        let (x, y) = center(hue_bar);
        assert_eq!(default_layout.hit(x, y), Some(PartsHit::ColorHue(1)));
        let h_mid = default_layout.color_hue_at(x).expect("hue value");
        assert!((h_mid - 180.0).abs() < 1.0);
        // Every quick-pick preset color is offered as a swatch.
        for &rgb in &crate::color::PART_PALETTE {
            let hit = PartsHit::ColorPick {
                part: 1,
                color: Some(rgb),
            };
            assert_eq!(click(&default_layout, hit), Some(hit));
        }
        // Default button is disabled while the part already uses its automatic color.
        let default = PartsHit::ColorPick {
            part: 1,
            color: None,
        };
        assert!(find(&default_layout, default).is_none(), "Default disabled");
        // Clicking outside the picker returns ColorClose.
        assert_eq!(
            default_layout.hit(picker.rect.x - 10.0, picker.rect.y),
            Some(PartsHit::ColorClose)
        );
        // With a custom color, the Default button is clickable.
        let custom_layout = lay_out_view(
            &PartsView {
                color_open: Some(open(true)),
                ..view(&list)
            },
            false,
            720.0,
            false,
        );
        assert_eq!(click(&custom_layout, default), Some(default));
        // A list open at the same time wins: only one popup is ever open.
        let both = lay_out_view(
            &PartsView {
                color_open: Some(open(true)),
                list: Some(PartsList::PartLane(1)),
                ..view(&list)
            },
            false,
            720.0,
            false,
        );
        assert!(both.picker.is_none() && both.list.is_some());
    }
}
