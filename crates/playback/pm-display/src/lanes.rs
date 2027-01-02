//! The Lanes panel: where a song is played. A card per lane, lettered A to F, then *New lane*,
//! then the parts on no lane under *Not on a lane*; see [the
//! decision](../../../docs/decisions/interface.md#the-lanes-panel-is-where-a-song-is-played-parts-is-its-configuration).
//!
//! A card has a stripe in its letter's color, a chevron, the letter's [badge], the lane's name,
//! a badge saying what it shows that opens its settings, and I play, Solo and Hide (a lane of
//! chords or lyrics, which makes no sound, has Hide alone). A dedicated lane, of the song's chords
//! or of the lyrics ([`LaneLine::dedicated`]), takes no part: it has no +, no lane chip lists it,
//! its settings have no *Shows*, and its header bears the picture of what it shows. A lane of
//! notes unfolds into the parts on it, each with its lane chip, and *Add a part*. Every choice of
//! a named value opens a [`ListPopup`] under the button that asked for it ([`LanesList`]).
//!
//! [`LanesLayout::new`] lays it out with no drawing, so a click is found from the layout that
//! draws it. [`LanesLayout::sheet`] lays it out as a compact screen's sheet: over the notes as
//! wide as a phone ([`Sheet::MOST_PT`]), its header the name and Close alone, no Rename (a compact
//! screen names no lanes), and a *Shape* button beside *New lane* ([`LanesSheet`]);
//! see [the
//! decision](../../../docs/decisions/interface.md#pockets-lanes-follow-the-full-apps-one-lanes-dialog-up-to-three-lanes-in-a-shape).

use pm_song::KeySignature;
use sdl3::render::{FRect, WindowCanvas};
use sm_locale::{Catalog, Locale};

use crate::chord_lane::LaneBass;
use crate::color::{Rgb, text_on};
use crate::described::{DescribedLane, DescribedLaneSetting, DescribedOption, LanesDescription};
use crate::frame::PanelId;
use crate::fretted::{LaneCapo, LaneInstrument};
use crate::lane::{ChordsFrom, LaneChoice, LaneShows, Letter, PutOn};
use crate::list_popup::{Lead, ListItem, ListPopup, SHAPE_ASPECT, badge, lay_shape, new_badge};
use crate::panels::Sheet;
use crate::parts::{ChordPartChoice, chord_part_item, timeline};
use crate::pictures;
use crate::screen::{PartKind, PartLine, TIMELINE_BINS};
use crate::staff_lane::LaneClef;
use crate::text::Text;
use crate::ui::{self, Align, Glyph, Kind, Layer, Mode, Scale, SidePanel, Size, Style, theme};
use crate::view::falling_fill;
use crate::view::{LaneDrums, LaneSimplify};

/// The color of the note marking the part that plays the sung line, and of the lyrics' square.
const NOTE_INK: Rgb = (240, 150, 200);

/// The picture and the square's color standing for what a lane of chords or lyrics shows, where a
/// part has its number; `None` for notes, whose parts have their own.
fn shows_mark(shows: LaneShows) -> Option<(Glyph, Rgb)> {
    match shows {
        LaneShows::Notes => None,
        LaneShows::Chords => Some((Glyph::Chords, crate::color_guide::CHORD_BLUE)),
        LaneShows::Lyrics => Some((Glyph::Lyrics, NOTE_INK)),
    }
}

/// [`shows_mark`] as a list's lead.
fn shows_lead(shows: LaneShows) -> Lead {
    shows_mark(shows).map_or(Lead::None, |(glyph, color)| Lead::Glyph { glyph, color })
}

/// The list open over the Lanes panel, if any: which button opened it, and so what it holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanesList {
    /// A lane's settings, from the badge saying what it shows: a row per setting, then Rename and
    /// Remove lane.
    Settings(Letter),
    /// One of a lane's settings' values, opened from its row of [`LanesList::Settings`].
    Setting(Letter, LaneSetting),
    /// The parts not on this lane, from its *Add a part*.
    AddPart(Letter),
    /// The other lanes, from a lane's letter badge: one picked swaps letters with it.
    Letter(Letter),
    /// *New lane*'s list: the song's parts, then Chords, then Lyrics.
    NewLane,
    /// A part's lane chip's list: *No lane*, the lanes and *New lane*.
    PartLane(usize),
}

/// One of a lane's settings, a row of its settings list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LaneSetting {
    /// What it shows: notes, chords or lyrics.
    Shows,
    /// Where a lane of chords takes them from.
    From,
    /// What a lane is drawn as: a lane of chords' keys, strings, staff or names; a lane of
    /// notes' keys or staff.
    Drawn,
    /// Whether a lane of chords on keys or a staff shows a slash chord's bass.
    Bass,
    /// The clef of a lane on a staff, of chords or of notes.
    Clef,
    /// The capo of a lane of chords on strings or as names, or of the lyrics.
    Capo,
    /// How a lane of notes with a drum part on it splits its hits: by sound or by drum.
    Drums,
    /// Whether a lane of notes draws them simplified: repeats merged, one octave.
    Simplify,
}

/// A lane as the Lanes panel shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaneLine {
    /// Its letter: its badge, its stripe's color, and what its hits name it by.
    pub letter: Letter,
    /// The name the player gave it (or what is typed while renaming); empty when unnamed.
    pub name: String,
    /// What it is called while unnamed, in the app's language: its one part's name; with more,
    /// their family, or their two joined by "+"; empty for a lane with no part, or with parts of
    /// more than two families.
    pub default_name: String,
    /// Whether its name is being typed.
    pub naming: bool,
    /// What it shows.
    pub shows: LaneShows,
    /// Where it takes its chords from, showing chords.
    pub from: ChordsFrom,
    /// What it is drawn as: showing chords, any [`LaneInstrument`]; showing notes, keys or a
    /// staff ([`LaneInstrument::for_notes`]).
    pub drawn: LaneInstrument,
    /// Whether it shows a slash chord's bass, showing chords on keys or a staff.
    pub bass: LaneBass,
    /// Its clef, on a staff; the grand staff only showing notes.
    pub clef: LaneClef,
    /// Its capo, on a lane of chords drawn on strings or as names, and on the lyrics' lane.
    pub capo: LaneCapo,
    /// How it splits its hits, as a lane of drums.
    pub drums: LaneDrums,
    /// Whether it draws its notes simplified, as a lane of notes.
    pub simplify: LaneSimplify,
    /// Whether the player plays its parts: they fall and are not heard.
    pub i_play: bool,
    /// Whether its parts are soloed.
    pub solo: bool,
    /// Whether it is hidden on the stage, kept but not drawn.
    pub hidden: bool,
    /// Its hourglass beside the badge, while wait mode is on and it can wait: lit (`true`) on
    /// the wait lane, dim on the others, where a click makes it the wait lane. `None` draws none.
    pub wait: Option<bool>,
    /// The parts on it, by number from 0, in order.
    pub parts: Vec<usize>,
}

impl LaneLine {
    /// What the lane is called: the name the player gave it, else
    /// [its default name](LaneLine::default_name); empty for neither.
    #[must_use]
    pub fn called(&self) -> &str {
        if self.name.is_empty() {
            &self.default_name
        } else {
            &self.name
        }
    }

    /// Whether parts go on it: a lane of notes, or of chords drawing its parts'
    /// ([`LaneShows::takes_parts`]).
    #[must_use]
    pub fn takes_parts(&self) -> bool {
        self.shows.takes_parts(!self.parts.is_empty())
    }

    /// Whether it is a dedicated lane, of the song's chords or of the lyrics: it takes no part,
    /// and what it shows cannot change ([`LaneShows::dedicated`]).
    #[must_use]
    pub fn dedicated(&self) -> bool {
        !self.takes_parts()
    }

    /// The lane as a list of lanes names it in `locale`, for the Parts panel's lane chips: its
    /// name, else its default name, else what it shows, as the Lanes panel's own lists say.
    #[must_use]
    pub fn choice(&self, locale: Locale) -> LaneChoice {
        LaneChoice {
            letter: self.letter,
            name: self.name.clone(),
            shows: self.shows,
            takes_parts: self.takes_parts(),
            label: lane_label(crate::words::messages(locale), self),
        }
    }
}

/// What the Lanes panel shows.
#[derive(Debug, Clone, Copy)]
pub struct LanesView<'a> {
    /// The lanes there are, by letter.
    pub lanes: &'a [LaneLine],
    /// Every part of the song, by number from 0. A part is on lane
    /// `Letter::from_index(lane)` while `played`, and on none otherwise.
    pub parts: &'a [PartLine],
    /// The part the cursor is on, if any.
    pub cursor: Option<usize>,
    /// The lanes whose parts are shown, unfolded.
    pub opened: &'a [Letter],
    /// The slim panel (the header's width button): narrower, its switches pictures alone.
    pub slim: bool,
    /// The list open over the panel, if any.
    pub list: Option<LanesList>,
    /// How far the open list is scrolled, in pixels.
    pub list_scroll: f32,
    /// The letter a new lane takes; `None` with six lanes.
    pub free: Option<Letter>,
    /// Whether the song has a chord chart, for a lane of chords to take its chords from.
    pub has_chart: bool,
    /// Whether the song has lyrics, for a lane to show them.
    pub has_lyrics: bool,
    /// The lane showing the lyrics, if one does: there is one at most.
    pub lyrics_taken: Option<Letter>,
    /// Whether the lanes are being arranged on the Stage: the header's Arrange is lit.
    pub arranging: bool,
    /// The lane whose Remove lane was clicked once and waits for the second click that confirms
    /// it: its row asks "Sure?".
    pub remove_armed: Option<Letter>,
    /// Each part's timeline, by part number, and how far into the song the mark across them
    /// stands, drawn under the parts' names as the Parts panel draws them; `None` draws none.
    pub timelines: Option<(&'a [[f32; TIMELINE_BINS]], f32)>,
    /// Whether the panel is being edited (the header's Edit, lit): each lane's *Add a part*,
    /// *New lane* and the parts on no lane show. Off, the panel shows the lanes and their parts
    /// alone; with no lane yet it is edited whatever this says, as there is nothing else to do.
    pub editing: bool,
    /// The key the song starts in, as it sounds, for a lane's capo to name the key it is played
    /// in; `None` where it is not known.
    pub key: Option<KeySignature>,
    /// The song's chord part, for a part's lane chip list to end in *Set as chord part*; `None`
    /// for a song with no part that names chords.
    pub chord_part: Option<&'a ChordPartChoice>,
}

/// What a click on the Lanes panel hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanesHit {
    /// The header's close button.
    Close,
    /// The header's width button: the slim panel, or back to the whole one.
    Slim,
    /// Unfold every lane of notes, or fold every one once all are open.
    OpenEvery,
    /// The header's Edit: show *Add a part*, *New lane* and the parts on no lane, or hide them.
    Edit,
    /// The song's views, the picture among the header's buttons.
    Views,
    /// The header's Arrange: arrange the lanes' boxes on the Stage, or stop. Only with two
    /// lanes or more, or while arranging. On the compact sheet ([`LanesLayout::sheet`]), the
    /// *Shape* button beside *New lane*: opens or closes the list of shapes, which the sheet keeps.
    Arrange,
    /// A lane's header: shows its parts, or folds them away.
    ToggleOpen(Letter),
    /// A lane's I play switch: its parts fall and are not heard, the player plays them.
    IPlay(Letter),
    /// A lane's Solo switch.
    Solo(Letter),
    /// A lane's Hide switch: kept, but not drawn on the stage.
    Hide(Letter),
    /// A lane's dim hourglass, while wait mode is on: it becomes the lane the song waits on.
    Wait(Letter),
    /// A lane's badge saying what it shows: opens or closes [`LanesList::Settings`].
    Settings(Letter),
    /// A row of a lane's settings list: opens that setting's values in its place.
    Setting(Letter, LaneSetting),
    /// What a lane shows, picked.
    Shows(Letter, LaneShows),
    /// Where a lane of chords takes them from, picked.
    From(Letter, ChordsFrom),
    /// What a lane is drawn as, picked.
    Drawn(Letter, LaneInstrument),
    /// Whether a lane of chords shows a slash chord's bass, picked.
    Bass(Letter, LaneBass),
    /// A lane's clef on a staff, picked.
    Clef(Letter, LaneClef),
    /// A lane's capo, picked.
    Capo(Letter, LaneCapo),
    /// How a lane of drums splits its hits, picked.
    Drums(Letter, LaneDrums),
    /// Whether a lane of notes draws them simplified, picked.
    Simplify(Letter, LaneSimplify),
    /// Start renaming a lane.
    Rename(Letter),
    /// Remove a lane; its parts, if it holds notes, go on no lane.
    Remove(Letter),
    /// A lane's +, while editing: opens or closes [`LanesList::AddPart`].
    AddPart(Letter),
    /// A lane's letter badge, with another lane to swap with: opens or closes
    /// [`LanesList::Letter`].
    Letter(Letter),
    /// An item of [`LanesList::Letter`]: the two lanes swap letters, each taking the other's
    /// place and keeping its settings and parts.
    SwapLetters(Letter, Letter),
    /// *New lane*: opens or closes [`LanesList::NewLane`].
    NewLane,
    /// An item of *New lane*'s list: what the new lane is made with.
    NewLaneWith(NewLaneOf),
    /// A part's lane chip: opens or closes [`LanesList::PartLane`].
    PartLane(usize),
    /// *Set as chord part* in a part's lane chip list: that part, or `None` for Auto again.
    ChordPart(Option<usize>),
    /// An item of a chip's list or of *Add a part*'s: `part` goes `on` there.
    PutPart {
        /// The part, by number from 0.
        part: usize,
        /// Where it goes.
        on: PutOn,
    },
    /// Anywhere off an open list: closes it and does nothing more.
    ListClose,
    /// A part's number: spotlights and selects it.
    PartNumber(usize),
    /// Anywhere else on a part's row: selects it.
    PartSelect(usize),
}

/// What a new lane is made with, from *New lane*'s list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NewLaneOf {
    /// A lane of notes with this part alone on it, by number from 0.
    Part(usize),
    /// A lane of chords.
    Chords,
    /// The lane of lyrics.
    Lyrics,
}

/// What the compact sheet has that the side panel does not: see [`LanesLayout::sheet`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LanesSheet {
    /// The shape the lanes stand in, as the screen stands them now, in unit boxes
    /// ([`crate::Layout::picture`]): drawn on the *Shape* button beside *New lane*. `None` leaves
    /// the button out, as with fewer than two lanes there is no shape to choose.
    pub shape: Option<Vec<(Letter, FRect)>>,
    /// Whether the list of shapes is open, hung from the button: the button is lit.
    pub shapes_open: bool,
}

/// Where the panel is laid out: the side panel of the whole layout, or a compact screen's sheet.
#[derive(Debug, Clone, Copy)]
enum Host<'a> {
    /// The full app's panel, beside the stage.
    Panel,
    /// A compact screen's sheet over the notes.
    Sheet(&'a LanesSheet),
}

/// The Lanes panel laid out.
#[derive(Debug, Clone)]
pub struct LanesLayout {
    /// The panel's frame and header, drawn unclipped.
    pub chrome: Layer<LanesHit>,
    /// The cards, *New lane* and the parts on no lane, drawn clipped to [`LanesLayout::body`].
    pub rows: Layer<LanesHit>,
    /// The list open over the panel, hung from the button that opened it.
    pub list: Option<ListPopup<LanesHit>>,
    /// Where the panel lies.
    pub panel: SidePanel,
    /// Where the rows show.
    pub body: FRect,
    /// How tall the rows are together.
    pub content_h: f32,
    /// Each part's kind picture, where it is drawn.
    kinds: Vec<(FRect, PartKind)>,
    /// The note after the name of the part that plays the sung line.
    notes: Vec<FRect>,
    /// The compact sheet's *Shape* button, where it is laid out ([`LanesSheet::shape`]): the list
    /// of shapes hangs from it.
    pub shape_button: Option<FRect>,
}

/// Whether every lane of notes in `view` is unfolded, and there is at least one.
#[must_use]
pub fn all_lanes_opened(view: &LanesView) -> bool {
    let mut notes = view
        .lanes
        .iter()
        .filter(|l| l.shows.holds_parts())
        .peekable();
    notes.peek().is_some() && notes.all(|l| view.opened.contains(&l.letter))
}

/// The lane `part` is on, if any.
fn on_lane(part: &PartLine) -> Option<Letter> {
    part.played
        .then(|| Letter::from_index(usize::from(part.lane)))
        .flatten()
}

/// Whether `view` shows what makes and fills lanes: being edited, or with no lane yet.
fn editing(view: &LanesView) -> bool {
    view.editing || view.lanes.is_empty()
}

/// What no lane shows that one could, listed under the parts on no lane: the chords while no lane
/// shows them, and the lyrics, for a song with lyrics, while no lane shows them.
fn unshown(view: &LanesView) -> Vec<LaneShows> {
    let mut unshown = Vec::new();
    // The song's chords: a lane of chords with parts shows its parts' chords instead.
    if !view
        .lanes
        .iter()
        .any(|l| l.shows == LaneShows::Chords && l.parts.is_empty())
    {
        unshown.push(LaneShows::Chords);
    }
    if view.has_lyrics && view.lyrics_taken.is_none() {
        unshown.push(LaneShows::Lyrics);
    }
    unshown
}

/// Whether part `index` is alone on its lane, so a new lane would only move it.
fn alone(view: &LanesView, index: usize) -> bool {
    view.parts
        .get(index)
        .and_then(on_lane)
        .is_some_and(|on| view.parts.iter().filter(|p| on_lane(p) == Some(on)).count() == 1)
}

/// The fill of part `part`'s number square: the color its notes fall in, as the Parts screen
/// draws it.
fn swatch(part: &PartLine) -> Rgb {
    part.color.map_or(theme::RAISED, falling_fill)
}

/// Height of a lane card's header.
fn header_row_h(scale: Scale) -> f32 {
    if scale.mode == Mode::Mouse {
        scale.pt(38.0)
    } else {
        scale.target() + scale.pt(6.0)
    }
}

/// Where a card's letter badge stands in a header at `header`: after the chevron's room, centered
/// on the header. The parts of an unfolded lane start where it ends, so they read as the lane's.
fn badge_spot(scale: Scale, header: FRect) -> FRect {
    let left = header.x + scale.pt(14.0) + scale.pt(14.0).min(header.h) + scale.pt(6.0);
    let side = scale.pt(24.0).min(header.h - scale.pt(8.0));
    FRect::new(left, header.y + (header.h - side) / 2.0, side, side)
}

/// Height of a part's row.
fn part_row_h(scale: Scale) -> f32 {
    if scale.mode == Mode::Mouse {
        scale.pt(34.0)
    } else {
        scale.target()
    }
}

/// Side of a switch, a chip and the height of the panel's other buttons: a finger's on a touch
/// screen.
fn control_h(scale: Scale) -> f32 {
    if scale.mode == Mode::Mouse {
        scale.pt(24.0)
    } else {
        scale.target()
    }
}

impl LanesLayout {
    /// The panel's width, `slim` or not, in a window `width` pixels wide. The slim panel is as
    /// wide as its header's six buttons and its name need; the whole one only a little wider,
    /// for the parts' pictures, as nothing else on it needs the room.
    #[must_use]
    pub fn width(scale: Scale, slim: bool, width: f32) -> f32 {
        let points = match (slim, scale.is_touch()) {
            (true, true) => 390.0,
            (true, false) => 324.0,
            (false, true) => 480.0,
            (false, false) => 400.0,
        };
        scale.pt(points).min(width * 0.6)
    }

    /// Lays out the Lanes panel at the right of `area`, beside the stage, scrolled down by
    /// `scroll` pixels.
    #[must_use]
    pub fn new(
        text: &Text,
        (scale, locale): (Scale, Locale),
        area: FRect,
        view: &LanesView,
        scroll: f32,
    ) -> Self {
        Self::lay(text, (scale, locale), area, view, Host::Panel, scroll)
    }

    /// Lays out the Lanes panel as a compact screen's sheet over `area`: a sheet at its
    /// right over the notes, as wide as a phone ([`Sheet::MOST_PT`]) or `area`, scrolled down by
    /// `scroll` pixels. Its header is the name and Close; its lanes' settings lists have no
    /// Rename; and `sheet` gives the *Shape* button beside *New lane*, whose click is
    /// [`LanesHit::Arrange`].
    #[must_use]
    pub fn sheet(
        text: &Text,
        (scale, locale): (Scale, Locale),
        area: FRect,
        view: &LanesView,
        sheet: &LanesSheet,
        scroll: f32,
    ) -> Self {
        Self::lay(
            text,
            (scale, locale),
            area,
            view,
            Host::Sheet(sheet),
            scroll,
        )
    }

    /// Lays out the panel in `host` over `area`, scrolled down by `scroll` pixels.
    fn lay(
        text: &Text,
        (scale, locale): (Scale, Locale),
        area: FRect,
        view: &LanesView,
        host: Host,
        scroll: f32,
    ) -> Self {
        let s = scale;
        let words = crate::words::messages(locale);
        let (width, over, sheet) = match host {
            Host::Panel => (Self::width(s, view.slim, area.w), false, None),
            Host::Sheet(sheet) => (s.pt(Sheet::MOST_PT).min(area.w), true, Some(sheet)),
        };
        let panel = SidePanel::at_right(area, width, s, over);

        let mut rows = Rows {
            text,
            words,
            view,
            s,
            layer: Layer::new(s, ui::THEME),
            kinds: Vec::new(),
            notes: Vec::new(),
            anchors: Vec::new(),
            sheet,
        };
        let top = panel.body.y;
        let bottom = rows.lay_out((panel.body.x, top, panel.body.w));
        let content_h = (bottom - top).max(0.0);
        let scroll = if scroll.is_finite() {
            scroll.clamp(0.0, (content_h - panel.body.h).max(0.0))
        } else {
            0.0
        };
        rows.shift(-scroll);
        let Rows {
            layer: rows,
            kinds,
            notes,
            anchors,
            ..
        } = rows;

        // Over the notes, the panel ends under its rows.
        let panel = panel.fit(content_h, s);
        let chrome = lay_out_header((text, words), s, &panel, view, host);
        let body = panel.body;
        let shape_button = anchors
            .iter()
            .find(|(at, _)| *at == Anchor::Shape)
            .map(|&(_, rect)| rect);

        // The list hangs from the button that opened it, in the panel's column.
        let within = FRect::new(panel.rect.x, area.y, panel.rect.w, area.h);
        let list = view.list.and_then(|list| {
            let anchor = anchors
                .iter()
                .find(|(at, _)| at.opens(list))
                .map(|&(_, rect)| rect)?;
            let items = list_items(words, view, list, sheet.is_none());
            Some(ListPopup::new(
                text,
                s,
                anchor,
                within,
                &items,
                LanesHit::ListClose,
                view.list_scroll,
            ))
        });

        Self {
            chrome,
            rows,
            list,
            panel,
            body,
            content_h,
            kinds,
            notes,
            shape_button,
        }
    }

    /// The farthest the rows scroll, in pixels.
    #[must_use]
    pub fn max_scroll(&self) -> f32 {
        (self.content_h - self.body.h).max(0.0)
    }

    /// The scroll that brings part `part`'s row into view from `scroll`, as
    /// [`crate::PartsLayout::scroll_to`] does on the Parts panel. `scroll` unchanged when the part
    /// has no row laid out: on a folded lane, or not in the song.
    #[must_use]
    pub fn scroll_to(&self, part: usize, scroll: f32) -> f32 {
        let Some(row) = self
            .rows
            .widgets
            .iter()
            .find(|w| w.hit == Some(LanesHit::PartSelect(part)))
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

    /// What a click at `(x, y)` hit; `None` off the panel's buttons and rows. While a list is
    /// open it answers first: an item, or [`LanesHit::ListClose`] anywhere off it.
    #[must_use]
    pub fn hit(&self, x: f32, y: f32) -> Option<LanesHit> {
        if let Some(list) = &self.list {
            return list.hit(x, y);
        }
        self.chrome.hit(x, y).or_else(|| {
            ui::inside(self.body, x, y)
                .then(|| self.rows.hit(x, y))
                .flatten()
        })
    }

    /// Whether `(x, y)` is on the panel or on its open list.
    #[must_use]
    pub fn covers(&self, x: f32, y: f32) -> bool {
        ui::inside(self.panel.rect, x, y) || self.list.as_ref().is_some_and(|l| l.covers(x, y))
    }

    /// Draws the panel; `pointer`, where the mouse is, lights the button under it.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        pointer: Option<(f32, f32)>,
    ) -> Result<(), sdl3::Error> {
        // Under an open list, nothing lights: a click there only closes it.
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
            for &rect in &self.notes {
                pictures::note(canvas, rect, NOTE_INK)?;
            }
            Ok(())
        })();
        canvas.set_clip_rect(previous);
        drawn?;
        if let Some(list) = &self.list {
            list.draw(canvas, text, pointer)?;
        }
        Ok(())
    }
}

/// Lays out the panel's frame and header: its name, then Arrange, Views, Open every, the width
/// and Close, each its picture alone. The compact sheet has its name and Close alone.
fn lay_out_header(
    (text, words): (&Text, &Catalog),
    s: Scale,
    panel: &SidePanel,
    view: &LanesView,
    host: Host,
) -> Layer<LanesHit> {
    let mut chrome = Layer::new(s, ui::THEME);
    let title = PanelId::Lanes.name(words);
    let header = panel.header;
    let t = s.target();
    if let Host::Sheet(_) = host {
        let gap = SidePanel::button_gap(s);
        panel.lay_out(&mut chrome, &title, (header.w - 2.0 * t - gap).max(0.0));
        chrome.button(
            FRect::new(header.x + header.w - t, header.y, t, t),
            ("", Some(Glyph::Close)),
            Style::Plain,
            false,
            LanesHit::Close,
        );
        let edit = FRect::new(header.x + header.w - 2.0 * t - gap, header.y, t, t);
        edit_button(&mut chrome, s, view, edit);
        return chrome;
    }
    // Set close together on a touch screen, so the name has room.
    let gap = SidePanel::button_gap(s);
    let buttons_w = 6.0f32.mul_add(t, 6.0 * gap);
    let title_w = (text.width(&title) + gap).min((header.w - buttons_w).max(0.0));
    panel.lay_out(&mut chrome, &title, title_w);
    let mut right = header.x + header.w - t;
    chrome.button(
        FRect::new(right, header.y, t, t),
        ("", Some(Glyph::Close)),
        Style::Plain,
        false,
        LanesHit::Close,
    );
    // Beside Close, the panel slim or whole: arrows toward the edge it shrinks to, or away.
    right -= gap + t;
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
        LanesHit::Slim,
    );
    let all_open = all_lanes_opened(view);
    right -= gap + t;
    chrome.button(
        FRect::new(right, header.y, t, t),
        (
            "",
            Some(if all_open {
                Glyph::Collapse
            } else {
                Glyph::Expand
            }),
        ),
        Style::PlainAccent,
        all_open,
        LanesHit::OpenEvery,
    );
    right -= gap + t;
    chrome.button(
        FRect::new(right, header.y, t, t),
        ("", Some(Glyph::Views)),
        Style::Plain,
        false,
        LanesHit::Views,
    );
    right -= gap + t;
    edit_button(&mut chrome, s, view, FRect::new(right, header.y, t, t));
    // Arrange, lit while arranging; dim, and taking no click, with fewer than two lanes to
    // arrange, unless they are being arranged and it is how to stop.
    right -= gap + t;
    let arrange = FRect::new(right, header.y, t, t);
    if view.arranging || view.lanes.len() >= 2 {
        chrome.button(
            arrange,
            ("", Some(Glyph::Arrange)),
            Style::PlainAccent,
            view.arranging,
            LanesHit::Arrange,
        );
    } else {
        let side = ui::glyph_side(s).min(t * 0.8);
        chrome.push(
            FRect::new(
                arrange.x + (t - side) / 2.0,
                arrange.y + (t - side) / 2.0,
                side,
                side,
            ),
            Kind::Picture {
                glyph: Glyph::Arrange,
                color: theme::LINE,
            },
            None,
        );
    }
    chrome
}

/// Lays out the header's Edit in `rect`: a pencil, lit while the panel is edited; dim, and taking
/// no click, with no lane yet, when the panel is edited whatever it says.
fn edit_button(chrome: &mut Layer<LanesHit>, s: Scale, view: &LanesView, rect: FRect) {
    if view.lanes.is_empty() {
        let side = ui::glyph_side(s).min(rect.w * 0.8);
        chrome.push(
            FRect::new(
                rect.x + (rect.w - side) / 2.0,
                rect.y + (rect.h - side) / 2.0,
                side,
                side,
            ),
            Kind::Picture {
                glyph: Glyph::Rename,
                color: theme::LINE,
            },
            None,
        );
    } else {
        chrome.button(
            rect,
            ("", Some(Glyph::Rename)),
            Style::PlainAccent,
            view.editing,
            LanesHit::Edit,
        );
    }
}

/// A button a list hangs from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Anchor {
    /// A lane's badge saying what it shows.
    Shows(Letter),
    /// A lane's +.
    Add(Letter),
    /// A lane's letter badge.
    Letter(Letter),
    /// *New lane*.
    NewLane,
    /// A part's lane chip.
    Chip(usize),
    /// The compact sheet's *Shape* button, whose list the sheet keeps.
    Shape,
}

impl Anchor {
    /// Whether `list` hangs from this button.
    fn opens(self, list: LanesList) -> bool {
        match (self, list) {
            (Self::Shows(a), LanesList::Settings(b) | LanesList::Setting(b, _))
            | (Self::Add(a), LanesList::AddPart(b))
            | (Self::Letter(a), LanesList::Letter(b)) => a == b,
            (Self::NewLane, LanesList::NewLane) => true,
            (Self::Chip(a), LanesList::PartLane(b)) => a == b,
            _ => false,
        }
    }
}

/// The panel's rows being laid out, top to bottom.
struct Rows<'a> {
    text: &'a Text,
    words: &'a Catalog,
    view: &'a LanesView<'a>,
    s: Scale,
    layer: Layer<LanesHit>,
    kinds: Vec<(FRect, PartKind)>,
    notes: Vec<FRect>,
    /// Where each button a list can hang from is.
    anchors: Vec<(Anchor, FRect)>,
    /// The compact sheet, when the panel is laid out as one.
    sheet: Option<&'a LanesSheet>,
}

impl Rows<'_> {
    /// Lays out every row from `y` down, `w` wide from `x`: the cards, *New lane*, and the parts
    /// on no lane. Where the rows end.
    fn lay_out(&mut self, (x, top, w): (f32, f32, f32)) -> f32 {
        let s = self.s;
        let view = self.view;
        let mut y = top;
        if view.lanes.is_empty() {
            // A short line saying what to do: a lane is made with a part on it.
            let line_h = self.text.small().line_height() + s.pt(4.0);
            let hint = self.words.msg("lanes-none");
            for line in ui::wrap(self.text.small(), &hint, (w - s.pt(16.0)).max(0.0)) {
                self.layer.label(
                    FRect::new(x + s.pt(8.0), y, (w - s.pt(16.0)).max(0.0), line_h),
                    &line,
                    Size::Small,
                    theme::DIM,
                    Align::Left,
                );
                y += line_h;
            }
            y += s.pt(6.0);
        }
        for lane in view.lanes {
            y += self.card((x, y, w), lane) + s.pt(6.0);
        }
        // Out of editing, the lanes and their parts alone; on the compact sheet, its *Shape* button
        // stays, at the right of a row of its own, as the shape is no lane being made.
        if !editing(view) {
            if let Some(LanesSheet {
                shape: Some(boxes),
                shapes_open,
            }) = self.sheet
            {
                self.shape_button((x, y, w), boxes, *shapes_open);
                y += control_h(s) + s.pt(8.0);
            }
            return y;
        }
        y = self.new_lane((x, y, w)) + s.pt(8.0);

        let off: Vec<usize> = (0..view.parts.len())
            .filter(|&i| on_lane(&view.parts[i]).is_none())
            .collect();
        let unshown = unshown(view);
        if !off.is_empty() || !unshown.is_empty() {
            let heading_h = self.text.small().line_height() + s.pt(8.0);
            self.layer.label(
                FRect::new(x + s.pt(8.0), y, (w - s.pt(16.0)).max(0.0), heading_h),
                &self.words.msg("lanes-not-on"),
                Size::Small,
                theme::DIM,
                Align::Left,
            );
            y += heading_h;
            let row_h = part_row_h(s);
            for index in off {
                self.part_row(FRect::new(x, y, w, row_h), index);
                y += row_h + s.pt(3.0);
            }
            for shows in unshown {
                self.shows_row(FRect::new(x, y, w, row_h), shows);
                y += row_h + s.pt(3.0);
            }
        }
        y
    }

    /// Lays out the row of the chords or the lyrics, which no lane shows, in `rect`: its square
    /// with its picture, its name, and a chip at the right as a part on no lane has, a click on
    /// which makes a lane showing it (dim with six lanes).
    fn shows_row(&mut self, rect: FRect, shows: LaneShows) {
        let s = self.s;
        let Some((glyph, color)) = shows_mark(shows) else {
            return;
        };
        let radius = s.pt(8.0);
        self.layer.fill(rect, theme::PANEL, radius);
        let pad = s.pt(6.0);
        let line = FRect::new(rect.x + pad, rect.y, (rect.w - 2.0 * pad).max(0.0), rect.h);
        let ch = control_h(s).min(line.h);
        let chip = FRect::new(line.x + line.w - ch, line.y + (line.h - ch) / 2.0, ch, ch);
        let of = match shows {
            LaneShows::Lyrics => NewLaneOf::Lyrics,
            _ => NewLaneOf::Chords,
        };
        if self.view.free.is_some() {
            self.layer.button(
                chip,
                ("", None),
                Style::Mini,
                false,
                LanesHit::NewLaneWith(of),
            );
        } else {
            self.layer.push(
                chip,
                Kind::Button {
                    label: String::new(),
                    glyph: None,
                    style: Style::ChipDisabled,
                    on: false,
                },
                None,
            );
        }
        self.layer
            .label(chip, "\u{2013}", Size::Small, theme::DIM, Align::Center);
        // Where a part has its number: the picture on its square.
        let side = s.pt(22.0).min(line.h);
        let square = FRect::new(line.x, line.y + (line.h - side) / 2.0, side, side);
        self.layer.fill(square, color, s.pt(6.0));
        let inset = side * 0.16;
        self.layer.push(
            FRect::new(
                square.x + inset,
                square.y + inset,
                side - 2.0 * inset,
                side - 2.0 * inset,
            ),
            Kind::Picture {
                glyph,
                color: text_on(color),
            },
            None,
        );
        let left = square.x + side + s.pt(8.0);
        let name_w = (chip.x - s.pt(6.0) - left).max(0.0);
        let name = ui::fit(self.text.small(), &shows_word(self.words, shows), name_w);
        self.layer.label(
            FRect::new(left, line.y, name_w, line.h),
            &name,
            Size::Small,
            theme::INK,
            Align::Left,
        );
    }

    /// Moves everything laid out by `dy` pixels: the rows scrolled.
    fn shift(&mut self, dy: f32) {
        self.layer.shift(dy);
        for (rect, _) in &mut self.kinds {
            rect.y += dy;
        }
        for rect in &mut self.notes {
            rect.y += dy;
        }
        for (_, rect) in &mut self.anchors {
            rect.y += dy;
        }
    }

    /// Lays out `lane`'s card at the top of `(x, y, w)`. How tall it is.
    fn card(&mut self, (x, y, w): (f32, f32, f32), lane: &LaneLine) -> f32 {
        let s = self.s;
        let view = self.view;
        let letter = lane.letter;
        // Only a lane with parts unfolds: what it would unfold to is its parts.
        let notes = lane.shows.holds_parts() && !lane.parts.is_empty();
        let open = notes && view.opened.contains(&letter);
        let hh = header_row_h(s);
        let radius = s.pt(10.0);

        // The card's fill, its stripe and its edge are made as tall as the header, and stretched
        // once what is under it is laid out.
        let fill = self.layer.widgets.len();
        self.layer
            .fill(FRect::new(x, y, w, hh), theme::STAGE, radius);
        if notes {
            // A click anywhere on the header, off its buttons, folds or unfolds it.
            self.layer.push(
                FRect::new(x, y, w, hh),
                Kind::Fill {
                    color: theme::STAGE,
                    radius,
                },
                Some(LanesHit::ToggleOpen(letter)),
            );
        }
        let stripe = self.layer.widgets.len();
        let stripe_inset = s.pt(6.0);
        self.layer.fill(
            FRect::new(
                x + s.pt(3.0),
                y + stripe_inset,
                s.pt(4.0),
                hh - 2.0 * stripe_inset,
            ),
            letter.color(),
            s.pt(2.0),
        );
        let edge = lane.naming.then(|| {
            self.layer.push(
                FRect::new(x, y, w, hh),
                Kind::Outline {
                    color: theme::ACCENT,
                    radius,
                },
                None,
            );
            self.layer.widgets.len() - 1
        });

        self.card_header(FRect::new(x, y, w, hh), lane, open);
        let mut h = hh;
        if open {
            h += self.card_parts((x, y + hh, w), lane);
        }

        self.layer.widgets[fill].rect.h = h;
        self.layer.widgets[stripe].rect.h = (h - 2.0 * stripe_inset).max(0.0);
        if let Some(edge) = edge {
            self.layer.widgets[edge].rect.h = h;
        }
        h
    }

    /// Lays out a card's header in `header`: the chevron, the badge, the light, the name, the
    /// badge saying what it shows, and the switches.
    fn card_header(&mut self, header: FRect, lane: &LaneLine, open: bool) {
        let s = self.s;
        let text = self.text;
        let view = self.view;
        let letter = lane.letter;
        let notes = lane.shows.holds_parts() && !lane.parts.is_empty();
        let ch = control_h(s);
        let cy = header.y + (header.h - ch) / 2.0;
        let gap = s.pt(4.0);

        // The switches, from the right: Hide, then Solo and I play on a lane with parts to sound.
        let sounds = notes;
        let mut right = header.x + header.w - s.pt(8.0) - ch;
        let shown = !lane.hidden;
        self.layer.button(
            FRect::new(right, cy, ch, ch),
            ("", Some(Glyph::View)),
            if shown {
                Style::SegmentTint(theme::SHOWN)
            } else {
                Style::Mini
            },
            shown,
            LanesHit::Hide(letter),
        );
        if sounds {
            right -= gap + ch;
            self.layer.button(
                FRect::new(right, cy, ch, ch),
                ("", Some(Glyph::Solo)),
                Style::Mini,
                lane.solo,
                LanesHit::Solo(letter),
            );
            right -= gap + ch;
            self.layer.button(
                FRect::new(right, cy, ch, ch),
                ("", Some(Glyph::Play)),
                if lane.i_play {
                    Style::SegmentTint(theme::ACCENT)
                } else {
                    Style::Mini
                },
                lane.i_play,
                LanesHit::IPlay(letter),
            );
        }
        // While editing, a lane that takes parts has a + to put one on it, dim when every part
        // already is; a dedicated lane, of the song's chords or the lyrics, has none.
        if lane.takes_parts() && editing(view) {
            right -= gap + ch;
            let add = FRect::new(right, cy, ch, ch);
            if (0..view.parts.len()).any(|i| !lane.parts.contains(&i)) {
                let listed = view.list == Some(LanesList::AddPart(letter));
                self.layer.button(
                    add,
                    ("", Some(Glyph::Plus)),
                    Style::Mini,
                    listed,
                    LanesHit::AddPart(letter),
                );
                self.anchors.push((Anchor::Add(letter), add));
            } else {
                let side = ch * 0.6;
                self.layer.push(
                    FRect::new(
                        add.x + (ch - side) / 2.0,
                        add.y + (ch - side) / 2.0,
                        side,
                        side,
                    ),
                    Kind::Picture {
                        glyph: Glyph::Plus,
                        color: theme::LINE,
                    },
                    None,
                );
            }
        }
        right -= s.pt(8.0);

        // From the left: the chevron (its room kept on every card, so the badges line up), the
        // badge, the light.
        let mut left = header.x + s.pt(14.0);
        let chevron = s.pt(14.0).min(header.h);
        if notes {
            self.layer.push(
                FRect::new(
                    left,
                    header.y + (header.h - chevron) / 2.0,
                    chevron,
                    chevron,
                ),
                Kind::Picture {
                    glyph: if open {
                        Glyph::ChevronDown
                    } else {
                        Glyph::ChevronRight
                    },
                    color: if open { theme::INK } else { theme::DIM },
                },
                None,
            );
        }
        let badge_rect = badge_spot(s, header);
        let side = badge_rect.w;
        left = badge_rect.x;
        // With another lane to swap with, the badge opens the list of them: a target as tall
        // as the header, under the badge, outlined while its list is open.
        if view.lanes.len() > 1 {
            let target = FRect::new(left - s.pt(3.0), header.y, side + s.pt(6.0), header.h);
            self.layer.push(
                target,
                Kind::Fill {
                    color: theme::STAGE,
                    radius: 0.0,
                },
                Some(LanesHit::Letter(letter)),
            );
            self.anchors.push((Anchor::Letter(letter), badge_rect));
        }
        badge(&mut self.layer, badge_rect, letter);
        if view.list == Some(LanesList::Letter(letter)) {
            let ring = s.pt(2.0);
            self.layer.push(
                FRect::new(
                    badge_rect.x - ring,
                    badge_rect.y - ring,
                    side + 2.0 * ring,
                    side + 2.0 * ring,
                ),
                Kind::Outline {
                    color: theme::ACCENT,
                    radius: side * 0.3,
                },
                None,
            );
        }
        left += side + s.pt(8.0);
        // While wait mode is on, the hourglass of a lane that can wait: lit on the one waited on,
        // dim on the others, which a click makes the wait lane.
        if let Some(lit) = lane.wait {
            let mark = s.pt(20.0).min(header.h - s.pt(10.0));
            let square = FRect::new(left, header.y + (header.h - mark) / 2.0, mark, mark);
            if !lit {
                let target = FRect::new(left - s.pt(3.0), header.y, mark + s.pt(6.0), header.h);
                self.layer.push(
                    target,
                    Kind::Fill {
                        color: theme::STAGE,
                        radius: 0.0,
                    },
                    Some(LanesHit::Wait(letter)),
                );
            }
            self.layer.push(
                square,
                Kind::Picture {
                    glyph: Glyph::Hourglass,
                    color: if lit { letter.color() } else { theme::DIM },
                },
                None,
            );
            left += mark + s.pt(8.0);
        }
        // A dedicated lane says so: the picture of what it shows on its square, as the row that
        // makes it under *Not on a lane* has, before its name.
        if lane.dedicated()
            && let Some((glyph, color)) = shows_mark(lane.shows)
        {
            let mark = s.pt(20.0).min(header.h - s.pt(10.0));
            let square = FRect::new(left, header.y + (header.h - mark) / 2.0, mark, mark);
            self.layer.fill(square, color, s.pt(5.0));
            let inset = mark * 0.16;
            self.layer.push(
                FRect::new(
                    square.x + inset,
                    square.y + inset,
                    mark - 2.0 * inset,
                    mark - 2.0 * inset,
                ),
                Kind::Picture {
                    glyph,
                    color: text_on(color),
                },
                None,
            );
            left += mark + s.pt(8.0);
        }
        // Lit while any of its parts sounds, as each part's own light is; none with the lights
        // off (every part's `sounding` is `None`).
        let lights = lane
            .parts
            .iter()
            .filter_map(|&i| view.parts.get(i)?.sounding);
        if let Some(sounding) = lights.reduce(|a, b| a || b) {
            let dot = s.pt(8.0);
            self.layer.push(
                FRect::new(left, header.y + (header.h - dot) / 2.0, dot, dot),
                Kind::Dot {
                    color: if sounding {
                        theme::CONNECTED
                    } else {
                        theme::LINE
                    },
                },
                None,
            );
            left += dot + s.pt(8.0);
        }

        // What it shows, a badge before the switches that opens its settings: the name gives way
        // first, down to some room of its own.
        let shows = badge_words(self.words, lane);
        let room = (right - left).max(0.0);
        let want = ui::button_width(text, s, &shows, None);
        let badge_w = want.min(room * 0.6).max(ch.min(room));
        let shows_rect = FRect::new(right - badge_w, cy, badge_w, ch);
        let label = ui::fit(text.small(), &shows, (badge_w - s.pt(16.0)).max(0.0));
        let listed = matches!(
            view.list,
            Some(LanesList::Settings(l) | LanesList::Setting(l, _)) if l == letter
        );
        self.layer.button(
            shows_rect,
            (&label, None),
            Style::Chip,
            listed,
            LanesHit::Settings(letter),
        );
        self.anchors.push((Anchor::Shows(letter), shows_rect));

        let name_w = (shows_rect.x - s.pt(6.0) - left).max(0.0);
        let (name, ink) = if lane.naming {
            (format!("{}|", lane.name), theme::ACCENT)
        } else if lane.name.is_empty() && lane.dedicated() {
            // Unnamed, a dedicated lane is called by what it is, in ink: Song chords, Lyrics.
            let ink = if lane.hidden { theme::DIM } else { theme::INK };
            (dedicated_word(self.words, lane.shows), ink)
        } else if lane.called().is_empty() {
            (self.words.msg("lanes-unnamed").into_owned(), theme::DIM)
        } else if lane.hidden {
            (lane.called().to_owned(), theme::DIM)
        } else {
            (lane.called().to_owned(), theme::INK)
        };
        self.layer.label(
            FRect::new(left, header.y, name_w, header.h),
            &ui::fit(text.small(), &name, name_w),
            Size::Small,
            ink,
            Align::Left,
        );
    }

    /// Lays out an unfolded lane's parts under its header at `(x, y)`, indented to start where
    /// the header's letter badge ends. How tall they are.
    fn card_parts(&mut self, (x, y, w): (f32, f32, f32), lane: &LaneLine) -> f32 {
        let s = self.s;
        let view = self.view;
        let pad = s.pt(8.0);
        self.layer.fill(
            FRect::new(x + pad, y, (w - 2.0 * pad).max(0.0), s.pt(1.0)),
            theme::LINE,
            0.0,
        );
        let badge = badge_spot(s, FRect::new(x, y, w, header_row_h(s)));
        let ix = badge.x + badge.w;
        let iw = (x + w - pad - ix).max(0.0);
        let row_h = part_row_h(s);
        let mut py = y + s.pt(6.0);
        for &index in &lane.parts {
            if index < view.parts.len() {
                self.part_row(FRect::new(ix, py, iw, row_h), index);
                py += row_h + s.pt(3.0);
            }
        }

        py + s.pt(3.0) - y
    }

    /// Lays out *New lane* at the top of `(x, y, w)`: the free letter's badge and the words, dim
    /// with six lanes (or as many as the song may have). On the compact sheet, the *Shape* button
    /// stands at the right of the same row. Where it ends.
    fn new_lane(&mut self, (x, y, w): (f32, f32, f32)) -> f32 {
        let w = match self.sheet {
            Some(LanesSheet {
                shape: Some(boxes),
                shapes_open,
            }) => {
                let shape_w = self.shape_button((x, y, w), boxes, *shapes_open);
                (w - shape_w - self.s.pt(8.0)).max(0.0)
            }
            _ => w,
        };
        let s = self.s;
        let view = self.view;
        let ch = control_h(s);
        let words = self.words.msg("lanes-new");
        let side = (ch - s.pt(8.0)).min(s.pt(22.0));
        let lead = s.pt(10.0);
        let words_x = lead + side + s.pt(8.0);
        let button_w = (words_x + self.text.small().width(&words) + s.pt(14.0)).min(w);
        let rect = FRect::new(x, y, button_w, ch);
        let spot = FRect::new(x + lead, y + (ch - side) / 2.0, side, side);
        let ink = if let Some(letter) = view.free {
            self.layer.button(
                rect,
                ("", None),
                Style::Chip,
                view.list == Some(LanesList::NewLane),
                LanesHit::NewLane,
            );
            new_badge(&mut self.layer, spot, letter);
            self.anchors.push((Anchor::NewLane, rect));
            theme::INK
        } else {
            self.layer.push(
                rect,
                Kind::Button {
                    label: String::new(),
                    glyph: None,
                    style: Style::ChipDisabled,
                    on: false,
                },
                None,
            );
            self.layer.push(
                spot,
                Kind::Picture {
                    glyph: Glyph::Plus,
                    color: theme::DIM,
                },
                None,
            );
            theme::DIM
        };
        let room = (button_w - words_x - s.pt(6.0)).max(0.0);
        self.layer.label(
            FRect::new(x + words_x, y, room, ch),
            &ui::fit(self.text.small(), &words, room),
            Size::Small,
            ink,
            Align::Left,
        );
        y + ch
    }

    /// Lays out the compact sheet's *Shape* button at the right of `(x, y, w)`: its word and a
    /// picture of `boxes`, the shape the lanes stand in, lit while its list is `open`. How wide it
    /// is.
    fn shape_button(
        &mut self,
        (x, y, w): (f32, f32, f32),
        boxes: &[(Letter, FRect)],
        open: bool,
    ) -> f32 {
        let s = self.s;
        let ch = control_h(s);
        let words = self.words.msg("lanes-shape");
        let side = (ch - s.pt(12.0)).min(s.pt(22.0)).max(0.0);
        let picture_w = side * SHAPE_ASPECT;
        let pad = s.pt(10.0);
        let words_w = self.text.small().width(&words);
        let button_w = (pad + words_w + s.pt(8.0) + picture_w + pad).max(ch).min(w);
        let rect = FRect::new(x + w - button_w, y, button_w, ch);
        self.layer
            .button(rect, ("", None), Style::Chip, open, LanesHit::Arrange);
        let picture = FRect::new(
            rect.x + rect.w - pad - picture_w,
            y + (ch - side) / 2.0,
            picture_w,
            side,
        );
        let room = (picture.x - s.pt(8.0) - rect.x - pad).max(0.0);
        self.layer.label(
            FRect::new(rect.x + pad, y, room, ch),
            &ui::fit(self.text.small(), &words, room),
            Size::Small,
            theme::INK,
            Align::Left,
        );
        lay_shape(
            &mut self.layer,
            self.text,
            picture,
            boxes,
            (|c| c, Letter::INK),
        );
        self.anchors.push((Anchor::Shape, rect));
        button_w
    }

    /// Lays out part `index`'s row in `rect`: its number on its color, its light, its kind, its
    /// timeline when shown, its name with the sung line's note, and its lane chip at the right.
    fn part_row(&mut self, rect: FRect, index: usize) {
        let s = self.s;
        let text = self.text;
        let view = self.view;
        let part = &view.parts[index];
        let here = view.cursor == Some(index);
        let radius = s.pt(8.0);
        self.layer.push(
            rect,
            Kind::Fill {
                color: if here { theme::CHOSEN } else { theme::PANEL },
                radius,
            },
            Some(LanesHit::PartSelect(index)),
        );
        if here {
            self.layer.push(
                rect,
                Kind::Outline {
                    color: theme::ACCENT,
                    radius,
                },
                None,
            );
        }
        let pad = s.pt(6.0);
        let line = FRect::new(rect.x + pad, rect.y, (rect.w - 2.0 * pad).max(0.0), rect.h);

        // The lane chip: the lane's badge, or a dim dash on no lane.
        let ch = control_h(s).min(line.h);
        let chip = FRect::new(line.x + line.w - ch, line.y + (line.h - ch) / 2.0, ch, ch);
        let listed = view.list == Some(LanesList::PartLane(index));
        self.layer.button(
            chip,
            ("", None),
            Style::Mini,
            listed,
            LanesHit::PartLane(index),
        );
        match on_lane(part) {
            Some(letter) => {
                let inset = s.pt(3.0);
                badge(
                    &mut self.layer,
                    FRect::new(
                        chip.x + inset,
                        chip.y + inset,
                        chip.w - 2.0 * inset,
                        chip.h - 2.0 * inset,
                    ),
                    letter,
                );
            }
            None => self
                .layer
                .label(chip, "\u{2013}", Size::Small, theme::DIM, Align::Center),
        }
        if part.off_lane {
            // Its notes fall elsewhere: a drum part beside a melody falls in the drum strip.
            self.layer.push(
                chip,
                Kind::Picture {
                    glyph: Glyph::Close,
                    color: theme::OFF,
                },
                None,
            );
        }
        self.anchors.push((Anchor::Chip(index), chip));
        let right = chip.x;

        // From the left: the number on the part's color, the light, the kind, the name and the
        // sung line's note.
        let mut left = line.x;
        let side = s.pt(22.0).min(line.h);
        let square = FRect::new(left, line.y + (line.h - side) / 2.0, side, side);
        let fill = swatch(part);
        self.layer.push(
            square,
            Kind::Fill {
                color: fill,
                radius: s.pt(6.0),
            },
            Some(LanesHit::PartNumber(index)),
        );
        self.layer.label(
            square,
            &(index + 1).to_string(),
            Size::Small,
            text_on(fill),
            Align::Center,
        );
        left += side + s.pt(6.0);
        if let Some(sounding) = part.sounding {
            let dot = s.pt(8.0);
            self.layer.push(
                FRect::new(left, line.y + (line.h - dot) / 2.0, dot, dot),
                Kind::Dot {
                    color: if sounding {
                        theme::CONNECTED
                    } else {
                        theme::LINE
                    },
                },
                None,
            );
            left += dot + s.pt(6.0);
        }
        let small_line = text.small().line_height();
        // The picture tells the parts apart at a glance under a mouse; in the slim panel and on a
        // touch screen the name keeps its room.
        if !view.slim && s.mode == Mode::Mouse {
            let side = (small_line * 0.9).max(s.pt(12.0)).min(line.h);
            self.kinds.push((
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
        // The name and its timeline sit in a dark well, the stage the Parts panel's rows are
        // drawn on, so the timeline's colors read as they do there; the rest of the row keeps
        // the panel's color.
        let inset = s.pt(2.0);
        let well = FRect::new(
            left,
            line.y + inset,
            (right - s.pt(6.0) - left).max(0.0),
            (line.h - 2.0 * inset).max(0.0),
        );
        self.layer.push(
            well,
            Kind::Fill {
                color: theme::STAGE,
                radius: s.pt(6.0),
            },
            None,
        );
        let left = left + s.pt(6.0);
        let name_w = (well.x + well.w - s.pt(6.0) - left - note_room).max(0.0);
        // A part on no lane and muted is neither seen nor heard.
        let ink = if on_lane(part).is_none() && part.muted {
            theme::DIM
        } else {
            theme::INK
        };
        // The timeline under the name, across the well, as on the Parts panel: every row's ends
        // at the same place, so the parts' timelines line up.
        if let Some(timelines) = view.timelines {
            timeline(
                &mut self.layer,
                s,
                (
                    FRect::new(
                        left,
                        well.y,
                        (well.x + well.w - s.pt(6.0) - left).max(0.0),
                        well.h,
                    ),
                    ink,
                ),
                timelines,
                (index, part),
            );
        }
        let name = ui::fit(text.small(), &part.name, name_w);
        let name_row = FRect::new(left, line.y, name_w, line.h);
        self.layer
            .label(name_row, &name, Size::Small, ink, Align::Left);
        if part.off_lane {
            ui::strike(&mut self.layer, text, name_row, &name);
        }
        if part.sings {
            let nx = left + text.small().width(&name).min(name_w) + s.pt(4.0);
            self.notes.push(FRect::new(
                nx,
                line.y + (line.h - note_side) / 2.0,
                note_side,
                note_side,
            ));
        }
    }
}

/// What a lane showing `shows` is called.
fn shows_word(words: &Catalog, shows: LaneShows) -> String {
    words
        .msg(match shows {
            LaneShows::Notes => "lanes-shows-notes",
            LaneShows::Chords => "lanes-shows-chords",
            LaneShows::Lyrics => "lanes-shows-lyrics",
        })
        .into_owned()
}

/// What a dedicated lane showing `shows` is called while unnamed: "Song chords", "Lyrics".
fn dedicated_word(words: &Catalog, shows: LaneShows) -> String {
    match shows {
        LaneShows::Chords => words.msg("lanes-song-chords").into_owned(),
        shows => shows_word(words, shows),
    }
}

/// What a lane of chords taking them `from` there says.
fn from_word(words: &Catalog, from: ChordsFrom) -> String {
    words
        .msg(match from {
            ChordsFrom::Chart => "lanes-from-chart",
            ChordsFrom::Detected => "lanes-from-detected",
            ChordsFrom::ChordPart => "lanes-from-chord-part",
        })
        .into_owned()
}

/// What a lane of chords `drawn` so says.
fn drawn_word(words: &Catalog, drawn: LaneInstrument) -> String {
    words
        .msg(match drawn {
            LaneInstrument::Keys => "lanes-instrument-keys",
            LaneInstrument::Guitar => "lanes-instrument-guitar",
            LaneInstrument::Ukulele => "lanes-instrument-ukulele",
            LaneInstrument::Staff => "lanes-instrument-staff",
            LaneInstrument::Names => "lanes-instrument-names",
            LaneInstrument::Sheet => "lanes-instrument-sheet",
        })
        .into_owned()
}

/// What a lane showing `shows` and `drawn` so says: a lane of lyrics that is no sheet is a karaoke
/// screen's two rows, whatever it keeps.
fn drawn_as_word(words: &Catalog, shows: LaneShows, drawn: LaneInstrument) -> String {
    if shows == LaneShows::Lyrics && drawn != LaneInstrument::Sheet {
        words.msg("lanes-lyrics-karaoke").into_owned()
    } else {
        drawn_word(words, drawn)
    }
}

/// What a lane showing `shows` can be drawn as.
fn drawn_choices(shows: LaneShows) -> &'static [LaneInstrument] {
    match shows {
        LaneShows::Notes => &LaneInstrument::NOTES,
        LaneShows::Chords => &LaneInstrument::ALL,
        LaneShows::Lyrics => &LaneInstrument::LYRICS,
    }
}

/// What a lane of chords' bass setting `bass` says.
fn bass_word(words: &Catalog, bass: LaneBass) -> String {
    words
        .msg(match bass {
            LaneBass::Auto => "lanes-value-auto",
            LaneBass::On => "lanes-value-on",
            LaneBass::Off => "lanes-value-off",
        })
        .into_owned()
}

/// What a lane of drums' split `drums` says.
fn drums_word(words: &Catalog, drums: LaneDrums) -> String {
    words
        .msg(match drums {
            LaneDrums::Sounds => "lanes-drums-sounds",
            LaneDrums::Drums => "lanes-drums-drums",
        })
        .into_owned()
}

/// What the simplify setting `simplify` of a lane showing `shows` says: of a sheet of the lyrics,
/// how its chords are written.
fn simplify_word(words: &Catalog, shows: LaneShows, simplify: LaneSimplify) -> String {
    words
        .msg(match (shows, simplify) {
            (LaneShows::Lyrics, LaneSimplify::Off) => "lanes-simplify-sheet-off",
            (LaneShows::Lyrics, LaneSimplify::On) => "lanes-simplify-sheet-on",
            (_, LaneSimplify::Off) => "lanes-simplify-off",
            (_, LaneSimplify::On) => "lanes-simplify-on",
        })
        .into_owned()
}

/// What a lane's clef `clef` says.
fn clef_word(words: &Catalog, clef: LaneClef) -> String {
    words
        .msg(match clef {
            LaneClef::Auto => "lanes-value-auto",
            LaneClef::Treble => "lanes-value-treble",
            LaneClef::Bass => "lanes-value-bass",
            LaneClef::Grand => "lanes-value-grand",
        })
        .into_owned()
}

/// What a capo `capo` says: none, or its fret, and with the song's `key` known the key the player
/// reads with it there: "3, plays in G".
fn capo_word(words: &Catalog, capo: LaneCapo, key: Option<KeySignature>) -> String {
    if !capo.is_on() {
        return words.msg("lanes-capo-none").into_owned();
    }
    let fret = capo.name();
    match key {
        Some(key) => words
            .msg_with(
                "lanes-capo-plays-in",
                &[
                    ("fret", fret.into()),
                    ("key", key.transposed(capo.down()).name().into()),
                ],
            )
            .into_owned(),
        None => fret.to_owned(),
    }
}

/// What `lane` is drawn as, read for what it shows: a lane of notes draws keys or a staff alone.
fn drawn_of(lane: &LaneLine) -> LaneInstrument {
    match lane.shows {
        LaneShows::Notes => lane.drawn.for_notes(),
        LaneShows::Chords => lane.drawn.for_chords(),
        LaneShows::Lyrics if lane.drawn == LaneInstrument::Sheet => LaneInstrument::Sheet,
        LaneShows::Lyrics => LaneInstrument::Keys,
    }
}

/// `lane`'s clef, read for what it shows: a lane of chords has no grand staff, and reads it as
/// Auto.
fn clef_of(lane: &LaneLine) -> LaneClef {
    match (lane.shows, lane.clef) {
        (LaneShows::Notes, clef) => clef,
        (_, LaneClef::Grand) => LaneClef::Auto,
        (_, clef) => clef,
    }
}

/// A lane's setting's name, in its settings list.
fn setting_word(words: &Catalog, setting: LaneSetting) -> String {
    words
        .msg(match setting {
            LaneSetting::Shows => "lanes-setting-shows",
            LaneSetting::From => "lanes-setting-from",
            LaneSetting::Drawn => "lanes-setting-drawn",
            LaneSetting::Bass => "lanes-setting-bass",
            LaneSetting::Clef => "lanes-setting-clef",
            LaneSetting::Capo => "lanes-setting-capo",
            LaneSetting::Drums => "lanes-setting-drums",
            LaneSetting::Simplify => "lanes-setting-simplify",
        })
        .into_owned()
}

/// What a lane's badge says it shows: "Notes", "Lyrics", or a lane of chords' source and what it
/// is drawn as, "Chart · Guitar".
fn badge_words(words: &Catalog, lane: &LaneLine) -> String {
    match lane.shows {
        LaneShows::Chords => words
            .msg_with(
                "lanes-badge-chords",
                &[
                    // With parts, its chords are theirs, whatever source it keeps for none.
                    (
                        "from",
                        if lane.parts.is_empty() {
                            from_word(words, lane.from)
                        } else {
                            shows_word(words, LaneShows::Chords)
                        }
                        .into(),
                    ),
                    ("drawn", drawn_word(words, drawn_of(lane)).into()),
                ],
            )
            .into_owned(),
        LaneShows::Notes if drawn_of(lane) == LaneInstrument::Staff => words
            .msg_with(
                "lanes-badge-notes",
                &[("drawn", drawn_word(words, LaneInstrument::Staff).into())],
            )
            .into_owned(),
        LaneShows::Lyrics if drawn_of(lane) == LaneInstrument::Sheet => words
            .msg_with(
                "lanes-badge-lyrics",
                &[("drawn", drawn_word(words, LaneInstrument::Sheet).into())],
            )
            .into_owned(),
        shows => shows_word(words, shows),
    }
}

/// What a list naming lanes says after a lane's badge: what it is called ([`LaneLine::called`]),
/// or what it shows when it is called nothing.
fn lane_label(words: &Catalog, lane: &LaneLine) -> String {
    if lane.called().is_empty() {
        badge_words(words, lane)
    } else {
        lane.called().to_owned()
    }
}

/// The settings a lane's list has a row for: what it shows (not on a dedicated lane, whose kind
/// is fixed), and for a lane of chords its source (with no part on it: with parts, its chords are
/// theirs), what it is drawn as, its bass (on keys or a staff, as a shape held on strings has its
/// bass in it), its clef (on a staff) and its capo (on strings or as names); for a lane of notes, what it is drawn as (keys or a
/// staff), its clef on a staff, whether it simplifies its notes, and with a drum part of `parts`
/// on it, how its drums are split; for the lyrics, what they are drawn as, their chords' capo, and
/// on a sheet where its chords come from and how they are written.
fn settings_of(lane: &LaneLine, parts: &[PartLine]) -> Vec<LaneSetting> {
    let mut settings = Vec::new();
    if !lane.dedicated() {
        settings.push(LaneSetting::Shows);
    }
    let drums = lane
        .parts
        .iter()
        .any(|&part| parts.get(part).is_some_and(|p| p.kind == PartKind::Drums));
    if lane.shows == LaneShows::Notes {
        settings.push(LaneSetting::Drawn);
        if drawn_of(lane) == LaneInstrument::Staff {
            settings.push(LaneSetting::Clef);
        }
        settings.push(LaneSetting::Simplify);
        if drums {
            settings.push(LaneSetting::Drums);
        }
    }
    if lane.shows == LaneShows::Chords {
        if lane.parts.is_empty() {
            settings.push(LaneSetting::From);
        }
        settings.push(LaneSetting::Drawn);
        if matches!(lane.drawn, LaneInstrument::Keys | LaneInstrument::Staff) {
            settings.push(LaneSetting::Bass);
        }
        if lane.drawn == LaneInstrument::Staff {
            settings.push(LaneSetting::Clef);
        }
        if matches!(
            lane.drawn,
            LaneInstrument::Guitar | LaneInstrument::Ukulele | LaneInstrument::Names
        ) {
            settings.push(LaneSetting::Capo);
        }
    }
    if lane.shows == LaneShows::Lyrics {
        settings.push(LaneSetting::Drawn);
        if drawn_of(lane) == LaneInstrument::Sheet {
            settings.extend([LaneSetting::From, LaneSetting::Capo, LaneSetting::Simplify]);
        } else {
            settings.push(LaneSetting::Capo);
        }
    }
    settings
}

/// The value `setting` of `lane` has, worded, in a song in `key`.
fn setting_value(
    words: &Catalog,
    lane: &LaneLine,
    setting: LaneSetting,
    key: Option<KeySignature>,
) -> String {
    match setting {
        LaneSetting::Shows => shows_word(words, lane.shows),
        LaneSetting::From => from_word(words, lane.from),
        LaneSetting::Drawn => drawn_as_word(words, lane.shows, drawn_of(lane)),
        LaneSetting::Bass => bass_word(words, lane.bass),
        LaneSetting::Clef => clef_word(words, clef_of(lane)),
        LaneSetting::Capo => capo_word(words, lane.capo, key),
        LaneSetting::Drums => drums_word(words, lane.drums),
        LaneSetting::Simplify => simplify_word(words, lane.shows, lane.simplify),
    }
}

/// A part as a list names it: its number on its color, its name, and the lane it is on.
fn part_item(
    words: &Catalog,
    (index, part): (usize, &PartLine),
    hit: LanesHit,
) -> ListItem<LanesHit> {
    let item = ListItem::item(part.name.clone(), hit).lead(Lead::Number {
        number: index + 1,
        color: swatch(part),
    });
    match on_lane(part) {
        Some(on) => item
            .detail(words.msg_with("lanes-on-lane", &[("letter", on.char().to_string().into())])),
        None => item,
    }
}

/// The menu a right-click on a lane on the Stage opens, hung from `anchor` (where the pointer
/// was) inside `within`: with `list` a lane's [`LanesList::Settings`], the lane named in a
/// heading, its switches (I play and Solo on a lane with parts to sound, then Hide), and under a
/// line its settings as the Lanes panel lists them; with a [`LanesList::Setting`], that
/// setting's values. Its clicks are the panel's [`LanesHit`]s, so the app answers them as it
/// answers the panel's. `None` for any other list, or a lane `view` does not have.
#[must_use]
pub fn lane_menu(
    text: &Text,
    (scale, locale): (Scale, Locale),
    view: &LanesView,
    list: LanesList,
    (anchor, within): (FRect, FRect),
    rename: bool,
) -> Option<ListPopup<LanesHit>> {
    let words = crate::words::messages(locale);
    let items = match list {
        LanesList::Settings(letter) => {
            let lane = view.lanes.iter().find(|l| l.letter == letter)?;
            let mut items = lane_menu_switches(words, lane);
            items.push(ListItem::separator());
            items.extend(list_items(words, view, list, rename));
            items
        }
        LanesList::Setting(letter, _) => {
            view.lanes.iter().find(|l| l.letter == letter)?;
            list_items(words, view, list, rename)
        }
        _ => return None,
    };
    Some(ListPopup::new(
        text,
        scale,
        anchor,
        within,
        &items,
        LanesHit::ListClose,
        view.list_scroll,
    ))
}

/// What lane `letter` of `view` is set to, as [`lane_menu`] lists it, in `locale`: its switches
/// that are on (I play, Solo), then each of its settings with its value (*Shows: Notes*). A
/// remote's Stage writes it in the lane's empty box. Empty for a lane `view` does not have.
#[must_use]
pub fn lane_summary(locale: Locale, view: &LanesView, letter: Letter) -> Vec<String> {
    let words = crate::words::messages(locale);
    let Some(lane) = view.lanes.iter().find(|l| l.letter == letter) else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    // As the menu: a lane of chords or of lyrics makes no sound, so it has neither switch.
    if lane.shows.holds_parts() && !lane.parts.is_empty() {
        if lane.i_play {
            lines.push(words.msg("lanes-switch-i-play").into_owned());
        }
        if lane.solo {
            lines.push(words.msg("lanes-switch-solo").into_owned());
        }
    }
    lines.extend(settings_of(lane, view.parts).into_iter().map(|setting| {
        words
            .msg_with(
                "lanes-summary-setting",
                &[
                    ("setting", setting_word(words, setting).into()),
                    (
                        "value",
                        setting_value(words, lane, setting, view.key).into(),
                    ),
                ],
            )
            .into_owned()
    }));
    lines
}

/// The top of [`lane_menu`]: the lane named, as its card names it, then its switches.
fn lane_menu_switches(words: &Catalog, lane: &LaneLine) -> Vec<ListItem<LanesHit>> {
    let letter = lane.letter;
    let heading = words.msg_with(
        "lanes-menu-heading",
        &[
            ("letter", letter.char().to_string().into()),
            ("name", lane_label(words, lane).into()),
        ],
    );
    let mut items = vec![ListItem::heading(heading)];
    // As on the card: a lane of chords or of lyrics makes no sound, so it has Hide alone.
    if lane.shows.holds_parts() && !lane.parts.is_empty() {
        items.push(
            ListItem::item(words.msg("lanes-switch-i-play"), LanesHit::IPlay(letter))
                .checked(lane.i_play),
        );
        items.push(
            ListItem::item(words.msg("lanes-switch-solo"), LanesHit::Solo(letter))
                .checked(lane.solo),
        );
    }
    items.push(
        ListItem::item(words.msg("lanes-switch-hide"), LanesHit::Hide(letter)).checked(lane.hidden),
    );
    items
}

/// The rows of a part's lane list, over `view`, in `locale`: *No lane*, the lanes that take
/// parts and *New lane*, the lane `part` is on checked. The parts band hangs it from a row's lane
/// box.
#[must_use]
pub fn part_lane_items(locale: Locale, view: &LanesView, part: usize) -> Vec<ListItem<LanesHit>> {
    list_items(
        crate::words::messages(locale),
        view,
        LanesList::PartLane(part),
        false,
    )
}

/// The rows of `list`, over `view`; a lane's settings list has Rename only with `rename`.
fn list_items(
    words: &Catalog,
    view: &LanesView,
    list: LanesList,
    rename: bool,
) -> Vec<ListItem<LanesHit>> {
    let lane_of = |letter: Letter| view.lanes.iter().find(|l| l.letter == letter);
    match list {
        LanesList::Settings(letter) => {
            let Some(lane) = lane_of(letter) else {
                return Vec::new();
            };
            // While wait mode is on and the lane can wait: the song waits on it, checked on the
            // wait lane, as its hourglass says.
            let wait = lane.wait.map(|on| {
                ListItem::item(words.msg("lanes-wait-here"), LanesHit::Wait(letter)).checked(on)
            });
            let mut items: Vec<_> = wait
                .into_iter()
                .chain(settings_of(lane, view.parts).into_iter().map(|setting| {
                    ListItem::item(
                        setting_word(words, setting),
                        LanesHit::Setting(letter, setting),
                    )
                    .detail(setting_value(words, lane, setting, view.key))
                    .more()
                }))
                .collect();
            if rename {
                items.push(ListItem::item(
                    words.msg("lanes-rename"),
                    LanesHit::Rename(letter),
                ));
            }
            let remove = if view.remove_armed == Some(letter) {
                "lanes-remove-sure"
            } else {
                "lanes-remove"
            };
            items.push(ListItem::item(words.msg(remove), LanesHit::Remove(letter)));
            items
        }
        LanesList::Setting(letter, setting) => {
            let Some(lane) = lane_of(letter) else {
                return Vec::new();
            };
            let mut items = vec![ListItem::heading(setting_word(words, setting))];
            match setting {
                // Only a lane with parts has the row: it turns between notes and chords, keeping
                // them. Lyrics would take them off, and a dedicated lane's kind is fixed.
                LaneSetting::Shows => items.extend(
                    [LaneShows::Notes, LaneShows::Chords]
                        .into_iter()
                        .filter(|_| !lane.dedicated())
                        .map(|shows| {
                            ListItem::item(shows_word(words, shows), LanesHit::Shows(letter, shows))
                                .checked(lane.shows == shows)
                        }),
                ),
                LaneSetting::From => items.extend(ChordsFrom::ALL.map(|from| {
                    let enabled = from != ChordsFrom::Chart || view.has_chart || lane.from == from;
                    ListItem::item(from_word(words, from), LanesHit::From(letter, from))
                        .checked(lane.from == from)
                        .enabled(enabled)
                })),
                LaneSetting::Drawn => {
                    items.extend(drawn_choices(lane.shows).iter().map(|&drawn| {
                        ListItem::item(
                            drawn_as_word(words, lane.shows, drawn),
                            LanesHit::Drawn(letter, drawn),
                        )
                        .checked(drawn_of(lane) == drawn)
                    }));
                }
                LaneSetting::Bass => items.extend(LaneBass::ALL.map(|bass| {
                    ListItem::item(bass_word(words, bass), LanesHit::Bass(letter, bass))
                        .checked(lane.bass == bass)
                })),
                // The grand staff only on a lane of notes: a chord card has one staff.
                LaneSetting::Clef => items.extend(
                    if lane.shows == LaneShows::Notes {
                        &LaneClef::ALL[..]
                    } else {
                        &LaneClef::CHORDS[..]
                    }
                    .iter()
                    .map(|&clef| {
                        ListItem::item(clef_word(words, clef), LanesHit::Clef(letter, clef))
                            .checked(clef_of(lane) == clef)
                    }),
                ),
                LaneSetting::Capo => items.extend(LaneCapo::ALL.map(|capo| {
                    ListItem::item(
                        capo_word(words, capo, view.key),
                        LanesHit::Capo(letter, capo),
                    )
                    .checked(lane.capo == capo)
                })),
                LaneSetting::Drums => items.extend(LaneDrums::ALL.map(|drums| {
                    ListItem::item(drums_word(words, drums), LanesHit::Drums(letter, drums))
                        .checked(lane.drums == drums)
                })),
                LaneSetting::Simplify => items.extend(LaneSimplify::ALL.map(|simplify| {
                    ListItem::item(
                        simplify_word(words, lane.shows, simplify),
                        LanesHit::Simplify(letter, simplify),
                    )
                    .checked(lane.simplify == simplify)
                })),
            }
            items
        }
        LanesList::AddPart(letter) => {
            let Some(lane) = lane_of(letter) else {
                return Vec::new();
            };
            // Headed with what it does, as the + it hangs from says nothing.
            let mut items = vec![ListItem::heading(words.msg("lanes-add-part"))];
            items.extend(
                view.parts
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| !lane.parts.contains(i))
                    .map(|(i, part)| {
                        part_item(
                            words,
                            (i, part),
                            LanesHit::PutPart {
                                part: i,
                                on: PutOn::Lane(letter),
                            },
                        )
                    }),
            );
            items
        }
        LanesList::Letter(letter) => {
            let mut items = vec![ListItem::heading(words.msg("lanes-swap-with"))];
            items.extend(view.lanes.iter().filter(|l| l.letter != letter).map(|l| {
                ListItem::item(
                    lane_label(words, l),
                    LanesHit::SwapLetters(letter, l.letter),
                )
                .lead(Lead::Badge(l.letter))
            }));
            items
        }
        LanesList::NewLane => {
            let room = view.free.is_some();
            let mut items: Vec<_> = view
                .parts
                .iter()
                .enumerate()
                .map(|(i, part)| {
                    // A part alone on its lane would only move: refused, as its chip's is.
                    part_item(words, (i, part), LanesHit::NewLaneWith(NewLaneOf::Part(i)))
                        .enabled(room && !alone(view, i))
                })
                .collect();
            items.push(
                ListItem::item(
                    shows_word(words, LaneShows::Chords),
                    LanesHit::NewLaneWith(NewLaneOf::Chords),
                )
                .lead(shows_lead(LaneShows::Chords))
                .enabled(room),
            );
            if view.has_lyrics && view.lyrics_taken.is_none() {
                items.push(
                    ListItem::item(
                        shows_word(words, LaneShows::Lyrics),
                        LanesHit::NewLaneWith(NewLaneOf::Lyrics),
                    )
                    .lead(shows_lead(LaneShows::Lyrics))
                    .enabled(room),
                );
            }
            items
        }
        LanesList::PartLane(part) => {
            let on = view.parts.get(part).and_then(on_lane);
            // No lane first, then the lanes, then New lane.
            let mut items = Vec::with_capacity(view.lanes.len() + 2);
            items.push(
                ListItem::item(
                    words.msg("lanes-no-lane"),
                    LanesHit::PutPart {
                        part,
                        on: PutOn::None,
                    },
                )
                .checked(on.is_none()),
            );
            // A dedicated lane, of the song's chords or the lyrics, takes no part: left out.
            items.extend(view.lanes.iter().filter(|l| l.takes_parts()).map(|lane| {
                ListItem::item(
                    lane_label(words, lane),
                    LanesHit::PutPart {
                        part,
                        on: PutOn::Lane(lane.letter),
                    },
                )
                .lead(Lead::Badge(lane.letter))
                .checked(on == Some(lane.letter))
            }));
            items.push(
                ListItem::item(
                    words.msg("lanes-new"),
                    LanesHit::PutPart {
                        part,
                        on: PutOn::New,
                    },
                )
                .lead(view.free.map_or(Lead::None, Lead::New))
                .enabled(view.free.is_some() && !alone(view, part)),
            );
            if let Some(choice) = view.chord_part {
                items.push(ListItem::separator());
                items.push(chord_part_item(words, choice, part, LanesHit::ChordPart));
            }
            items
        }
    }
}

/// The items of a list that can be picked, as options: headings and separators left out.
fn options(items: Vec<ListItem<LanesHit>>) -> Vec<DescribedOption<LanesHit>> {
    items
        .into_iter()
        .filter_map(|item| match item {
            ListItem::Item {
                words,
                checked,
                enabled,
                hit,
                ..
            } => Some(DescribedOption {
                label: words,
                hit,
                checked,
                enabled,
            }),
            ListItem::Heading(_) | ListItem::Separator => None,
        })
        .collect()
}

impl LanesView<'_> {
    /// The panel described rather than drawn, in `locale`: each lane's card words and its
    /// settings with the values each takes, *New lane*'s list and each part's lane chip's, all
    /// from the lists the panel itself hangs from its buttons, so a client offers what a click
    /// there would.
    #[must_use]
    pub fn describe(&self, locale: Locale) -> LanesDescription {
        let words = crate::words::messages(locale);
        let lanes = self
            .lanes
            .iter()
            .map(|lane| DescribedLane {
                letter: lane.letter,
                called: lane_label(words, lane),
                badge: badge_words(words, lane),
                sounds: lane.shows.holds_parts() && !lane.parts.is_empty(),
                settings: settings_of(lane, self.parts)
                    .into_iter()
                    .map(|setting| DescribedLaneSetting {
                        setting,
                        label: setting_word(words, setting),
                        value: setting_value(words, lane, setting, self.key),
                        options: options(list_items(
                            words,
                            self,
                            LanesList::Setting(lane.letter, setting),
                            false,
                        )),
                    })
                    .collect(),
            })
            .collect();
        let part_lanes = (0..self.parts.len())
            .map(|part| {
                let mut chip = options(list_items(words, self, LanesList::PartLane(part), false));
                // The chord part ends the chip's list; it is the Parts panel's own choice.
                chip.retain(|o| matches!(o.hit, LanesHit::PutPart { .. }));
                chip
            })
            .collect();
        LanesDescription {
            lanes,
            new_lane: options(list_items(words, self, LanesList::NewLane, false)),
            part_lanes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: FRect = FRect {
        x: 0.0,
        y: 48.0,
        w: 1280.0,
        h: 620.0,
    };

    fn letter(index: usize) -> Letter {
        Letter::from_index(index).unwrap()
    }

    fn part(name: &str, on: Option<usize>) -> PartLine {
        PartLine {
            key: None,
            name: name.into(),
            played: on.is_some(),
            muted: false,
            solo: false,
            lane: on.unwrap_or(0) as u8,
            off_lane: false,
            color: Some((80, 140, 220)),
            icon_color: (80, 140, 220),
            sounding: Some(false),
            kind: PartKind::Keys,
            sings: false,
            chords: false,
        }
    }

    fn lane(index: usize, shows: LaneShows, parts: Vec<usize>) -> LaneLine {
        LaneLine {
            letter: letter(index),
            name: String::new(),
            default_name: String::new(),
            naming: false,
            shows,
            from: ChordsFrom::Detected,
            drawn: LaneInstrument::Keys,
            bass: LaneBass::Auto,
            clef: LaneClef::Auto,
            capo: LaneCapo::NONE,
            drums: LaneDrums::Drums,
            simplify: LaneSimplify::Off,
            wait: None,
            i_play: false,
            solo: false,
            hidden: false,
            parts,
        }
    }

    /// Piano and Bass on lane A, Strings alone on B, Voice on no lane; C shows chords.
    fn song() -> (Vec<PartLine>, Vec<LaneLine>) {
        let parts = vec![
            part("Piano", Some(0)),
            part("Bass", Some(0)),
            part("Strings", Some(1)),
            part("Voice", None),
        ];
        let mut a = lane(0, LaneShows::Notes, vec![0, 1]);
        a.name = "Right hand".into();
        let lanes = vec![
            a,
            lane(1, LaneShows::Notes, vec![2]),
            lane(2, LaneShows::Chords, vec![]),
        ];
        (parts, lanes)
    }

    #[test]
    fn the_panel_is_described_from_its_own_lists() {
        let (parts, lanes) = song();
        let described = view(&parts, &lanes).describe(Locale::English);
        let called: Vec<&str> = described.lanes.iter().map(|l| l.called.as_str()).collect();
        assert_eq!(called[0], "Right hand");
        let (a, c) = (&described.lanes[0], &described.lanes[2]);
        assert!(a.sounds, "a lane with parts sounds");
        assert!(!c.sounds, "a lane of the song's chords makes no sound");
        let names = |lane: &DescribedLane| -> Vec<&str> {
            lane.settings.iter().map(|s| s.setting.name()).collect()
        };
        assert_eq!(names(a), vec!["shows", "drawn", "simplify"]);
        assert_eq!(
            names(c),
            vec!["from", "drawn", "bass"],
            "dedicated: no Shows"
        );
        let drawn = &a.settings[1];
        assert_eq!(drawn.label, "Drawn as");
        let ids: Vec<_> = drawn.options.iter().map(|o| o.hit.option_id()).collect();
        assert_eq!(ids, vec![Some("keys"), Some("staff")]);
        assert!(drawn.options[0].checked);
        assert_eq!(
            drawn.options[1].hit,
            LanesHit::Drawn(letter(0), LaneInstrument::Staff)
        );
        // Voice may go on a new lane; Strings, alone on B, would only move.
        let new: Vec<_> = described.new_lane.iter().map(|o| o.enabled).collect();
        assert_eq!(new, vec![true, true, false, true, true]);
        let chip: Vec<_> = described.part_lanes[3]
            .iter()
            .map(|o| o.hit.option_id())
            .collect();
        assert_eq!(chip, vec![Some("none"), Some("A"), Some("B"), Some("new")]);
        assert!(described.part_lanes[3][0].checked, "Voice is on no lane");
    }

    #[test]
    fn a_capos_frets_name_the_key_played_in() {
        let (parts, mut lanes) = song();
        lanes[2].drawn = LaneInstrument::Guitar;
        lanes[2].capo = LaneCapo::ALL[3];
        let c = letter(2);
        let list = LanesList::Setting(c, LaneSetting::Capo);
        let rows = |v: &LanesView| -> Vec<(String, bool)> {
            list_items(words(), v, list, true)
                .into_iter()
                .filter_map(|row| match row {
                    ListItem::Item { words, checked, .. } => Some((words, checked)),
                    _ => None,
                })
                .collect()
        };
        let plain = rows(&view(&parts, &lanes));
        assert_eq!(plain.len(), 8);
        assert_eq!(plain[0], ("None".to_owned(), false));
        assert_eq!(plain[3], ("3".to_owned(), true), "no key known");
        let keyed = LanesView {
            key: KeySignature::from_name("Bb"),
            ..view(&parts, &lanes)
        };
        assert_eq!(rows(&keyed)[3], ("3, plays in G".to_owned(), true));
        let described = keyed.describe(Locale::English);
        let capo = (described.lanes[2].settings.iter())
            .find(|s| s.setting == LaneSetting::Capo)
            .unwrap();
        assert_eq!(capo.value, "3, plays in G");
        assert_eq!(capo.options[3].hit, LanesHit::Capo(c, LaneCapo::ALL[3]));
        // The lyrics have one on a sheet and as a karaoke screen's rows alike.
        let mut lyrics = lane(3, LaneShows::Lyrics, vec![]);
        for drawn in LaneInstrument::LYRICS {
            lyrics.drawn = drawn;
            assert!(settings_of(&lyrics, &parts).contains(&LaneSetting::Capo));
        }
    }

    #[test]
    fn an_unnamed_lane_is_called_by_its_default_name() {
        let mut lane = lane(0, LaneShows::Notes, vec![0]);
        let label = |lane: &LaneLine| lane.choice(Locale::English).label;
        let shows = label(&lane);
        lane.default_name = "Keys".into();
        assert_eq!((lane.called(), label(&lane).as_str()), ("Keys", "Keys"));
        lane.name = "Right hand".into();
        assert_eq!(
            (lane.called(), label(&lane).as_str()),
            ("Right hand", "Right hand"),
            "the player's name wins"
        );
        lane.name.clear();
        lane.default_name.clear();
        assert_eq!(label(&lane), shows, "called nothing, it says what it shows");
    }

    fn view<'a>(parts: &'a [PartLine], lanes: &'a [LaneLine]) -> LanesView<'a> {
        LanesView {
            lanes,
            parts,
            cursor: None,
            opened: &[],
            slim: false,
            list: None,
            list_scroll: 0.0,
            free: Letter::from_index(lanes.len()),
            has_chart: false,
            has_lyrics: false,
            lyrics_taken: None,
            arranging: false,
            remove_armed: None,
            timelines: None,
            editing: true,
            key: None,
            chord_part: None,
        }
    }

    fn lay_at(scale: Scale, view: &LanesView) -> LanesLayout {
        LanesLayout::new(&Text::debug(), (scale, Locale::English), AREA, view, 0.0)
    }

    fn lay(view: &LanesView) -> LanesLayout {
        lay_at(Scale::mouse(1.0), view)
    }

    fn words() -> &'static Catalog {
        crate::words::messages(Locale::English)
    }

    /// Every widget of the layout, the open list's included.
    fn widgets(layout: &LanesLayout) -> impl Iterator<Item = &ui::Widget<LanesHit>> {
        layout
            .chrome
            .widgets
            .iter()
            .chain(&layout.rows.widgets)
            .chain(layout.list.iter().flat_map(|l| &l.layer.widgets))
    }

    fn rect_of(layout: &LanesLayout, hit: LanesHit) -> Option<FRect> {
        widgets(layout).find(|w| w.hit == Some(hit)).map(|w| w.rect)
    }

    fn center(r: FRect) -> (f32, f32) {
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    /// Asserts each of `hits` is laid out, and a click on its middle hits it; a card's header,
    /// whose middle its buttons may cover, at its chevron.
    fn assert_hits(layout: &LanesLayout, hits: &[LanesHit]) {
        for &hit in hits {
            let rect = rect_of(layout, hit).unwrap_or_else(|| panic!("missing {hit:?}"));
            let (mut x, y) = center(rect);
            if matches!(hit, LanesHit::ToggleOpen(_)) {
                x = rect.x + 16.0;
            }
            assert_eq!(layout.hit(x, y), Some(hit), "{rect:?}");
        }
    }

    fn assert_missing(layout: &LanesLayout, hits: &[LanesHit]) {
        for &hit in hits {
            assert!(rect_of(layout, hit).is_none(), "{hit:?} is there");
        }
    }

    /// Every word the layout draws, on labels and buttons.
    fn labels(layout: &LanesLayout) -> Vec<String> {
        widgets(layout)
            .filter_map(|w| match &w.kind {
                Kind::Label { text, .. } => Some(text.clone()),
                Kind::Button { label, .. } if !label.is_empty() => Some(label.clone()),
                _ => None,
            })
            .collect()
    }

    /// Whether a label saying `words` lies inside `rect`.
    fn says_inside(layout: &LanesLayout, rect: FRect, words: &str) -> bool {
        layout.rows.widgets.iter().any(|w| {
            ui::inside(rect, w.rect.x + w.rect.w / 2.0, w.rect.y + w.rect.h / 2.0)
                && matches!(&w.kind, Kind::Label { text, .. } if text == words)
        })
    }

    /// The items of `list`, as (words, hit, checked, enabled), headings left out.
    fn items(view: &LanesView, list: LanesList) -> Vec<(String, LanesHit, bool, bool)> {
        list_items(words(), view, list, true)
            .into_iter()
            .filter_map(|item| match item {
                ListItem::Item {
                    words,
                    hit,
                    checked,
                    enabled,
                    ..
                } => Some((words, hit, checked, enabled)),
                ListItem::Heading(_) | ListItem::Separator => None,
            })
            .collect()
    }

    fn hits(view: &LanesView, list: LanesList) -> Vec<LanesHit> {
        items(view, list).into_iter().map(|i| i.1).collect()
    }

    /// The clicks of the menu a right-click on `list`'s lane on the Stage opens, top to bottom.
    fn menu_hits(view: &LanesView, list: LanesList) -> Option<Vec<LanesHit>> {
        let anchor = FRect::new(100.0, 100.0, 0.0, 0.0);
        let menu = lane_menu(
            &Text::debug(),
            (Scale::mouse(1.0), Locale::English),
            view,
            list,
            (anchor, AREA),
            true,
        )?;
        Some(menu.layer.widgets.iter().filter_map(|w| w.hit).collect())
    }

    #[test]
    fn a_lane_s_menu_has_its_switches_then_its_settings() {
        let (parts, lanes) = song();
        let view = view(&parts, &lanes);
        let a = letter(0);
        let hits = menu_hits(&view, LanesList::Settings(a)).expect("lane A's menu");
        // The switches the card has, then the rows of its settings list, as the panel has them.
        let mut want = vec![LanesHit::IPlay(a), LanesHit::Solo(a), LanesHit::Hide(a)];
        want.extend(hits_of_settings(&view, a));
        assert_eq!(hits, want);
        // A lane of the song's chords makes no sound: Hide alone, as on its card.
        let c = letter(2);
        let hits = menu_hits(&view, LanesList::Settings(c)).expect("lane C's menu");
        assert_eq!(hits[0], LanesHit::Hide(c));
        assert!(
            !hits
                .iter()
                .any(|h| matches!(h, LanesHit::IPlay(_) | LanesHit::Solo(_))),
            "no I play or Solo on a lane that makes no sound"
        );
    }

    #[test]
    fn a_lane_s_settings_say_wait_on_it_while_wait_mode_is_on_and_it_can_wait() {
        let (parts, mut lanes) = song();
        let (a, b) = (letter(0), letter(1));
        assert!(!hits_of_settings(&view(&parts, &lanes), a).contains(&LanesHit::Wait(a)));
        lanes[0].wait = Some(false);
        lanes[1].wait = Some(true);
        let view = view(&parts, &lanes);
        let first = |l: Letter| {
            items(&view, LanesList::Settings(l))
                .into_iter()
                .next()
                .unwrap()
        };
        let (words, hit, checked, _) = first(a);
        assert_eq!(
            (words.as_str(), hit, checked),
            ("Wait on this lane", LanesHit::Wait(a), false)
        );
        assert_eq!(first(b).1, LanesHit::Wait(b));
        assert!(first(b).2, "checked on the wait lane");
        // The Stage's menu has it too, after the switches.
        let menu = menu_hits(&view, LanesList::Settings(a)).unwrap();
        assert!(menu.contains(&LanesHit::Wait(a)));
    }

    fn hits_of_settings(view: &LanesView, letter: Letter) -> Vec<LanesHit> {
        hits(view, LanesList::Settings(letter))
    }

    #[test]
    fn a_lane_s_menu_opens_a_setting_s_values_and_nothing_else() {
        let (parts, lanes) = song();
        let view = view(&parts, &lanes);
        let a = letter(0);
        let list = LanesList::Setting(a, LaneSetting::Shows);
        assert_eq!(menu_hits(&view, list), Some(hits(&view, list)));
        assert_eq!(
            menu_hits(&view, LanesList::NewLane),
            None,
            "only a lane's own lists"
        );
        assert_eq!(
            menu_hits(&view, LanesList::Settings(letter(5))),
            None,
            "no menu for a lane that is not there"
        );
    }

    #[test]
    fn a_lane_s_summary_is_its_switches_on_and_its_settings() {
        let (parts, mut lanes) = song();
        lanes[0].i_play = true;
        let view = view(&parts, &lanes);
        let lines = lane_summary(Locale::English, &view, lanes[0].letter);
        assert_eq!(
            lines.first().map(String::as_str),
            Some("I play"),
            "{lines:?}"
        );
        assert!(!lines.iter().any(|l| l == "Solo"), "Solo is off: {lines:?}");
        assert!(
            lines
                .iter()
                .any(|l| l.contains("Shows") && l.contains(": ")),
            "{lines:?}"
        );
        assert!(lane_summary(Locale::English, &view, letter(5)).is_empty());
    }

    #[test]
    fn a_lane_s_menu_stays_inside_the_stage() {
        let (parts, lanes) = song();
        let view = view(&parts, &lanes);
        // Opened at the stage's bottom right corner, it turns up and left to stay in it.
        let corner = FRect::new(AREA.x + AREA.w - 1.0, AREA.y + AREA.h - 1.0, 0.0, 0.0);
        let menu = lane_menu(
            &Text::debug(),
            (Scale::mouse(1.0), Locale::English),
            &view,
            LanesList::Settings(letter(0)),
            (corner, AREA),
            true,
        )
        .expect("menu");
        let r = menu.rect;
        assert!(
            r.x >= AREA.x - 0.5 && r.x + r.w <= AREA.x + AREA.w + 0.5,
            "{r:?}"
        );
        assert!(
            r.y >= AREA.y - 0.5 && r.y + r.h <= AREA.y + AREA.h + 0.5,
            "{r:?}"
        );
    }

    #[test]
    fn scroll_to_brings_a_part_s_row_into_view() {
        let parts: Vec<PartLine> = (0..40).map(|i| part(&format!("P{i}"), Some(0))).collect();
        let lanes = vec![lane(0, LaneShows::Notes, (0..40).collect())];
        let opened = [letter(0)];
        let at = |cursor: usize, scroll: f32| {
            let view = LanesView {
                cursor: Some(cursor),
                opened: &opened,
                ..view(&parts, &lanes)
            };
            LanesLayout::new(
                &Text::debug(),
                (Scale::mouse(1.0), Locale::English),
                AREA,
                &view,
                scroll,
            )
        };
        let top = at(39, 0.0);
        assert!(top.max_scroll() > 0.0, "the rows overflow the panel");
        let in_view = |layout: &LanesLayout, part: usize| {
            let row = rect_of(layout, LanesHit::PartSelect(part)).expect("row");
            row.y >= layout.body.y - 0.5 && row.y + row.h <= layout.body.y + layout.body.h + 0.5
        };
        assert!(!in_view(&top, 39), "the last part starts out of view");

        // Down to the last part, and back up to the first.
        let down = top.scroll_to(39, 0.0);
        assert!(down > 0.0 && down <= top.max_scroll());
        let scrolled = at(39, down);
        assert!(in_view(&scrolled, 39));
        let up = scrolled.scroll_to(0, down);
        assert!(up < down);
        assert!(in_view(&at(0, up), 0));

        // A part already in view leaves the scroll as it is; one with no row, too.
        assert_eq!(top.scroll_to(0, 0.0), 0.0);
        assert_eq!(top.scroll_to(99, 12.0), 12.0);
    }

    #[test]
    fn a_folded_card_has_its_badge_switches_and_settings() {
        let (parts, lanes) = song();
        let layout = lay(&view(&parts, &lanes));
        let (a, c) = (letter(0), letter(2));
        assert_hits(
            &layout,
            &[
                LanesHit::Close,
                LanesHit::Slim,
                LanesHit::OpenEvery,
                LanesHit::Views,
                LanesHit::ToggleOpen(a),
                LanesHit::IPlay(a),
                LanesHit::Solo(a),
                LanesHit::Hide(a),
                LanesHit::Settings(a),
                // The +, in the header, folded or not.
                LanesHit::AddPart(a),
                LanesHit::Settings(c),
                LanesHit::Hide(c),
                LanesHit::NewLane,
                // Voice, on no lane, is listed under the lanes with its chip.
                LanesHit::PartNumber(3),
                LanesHit::PartLane(3),
                LanesHit::PartSelect(3),
            ],
        );
        // Folded: the parts on a lane are inside it, not shown.
        assert_missing(&layout, &[LanesHit::PartNumber(0), LanesHit::PartLane(0)]);
        let said = labels(&layout);
        for words in [
            "Right hand",
            "Lane",
            "Notes",
            "Detected · Keys",
            "New lane",
            "Not on a lane",
        ] {
            assert!(said.iter().any(|s| s == words), "{words:?} in {said:?}");
        }
        // Left to right: what it shows, I play, Solo, Hide.
        let x = |hit| rect_of(&layout, hit).unwrap().x;
        assert!(x(LanesHit::Settings(a)) < x(LanesHit::IPlay(a)));
        assert!(x(LanesHit::IPlay(a)) < x(LanesHit::Solo(a)));
        assert!(x(LanesHit::Solo(a)) < x(LanesHit::Hide(a)));
    }

    #[test]
    fn an_unfolded_lane_s_parts_start_where_its_letter_badge_ends() {
        let (parts, lanes) = song();
        let opened = [letter(0)];
        let layout = lay(&LanesView {
            opened: &opened,
            ..view(&parts, &lanes)
        });
        // The badge's target reaches 3 pt past the badge on each side.
        let target = rect_of(&layout, LanesHit::Letter(letter(0))).unwrap();
        let badge_end = target.x + target.w - 3.0;
        for part in [0, 1] {
            let row = rect_of(&layout, LanesHit::PartSelect(part)).unwrap();
            assert!((row.x - badge_end).abs() < 0.5, "part {part} at {}", row.x);
        }
    }

    #[test]
    fn a_card_is_drawn_in_its_letter_s_color() {
        let (parts, lanes) = song();
        let layout = lay(&view(&parts, &lanes));
        let b = letter(1);
        let card = rect_of(&layout, LanesHit::ToggleOpen(b)).unwrap();
        let fills = layout
            .rows
            .widgets
            .iter()
            .filter(|w| ui::inside(card, w.rect.x, w.rect.y + w.rect.h / 2.0))
            .filter(|w| matches!(w.kind, Kind::Fill { color, .. } if color == b.color()))
            .count();
        assert!(fills >= 2, "the stripe and the badge");
        assert!(layout.rows.widgets.iter().any(|w| matches!(
            &w.kind,
            Kind::Label { text, color, .. } if text == "B" && *color == Letter::INK
        )));
    }

    #[test]
    fn a_lane_s_badge_lists_the_other_lanes_to_swap_letters_with() {
        let (parts, lanes) = song();
        let (a, b, c) = (letter(0), letter(1), letter(2));
        let v = view(&parts, &lanes);
        assert_eq!(
            items(&v, LanesList::Letter(a)),
            [
                ("Notes".to_owned(), LanesHit::SwapLetters(a, b), false, true),
                (
                    "Detected · Keys".to_owned(),
                    LanesHit::SwapLetters(a, c),
                    false,
                    true
                ),
            ]
        );
        let rows = list_items(words(), &v, LanesList::Letter(a), true);
        assert_eq!(rows[0], ListItem::heading("Swap letters with"));
        assert!(matches!(rows[1], ListItem::Item { lead: Lead::Badge(l), .. } if l == b));
        // The badge opens it, and it hangs from the badge.
        let layout = lay(&v);
        assert_hits(&layout, &[LanesHit::Letter(a), LanesHit::Letter(c)]);
        let open = lay(&LanesView {
            list: Some(LanesList::Letter(a)),
            ..v
        });
        assert_hits(&open, &[LanesHit::SwapLetters(a, c)]);
        // With one lane, there is none to swap with.
        let one = lay(&view(&parts, &lanes[..1]));
        assert_missing(&one, &[LanesHit::Letter(a)]);
    }

    #[test]
    fn a_chip_s_list_ends_in_set_as_chord_part_after_a_line() {
        let (parts, lanes) = song();
        let choice = ChordPartChoice {
            label: "2 Bass".into(),
            choices: vec![(None, "Auto".into()), (Some(1), "2 Bass".into())],
            chosen: Some(1),
        };
        let v = LanesView {
            chord_part: Some(&choice),
            ..view(&parts, &lanes)
        };
        let rows = |part| list_items(words(), &v, LanesList::PartLane(part), true);
        // A line, then the item: for Piano, naming no chords, dimmed.
        let piano = rows(0);
        assert!(matches!(piano[piano.len() - 2], ListItem::Separator));
        assert_eq!(
            items(&v, LanesList::PartLane(0)).last().unwrap(),
            &(
                "Set as chord part".to_owned(),
                LanesHit::ChordPart(Some(0)),
                false,
                false
            )
        );
        // Bass is the chord part: checked, and a click goes back to Auto.
        assert_eq!(
            items(&v, LanesList::PartLane(1)).last().unwrap(),
            &(
                "Set as chord part".to_owned(),
                LanesHit::ChordPart(None),
                true,
                true
            )
        );
        // With no part naming chords, neither the line nor the item.
        let plain = rows_without(&parts, &lanes);
        assert!(!plain.iter().any(|r| matches!(r, ListItem::Separator)));
        // The line takes no click, and the list lays it out.
        let opened = [letter(0)];
        let layout = lay(&LanesView {
            list: Some(LanesList::PartLane(1)),
            opened: &opened,
            ..v
        });
        assert_hits(&layout, &[LanesHit::ChordPart(None)]);
    }

    fn rows_without(parts: &[PartLine], lanes: &[LaneLine]) -> Vec<ListItem<LanesHit>> {
        list_items(words(), &view(parts, lanes), LanesList::PartLane(0), true)
    }

    #[test]
    fn chords_and_lyrics_no_lane_shows_are_listed_with_the_parts_on_none() {
        let (parts, lanes) = song();
        // `song` has a lane of chords: only the lyrics, for a song with them, are listed.
        let lyrical = LanesView {
            has_lyrics: true,
            ..view(&parts, &lanes)
        };
        let chords = LanesHit::NewLaneWith(NewLaneOf::Chords);
        let lyrics = LanesHit::NewLaneWith(NewLaneOf::Lyrics);
        let with = lay(&lyrical);
        assert_hits(&with, &[lyrics]);
        assert!(rect_of(&with, chords).is_none(), "a lane shows the chords");
        assert!(labels(&with).iter().any(|l| l == "Lyrics"));
        // Under the part on no lane, a square in its color first, as a part's number is.
        let voice = rect_of(&with, LanesHit::PartSelect(3)).unwrap();
        let chip = rect_of(&with, lyrics).unwrap();
        assert!(chip.y > voice.y + voice.h);
        assert!(widgets(&with).any(|w| matches!(
            w.kind,
            Kind::Picture {
                glyph: Glyph::Lyrics,
                ..
            }
        )));
        // With no lane of chords, they are listed too; with the lyrics taken, they are not.
        let notes_only: Vec<LaneLine> = lanes
            .iter()
            .filter(|l| l.shows == LaneShows::Notes)
            .cloned()
            .collect();
        let taken = lay(&LanesView {
            lyrics_taken: Some(letter(5)),
            ..view(&parts, &notes_only)
        });
        assert_hits(&taken, &[chords]);
        assert!(rect_of(&taken, lyrics).is_none());
        // With six lanes there is no room: the chip takes no click.
        let full = lay(&LanesView {
            free: None,
            ..lyrical
        });
        assert!(rect_of(&full, lyrics).is_none());
        assert!(labels(&full).iter().any(|l| l == "Lyrics"));
        // New lane's list leads Chords and Lyrics with the same squares.
        let rows = list_items(words(), &lyrical, LanesList::NewLane, true);
        let lead_of = |hit| {
            rows.iter().find_map(|r| match r {
                ListItem::Item { hit: h, lead, .. } if *h == hit => Some(lead.clone()),
                _ => None,
            })
        };
        assert!(matches!(
            lead_of(chords),
            Some(Lead::Glyph {
                glyph: Glyph::Chords,
                ..
            })
        ));
        assert!(matches!(
            lead_of(lyrics),
            Some(Lead::Glyph {
                glyph: Glyph::Lyrics,
                ..
            })
        ));
    }

    #[test]
    fn out_of_editing_only_the_lanes_and_their_parts_show() {
        let (parts, lanes) = song();
        let opened = [letter(0)];
        let editing = LanesView {
            opened: &opened,
            ..view(&parts, &lanes)
        };
        let making = [
            LanesHit::AddPart(letter(0)),
            LanesHit::NewLane,
            LanesHit::PartLane(3),
        ];
        let edited = lay(&editing);
        assert_hits(&edited, &making);
        assert_hits(&edited, &[LanesHit::Edit]);
        let not = lay(&LanesView {
            editing: false,
            ..editing
        });
        assert_missing(&not, &making);
        assert!(!labels(&not).iter().any(|l| l == "Not on a lane"));
        // The lanes and the parts on them stay, and so does Edit, to come back.
        assert_hits(
            &not,
            &[
                LanesHit::ToggleOpen(letter(0)),
                LanesHit::PartLane(0),
                LanesHit::PartLane(1),
                LanesHit::Edit,
            ],
        );
        assert!(not.content_h < edited.content_h);
        // With no lane yet there is nothing else to do: edited, and Edit takes no click.
        let none = lay(&LanesView {
            editing: false,
            ..view(&parts, &[])
        });
        assert_hits(&none, &[LanesHit::NewLane, LanesHit::PartLane(3)]);
        assert_missing(&none, &[LanesHit::Edit]);
        // The compact sheet has Edit beside Close.
        let sheet = sheet_at(&editing, &LanesSheet::default());
        assert!(
            sheet
                .chrome
                .widgets
                .iter()
                .any(|w| w.hit == Some(LanesHit::Edit))
        );
    }

    #[test]
    fn with_timelines_a_part_s_row_has_its_timeline_under_its_name() {
        let (parts, lanes) = song();
        let opened = [letter(0)];
        let busy = [[0.5; TIMELINE_BINS]; 4];
        let bars = |layout: &LanesLayout| -> Vec<FRect> {
            widgets(layout)
                .filter(|w| matches!(w.kind, Kind::Bars { .. }))
                .map(|w| w.rect)
                .collect()
        };
        let plain = LanesView {
            opened: &opened,
            ..view(&parts, &lanes)
        };
        assert!(bars(&lay(&plain)).is_empty(), "none while hidden");
        let layout = lay(&LanesView {
            timelines: Some((&busy, 0.25)),
            ..plain
        });
        let bars = bars(&layout);
        // A's two parts and the part on no lane: a timeline in each row, left of its chip.
        let shown: Vec<usize> = (0..parts.len())
            .filter(|&i| rect_of(&layout, LanesHit::PartSelect(i)).is_some())
            .collect();
        assert_eq!(bars.len(), shown.len());
        let row_bar = |i: usize| {
            let row = rect_of(&layout, LanesHit::PartSelect(i)).unwrap();
            let bar = *bars
                .iter()
                .find(|b| ui::inside(row, b.x + b.w / 2.0, b.y + b.h / 2.0))
                .unwrap_or_else(|| panic!("part {i}: a timeline in its row"));
            (row, bar)
        };
        for &i in &shown {
            let (_, bar) = row_bar(i);
            let chip = rect_of(&layout, LanesHit::PartLane(i)).unwrap();
            assert!(bar.x + bar.w <= chip.x, "part {i}: left of its chip");
        }
        // The rows of one card line up: their timelines start and end at the same place.
        let (a0, a1) = (row_bar(0), row_bar(1));
        assert!((a0.0.x - a1.0.x).abs() < 0.5, "both on A");
        assert!((a0.1.x - a1.1.x).abs() < 0.5 && (a0.1.w - a1.1.w).abs() < 0.5);
    }

    #[test]
    fn an_unfolded_card_lists_its_parts_and_add_a_part() {
        let (parts, lanes) = song();
        let a = letter(0);
        let opened = [a];
        let folded = lay(&view(&parts, &lanes));
        let layout = lay(&LanesView {
            opened: &opened,
            cursor: Some(1),
            ..view(&parts, &lanes)
        });
        assert_hits(
            &layout,
            &[
                LanesHit::ToggleOpen(a),
                LanesHit::PartNumber(0),
                LanesHit::PartLane(0),
                LanesHit::PartSelect(0),
                LanesHit::PartNumber(1),
                LanesHit::PartLane(1),
                LanesHit::AddPart(a),
                LanesHit::Settings(a),
            ],
        );
        // B stays folded.
        assert_missing(&layout, &[LanesHit::PartLane(2)]);
        assert!(layout.content_h > folded.content_h);
        // Indented inside the card, under its header.
        let header = rect_of(&layout, LanesHit::ToggleOpen(a)).unwrap();
        let row = rect_of(&layout, LanesHit::PartSelect(0)).unwrap();
        assert!(row.x > header.x + 10.0);
        assert!(row.y >= header.y + header.h);
        // A part's chip is its lane's badge.
        let chip = rect_of(&layout, LanesHit::PartLane(0)).unwrap();
        assert!(says_inside(&layout, chip, "A"));
        assert!(all_lanes_opened(&LanesView {
            opened: &[a, letter(1), letter(2)],
            ..view(&parts, &lanes)
        }));
        assert!(!all_lanes_opened(&LanesView {
            opened: &opened,
            ..view(&parts, &lanes)
        }));
    }

    /// Whether a dedicated lane's mark, `glyph` on its square, is drawn in its card's header.
    fn marked(layout: &LanesLayout, letter: Letter, glyph: Glyph) -> bool {
        let header = rect_of(layout, LanesHit::Hide(letter)).unwrap();
        layout.rows.widgets.iter().any(|w| {
            matches!(w.kind, Kind::Picture { glyph: g, .. } if g == glyph)
                && w.rect.y < header.y + header.h
                && w.rect.y + w.rect.h > header.y
        })
    }

    #[test]
    fn a_dedicated_lane_offers_hide_alone_takes_no_part_and_says_what_it_is() {
        let (mut parts, mut lanes) = song();
        lanes[1].shows = LaneShows::Lyrics;
        lanes[1].parts.clear();
        let (b, c) = (letter(1), letter(2));
        let opened = [b, c];
        let lay_open = |parts: &[PartLine], lanes: &[LaneLine]| {
            lay(&LanesView {
                opened: &opened,
                ..view(parts, lanes)
            })
        };
        let layout = lay_open(&parts, &lanes);
        assert_hits(&layout, &[LanesHit::Hide(b), LanesHit::Settings(b)]);
        assert_missing(
            &layout,
            &[
                LanesHit::IPlay(b),
                LanesHit::Solo(b),
                LanesHit::ToggleOpen(b),
                LanesHit::AddPart(b),
            ],
        );
        assert!(labels(&layout).iter().any(|s| s == "Lyrics"));
        assert!(marked(&layout, b, Glyph::Lyrics));
        // C, of the song's chords: nothing to unfold or sound, and no + either, as it takes no
        // part; called Song chords, its mark the chords' picture.
        assert_missing(
            &layout,
            &[
                LanesHit::ToggleOpen(c),
                LanesHit::AddPart(c),
                LanesHit::IPlay(c),
                LanesHit::Solo(c),
            ],
        );
        assert!(labels(&layout).iter().any(|s| s == "Song chords"));
        assert!(marked(&layout, c, Glyph::Chords));
        // Named, it says its name, and keeps its mark.
        lanes[2].name = "Chart".into();
        let layout = lay_open(&parts, &lanes);
        assert!(!labels(&layout).iter().any(|s| s == "Song chords"));
        assert!(marked(&layout, c, Glyph::Chords));
        // A lane of chords with parts, a lane of notes turned to chords, draws their chords: it
        // takes parts, sounds them, lists them, and has no mark.
        parts[3] = part("Voice", Some(2));
        lanes[2].parts = vec![3];
        let layout = lay_open(&parts, &lanes);
        assert_hits(
            &layout,
            &[
                LanesHit::IPlay(c),
                LanesHit::Solo(c),
                LanesHit::PartLane(3),
                LanesHit::AddPart(c),
            ],
        );
        assert!(!marked(&layout, c, Glyph::Chords));
    }

    #[test]
    fn the_settings_list_has_a_row_per_setting_then_rename_and_remove() {
        let (parts, mut lanes) = song();
        let (a, c) = (letter(0), letter(2));
        let v = view(&parts, &lanes);
        assert_eq!(
            hits(&v, LanesList::Settings(a)),
            [
                LanesHit::Setting(a, LaneSetting::Shows),
                LanesHit::Setting(a, LaneSetting::Drawn),
                LanesHit::Setting(a, LaneSetting::Simplify),
                LanesHit::Rename(a),
                LanesHit::Remove(a),
            ]
        );
        let rows = list_items(words(), &v, LanesList::Settings(a), true);
        assert!(matches!(
            &rows[0],
            ListItem::Item { words, detail: Some(d), more: true, .. }
                if words == "Shows" && d == "Notes"
        ));
        // Remove lane, clicked once, asks for the second click on its own row.
        let said = |v: &LanesView| match list_items(words(), v, LanesList::Settings(a), true).pop()
        {
            Some(ListItem::Item { words, .. }) => words,
            other => panic!("{other:?}"),
        };
        assert_eq!(said(&v), "Remove lane");
        let armed = LanesView {
            remove_armed: Some(a),
            ..v
        };
        assert_eq!(said(&armed), "Sure? Remove lane");
        // The song's chords on keys, a dedicated lane: no Shows, as its kind is fixed; where
        // from, drawn as, and the bass.
        let setting = |s| LanesHit::Setting(c, s);
        assert_eq!(
            hits(&v, LanesList::Settings(c)),
            [
                setting(LaneSetting::From),
                setting(LaneSetting::Drawn),
                setting(LaneSetting::Bass),
                LanesHit::Rename(c),
                LanesHit::Remove(c),
            ]
        );
        // On a guitar no bass; on a staff the clef too.
        lanes[2].drawn = LaneInstrument::Guitar;
        let v = view(&parts, &lanes);
        assert!(!hits(&v, LanesList::Settings(c)).contains(&setting(LaneSetting::Bass)));
        assert!(hits(&v, LanesList::Settings(c)).contains(&setting(LaneSetting::Capo)));
        lanes[2].drawn = LaneInstrument::Staff;
        let v = view(&parts, &lanes);
        let staff = hits(&v, LanesList::Settings(c));
        assert!(staff.contains(&setting(LaneSetting::Bass)));
        assert!(staff.contains(&setting(LaneSetting::Clef)));
        assert!(!staff.contains(&setting(LaneSetting::Capo)), "no strings");
        // A lane of notes offers how its drums are split only with a drum part on it.
        let b = letter(1);
        let drums = LanesHit::Setting(b, LaneSetting::Drums);
        assert!(!hits(&v, LanesList::Settings(b)).contains(&drums));
        let mut parts = parts.clone();
        parts[2].kind = PartKind::Drums;
        let v = view(&parts, &lanes);
        assert!(hits(&v, LanesList::Settings(b)).contains(&drums));
        let rows = list_items(words(), &v, LanesList::Setting(b, LaneSetting::Drums), true);
        assert_eq!(rows[0], ListItem::heading("Drums"));
        assert_eq!(
            hits(&v, LanesList::Setting(b, LaneSetting::Drums)),
            [
                LanesHit::Drums(b, LaneDrums::Drums),
                LanesHit::Drums(b, LaneDrums::Sounds)
            ]
        );

        // Opened, it hangs from the badge, and its rows hit.
        let layout = lay(&LanesView {
            list: Some(LanesList::Settings(c)),
            ..v
        });
        let badge = rect_of(&layout, LanesHit::Settings(c)).unwrap();
        let list = layout.list.as_ref().expect("the list");
        assert!(list.rect.y >= badge.y + badge.h);
        assert_hits(
            &layout,
            &[
                setting(LaneSetting::Clef),
                LanesHit::Remove(c),
                LanesHit::Rename(c),
            ],
        );
    }

    #[test]
    fn a_lane_of_notes_is_drawn_on_keys_or_a_staff_with_a_grand_clef() {
        let (parts, mut lanes) = song();
        let a = letter(0);
        let v = view(&parts, &lanes);
        // Keys or a staff, keys checked; no clef on keys.
        assert_eq!(
            hits(&v, LanesList::Setting(a, LaneSetting::Drawn)),
            [
                LanesHit::Drawn(a, LaneInstrument::Keys),
                LanesHit::Drawn(a, LaneInstrument::Staff)
            ]
        );
        assert!(
            !hits(&v, LanesList::Settings(a)).contains(&LanesHit::Setting(a, LaneSetting::Clef))
        );
        // On a staff: the clef, with the grand staff, which a lane of chords has not.
        lanes[0].drawn = LaneInstrument::Staff;
        lanes[0].clef = LaneClef::Grand;
        let v = view(&parts, &lanes);
        assert!(
            hits(&v, LanesList::Settings(a)).contains(&LanesHit::Setting(a, LaneSetting::Clef))
        );
        let clefs = items(&v, LanesList::Setting(a, LaneSetting::Clef));
        assert_eq!(clefs.len(), 4);
        assert!(
            clefs
                .iter()
                .any(|i| i.1 == LanesHit::Clef(a, LaneClef::Grand) && i.2)
        );
        assert_eq!(badge_words(words(), &lanes[0]), "Notes · Staff");
        // A lane of chords on a staff keeps three clefs.
        let c = letter(2);
        lanes[2].drawn = LaneInstrument::Staff;
        let v = view(&parts, &lanes);
        assert_eq!(items(&v, LanesList::Setting(c, LaneSetting::Clef)).len(), 3);
        // A guitar kept from a lane of chords reads as keys.
        lanes[0].drawn = LaneInstrument::Guitar;
        let v = view(&parts, &lanes);
        let drawn = items(&v, LanesList::Setting(a, LaneSetting::Drawn));
        assert!(
            drawn
                .iter()
                .any(|i| i.1 == LanesHit::Drawn(a, LaneInstrument::Keys) && i.2)
        );
        assert_eq!(badge_words(words(), &lanes[0]), "Notes");
    }

    #[test]
    fn a_setting_s_values_check_the_current_one_and_dim_what_cannot_be() {
        let (parts, mut lanes) = song();
        let (a, b, c) = (letter(0), letter(1), letter(2));
        let v = view(&parts, &lanes);
        // Shows, on a lane of notes: notes checked, or chords; never lyrics, which would take
        // its parts off, even in a song with lyrics and no lane of them.
        let with_lyrics = LanesView {
            has_lyrics: true,
            ..v
        };
        let state: Vec<_> = items(&with_lyrics, LanesList::Setting(a, LaneSetting::Shows))
            .into_iter()
            .map(|i| (i.1, i.2, i.3))
            .collect();
        assert_eq!(
            state,
            [
                (LanesHit::Shows(a, LaneShows::Notes), true, true),
                (LanesHit::Shows(a, LaneShows::Chords), false, true),
            ]
        );
        // The song's chords, a dedicated lane, cannot turn to anything, lyrics included.
        assert!(items(&with_lyrics, LanesList::Setting(c, LaneSetting::Shows)).is_empty());
        assert!(items(&with_lyrics, LanesList::Setting(b, LaneSetting::Shows)).len() == 2);
        // From: the chart only with a chart.
        let from = items(&v, LanesList::Setting(c, LaneSetting::From));
        assert_eq!(
            from.iter().map(|i| (i.1, i.2, i.3)).collect::<Vec<_>>(),
            [
                (LanesHit::From(c, ChordsFrom::Chart), false, false),
                (LanesHit::From(c, ChordsFrom::Detected), true, true),
                (LanesHit::From(c, ChordsFrom::ChordPart), false, true),
            ]
        );
        let charted = LanesView {
            has_chart: true,
            ..v
        };
        assert!(items(&charted, LanesList::Setting(c, LaneSetting::From))[0].3);
        // Drawn as, bass and clef: every value, the current one checked.
        lanes[2].drawn = LaneInstrument::Staff;
        lanes[2].bass = LaneBass::Off;
        lanes[2].clef = LaneClef::Bass;
        let v = view(&parts, &lanes);
        for (setting, count, checked) in [
            (
                LaneSetting::Drawn,
                5,
                LanesHit::Drawn(c, LaneInstrument::Staff),
            ),
            (LaneSetting::Bass, 3, LanesHit::Bass(c, LaneBass::Off)),
            (LaneSetting::Clef, 3, LanesHit::Clef(c, LaneClef::Bass)),
        ] {
            let values = items(&v, LanesList::Setting(c, setting));
            assert_eq!(values.len(), count);
            assert!(values.iter().all(|i| i.3));
            let on: Vec<_> = values.iter().filter(|i| i.2).map(|i| i.1).collect();
            assert_eq!(on, [checked]);
        }
        // Opened in place of the settings, under the same badge, with a heading naming it.
        let layout = lay(&LanesView {
            list: Some(LanesList::Setting(c, LaneSetting::Clef)),
            ..v
        });
        assert_hits(&layout, &[LanesHit::Clef(c, LaneClef::Treble)]);
        let rows = list_items(words(), &v, LanesList::Setting(c, LaneSetting::Clef), true);
        assert_eq!(rows[0], ListItem::heading("Clef"));
    }

    #[test]
    fn add_a_part_lists_the_parts_not_on_the_lane() {
        let (parts, lanes) = song();
        let b = letter(1);
        let v = view(&parts, &lanes);
        let put = |part| LanesHit::PutPart {
            part,
            on: PutOn::Lane(b),
        };
        assert_eq!(hits(&v, LanesList::AddPart(b)), [put(0), put(1), put(3)]);
        // Each led by its number on its color, its lane after its name.
        // Under a heading saying what it does; each led by its number on its color, its lane
        // after its name.
        let rows = list_items(words(), &v, LanesList::AddPart(b), true);
        assert_eq!(rows[0], ListItem::heading("Add a part"));
        assert!(matches!(
            &rows[1],
            ListItem::Item { lead: Lead::Number { number: 1, .. }, detail: Some(d), .. }
                if d == "Lane A"
        ));
        assert!(matches!(&rows[3], ListItem::Item { detail: None, .. }));

        let opened = [b];
        let layout = lay(&LanesView {
            opened: &opened,
            list: Some(LanesList::AddPart(b)),
            ..v
        });
        let add = rect_of(&layout, LanesHit::AddPart(b)).unwrap();
        assert!(layout.list.as_ref().unwrap().rect.y >= add.y + add.h);
        assert_hits(&layout, &[put(3)]);
    }

    #[test]
    fn new_lane_lists_the_parts_then_chords_then_lyrics() {
        let (parts, lanes) = song();
        let v = view(&parts, &lanes);
        let with = LanesHit::NewLaneWith;
        let state: Vec<_> = items(&v, LanesList::NewLane)
            .into_iter()
            .map(|i| (i.1, i.3))
            .collect();
        // Strings is alone on B: a new lane would only move it.
        assert_eq!(
            state,
            [
                (with(NewLaneOf::Part(0)), true),
                (with(NewLaneOf::Part(1)), true),
                (with(NewLaneOf::Part(2)), false),
                (with(NewLaneOf::Part(3)), true),
                (with(NewLaneOf::Chords), true),
            ]
        );
        let lyrics = LanesView {
            has_lyrics: true,
            ..v
        };
        assert_eq!(
            hits(&lyrics, LanesList::NewLane).last(),
            Some(&with(NewLaneOf::Lyrics))
        );
        let taken = LanesView {
            lyrics_taken: Some(letter(2)),
            ..lyrics
        };
        assert!(!hits(&taken, LanesList::NewLane).contains(&with(NewLaneOf::Lyrics)));

        let layout = lay(&LanesView {
            list: Some(LanesList::NewLane),
            ..v
        });
        assert_hits(
            &layout,
            &[with(NewLaneOf::Part(3)), with(NewLaneOf::Chords)],
        );
        // The button shows the lane it would make, D, as an outline in D's color with a plus:
        // no letter, which would read as a lane there is.
        let button = rect_of(&layout, LanesHit::NewLane).unwrap();
        assert!(!says_inside(&layout, button, "D"));
        let inside = |w: &&ui::Widget<LanesHit>| {
            w.rect.x >= button.x
                && w.rect.y >= button.y
                && w.rect.x + w.rect.w <= button.x + button.w
                && w.rect.y + w.rect.h <= button.y + button.h
        };
        let d = letter(3).color();
        assert!(
            widgets(&layout)
                .filter(inside)
                .any(|w| matches!(w.kind, Kind::Outline { color, .. } if color == d))
        );
        assert!(widgets(&layout).filter(inside).any(|w| matches!(
            w.kind,
            Kind::Label { ref text, color, .. } if text == "+" && color == d
        )));
    }

    #[test]
    fn new_lane_is_dim_with_six_lanes() {
        let parts: Vec<PartLine> = (0..6).map(|i| part("Part", Some(i))).collect();
        let lanes: Vec<LaneLine> = (0..6).map(|i| lane(i, LaneShows::Notes, vec![i])).collect();
        let v = view(&parts, &lanes);
        assert_eq!(v.free, None);
        let layout = lay(&v);
        assert_missing(&layout, &[LanesHit::NewLane]);
        assert!(labels(&layout).iter().any(|s| s == "New lane"));
        // Its list, were it open, offers nothing; nor does a chip's New lane.
        assert!(items(&v, LanesList::NewLane).iter().all(|i| !i.3));
        assert!(!items(&v, LanesList::PartLane(0)).last().unwrap().3);
    }

    #[test]
    fn a_chip_lists_no_lane_the_lanes_and_new_lane() {
        let (parts, lanes) = song();
        let v = view(&parts, &lanes);
        let put = |part, on| LanesHit::PutPart { part, on };
        let (a, b) = (letter(0), letter(1));
        // Piano, on A: A checked, B offered, C (the song's chords, taking no part) left out, a new
        // lane is D.
        let piano = items(&v, LanesList::PartLane(0));
        assert_eq!(
            piano
                .iter()
                .map(|i| (i.0.as_str(), i.1, i.2, i.3))
                .collect::<Vec<_>>(),
            [
                ("No lane", put(0, PutOn::None), false, true),
                ("Right hand", put(0, PutOn::Lane(a)), true, true),
                ("Notes", put(0, PutOn::Lane(b)), false, true),
                ("New lane", put(0, PutOn::New), false, true),
            ]
        );
        let rows = list_items(words(), &v, LanesList::PartLane(0), true);
        assert!(matches!(
            rows[0],
            ListItem::Item {
                lead: Lead::None,
                ..
            }
        ));
        assert!(matches!(rows[1], ListItem::Item { lead: Lead::Badge(l), .. } if l == a));
        assert!(matches!(
            rows.last(),
            Some(ListItem::Item { lead: Lead::New(l), .. }) if *l == letter(3)
        ));
        // Strings, alone on B: no new lane. Voice, on none: No lane checked.
        assert!(!items(&v, LanesList::PartLane(2)).last().unwrap().3);
        let voice = items(&v, LanesList::PartLane(3));
        assert!(voice[0].2);
        assert_eq!(voice.iter().filter(|i| i.2).count(), 1);

        let layout = lay(&LanesView {
            list: Some(LanesList::PartLane(3)),
            ..v
        });
        assert_hits(&layout, &[put(3, PutOn::Lane(b)), put(3, PutOn::New)]);
    }

    #[test]
    fn an_open_list_answers_first_and_closes_off_it() {
        let (parts, lanes) = song();
        let a = letter(0);
        let layout = lay(&LanesView {
            list: Some(LanesList::Settings(a)),
            ..view(&parts, &lanes)
        });
        let close = layout
            .chrome
            .widgets
            .iter()
            .find(|w| w.hit == Some(LanesHit::Close))
            .unwrap()
            .rect;
        let (x, y) = center(close);
        assert_eq!(layout.hit(x, y), Some(LanesHit::ListClose));
        let (x, y) = center(layout.list.as_ref().unwrap().rect);
        assert!(layout.covers(x, y));
        assert_eq!(layout.hit(5.0, AREA.y + 5.0), Some(LanesHit::ListClose));
        // A list whose button is not laid out (a lane's +, out of editing) is not opened.
        let folded = lay(&LanesView {
            list: Some(LanesList::AddPart(a)),
            editing: false,
            ..view(&parts, &lanes)
        });
        assert!(folded.list.is_none());
    }

    #[test]
    fn a_list_flips_above_its_button_and_stays_in_the_panel_s_column() {
        // Four lanes, then six parts on no lane: the last one's chip sits near the panel's
        // foot, with no room under it for the lanes' list.
        let parts: Vec<PartLine> = (0..10)
            .map(|i| part(&format!("Part {i}"), (i < 4).then_some(i)))
            .collect();
        let lanes: Vec<LaneLine> = (0..4).map(|i| lane(i, LaneShows::Notes, vec![i])).collect();
        let v = view(&parts, &lanes);
        let plain = lay(&v);
        let last = parts.len() - 1;
        let chip = rect_of(&plain, LanesHit::PartLane(last)).unwrap();
        assert!(chip.y + chip.h <= plain.body.y + plain.body.h, "in view");
        let layout = lay(&LanesView {
            list: Some(LanesList::PartLane(last)),
            ..v
        });
        let list = layout.list.as_ref().unwrap().rect;
        assert!(list.y + list.h <= chip.y + 0.01, "{list:?} above {chip:?}");
        let column = layout.panel.rect;
        assert!(list.x >= column.x - 0.01 && list.x + list.w <= column.x + column.w + 0.01);
        assert!(list.y >= AREA.y - 0.01 && list.y + list.h <= AREA.y + AREA.h + 0.01);
    }

    #[test]
    fn the_rows_scroll_and_take_no_click_off_the_body() {
        let parts: Vec<PartLine> = (0..6).map(|i| part("Part", Some(i))).collect();
        let lanes: Vec<LaneLine> = (0..6).map(|i| lane(i, LaneShows::Notes, vec![i])).collect();
        let opened = Letter::ALL;
        let short = FRect::new(0.0, 48.0, 1280.0, 300.0);
        let at = |scroll| {
            LanesLayout::new(
                &Text::debug(),
                (Scale::mouse(1.0), Locale::English),
                short,
                &LanesView {
                    opened: &opened,
                    ..view(&parts, &lanes)
                },
                scroll,
            )
        };
        let top = at(0.0);
        let max = top.max_scroll();
        assert!(max > 0.0);
        let end = at(max + 500.0);
        let moved = |hit| rect_of(&top, hit).unwrap().y - rect_of(&end, hit).unwrap().y;
        assert!((moved(LanesHit::ToggleOpen(letter(0))) - max).abs() < 0.01);
        // Scrolled to the end, the last card is in view and the first is not.
        let first = rect_of(&end, LanesHit::IPlay(letter(0))).unwrap();
        assert!(first.y + first.h < end.body.y);
        let (x, y) = center(first);
        assert_eq!(end.hit(x, y), None);
        assert_hits(
            &end,
            &[LanesHit::IPlay(letter(5)), LanesHit::AddPart(letter(5))],
        );
        assert_eq!(at(-20.0).rows.widgets, top.rows.widgets);
    }

    #[test]
    fn the_slim_panel_is_narrower_and_keeps_every_control() {
        let (parts, lanes) = song();
        let a = letter(0);
        let opened = [a];
        let whole = lay(&LanesView {
            opened: &opened,
            ..view(&parts, &lanes)
        });
        let slim = lay(&LanesView {
            opened: &opened,
            slim: true,
            ..view(&parts, &lanes)
        });
        assert!(slim.panel.rect.w < whole.panel.rect.w);
        // The header folds the card off its buttons: left of the name, by the chevron.
        let header = rect_of(&slim, LanesHit::ToggleOpen(a)).unwrap();
        assert_eq!(
            slim.hit(header.x + 16.0, header.y + header.h / 2.0),
            Some(LanesHit::ToggleOpen(a))
        );
        assert_hits(
            &slim,
            &[
                LanesHit::Slim,
                LanesHit::IPlay(a),
                LanesHit::Solo(a),
                LanesHit::Hide(a),
                LanesHit::Settings(a),
                LanesHit::PartLane(0),
                LanesHit::AddPart(a),
                LanesHit::NewLane,
            ],
        );
        // The switches are pictures alone; the kinds' pictures give the names their room.
        for hit in [LanesHit::IPlay(a), LanesHit::Solo(a), LanesHit::Hide(a)] {
            assert!(slim.rows.widgets.iter().any(|w| w.hit == Some(hit)
                && matches!(&w.kind, Kind::Button { label, glyph: Some(_), .. } if label.is_empty())));
        }
        assert!(slim.kinds.is_empty());
        assert!(!whole.kinds.is_empty());
    }

    #[test]
    fn every_button_is_a_finger_s_size_on_a_touch_screen() {
        let (parts, lanes) = song();
        let a = letter(0);
        let opened = [a];
        let s = Scale::touch(1.0);
        for slim in [false, true] {
            let layout = lay_at(
                s,
                &LanesView {
                    opened: &opened,
                    slim,
                    ..view(&parts, &lanes)
                },
            );
            for w in &layout.rows.widgets {
                if matches!(w.kind, Kind::Button { .. }) && w.hit.is_some() {
                    assert!(
                        w.rect.h >= s.target() - 0.01 && w.rect.w >= s.target() - 0.01,
                        "{slim}: {:?} {:?}",
                        w.hit,
                        w.rect
                    );
                }
            }
            // The header's buttons stay inside the card, with room for the name.
            let header = rect_of(&layout, LanesHit::ToggleOpen(a)).unwrap();
            for hit in [LanesHit::Settings(a), LanesHit::IPlay(a), LanesHit::Hide(a)] {
                let r = rect_of(&layout, hit).unwrap();
                assert!(
                    r.x >= header.x && r.x + r.w <= header.x + header.w,
                    "{slim}: {hit:?}"
                );
                assert!(r.h <= header.h);
            }
        }
    }

    #[test]
    fn with_no_lanes_a_line_says_to_put_a_part_on_one() {
        let parts = vec![part("Piano", None), part("Bass", None)];
        let v = view(&parts, &[]);
        let layout = lay(&v);
        let said = labels(&layout).join(" ");
        assert!(said.contains("Put a part on a lane"), "{said}");
        assert_hits(
            &layout,
            &[
                LanesHit::NewLane,
                LanesHit::PartLane(0),
                LanesHit::PartLane(1),
            ],
        );
        assert!(!all_lanes_opened(&v));
        // A part on no lane's chip is a dim dash.
        let chip = rect_of(&layout, LanesHit::PartLane(0)).unwrap();
        assert!(says_inside(&layout, chip, "\u{2013}"));
    }

    #[test]
    fn a_lane_s_light_is_lit_while_any_of_its_parts_sounds() {
        // A holds the quiet Piano alone; B holds Bass, sounding.
        let mut parts = vec![part("Piano", Some(0)), part("Bass", Some(1))];
        parts[1].sounding = Some(true);
        let lanes = vec![
            lane(0, LaneShows::Notes, vec![0]),
            lane(1, LaneShows::Notes, vec![1]),
        ];
        let dots = |parts: &[PartLine]| -> Vec<Rgb> {
            let layout = lay(&view(parts, &lanes));
            let mut dots: Vec<(f32, Rgb)> = layout
                .rows
                .widgets
                .iter()
                .filter_map(|w| match w.kind {
                    Kind::Dot { color } => Some((w.rect.y, color)),
                    _ => None,
                })
                .collect();
            dots.sort_by(|a, b| a.0.total_cmp(&b.0));
            dots.into_iter().map(|(_, color)| color).collect()
        };
        assert_eq!(dots(&parts), [theme::LINE, theme::CONNECTED]);
        for part in &mut parts {
            part.sounding = None;
        }
        assert!(dots(&parts).is_empty(), "no lights while they are off");
    }

    #[test]
    fn the_slim_panel_s_name_has_as_much_room_on_a_touch_screen_as_with_a_mouse() {
        // Five buttons a finger's size, with the usual gap between them, left "Lanes" cut to
        // "La…" on an iPad. The debug font is wider than any name, so the room is all it gets.
        let parts = vec![part("Piano", None)];
        let room = |touch: bool, locale: Locale| {
            let layout = LanesLayout::new(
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
                &LanesView {
                    slim: true,
                    ..view(&parts, &[])
                },
                0.0,
            );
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
        };
        for locale in Locale::ALL.iter().copied() {
            let (touch, mouse) = (room(true, locale), room(false, locale));
            assert!(touch >= mouse - 0.01, "{locale:?}: {touch} < {mouse}");
            assert!(touch >= 80.0, "{locale:?}: {touch}");
        }
    }

    #[test]
    fn arrange_stands_in_the_header_lit_while_arranging_and_dim_with_one_lane() {
        let (parts, lanes) = song();
        assert!(lanes.len() >= 2);
        let arrange_on = |layout: &LanesLayout| {
            widgets(layout).find_map(|w| match (&w.kind, w.hit) {
                (Kind::Button { on, .. }, Some(LanesHit::Arrange)) => Some(*on),
                _ => None,
            })
        };
        let layout = lay(&view(&parts, &lanes));
        assert_hits(&layout, &[LanesHit::Arrange, LanesHit::Views]);
        let x = |hit| rect_of(&layout, hit).unwrap().x;
        assert!(x(LanesHit::Arrange) < x(LanesHit::Views), "left of Views");
        assert_eq!(arrange_on(&layout), Some(false));
        let arranging = lay(&LanesView {
            arranging: true,
            ..view(&parts, &lanes)
        });
        assert_eq!(arrange_on(&arranging), Some(true), "lit while arranging");
        // One lane has nothing to arrange: the picture stays, dim, and takes no click.
        let one = &lanes[..1];
        let alone = lay(&view(&parts, one));
        assert_missing(&alone, &[LanesHit::Arrange]);
        assert!(alone.chrome.widgets.iter().any(|w| matches!(
            w.kind,
            Kind::Picture {
                glyph: Glyph::Arrange,
                color: theme::LINE
            }
        )));
        // Unless the lanes are being arranged: it is how to stop.
        let stopping = lay(&LanesView {
            arranging: true,
            ..view(&parts, one)
        });
        assert_hits(&stopping, &[LanesHit::Arrange]);
    }

    /// The panel as the compact sheet lays it out on an iPhone in portrait, a finger's sizes.
    fn sheet_at(view: &LanesView, sheet: &LanesSheet) -> LanesLayout {
        LanesLayout::sheet(
            &Text::debug(),
            (Scale::touch(1.0), Locale::English),
            FRect::new(0.0, 59.0, 393.0, 700.0),
            view,
            sheet,
            0.0,
        )
    }

    #[test]
    fn the_compact_sheet_is_a_phone_wide_its_header_close_alone() {
        let (parts, lanes) = song();
        let a = letter(0);
        let opened = [a];
        let v = LanesView {
            opened: &opened,
            ..view(&parts, &lanes)
        };
        let layout = sheet_at(&v, &LanesSheet::default());
        assert!(layout.panel.rect.w <= 393.0 + 0.01);
        assert_hits(
            &layout,
            &[
                LanesHit::Close,
                LanesHit::IPlay(a),
                LanesHit::Solo(a),
                LanesHit::Hide(a),
                LanesHit::Settings(a),
                LanesHit::PartLane(0),
                LanesHit::AddPart(a),
                LanesHit::NewLane,
            ],
        );
        assert_missing(
            &layout,
            &[
                LanesHit::Slim,
                LanesHit::Views,
                LanesHit::OpenEvery,
                LanesHit::Arrange,
            ],
        );
        assert_eq!(layout.shape_button, None, "no shape given");
        let s = Scale::touch(1.0);
        for w in layout.rows.widgets.iter().chain(&layout.chrome.widgets) {
            if matches!(w.kind, Kind::Button { .. }) && w.hit.is_some() {
                assert!(
                    w.rect.h >= s.target() - 0.01 && w.rect.w >= s.target() - 0.01,
                    "{:?} {:?}",
                    w.hit,
                    w.rect
                );
            }
        }
        // A compact screen names no lanes: no Rename among a lane's settings.
        let settings = sheet_at(
            &LanesView {
                list: Some(LanesList::Settings(a)),
                ..v
            },
            &LanesSheet::default(),
        );
        assert_hits(&settings, &[LanesHit::Remove(a)]);
        assert_missing(&settings, &[LanesHit::Rename(a)]);
    }

    #[test]
    fn the_compact_shape_button_stands_beside_new_lane_with_the_shape_drawn() {
        let (parts, lanes) = song();
        let shape = crate::Layout::parse("A|(B/C)").unwrap();
        let sheet = LanesSheet {
            shape: Some(shape.picture()),
            shapes_open: true,
        };
        let layout = sheet_at(&view(&parts, &lanes), &sheet);
        assert_hits(&layout, &[LanesHit::Arrange, LanesHit::NewLane]);
        let button = rect_of(&layout, LanesHit::Arrange).unwrap();
        assert_eq!(layout.shape_button, Some(button));
        let new_lane = rect_of(&layout, LanesHit::NewLane).unwrap();
        assert!((button.y - new_lane.y).abs() < 0.01, "on New lane's row");
        assert!(new_lane.x + new_lane.w <= button.x, "New lane first");
        assert!(button.x + button.w <= layout.panel.rect.x + layout.panel.rect.w);
        assert!(says_inside(&layout, button, "Shape"));
        assert!(says_inside(&layout, button, "C"), "the boxes lettered");
        // Lit while its list is open.
        assert!(
            layout
                .rows
                .widgets
                .iter()
                .any(|w| w.hit == Some(LanesHit::Arrange)
                    && matches!(w.kind, Kind::Button { on: true, .. }))
        );
        // Out of editing, New lane goes and Shape stays, still the list's anchor.
        let not = sheet_at(
            &LanesView {
                editing: false,
                ..view(&parts, &lanes)
            },
            &sheet,
        );
        assert_missing(&not, &[LanesHit::NewLane]);
        let alone = rect_of(&not, LanesHit::Arrange).unwrap();
        assert_eq!(not.shape_button, Some(alone));
    }

    #[test]
    fn the_hourglass_marks_the_wait_lane_and_a_dim_one_takes_the_wait() {
        let (parts, mut lanes) = song();
        let (a, b, c) = (letter(0), letter(1), letter(2));
        // Wait mode off: no hourglass anywhere.
        let layout = lay(&view(&parts, &lanes));
        assert!(!marked(&layout, a, Glyph::Hourglass));
        assert_missing(&layout, &[LanesHit::Wait(a), LanesHit::Wait(b)]);
        // On: lit on A, the wait lane, with nothing to click; dim on B, which a click makes it.
        lanes[0].wait = Some(true);
        lanes[1].wait = Some(false);
        let layout = lay(&view(&parts, &lanes));
        assert!(marked(&layout, a, Glyph::Hourglass) && marked(&layout, b, Glyph::Hourglass));
        assert!(!marked(&layout, c, Glyph::Hourglass), "chords never wait");
        assert_hits(&layout, &[LanesHit::Wait(b)]);
        assert_missing(&layout, &[LanesHit::Wait(a), LanesHit::Wait(c)]);
    }
}
