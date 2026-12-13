//! The Parts panel: the song's configuration, a row per part with its Solo, its Mute and the lane
//! it is on.
//!
//! **The Lanes panel is where a song is played; this panel is where its parts are set up** (see
//! [the decision](../../../docs/decisions/interface.md#the-lanes-panel-is-where-a-song-is-played-parts-is-its-configuration)).
//! Each row has the part's number on a square in its color (a click picks the part out on the
//! screen, a right-click or a long press opens [its color picker](ColorOpen)), its light, its kind
//! picture, its name with a note after the part playing the sung line and a chord after the song's
//! chord part, its timeline under the name (G, or the View panel's switch), **Solo** and **Mute**, the part's own switches,
//! and its **lane chip**: the lane's letter badge while the part is on a lane, a dim "–" while it
//! is on none. A click on the chip opens [a list](PartsList::PartLane): *No lane*, then the lanes
//! by letter and name (a lane of chords or lyrics listed dimmed, since parts cannot go there), then
//! *New lane* with the letter it would take; see [the
//! decision](../../../docs/decisions/parts.md#a-part-goes-on-a-lane-or-on-none-and-the-lane-says-who-plays-it).
//! Under the parts are By channel, the song's [chord part](PartsList::ChordPart) as a list, and
//! Reset. The header holds Color by, whose [list](PartsList::Colors) picks how the notes are
//! colored, Slim and Close. The slim panel ends each row
//! in a "⋯" button, drawn as what the part sounds like, whose [list](PartsList::More) holds its Solo
//! and Mute.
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

use crate::color::{Rgb, Scheme, behind_text, mix, text_on};
use crate::lane::{LaneChoice, Letter, PutOn};
use crate::list_popup::{Lead, ListItem, ListPopup, badge, lay_badge};
use crate::pictures;
use crate::screen::{PartKind, PartLine, TIMELINE_BINS};
use crate::text::Text;
use crate::ui::{self, Align, Glyph, Kind, Layer, Scale, SidePanel, Size, Style, theme};
use crate::view::falling_fill;

/// What a click on the Parts panel hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartsHit {
    /// The header's close button.
    Close,
    /// The header's Color by: [its list](PartsList::Colors) of the color schemes opened under
    /// it, or closed again.
    ColorsOpen,
    /// An item of Color by's list: the notes colored so.
    Scheme(Scheme),
    /// The header's width button: the slim panel, or back to the whole one.
    Slim,
    /// A part's own Solo: while any part is soloed, only the soloed parts sound.
    Solo(usize),
    /// A part's own Mute.
    Mute(usize),
    /// A part's "⋯" in the slim panel: [its list](PartsList::More) of Solo and Mute opened under
    /// it, or closed again. A right-click or a long press on it turns the part's Solo on and off
    /// instead, which is the app's doing: the panel reports the one hit.
    More(usize),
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
    /// Every part back as the song opened.
    Reset,
}

/// The list open over the Parts panel, hung under the button that opened it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartsList {
    /// A part's lane chip's: *No lane*, each lane there is and *New lane*, answering
    /// [`PartsHit::PutPart`].
    PartLane(usize),
    /// The Chord part button's: Auto and each part that names chords, answering
    /// [`PartsHit::ChordPart`].
    ChordPart,
    /// A part's "⋯" in the slim panel: its Solo and Mute, each checked while on, answering
    /// [`PartsHit::Solo`] and [`PartsHit::Mute`].
    More(usize),
    /// The header's Color by: each color scheme, the one in use checked, answering
    /// [`PartsHit::Scheme`].
    Colors,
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
    /// "⋯" whose list holds its Solo and Mute, and Reset as a picture.
    pub slim: bool,
    /// How the notes are colored: checked in Color by's list.
    pub scheme: Scheme,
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

/// How tall everything under the rows is: the chord part and Reset.
fn foot_h(scale: Scale, view: &PartsView) -> f32 {
    let groups = usize::from(view.chord_part.is_some());
    groups as f32 * (group_h(scale) + group_gap(scale)) + reset_h(scale, view.slim)
}

impl PartsLayout {
    /// The panel's width, `slim` or not, in a window `width` pixels wide. It is the same in both
    /// densities, so the panel keeps its width as parts come and go.
    #[must_use]
    pub fn width(scale: Scale, (_, slim): (Density, bool), width: f32) -> f32 {
        let points = match (slim, scale.is_touch()) {
            (true, true) => 340.0,
            (true, false) => 270.0,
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
        let rows = view.parts.len() as f32 * (row_h(scale, density) + row_gap(scale, density));
        rows + scale.pt(8.0) - row_gap(scale, density) + foot_h(scale, view)
    }

    /// Lays out the panel at the right of `area`, beside the stage, scrolled down by `scroll`
    /// pixels.
    #[must_use]
    pub fn new(
        text: &Text,
        (scale, locale): (Scale, Locale),
        area: FRect,
        view: &PartsView,
        scroll: f32,
    ) -> Self {
        let s = scale;
        let words = crate::words::messages(locale);
        let density = Self::density(s, area.h, view);
        let width = Self::width(s, (density, view.slim), area.w);
        let panel = SidePanel::at_right(area, width, s, false);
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
        };
        for (index, part) in view.parts.iter().enumerate() {
            let rect = FRect::new(x, y, w, row_h(s, density));
            lay.row(
                &mut rows,
                (&mut kinds, &mut notes),
                rect,
                (index, part),
                view.cursor,
            );
            y += rect.h + row_gap(s, density);
        }
        // Under the rows, as they are seldom changed: the song's chord part, and Reset last. The
        // parts by channel are the View panel's.
        y += s.pt(8.0) - row_gap(s, density);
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
        let chrome = lay_out_header(text, (s, words), &panel, view);
        let body = panel.body;
        // A list hangs from its button, in the panel's column of the whole area.
        let column = FRect::new(panel.rect.x, area.y, panel.rect.w, area.h);
        let list = view.list.and_then(|open| {
            list_popup(text, (s, words), (&rows, &chrome, body, column), view, open)
        });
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

/// Lays out the panel's frame and header: its name, and as pictures Color by, the width and
/// Close.
fn lay_out_header(
    text: &Text,
    (s, words): (Scale, &Catalog),
    panel: &SidePanel,
    view: &PartsView,
) -> Layer<PartsHit> {
    let t = s.target();
    let mut chrome = Layer::new(s, crate::ui::THEME);
    let title = words.msg("frame-parts");
    let header = panel.header;
    // Set close together on a touch screen, so the name has room.
    let gap = SidePanel::button_gap(s);
    let buttons_w = 3.0f32.mul_add(t, 3.0 * gap);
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
    let next_x = right - gap - t;
    // How the notes are colored, the View panel's Colors one list away; lit while it is open.
    chrome.button(
        FRect::new(next_x, header.y, t, t),
        ("", Some(Glyph::Colors)),
        Style::Plain,
        view.list == Some(PartsList::Colors),
        PartsHit::ColorsOpen,
    );
    chrome
}

/// The items of Color by's list: each color scheme by its name, the one in use checked.
fn colors_items(words: &Catalog, view: &PartsView) -> Vec<ListItem<PartsHit>> {
    Scheme::ALL
        .iter()
        .map(|&scheme| {
            ListItem::item(scheme.label(words), PartsHit::Scheme(scheme))
                .checked(scheme == view.scheme)
        })
        .collect()
}

/// The items of part `part`'s "⋯" list: its Solo and Mute, each by its picture's words and
/// checked while on. `None` for a part there is not.
fn more_items(words: &Catalog, view: &PartsView, part: usize) -> Option<Vec<ListItem<PartsHit>>> {
    let line = view.parts.get(part)?;
    Some(vec![
        ListItem::item(words.msg("parts-solo"), PartsHit::Solo(part)).checked(line.solo),
        ListItem::item(words.msg("parts-mute"), PartsHit::Mute(part)).checked(line.muted),
    ])
}

/// The items of part `part`'s lane chip's list: *No lane* first, checked when the part is on
/// none; each lane taking parts, by its badge and label, checked when the part is on it (a
/// dedicated lane, of the song's chords or the lyrics, is left out); *New lane* led by [the lane
/// it would make](Lead::New), dimmed with six lanes or when
/// the part is alone on its lane already; and, when the song has a chord part to choose, a line
/// and then [*Set as chord part*](chord_part_item). `None` for a part there is not.
fn lane_items(words: &Catalog, view: &PartsView, part: usize) -> Option<Vec<ListItem<PartsHit>>> {
    let on = lane_of(view.parts.get(part)?);
    let put = |on| PartsHit::PutPart { part, on };
    let mut items: Vec<ListItem<PartsHit>> = Vec::with_capacity(view.lanes.len() + 2);
    items.push(ListItem::item(words.msg("parts-no-lane"), put(PutOn::None)).checked(on.is_none()));
    items.extend(
        view.lanes
            .iter()
            .filter(|lane| lane.takes_parts)
            .map(|lane| {
                ListItem::item(lane.label.clone(), put(PutOn::Lane(lane.letter)))
                    .lead(Lead::Badge(lane.letter))
                    .checked(on == Some(lane.letter))
            }),
    );
    let alone = on.is_some_and(|letter| {
        view.parts
            .iter()
            .enumerate()
            .all(|(other, line)| other == part || lane_of(line) != Some(letter))
    });
    let new = ListItem::item(words.msg("parts-new-lane"), put(PutOn::New))
        .enabled(view.free.is_some() && !alone);
    items.push(match view.free {
        Some(free) => new.lead(Lead::New(free)),
        None => new,
    });
    if let Some(choice) = view.chord_part {
        items.push(ListItem::separator());
        items.push(chord_part_item(words, choice, part, PartsHit::ChordPart));
    }
    Some(items)
}

/// *Set as chord part* for part `part` in a lane chip's list, the Parts panel's or the Lanes
/// panel's, answering `hit`: checked while the part is `choice`'s chosen one, when a click on it
/// goes back to Auto (`hit(None)`), and dimmed for a part that names no chords.
pub(crate) fn chord_part_item<H>(
    words: &Catalog,
    choice: &ChordPartChoice,
    part: usize,
    hit: impl Fn(Option<usize>) -> H,
) -> ListItem<H> {
    let chosen = choice.chosen == Some(part);
    let names_chords = choice.choices.iter().any(|(p, _)| *p == Some(part));
    ListItem::item(
        words.msg("parts-set-chord-part"),
        hit((!chosen).then_some(part)),
    )
    .checked(chosen)
    .enabled(chosen || names_chords)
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

/// Lays the list `open` out under the button that opens it, found in `rows` (or in the header,
/// `chrome`, for Color by's), kept inside `within`: `None` while a row's button is scrolled out
/// of `body`, or the list has nothing to show.
fn list_popup(
    text: &Text,
    (s, words): (Scale, &Catalog),
    (rows, chrome, body, within): (&Layer<PartsHit>, &Layer<PartsHit>, FRect, FRect),
    view: &PartsView,
    open: PartsList,
) -> Option<ListPopup<PartsHit>> {
    if open == PartsList::Colors {
        let anchor = chrome
            .widgets
            .iter()
            .find(|w| w.hit == Some(PartsHit::ColorsOpen))
            .map(|w| w.rect)?;
        return Some(ListPopup::new(
            text,
            s,
            anchor,
            within,
            &colors_items(words, view),
            PartsHit::ListClose,
            view.list_scroll,
        ));
    }
    let (anchor_hit, items) = match open {
        PartsList::Colors => return None,
        PartsList::PartLane(part) => (PartsHit::Lane(part), lane_items(words, view, part)?),
        PartsList::More(part) => (PartsHit::More(part), more_items(words, view, part)?),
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
    /// The slim panel: the lane chip and the "⋯" on every row, Solo and Mute in its list.
    slim: bool,
}

/// How the slim row's "⋯" is drawn, saying what the part sounds like now: lit while soloed, in
/// the color of a part off while muted, plain otherwise.
fn sound_face(part: &PartLine) -> (Style, bool) {
    if part.solo {
        (Style::Mini, true)
    } else if part.muted {
        (Style::SegmentTint(theme::OFF), true)
    } else {
        (Style::Mini, false)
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
        // From the right of the name's line: in the slim panel a "⋯" drawn as what the part
        // sounds like, whose list holds its Solo and Mute; the lane chip on every row, so the
        // names line up; and in the compact layout Solo and Mute before it.
        let mut right = line.x + line.w;
        if self.slim {
            let (style, on) = sound_face(part);
            layer.button(
                FRect::new(right - ch, control_y, ch, ch),
                ("", Some(Glyph::More)),
                style,
                on,
                PartsHit::More(index),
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
        if !self.slim && d == Density::Full {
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

    /// Lays out part `index`'s name's line, `line`, from its left up to `right`: its number,
    /// light, kind, timeline when shown, name and marks.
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
        if let Some(timelines) = self.timelines {
            timeline(
                layer,
                s,
                (
                    FRect::new(left, line.y, (right - left).max(0.0), line.h),
                    ink,
                ),
                timelines,
                (index, part),
            );
        }
        let name = ui::fit(self.text.small(), &part.name, name_w);
        let name_row = FRect::new(left, line.y, name_w, line.h);
        layer.label(name_row, &name, Size::Small, ink, Align::Left);
        if part.off_lane {
            ui::strike(layer, self.text, name_row, &name);
        }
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

/// The color of the mark across a timeline drawn on `ground`: the hit line's green
/// ([`theme::NOW`]), but faint, as bright as a gray little more than halfway to the text. A gray
/// read as the text it stands beside; the hit line's full green was too loud for a panel.
pub(crate) fn mark_color(ground: Rgb) -> Rgb {
    mix(ground, theme::NOW, 0.55)
}

/// Lays out part `index`'s timeline across `line`, under its name, which is drawn over it in
/// `ink`: the bars in the color the part's notes fall in (dimmer for a part muted), with the mark
/// across them at `at` of `all`'s `(bins, at)`. The Parts panel and the Lanes panel both draw it,
/// so a part's row reads the same on either. Before the song starts there is no mark: at the
/// timeline's left end it would stand just before the name, where it reads as a text cursor.
pub(crate) fn timeline<H: Copy>(
    layer: &mut Layer<H>,
    s: Scale,
    (line, ink): (FRect, Rgb),
    (all, at): (&[[f32; TIMELINE_BINS]], f32),
    (index, part): (usize, &PartLine),
) {
    // Low in the line, the tallest bar under the top of the name's letters.
    let inset = s.pt(3.0);
    let h = (line.h - 2.0 * inset) * 0.7;
    let bins = all.get(index).copied().unwrap_or([0.0; TIMELINE_BINS]);
    // A part with no color of its own keeps a faint gray, out of the name's way.
    let color = match (part.color.map(falling_fill), part.muted) {
        (Some(fill), false) => fill,
        (Some(fill), true) => mix(theme::STAGE, fill, 0.5),
        (None, false) => mix(theme::STAGE, theme::DIM, 0.28),
        (None, true) => mix(theme::STAGE, theme::DIM, 0.14),
    };
    // The name is drawn over the bars, so the color is dimmed toward the panel until the name
    // reads over it: a pale part color, mint or peach, would swallow the letters.
    let color = behind_text(color, theme::STAGE, ink);
    layer.push(
        FRect::new(line.x, line.y + line.h - inset - h, line.w, h),
        Kind::Bars {
            heights: bins.to_vec(),
            color,
            mark: (at > 0.0).then_some((at, mark_color(theme::STAGE))),
        },
        None,
    );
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

    /// Lane A of notes, named; B of the song's chords, a dedicated lane; C of notes, unnamed.
    static LANES: LazyLock<Vec<LaneChoice>> = LazyLock::new(|| {
        vec![
            LaneChoice {
                letter: letter(0),
                name: "Right hand".into(),
                shows: LaneShows::Notes,
                takes_parts: true,
                label: "Right hand".into(),
            },
            LaneChoice {
                letter: letter(1),
                name: String::new(),
                shows: LaneShows::Chords,
                takes_parts: false,
                label: "Chart · Keys".into(),
            },
            LaneChoice {
                letter: letter(2),
                name: String::new(),
                shows: LaneShows::Notes,
                takes_parts: true,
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
            chord_part: Some(&CHORDS),
            list: None,
            list_scroll: 0.0,
            color_open: None,
            timelines: None,
            slim: false,
            scheme: Scheme::PitchClass,
        }
    }

    fn scale(touch: bool) -> Scale {
        if touch {
            Scale::touch(1.0)
        } else {
            Scale::mouse(1.0)
        }
    }

    fn lay_out_view(view: &PartsView, touch: bool, height: f32) -> PartsLayout {
        PartsLayout::new(
            &Text::debug(),
            (scale(touch), Locale::English),
            FRect::new(0.0, 0.0, 1280.0, height),
            view,
            0.0,
        )
    }

    fn lay_out(parts: &[PartLine], touch: bool, height: f32, scroll: f32) -> PartsLayout {
        PartsLayout::new(
            &Text::debug(),
            (scale(touch), Locale::English),
            FRect::new(0.0, 0.0, 1280.0, height),
            &view(parts),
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
                0.0,
            ))
        };
        for locale in Locale::ALL.iter().copied() {
            let (touch, mouse) = (room(true, locale), room(false, locale));
            // The name whole on either, or the touch screen's as roomy as the mouse's.
            let name = Text::debug().width(&crate::words::messages(locale).msg("frame-parts"));
            assert!(
                touch >= mouse - 0.01 || touch >= name,
                "{locale:?}: {touch} < {mouse}"
            );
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
        // Its name is struck through in the cross's red too; no other name is.
        let strikes: Vec<FRect> = layout
            .rows
            .widgets
            .iter()
            .filter(|w| matches!(w.kind, Kind::Fill { color, .. } if color == theme::OFF))
            .map(|w| w.rect)
            .collect();
        let name_y = |i: usize| {
            layout
                .rows
                .widgets
                .iter()
                .find(|w| matches!(&w.kind, Kind::Label { text, .. } if *text == list[i].name))
                .map(|w| w.rect)
                .expect("the part's name")
        };
        assert_eq!(strikes.len(), 1, "{strikes:?}");
        let name = name_y(2);
        assert!(strikes[0].y > name.y && strikes[0].y < name.y + name.h);
        assert!((strikes[0].x - name.x).abs() < 0.5);
    }

    #[test]
    fn the_chip_s_list_offers_no_lane_the_lanes_and_new_lane() {
        let list = parts(4);
        let open = |part: usize| {
            lay_out_view(
                &PartsView {
                    list: Some(PartsList::PartLane(part)),
                    ..view(&list)
                },
                false,
                720.0,
            )
        };
        // Part 0 is on no lane.
        let layout = open(0);
        assert_eq!(
            list_items(&layout),
            vec![
                ("No lane".to_owned(), put(0, PutOn::None), true),
                (
                    "Right hand".to_owned(),
                    put(0, PutOn::Lane(letter(0))),
                    false
                ),
                ("Notes".to_owned(), put(0, PutOn::Lane(letter(2))), false),
                ("New lane".to_owned(), put(0, PutOn::New), false),
                ("Set as chord part".to_owned(), None, false),
            ],
            "No lane first and checked, the song's chords left out as they take no part, and a part \
             naming no chords cannot be the chord part"
        );
        // A line sets it apart from the lanes.
        let raw = lane_items(crate::words::messages(Locale::English), &view(&parts(4)), 0).unwrap();
        assert!(matches!(raw[raw.len() - 2], ListItem::Separator));
        // Set as chord part: a part naming chords becomes it; the one chosen is checked, and a
        // click on it goes back to Auto.
        let last = |part: usize| {
            list_items(&lay_out_view(
                &PartsView {
                    list: Some(PartsList::PartLane(part)),
                    ..view(&parts(6))
                },
                false,
                720.0,
            ))
            .pop()
            .unwrap()
        };
        assert_eq!(
            last(5),
            (
                "Set as chord part".to_owned(),
                Some(PartsHit::ChordPart(Some(5))),
                false
            )
        );
        assert_eq!(
            last(3),
            (
                "Set as chord part".to_owned(),
                Some(PartsHit::ChordPart(None)),
                true
            )
        );
        // Every lane taking parts leads with its badge, A and C (B, the song's chords, is left
        // out); New lane with an outline of D's in its color and a plus, no letter, so it is not
        // read as a lane there is.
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
        assert_eq!(badges, ["A", "C", "+"]);
        let d = letter(3).color();
        let popup = &layout.list.as_ref().unwrap().layer.widgets;
        assert!(
            popup
                .iter()
                .any(|w| matches!(w.kind, Kind::Outline { color, .. } if color == d))
        );
        assert!(popup.iter().any(|w| matches!(
            w.kind,
            Kind::Label { ref text, color, .. } if text == "+" && color == d
        )));
        // A part on a lane: that lane checked.
        let items = list_items(&open(2));
        assert_eq!(
            items[2],
            ("Notes".to_owned(), put(2, PutOn::Lane(letter(2))), true)
        );
        assert!(!items[0].2, "No lane unchecked");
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
            );
            list_items(&layout)
                .into_iter()
                .find(|item| item.0 == "New lane")
                .unwrap()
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
        assert_eq!(
            letters,
            LANES.iter().filter(|l| l.takes_parts).count(),
            "only the badges of the lanes taking parts"
        );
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
        );
        assert!(find(&none, PartsHit::ChordPartOpen).is_none());
    }

    #[test]
    fn the_foot_is_the_chord_part_then_reset() {
        let list = parts(6);
        let layout = lay_out(&list, false, 720.0, 0.0);
        let last_row = rect_of(&layout, PartsHit::Select(5));
        let chord = rect_of(&layout, PartsHit::ChordPartOpen);
        let reset = rect_of(&layout, PartsHit::Reset);
        assert!(last_row.y + last_row.h <= chord.y);
        assert!(chord.y + chord.h <= reset.y);
        // By channel is the View panel's, not here.
        assert!(!format!("{:?}", layout.rows.widgets).contains("By channel"));
        for hit in [PartsHit::ChordPartOpen, PartsHit::Reset] {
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
                ..view(&list)
            },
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
                    list_scroll,
                    ..view(&list)
                },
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
    fn the_slim_row_ends_in_more_drawn_as_its_sound() {
        let mut list = parts(4);
        list[0].solo = true;
        let slim = PartsView {
            slim: true,
            ..view(&list)
        };
        let shut = lay_out_view(&slim, true, 1180.0);
        let more = PartsHit::More(1);
        assert_eq!(click(&shut, more), Some(more), "the button opens its list");
        let chip = rect_of(&shut, PartsHit::Lane(1));
        assert!(
            chip.x + chip.w <= rect_of(&shut, more).x,
            "the chip is left of it"
        );
        // Three dots, lit while soloed and tinted while muted, so the row still says how the part
        // sounds: soloed, muted (part 1 of `parts`), or heard.
        for part in 0..3 {
            assert_eq!(button(&shut, PartsHit::More(part)).1, Some(Glyph::More));
        }
        assert!(button(&shut, PartsHit::More(0)).2, "soloed: lit");
        assert!(button(&shut, PartsHit::More(1)).2, "muted: lit");
        assert!(!button(&shut, PartsHit::More(2)).2, "heard: plain");
        // Nothing opens in the row: no chevron, no Solo or Mute of its own, and
        // the header has no Open every.
        assert_eq!(
            shut.rows
                .widgets
                .iter()
                .filter(|w| w.hit == Some(more))
                .count(),
            1
        );
        for hit in [PartsHit::Solo(1), PartsHit::Mute(1)] {
            assert!(find(&shut, hit).is_none(), "{hit:?}");
        }
        assert!(!format!("{:?}", shut.chrome.widgets).contains("Expand"));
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
    fn the_slim_row_s_more_lists_its_solo_and_mute() {
        let list = parts(6);
        for touch in [false, true] {
            let layout = lay_out_view(
                &PartsView {
                    slim: true,
                    list: Some(PartsList::More(1)),
                    ..view(&list)
                },
                touch,
                720.0,
            );
            // Part 1 is muted and not soloed.
            assert_eq!(
                list_items(&layout),
                vec![
                    ("Solo".to_owned(), Some(PartsHit::Solo(1)), false),
                    ("Mute".to_owned(), Some(PartsHit::Mute(1)), true),
                ],
                "touch {touch}"
            );
            for hit in [PartsHit::Solo(1), PartsHit::Mute(1)] {
                assert_eq!(click(&layout, hit), Some(hit));
            }
            // Hung from its button, and every row as tall as the others: nothing unfolds.
            let more = rect_of(&layout, PartsHit::More(1));
            let popup = layout.list.as_ref().unwrap().rect;
            assert!(popup.y >= more.y + more.h || popup.y + popup.h <= more.y);
            let h = rect_of(&layout, PartsHit::Select(0)).h;
            assert!(
                (0..list.len()).all(|i| (rect_of(&layout, PartsHit::Select(i)).h - h).abs() < 0.01)
            );
            // The foot: the chord part, and Reset as a picture as low as the rows' buttons.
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
    fn color_by_lists_the_schemes_under_the_header_the_one_in_use_checked() {
        let list = parts(6);
        let closed = lay_out(&list, false, 720.0, 0.0);
        assert!(!button(&closed, PartsHit::ColorsOpen).2);
        let open = lay_out_view(
            &PartsView {
                list: Some(PartsList::Colors),
                scheme: Scheme::Part,
                ..view(&list)
            },
            false,
            720.0,
        );
        assert!(button(&open, PartsHit::ColorsOpen).2, "lit while open");
        let words = crate::words::messages(Locale::English);
        assert_eq!(
            list_items(&open),
            Scheme::ALL
                .iter()
                .map(|&scheme| (
                    scheme.label(words),
                    Some(PartsHit::Scheme(scheme)),
                    scheme == Scheme::Part
                ))
                .collect::<Vec<_>>(),
            "every scheme, in order, the one in use checked"
        );
        let popup = open.list.as_ref().expect("the list hangs from the header");
        let anchor = rect_of(&open, PartsHit::ColorsOpen);
        assert!(
            popup.rect.y >= anchor.y + anchor.h - 0.5,
            "under its button"
        );
    }

    #[test]
    fn the_header_s_buttons_are_square_pictures() {
        let list = parts(6);
        let layout = lay_out(&list, false, 720.0, 0.0);
        for hit in [PartsHit::Close, PartsHit::Slim, PartsHit::ColorsOpen] {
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
                    !matches!(w.hit, Some(PartsHit::Select(_) | PartsHit::More(_)))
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
    fn a_timeline_has_its_green_mark_only_once_the_song_starts() {
        let busy = [[0.5; TIMELINE_BINS]; 4];
        let list = parts(4);
        let marks = |at: f32| -> Vec<Option<(f32, Rgb)>> {
            let layout = lay_out_view(
                &PartsView {
                    timelines: Some((&busy, at)),
                    ..view(&list)
                },
                false,
                720.0,
            );
            layout
                .rows
                .widgets
                .iter()
                .filter_map(|w| match &w.kind {
                    Kind::Bars { mark, .. } => Some(*mark),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(marks(0.0), vec![None; 4], "at the start, no mark");
        assert_eq!(
            marks(0.25),
            vec![Some((0.25, mark_color(theme::STAGE))); 4],
            "once playing, the mark, in a faint green"
        );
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
        );
        assert!(both.picker.is_none() && both.list.is_some());
    }
}
