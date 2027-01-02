//! The remote's Stage, and its Lanes and Parts panels, from the app's `StageDto`.
//!
//! **The Stage stands in the app's own [`Layout`]**: `Layout::parse` of `StageDto.layout`, its
//! boxes laid out over this screen's stage by [`Layout::rects`], each drawn by pm-display's
//! [`draw_lane_box`] (the function that labels the app's own lanes) with its letter, its name,
//! its parts' pictures, its hourglass and its "⋯", and its inside empty: no notes, keyboard,
//! staff, lyrics or chords. Each box also writes what its lane is set to (I play, Solo, *Shows:
//! Notes*…, as its "⋯" menu lists it), with a light by its label lit while its parts sound. All
//! parts is the app's alone: the remote's Stage stays, so its lanes are always at hand.
//!
//! **Arrange is the app's**: where the app allows it (`StageDto.arrange`, not a phone's screen)
//! and this screen is not compact, a divider dragged sends `PUT /stage/dividers/{divider}` as it
//! moves, one request on its way at a time and the last asked winning; the Lanes panel's
//! *Arrange* dims the boxes under the app's bar (*Shapes*, *Done*), a box dragged onto another
//! lights where it would land by [`Layout::drop_at`] and posts `/stage/lanes/{lane}/move` when let
//! go, and *Shapes* lists the app's shapes, `PUT /stage/layout`. A compact screen has the Lanes
//! sheet's *Shape* button instead, as the app's own compact layout does.
//!
//! **The Lanes and Parts panels are pm-display's own** ([`LanesLayout`], [`PartsLayout`]), their
//! views filled from `StageDto` (and the lights from `sounding`, the wait mode and the color
//! scheme from the Practice and View panels' descriptions), each hit sent as its `/lanes/…` or
//! `/parts/…` route, the lists the app opens for a choice opened here, never on the app's screen.
//! Remove lane and Reset ask twice, as on the app; a lane is named by typing here, sent once kept.
//!
//! Every change is shown at once with `Remote::press` and stays shown until the app's state has it.

use std::cell::RefCell;
use std::time::{Duration, Instant};

use pm_api::dto::{ControlDto, LaneDto, StageDto, StateDto};
use pm_display::color::{Rgb, Scheme, hsv_to_rgb, rgb_to_hsv};
use pm_display::layout::Drop as LaneDrop;
use pm_display::ui::{self, theme};
use pm_display::{
    Arrange, ArrangeHit, ChordPartChoice, ChordsFrom, ColorOpen, Edge, LaneBass, LaneBox,
    LaneBoxSpots, LaneCapo, LaneClef, LaneDrums, LaneInstrument, LaneLine, LaneSetting, LaneShows,
    LaneSimplify, LanesHit, LanesLayout, LanesList, LanesSheet, LanesView, Layout, Lead, Letter,
    ListItem, ListPopup, NewLaneOf, PanelId, PartKind, PartLine, PartsHit, PartsLayout, PartsList,
    PartsView, PutOn, Screen, SongFrame, Split, arrange_bar, draw_arrange_boxes,
    draw_arrange_ghost, draw_lane_box,
};
use pm_song::KeySignature;
use sdl3::keyboard::Keycode;
use sdl3::render::{FRect, WindowCanvas};
use serde_json::json;

use super::client::{Method, Request};
use super::{Look, Remote};
use crate::words::{self, say, say_hint_with};

/// How long Remove lane and Reset wait for the second press that confirms them, as the app's
/// own (`RESET_CONFIRM_FOR`).
const ASK_AGAIN: Duration = Duration::from_millis(2_500);

/// The longest name a lane takes, as the app's own.
const LANE_NAME_MAX: usize = 40;

/// What the Stage and its panels keep between frames: the lists open, the scroll, a drag under
/// way, a name typed, a press waiting for its second.
#[derive(Debug, Default)]
pub(super) struct Stage {
    /// The list open over the Lanes panel.
    lanes_list: Option<LanesList>,
    /// The list open over the Parts panel.
    parts_list: Option<PartsList>,
    /// How far the list open is scrolled.
    list_scroll: f32,
    /// How far the panel's rows are scrolled.
    scroll: f32,
    /// The lanes unfolded in the Lanes panel.
    opened: Vec<Letter>,
    /// The slim Lanes panel.
    lanes_slim: bool,
    /// The slim Parts panel.
    parts_slim: bool,
    /// The Lanes panel's Edit turned off: it starts on, as the app's does.
    edit_off: bool,
    /// The part picked out in the panels: this screen's own, the app keeps its own.
    cursor: Option<usize>,
    /// The color picker open under a part's number.
    color: Option<Picking>,
    /// Arranging the boxes, under Arrange's bar.
    arranging: bool,
    /// Arrange's list of shapes, or the compact sheet's, open.
    shapes_open: bool,
    /// A drag under way.
    drag: Option<Drag>,
    /// The layout as a divider dragged leaves it, shown while it is.
    dragged_layout: Option<Layout>,
    /// Whether a divider's or a color's request is on its way: the next waits for its answer.
    steady_flying: bool,
    /// What to send once the one on its way is answered, the last asked winning.
    steady_wanted: Option<Steady>,
    /// The lane whose Remove lane was pressed once, and when.
    remove_asked: Option<(Letter, Instant)>,
    /// When Reset was pressed once.
    reset_asked: Option<Instant>,
    /// The lane whose name is being typed, and the text so far.
    naming: Option<(Letter, String)>,
    /// A lane's menu, from its "⋯" on the Stage: which list, and where it hangs.
    menu: Option<(LanesList, (f32, f32))>,
    /// Where the last frame drew each box's label and buttons, for a press.
    drawn: RefCell<Vec<(Letter, LaneBoxSpots)>>,
}

/// The color picker open: the part, and its color as hue, saturation and value.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Picking {
    part: usize,
    hue: f32,
    sat: f32,
    val: f32,
}

/// A drag on the Stage or the Parts panel.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Drag {
    /// A lane's box, while arranging: where the pointer is, and where it would land.
    Lane {
        letter: Letter,
        at: (f32, f32),
        target: Option<(Letter, LaneDrop)>,
    },
    /// A divider, by its id.
    Divider(usize),
    /// The color picker's saturation and value field.
    ColorField(usize),
    /// The color picker's hue bar.
    ColorHue(usize),
}

/// A change sent one at a time while a drag goes on: a divider's place, a part's color.
#[derive(Debug, Clone, PartialEq)]
enum Steady {
    Divider {
        id: usize,
        percent: u8,
        layout: String,
    },
    Color {
        part: usize,
        color: Rgb,
    },
}

/// What a press on the list of shapes hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShapeHit {
    Pick(usize),
    Close,
}

/// The Stage as the panels and the boxes read it: `StageDto` turned back into pm-display's views.
struct Model {
    parts: Vec<PartLine>,
    lanes: Vec<LaneLine>,
    chord_part: Option<ChordPartChoice>,
    free: Option<Letter>,
    has_chart: bool,
    has_lyrics: bool,
    /// The key the song starts in, as it sounds.
    key: Option<KeySignature>,
    scheme: Scheme,
    layout: Layout,
    /// Whether each lane, by letter, stands on the Stage: there, and not hidden.
    shown: [bool; Letter::COUNT],
    /// Whether the app lets its boxes be moved and resized.
    arrange: bool,
    every: bool,
    /// The shapes the app offers: each one's text, name and whether the lanes stand in it.
    shapes: Vec<(String, String, bool)>,
}

impl Model {
    fn of(state: &StateDto, stage: &StageDto, naming: Option<&(Letter, String)>) -> Self {
        let wait_mode = switch_on(state, "practice", "wait");
        let scheme = chosen(state, "view", "colors")
            .and_then(Scheme::from_name)
            .unwrap_or(Scheme::PitchClass);
        let parts: Vec<PartLine> = (stage.parts.iter().enumerate())
            .map(|(i, part)| {
                let color = parse_hex(&part.color).unwrap_or(theme::DIM);
                let lane = part.lane.as_deref().and_then(Letter::parse);
                PartLine {
                    name: part.name.clone(),
                    key: char::from_digit(i as u32 + 1, 10).filter(|_| i < 9),
                    played: lane.is_some(),
                    muted: part.muted,
                    solo: part.solo,
                    lane: lane.map_or(0, |l| l.index() as u8),
                    off_lane: part.off_lane,
                    color: Some(color),
                    icon_color: color,
                    sounding: Some(state.sounding.contains(&i)),
                    sings: part.sings,
                    chords: part.chord_part,
                    kind: PartKind::from_name(&part.kind).unwrap_or(PartKind::Keys),
                }
            })
            .collect();
        let lanes: Vec<LaneLine> = (stage.lanes.iter())
            .filter_map(|lane| lane_line(lane, wait_mode, naming))
            .collect();
        let mut shown = [false; Letter::COUNT];
        for lane in &lanes {
            shown[lane.letter.index()] = !lane.hidden;
        }
        let chord_part = stage.chord_part.as_ref().map(|choice| {
            let choices: Vec<(Option<usize>, String)> = (choice.options.iter())
                .map(|o| {
                    (
                        o.id.as_deref().and_then(|id| id.parse().ok()),
                        o.label.clone(),
                    )
                })
                .collect();
            let at = choice.chosen.unwrap_or(0);
            ChordPartChoice {
                label: choices.get(at).map(|(_, l)| l.clone()).unwrap_or_default(),
                chosen: choices.get(at).and_then(|(p, _)| *p),
                choices,
            }
        });
        Self {
            parts,
            lanes,
            chord_part,
            free: stage.free.as_deref().and_then(Letter::parse),
            has_chart: stage.has_chart,
            has_lyrics: stage.has_lyrics,
            key: stage.key.as_deref().and_then(KeySignature::from_name),
            scheme,
            layout: Layout::parse(&stage.layout).unwrap_or_default(),
            shown,
            arrange: stage.arrange,
            every: stage.every,
            shapes: (stage.shapes.iter())
                .map(|s| (s.layout.clone(), s.name.clone(), s.current))
                .collect(),
        }
    }

    fn lane(&self, letter: Letter) -> Option<&LaneLine> {
        self.lanes.iter().find(|l| l.letter == letter)
    }

    fn shown_count(&self) -> usize {
        self.shown.iter().filter(|&&s| s).count()
    }

    /// The parts whose pictures follow lane `letter`'s name: its parts but drums, as the app's
    /// label has them, and its drums where it has nothing else.
    fn pictured(&self, letter: Letter) -> Vec<usize> {
        let on: Vec<usize> = (self.parts.iter().enumerate())
            .filter(|(_, p)| p.played && usize::from(p.lane) == letter.index())
            .map(|(i, _)| i)
            .collect();
        let melodic: Vec<usize> = (on.iter().copied())
            .filter(|&i| self.parts[i].kind != PartKind::Drums)
            .collect();
        if melodic.is_empty() { on } else { melodic }
    }
}

/// Lane `lane` as the Lanes panel shows it; `None` for a letter it does not know.
fn lane_line(
    lane: &LaneDto,
    wait_mode: bool,
    naming: Option<&(Letter, String)>,
) -> Option<LaneLine> {
    let letter = Letter::parse(&lane.letter)?;
    let value = |id: &str| -> Option<&str> {
        let setting = lane.settings.iter().find(|s| s.id == id)?;
        setting.options.get(setting.chosen?)?.id.as_deref()
    };
    let typed = naming.filter(|(l, _)| *l == letter);
    Some(LaneLine {
        letter,
        name: typed.map_or_else(|| lane.name.clone(), |(_, text)| text.clone()),
        default_name: lane.default_name.clone(),
        naming: typed.is_some(),
        shows: LaneShows::from_name(&lane.shows).unwrap_or(LaneShows::Notes),
        from: value("from")
            .and_then(ChordsFrom::from_name)
            .unwrap_or(ChordsFrom::Detected),
        drawn: value("drawn")
            .and_then(LaneInstrument::from_name)
            .unwrap_or(LaneInstrument::Keys),
        bass: value("bass")
            .and_then(LaneBass::from_name)
            .unwrap_or(LaneBass::Auto),
        clef: value("clef")
            .and_then(LaneClef::from_name)
            .unwrap_or(LaneClef::Auto),
        capo: value("capo")
            .and_then(LaneCapo::from_name)
            .unwrap_or_default(),
        drums: value("drums")
            .and_then(LaneDrums::from_name)
            .unwrap_or(LaneDrums::Drums),
        simplify: value("simplify")
            .and_then(LaneSimplify::from_name)
            .unwrap_or(LaneSimplify::Off),
        i_play: lane.i_play,
        solo: lane.solo,
        hidden: lane.hidden,
        wait: (wait_mode && lane.can_wait).then_some(lane.wait),
        parts: lane.parts.clone(),
    })
}

/// Whether the switch `control` of panel `panel` is on, as the app describes it.
fn switch_on(state: &StateDto, panel: &str, control: &str) -> bool {
    matches!(
        row(state, panel, control),
        Some(ControlDto::Switch { on: true })
    )
}

/// The id of the option chosen of the choice `control` of panel `panel`.
fn chosen<'a>(state: &'a StateDto, panel: &str, control: &str) -> Option<&'a str> {
    match row(state, panel, control)? {
        ControlDto::Choice { options, chosen } => options.get((*chosen)?)?.id.as_deref(),
        _ => None,
    }
}

fn row<'a>(state: &'a StateDto, panel: &str, control: &str) -> Option<&'a ControlDto> {
    let panel = state.panels.iter().find(|p| p.id == panel)?;
    (panel.groups.iter())
        .flat_map(|g| &g.rows)
        .find(|r| r.id.as_deref() == Some(control))
        .map(|r| &r.control)
}

/// The color `#rrggbb` names.
fn parse_hex(text: &str) -> Option<Rgb> {
    let hex = text.trim().strip_prefix('#').filter(|h| h.len() == 6)?;
    let byte = |at: usize| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok();
    Some((byte(0)?, byte(2)?, byte(4)?))
}

/// `#rrggbb`.
fn hex((r, g, b): Rgb) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// The name a route gives where a lane is dropped.
fn drop_name(drop: LaneDrop) -> &'static str {
    match drop {
        LaneDrop::Edge(Edge::Left) => "left",
        LaneDrop::Edge(Edge::Right) => "right",
        LaneDrop::Edge(Edge::Top) => "top",
        LaneDrop::Edge(Edge::Bottom) => "bottom",
        LaneDrop::Middle => "middle",
    }
}

/// The share of its split divider `id` gives its first side on `area`, in percent.
fn divider_percent(layout: &Layout, area: FRect, shown: &[bool; Letter::COUNT], id: usize) -> u8 {
    let Some(d) = layout
        .dividers(area, |l| shown[l.index()], Screen::BOX_GAP)
        .into_iter()
        .find(|d| d.id == id)
    else {
        return 50;
    };
    let (start, length, gap, at) = match d.split {
        Split::Across => (d.span.x, d.span.w, d.gap.w, d.gap.x),
        Split::Down => (d.span.y, d.span.h, d.gap.h, d.gap.y),
    };
    let ratio = (at - start) / (length - gap).max(1.0);
    (ratio * 100.0).round().clamp(0.0, 100.0) as u8
}

/// `shape`'s boxes in unit rects, drawn in a stage `aspect` wide for each tall, as the app's list
/// of shapes pictures them.
fn shape_picture(shape: &Layout, aspect: f32) -> Vec<(Letter, FRect)> {
    let aspect = aspect.max(0.1);
    shape
        .rects(FRect::new(0.0, 0.0, aspect, 1.0), |_| true, 0.0)
        .into_iter()
        .map(|(letter, r)| (letter, FRect::new(r.x / aspect, r.y, r.w / aspect, r.h)))
        .collect()
}

/// Changes the Stage of `state`, when it has one.
fn with_stage(state: &mut StateDto, change: impl FnOnce(&mut StageDto)) {
    if let Some(stage) = &mut state.stage {
        change(stage);
    }
}

/// Changes lane `letter` of `state`'s Stage, when it has it.
fn with_lane(state: &mut StateDto, letter: &str, change: impl FnOnce(&mut LaneDto)) {
    with_stage(state, |stage| {
        if let Some(lane) = stage.lanes.iter_mut().find(|l| l.letter == letter) {
            change(lane);
        }
    });
}

/// Changes `stage`'s layout by `change`, as its text.
fn relayout(stage: &mut StageDto, change: impl FnOnce(&mut Layout)) {
    if let Ok(mut layout) = Layout::parse(&stage.layout) {
        change(&mut layout);
        stage.layout = layout.to_text();
    }
}

/// `PUT path` with no body: a switch turned over, a color given back.
fn put_empty(path: String) -> Request {
    Request {
        method: Method::Put,
        body: None,
        ..Request::put(path, serde_json::Value::Null)
    }
}

impl Remote {
    /// The Stage read back into pm-display's views; `None` with no song open.
    fn model(&self) -> Option<Model> {
        let state = self.copy.state()?;
        let stage = state.stage.as_ref()?;
        let mut model = Model::of(state, stage, self.stage.naming.as_ref());
        if let Some(layout) = &self.stage.dragged_layout {
            model.layout = layout.clone();
        }
        Some(model)
    }

    /// Whether the boxes move and resize here: the app lets them, and this screen is not
    /// compact. All parts on the app does not stop it: the remote's Stage stays.
    fn arrangeable(look: &Look, model: &Model) -> bool {
        model.arrange && !look.compact
    }

    /// The room the boxes stand in: the stage, under Arrange's bar while arranging.
    fn boxes_area(&self, look: &Look, frame: &SongFrame) -> FRect {
        let stage = frame.stage;
        if !self.stage.arranging {
            return stage;
        }
        let bar = Screen::arrange_bar_height(look.text, look.scale);
        FRect::new(stage.x, stage.y + bar, stage.w, (stage.h - bar).max(1.0))
    }

    /// Each lane standing on the Stage and its box, in reading order. A compact screen taller
    /// than wide stands the shape turned, as the app's own compact layout does.
    fn boxes(&self, look: &Look, frame: &SongFrame, model: &Model) -> Vec<(Letter, FRect)> {
        let shown = model.shown;
        let area = self.boxes_area(look, frame);
        let turned;
        let layout = if look.compact && area.h > area.w {
            turned = model.layout.turned();
            &turned
        } else {
            &model.layout
        };
        layout.rects(area, |l| shown[l.index()], Screen::BOX_GAP)
    }

    /// Arrange's bar over the stage, while arranging.
    fn arrange_bar(
        &self,
        look: &Look,
        frame: &SongFrame,
    ) -> Option<(FRect, ui::Layer<ArrangeHit>)> {
        self.stage.arranging.then(|| {
            let stage = frame.stage;
            arrange_bar(
                look.text,
                (look.scale, words::locale()),
                (stage.x, stage.y),
                stage.w,
            )
        })
    }

    /// Draws the stage, the room `frame` leaves between the bars: each lane's box, empty but for
    /// its label, its light and its settings; Arrange over them while arranging. All parts on the
    /// app shows here as its button lit alone: the lanes stay.
    pub(super) fn draw_stage(
        &self,
        canvas: &mut WindowCanvas,
        look: &Look,
        frame: &SongFrame,
    ) -> Result<(), sdl3::Error> {
        self.stage.drawn.borrow_mut().clear();
        let Some(model) = self.model() else {
            return Ok(());
        };
        let stage = frame.stage;
        let (r, g, b) = Screen::GRID_GAP_COLOR;
        canvas.set_draw_color(sdl3::pixels::Color::RGB(r, g, b));
        canvas.fill_rect(stage)?;
        let boxes = self.boxes(look, frame, &model);
        if boxes.is_empty() {
            let (r, g, b) = theme::STAGE;
            canvas.set_draw_color(sdl3::pixels::Color::RGB(r, g, b));
            canvas.fill_rect(stage)?;
        }
        let mut named = Vec::with_capacity(boxes.len());
        for &(letter, rect) in &boxes {
            let Some(lane) = model.lane(letter) else {
                continue;
            };
            let pictured = model.pictured(letter);
            let lane_box = LaneBox {
                letter: Some(letter),
                name: if lane.naming {
                    &lane.name
                } else {
                    lane.called()
                },
                typing: lane.naming,
                shows: lane.shows,
                parts: &model.parts,
                pictured: &pictured,
                wait: lane.wait,
                more: !self.stage.arranging,
            };
            let spots = draw_lane_box(canvas, look.text, &lane_box, rect)?;
            if !self.stage.arranging {
                self.draw_lane_inside(canvas, look, &model, letter, (rect, &spots))?;
            }
            self.stage.drawn.borrow_mut().push((letter, spots));
            named.push((letter, lane.called().to_owned(), rect));
        }
        if let Some((_, bar)) = self.arrange_bar(look, frame) {
            let arrange = self.arrange_now();
            let boxes: Vec<(Letter, &str, FRect)> = (named.iter())
                .map(|(l, n, r)| (*l, n.as_str(), *r))
                .collect();
            draw_arrange_boxes(
                canvas,
                look.text,
                (look.scale, theme::STAGE),
                arrange,
                &boxes,
            )?;
            bar.draw(canvas, look.text, look.pointer)?;
            draw_arrange_ghost(canvas, look.text, look.scale, arrange)?;
        }
        Ok(())
    }

    /// What a lane's box holds under its label, since it has no notes: a light after the label,
    /// lit while any of its parts sounds (none with the lights off), and the lane's settings, a
    /// line each, as many as the box has room for.
    fn draw_lane_inside(
        &self,
        canvas: &mut WindowCanvas,
        look: &Look,
        model: &Model,
        letter: Letter,
        (rect, spots): (FRect, &LaneBoxSpots),
    ) -> Result<(), sdl3::Error> {
        let Some(lane) = model.lane(letter) else {
            return Ok(());
        };
        let s = look.scale;
        let mut layer: ui::Layer<()> = ui::Layer::new(s, ui::THEME);
        let lights = (lane.parts.iter()).filter_map(|&i| model.parts.get(i)?.sounding);
        if let Some(sounding) = lights.reduce(|a, b| a || b) {
            let dot = s.pt(8.0);
            let label = spots.label;
            let x = label.x + label.w + s.pt(8.0);
            let right = spots.more.map_or(rect.x + rect.w, |m| m.x);
            if x + dot <= right {
                let color = if sounding {
                    theme::CONNECTED
                } else {
                    theme::LINE
                };
                layer.push(
                    FRect::new(x, label.y + (label.h - dot) / 2.0, dot, dot),
                    ui::Kind::Dot { color },
                    None,
                );
            }
        }
        let view = self.lanes_view(model, look.compact);
        let small = look.text.small();
        let pad = s.pt(10.0);
        let line_h = small.line_height() + s.pt(2.0);
        let width = (rect.w - 2.0 * pad).max(0.0);
        let bottom = rect.y + rect.h - pad;
        let mut y = spots.label.y + spots.label.h + s.pt(6.0);
        'lines: for line in pm_display::lane_summary(words::locale(), &view, letter) {
            for part in ui::wrap(small, &line, width) {
                if y + line_h > bottom {
                    break 'lines;
                }
                layer.label(
                    FRect::new(rect.x + pad, y, width, line_h),
                    &part,
                    ui::Size::Small,
                    theme::DIM,
                    ui::Align::Left,
                );
                y += line_h;
            }
        }
        layer.draw(canvas, look.text, None)
    }

    /// Which way the divider under `at` splits, for the pointer's look: the one being dragged,
    /// else one a press at `at` would drag (on the stage, off the bars and the lists over it).
    pub(super) fn divider_split_at(
        &self,
        look: &Look,
        frame: &SongFrame,
        at: (f32, f32),
        covered: bool,
    ) -> Option<Split> {
        let model = self.model()?;
        let area = self.boxes_area(look, frame);
        let shown = model.shown;
        let split_of = |id: usize| {
            (model
                .layout
                .dividers(area, |l| shown[l.index()], Screen::BOX_GAP))
            .into_iter()
            .find(|d| d.id == id)
            .map(|d| d.split)
        };
        if let Some(Drag::Divider(id)) = self.stage.drag {
            return split_of(id);
        }
        let open = self.stage.menu.is_some() || self.stage.shapes_open || covered;
        if self.stage.arranging || open || !Self::arrangeable(look, &model) {
            return None;
        }
        let over = ui::inside(frame.stage, at.0, at.1)
            && frame.hit(at.0, at.1).is_none()
            && !frame.covers(at.0, at.1);
        split_of(self.divider_at(look, frame, &model, at).filter(|_| over)?)
    }

    /// Arrange as the screen draws it: the lane dragged and where it would land.
    fn arrange_now(&self) -> Arrange {
        match self.stage.drag {
            Some(Drag::Lane { letter, at, target }) => Arrange {
                dragging: Some((letter, at)),
                target,
            },
            _ => Arrange::default(),
        }
    }

    /// The divider whose room is within a finger's slop of `at`, the nearest.
    fn divider_at(
        &self,
        look: &Look,
        frame: &SongFrame,
        model: &Model,
        at: (f32, f32),
    ) -> Option<usize> {
        let slop = look.scale.pt(Screen::DIVIDER_SLOP);
        let (x, y) = at;
        let off = |at: f32, start: f32, length: f32| (start - at).max(at - start - length).max(0.0);
        let shown = model.shown;
        model
            .layout
            .dividers(
                self.boxes_area(look, frame),
                |l| shown[l.index()],
                Screen::BOX_GAP,
            )
            .into_iter()
            .filter_map(|d| {
                let g = d.gap;
                let (across, along) = match d.split {
                    Split::Across => (off(x, g.x, g.w), off(y, g.y, g.h)),
                    Split::Down => (off(y, g.y, g.h), off(x, g.x, g.w)),
                };
                (across <= slop && along == 0.0).then_some((d.id, across))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }

    /// A press at `at` on the stage, off the frame and the panels.
    pub(super) fn press_stage(&mut self, look: &Look, frame: &SongFrame, at: (f32, f32)) {
        let Some(model) = self.model() else {
            return;
        };
        if self.stage.arranging {
            if let Some((rect, bar)) = self.arrange_bar(look, frame)
                && ui::inside(rect, at.0, at.1)
            {
                match bar.hit(at.0, at.1) {
                    Some(ArrangeHit::Done) => self.end_arranging(),
                    Some(ArrangeHit::Shapes) => {
                        self.stage.list_scroll = 0.0;
                        self.stage.shapes_open = !self.stage.shapes_open;
                    }
                    _ => {}
                }
                return;
            }
            let held = (self.boxes(look, frame, &model).into_iter())
                .find(|(_, r)| ui::inside(*r, at.0, at.1));
            if let Some((letter, _)) = held {
                self.stage.drag = Some(Drag::Lane {
                    letter,
                    at,
                    target: None,
                });
            }
            return;
        }
        if Self::arrangeable(look, &model)
            && let Some(id) = self.divider_at(look, frame, &model, at)
        {
            self.stage.drag = Some(Drag::Divider(id));
            return;
        }
        let drawn = self.stage.drawn.borrow().clone();
        for (letter, spots) in drawn {
            if spots.more.is_some_and(|r| ui::inside(r, at.0, at.1)) {
                self.close_lists();
                self.stage.menu = Some((LanesList::Settings(letter), at));
                return;
            }
            if spots.wait.is_some_and(|r| ui::inside(r, at.0, at.1)) {
                self.set_wait_lane(letter);
                return;
            }
            if let Some(&(_, part)) =
                (spots.pictures.iter()).find(|(r, _)| ui::inside(*r, at.0, at.1))
            {
                self.pick_part(part);
                return;
            }
        }
    }

    /// The pointer held moved to `at`: a box, a divider or the color picker dragged.
    pub(super) fn drag_stage(&mut self, look: &Look, frame: &SongFrame, at: (f32, f32)) {
        let Some(drag) = self.stage.drag else {
            return;
        };
        let Some(model) = self.model() else {
            return;
        };
        match drag {
            Drag::Lane { letter, .. } => {
                let shown = model.shown;
                let target = model
                    .layout
                    .drop_at(
                        self.boxes_area(look, frame),
                        |l| shown[l.index()],
                        Screen::BOX_GAP,
                        at,
                    )
                    .filter(|&(onto, _)| onto != letter);
                self.stage.drag = Some(Drag::Lane { letter, at, target });
            }
            Drag::Divider(id) => {
                let area = self.boxes_area(look, frame);
                let shown = model.shown;
                let mut layout = model.layout.clone();
                layout.drag(id, at, area, |l| shown[l.index()], Screen::BOX_GAP);
                if layout == model.layout {
                    return;
                }
                let percent = divider_percent(&layout, area, &shown, id);
                let text = layout.to_text();
                self.stage.dragged_layout = Some(layout);
                self.steady(Steady::Divider {
                    id,
                    percent,
                    layout: text,
                });
            }
            Drag::ColorField(part) | Drag::ColorHue(part) => {
                let Some(parts) = self.parts_layout(look, frame, &model) else {
                    return;
                };
                let Some(picking) = &mut self.stage.color else {
                    return;
                };
                if matches!(drag, Drag::ColorField(_)) {
                    if let Some((sat, val)) = parts.color_field_at(at.0, at.1) {
                        (picking.sat, picking.val) = (sat, val);
                    }
                } else if let Some(hue) = parts.color_hue_at(at.0) {
                    picking.hue = hue;
                }
                let color = hsv_to_rgb(picking.hue, picking.sat, picking.val);
                self.steady(Steady::Color { part, color });
            }
        }
    }

    /// The pointer let go: a box dragged lands where it was lit.
    pub(super) fn release_stage(&mut self, _look: &Look) {
        let drag = self.stage.drag.take();
        self.stage.dragged_layout = None;
        if let Some(Drag::Lane {
            letter,
            target: Some((onto, drop)),
            ..
        }) = drag
        {
            self.move_lane(letter, onto, drop);
        }
    }

    /// Lane `letter` dropped on `onto`'s box at `drop`: docked on that edge, or the two swapped.
    pub(super) fn move_lane(&mut self, letter: Letter, onto: Letter, drop: LaneDrop) {
        let request = Request::post(
            format!("/stage/lanes/{letter}/move"),
            Some(json!({ "onto": onto.to_string(), "to": drop_name(drop) })),
        );
        self.press(request, move |state| {
            with_stage(state, |stage| {
                relayout(stage, |layout| match drop {
                    LaneDrop::Edge(edge) => layout.dock(letter, onto, edge),
                    LaneDrop::Middle => layout.swap(letter, onto),
                });
            });
        });
    }

    /// Sends `steady` now, or once the one on its way is answered, the last asked winning.
    fn steady(&mut self, steady: Steady) {
        if self.stage.steady_flying {
            self.stage.steady_wanted = Some(steady);
            return;
        }
        self.stage.steady_flying = true;
        match steady {
            Steady::Divider {
                id,
                percent,
                layout,
            } => self.press(
                Request::put(format!("/stage/dividers/{id}"), json!({ "value": percent })),
                move |state| with_stage(state, |stage| stage.layout.clone_from(&layout)),
            ),
            Steady::Color { part, color } => self.part_color(part, Some(color)),
        }
    }

    /// `request` was answered: the divider or the color waiting, if any, goes now.
    pub(super) fn stage_answered(&mut self, request: &Request) {
        let steady = request.path.starts_with("/stage/dividers/")
            || (request.path.starts_with("/parts/") && request.path.ends_with("/settings/color"));
        if !steady {
            return;
        }
        self.stage.steady_flying = false;
        if let Some(wanted) = self.stage.steady_wanted.take() {
            self.steady(wanted);
        }
    }

    // -- The panels ------------------------------------------------------------------------------

    /// The Lanes panel's view of `model`.
    fn lanes_view<'a>(&'a self, model: &'a Model, compact: bool) -> LanesView<'a> {
        LanesView {
            lanes: &model.lanes,
            parts: &model.parts,
            cursor: if compact { None } else { self.stage.cursor },
            opened: &self.stage.opened,
            slim: !compact && self.stage.lanes_slim,
            list: self.stage.lanes_list,
            list_scroll: self.stage.list_scroll,
            free: model.free,
            has_chart: model.has_chart,
            has_lyrics: model.has_lyrics,
            key: model.key,
            lyrics_taken: (model.lanes.iter())
                .find(|l| l.shows == LaneShows::Lyrics)
                .map(|l| l.letter),
            arranging: !compact && self.stage.arranging,
            remove_armed: self.remove_armed(),
            timelines: None,
            editing: !self.stage.edit_off,
            chord_part: if compact {
                None
            } else {
                model.chord_part.as_ref()
            },
        }
    }

    /// The Parts panel's view of `model`, its lane chips listing `lanes`.
    fn parts_view<'a>(
        &'a self,
        model: &'a Model,
        lanes: &'a [pm_display::LaneChoice],
    ) -> PartsView<'a> {
        PartsView {
            parts: &model.parts,
            lanes,
            free: model.free,
            cursor: self.stage.cursor,
            reset_armed: self.reset_armed(),
            chord_part: model.chord_part.as_ref(),
            list: self.stage.parts_list,
            list_scroll: self.stage.list_scroll,
            color_open: self.stage.color.and_then(|p| {
                let part = model.parts.get(p.part)?;
                let own = (self.copy.stage())
                    .and_then(|s| s.parts.get(p.part))
                    .is_some_and(|d| d.own_color);
                Some(ColorOpen {
                    part: p.part,
                    hue: p.hue,
                    sat: p.sat,
                    val: p.val,
                    color: part.icon_color,
                    custom: own,
                })
            }),
            timelines: None,
            slim: self.stage.parts_slim,
            scheme: model.scheme,
        }
    }

    /// The Lanes panel laid out, while it is open: its sheet on a compact screen.
    fn lanes_layout(&self, look: &Look, frame: &SongFrame, model: &Model) -> Option<LanesLayout> {
        if self.frame.panel != Some(PanelId::Lanes) {
            return None;
        }
        let view = self.lanes_view(model, look.compact);
        let locale = (look.scale, words::locale());
        Some(if look.compact {
            let tall = frame.stage.h > frame.stage.w;
            let shape = (model.lanes.len() >= 2 && !model.shapes.is_empty()).then(|| {
                if tall {
                    model.layout.turned().picture()
                } else {
                    model.layout.picture()
                }
            });
            let sheet = LanesSheet {
                shape,
                shapes_open: self.stage.shapes_open,
            };
            LanesLayout::sheet(
                look.text,
                locale,
                frame.body,
                &view,
                &sheet,
                self.stage.scroll,
            )
        } else {
            LanesLayout::new(look.text, locale, frame.body, &view, self.stage.scroll)
        })
    }

    /// The Parts panel laid out, while it is open: not on a compact screen, as on the app.
    fn parts_layout(&self, look: &Look, frame: &SongFrame, model: &Model) -> Option<PartsLayout> {
        if self.frame.panel != Some(PanelId::Parts) || look.compact {
            return None;
        }
        let lanes = self.lane_choices(model);
        let view = self.parts_view(model, &lanes);
        Some(PartsLayout::new(
            look.text,
            (look.scale, words::locale()),
            frame.body,
            &view,
            self.stage.scroll,
        ))
    }

    fn lane_choices(&self, model: &Model) -> Vec<pm_display::LaneChoice> {
        let locale = words::locale();
        model.lanes.iter().map(|l| l.choice(locale)).collect()
    }

    /// A lane's menu from its "⋯", hung where it was pressed, while it is open.
    fn lane_menu(
        &self,
        look: &Look,
        frame: &SongFrame,
        model: &Model,
    ) -> Option<ListPopup<LanesHit>> {
        let (list, (x, y)) = self.stage.menu?;
        let view = self.lanes_view(model, look.compact);
        pm_display::lane_menu(
            look.text,
            (look.scale, words::locale()),
            &view,
            list,
            (FRect::new(x, y, 0.0, 0.0), frame.stage),
            !look.compact,
        )
    }

    /// The list of shapes: Arrange's under its *Shapes*, or the compact sheet's under its *Shape*.
    fn shapes_list(
        &self,
        look: &Look,
        frame: &SongFrame,
        model: &Model,
    ) -> Option<ListPopup<ShapeHit>> {
        if !self.stage.shapes_open {
            return None;
        }
        let tall = frame.stage.h > frame.stage.w;
        let (anchor, within, aspect) = if look.compact {
            let sheet = self.lanes_layout(look, frame, model)?;
            let within = FRect::new(
                sheet.panel.rect.x,
                frame.body.y,
                sheet.panel.rect.w,
                frame.body.h,
            );
            (sheet.shape_button?, within, None)
        } else {
            let (_, bar) = self.arrange_bar(look, frame)?;
            let button = (bar.widgets.iter())
                .find(|w| w.hit == Some(ArrangeHit::Shapes))?
                .rect;
            let area = self.boxes_area(look, frame);
            (button, frame.stage, Some(area.w / area.h.max(1.0)))
        };
        let items: Vec<ListItem<ShapeHit>> = (model.shapes.iter().enumerate())
            .filter_map(|(i, (text, name, current))| {
                let shape = Layout::parse(text).ok()?;
                let picture = match aspect {
                    Some(aspect) => shape_picture(&shape, aspect),
                    None if tall => shape.turned().picture(),
                    None => shape.picture(),
                };
                Some(
                    ListItem::item(name.clone(), ShapeHit::Pick(i))
                        .lead(Lead::Shape(picture))
                        .checked(*current),
                )
            })
            .collect();
        Some(ListPopup::new(
            look.text,
            look.scale,
            anchor,
            within,
            &items,
            ShapeHit::Close,
            self.stage.list_scroll,
        ))
    }

    /// The Lanes or Parts panel's width, while one is open; `None` draws none.
    pub(super) fn stage_panel_width(&self, look: &Look) -> Option<f32> {
        let model = self.model()?;
        match self.frame.panel? {
            PanelId::Lanes => Some(LanesLayout::width(
                look.scale,
                self.stage.lanes_slim,
                look.size.0,
            )),
            PanelId::Parts => {
                let lanes = self.lane_choices(&model);
                let view = self.parts_view(&model, &lanes);
                let body_h =
                    look.size.1 - SongFrame::title_h(look.scale) - SongFrame::bar_h(look.scale);
                Some(PartsLayout::width_for(
                    look.scale,
                    (look.size.0, body_h),
                    &view,
                ))
            }
            _ => None,
        }
    }

    /// Draws the Lanes or Parts panel, while one is open, and the lists hung over the Stage.
    pub(super) fn draw_stage_panel(
        &self,
        canvas: &mut WindowCanvas,
        look: &Look,
        frame: &SongFrame,
    ) -> Result<(), sdl3::Error> {
        let Some(model) = self.model() else {
            return Ok(());
        };
        if let Some(lanes) = self.lanes_layout(look, frame, &model) {
            lanes.draw(canvas, look.text, look.pointer)?;
        }
        if let Some(parts) = self.parts_layout(look, frame, &model) {
            parts.draw(canvas, look.text, look.pointer)?;
        }
        if let Some(shapes) = self.shapes_list(look, frame, &model) {
            shapes.draw(canvas, look.text, look.pointer)?;
        }
        if let Some(menu) = self.lane_menu(look, frame, &model) {
            menu.draw(canvas, look.text, look.pointer)?;
        }
        Ok(())
    }

    /// A press at `at` on the Lanes or Parts panel, or on a list hung over the Stage: whether it
    /// took it.
    pub(super) fn press_stage_panel(
        &mut self,
        look: &Look,
        frame: &SongFrame,
        at: (f32, f32),
    ) -> bool {
        let Some(model) = self.model() else {
            return false;
        };
        // A name being typed is kept by a press anywhere else, as a tap away keeps it on the app.
        if self.stage.naming.is_some() {
            self.finish_lane_naming(true);
        }
        if let Some(menu) = self.lane_menu(look, frame, &model) {
            if let Some(hit) = menu.hit(at.0, at.1) {
                self.lane_menu_hit(hit, look.compact, &model);
            }
            return true;
        }
        if let Some(shapes) = self.shapes_list(look, frame, &model) {
            match shapes.hit(at.0, at.1) {
                Some(ShapeHit::Pick(i)) => {
                    if let Some((text, _, _)) = model.shapes.get(i) {
                        self.set_layout(text.clone());
                    }
                }
                Some(ShapeHit::Close) => self.stage.shapes_open = false,
                None => {}
            }
            return true;
        }
        if let Some(lanes) = self.lanes_layout(look, frame, &model) {
            let hit = lanes.hit(at.0, at.1);
            if let Some(hit) = hit {
                self.lanes_hit(hit, look.compact, &model);
            }
            return hit.is_some() || lanes.covers(at.0, at.1);
        }
        if let Some(parts) = self.parts_layout(look, frame, &model) {
            let hit = parts.hit(at.0, at.1);
            if let Some(hit) = hit {
                match hit {
                    PartsHit::ColorField(part) | PartsHit::ColorHue(part) => {
                        self.color_press(hit, part, &parts, at);
                    }
                    hit => self.parts_hit(hit),
                }
            }
            return hit.is_some() || parts.covers(at.0, at.1);
        }
        false
    }

    /// A right-click at `at` on the Parts or Lanes panel, as a long press on the app: a part's
    /// number opens its color picker, its lane chip puts it alone on a new lane, its "⋯" turns its
    /// Solo over. Whether it took it.
    pub(super) fn press_alt_stage_panel(
        &mut self,
        look: &Look,
        frame: &SongFrame,
        at: (f32, f32),
    ) -> bool {
        let Some(model) = self.model() else {
            return false;
        };
        if let Some(parts) = self.parts_layout(look, frame, &model) {
            let Some(hit) = parts.hit(at.0, at.1) else {
                return parts.covers(at.0, at.1);
            };
            self.close_lists();
            let was = self.stage.color.take().map(|p| p.part);
            match hit {
                PartsHit::Number(part) if was != Some(part) => self.open_color(part, &model),
                PartsHit::Lane(part) => self.put_part(part, PutOn::New),
                PartsHit::More(part) | PartsHit::Solo(part) => {
                    let solo = model.parts.get(part).is_some_and(|p| p.solo);
                    self.part_switch(part, "solo", !solo);
                }
                PartsHit::Mute(part) => {
                    let muted = model.parts.get(part).is_some_and(|p| p.muted);
                    self.part_switch(part, "mute", !muted);
                }
                _ => {}
            }
            return true;
        }
        if let Some(lanes) = self.lanes_layout(look, frame, &model) {
            if let Some(LanesHit::PartLane(part)) = lanes.hit(at.0, at.1) {
                self.close_lists();
                self.put_part(part, PutOn::New);
                return true;
            }
            return lanes.covers(at.0, at.1);
        }
        false
    }

    /// The wheel over the Lanes or Parts panel, or a list: whether it took it.
    pub(super) fn wheel_stage_panel(
        &mut self,
        look: &Look,
        frame: &SongFrame,
        at: (f32, f32),
        steps: isize,
    ) -> bool {
        let Some(model) = self.model() else {
            return false;
        };
        let line = look.text.small().line_height() * 3.0;
        let pixels = -(steps as f32) * line;
        let list = (self
            .lane_menu(look, frame, &model)
            .map(|l| (l.covers(at.0, at.1), l.max_scroll())))
        .or_else(|| {
            (self.shapes_list(look, frame, &model)).map(|l| (l.covers(at.0, at.1), l.max_scroll()))
        })
        .or_else(|| {
            (self.lanes_layout(look, frame, &model))
                .and_then(|l| l.list)
                .map(|l| (l.covers(at.0, at.1), l.max_scroll()))
        })
        .or_else(|| {
            (self.parts_layout(look, frame, &model))
                .and_then(|p| p.list)
                .map(|l| (l.covers(at.0, at.1), l.max_scroll()))
        });
        if let Some((true, most)) = list {
            self.stage.list_scroll = (self.stage.list_scroll + pixels).clamp(0.0, most);
            return true;
        }
        let panel = (self.lanes_layout(look, frame, &model))
            .map(|l| (l.covers(at.0, at.1), l.max_scroll()))
            .or_else(|| {
                (self.parts_layout(look, frame, &model))
                    .map(|p| (p.covers(at.0, at.1), p.max_scroll()))
            });
        if let Some((true, most)) = panel {
            self.stage.scroll = (self.stage.scroll + pixels).clamp(0.0, most);
            return true;
        }
        false
    }

    /// A key on the song screen while a name is typed, a list is open or the boxes are arranged:
    /// whether it took it. Enter keeps the name, Esc drops it, closes the list, or ends arranging.
    pub(super) fn stage_key(&mut self, key: Keycode) -> bool {
        if self.stage.naming.is_some() {
            match key {
                Keycode::Return | Keycode::KpEnter => self.finish_lane_naming(true),
                Keycode::Escape => self.finish_lane_naming(false),
                Keycode::Backspace => {
                    if let Some((_, typed)) = &mut self.stage.naming {
                        typed.pop();
                    }
                }
                _ => {}
            }
            return true;
        }
        if key != Keycode::Escape {
            return false;
        }
        if self.stage.menu.is_some()
            || self.stage.lanes_list.is_some()
            || self.stage.parts_list.is_some()
            || self.stage.shapes_open
            || self.stage.color.is_some()
        {
            self.close_lists();
            self.stage.color = None;
            return true;
        }
        if self.stage.arranging {
            self.end_arranging();
            return true;
        }
        false
    }

    /// Text typed while a lane's name is.
    pub(super) fn type_stage(&mut self, text: &str) {
        if let Some((_, typed)) = &mut self.stage.naming {
            let room = LANE_NAME_MAX.saturating_sub(typed.chars().count());
            typed.extend(text.chars().filter(|c| !c.is_control()).take(room));
        }
    }

    /// Whether a lane's name is being typed: the system's keyboard shows on a touch screen.
    pub(super) fn stage_typing(&self) -> bool {
        self.stage.naming.is_some()
    }

    // -- What a press does -----------------------------------------------------------------------

    fn close_lists(&mut self) {
        self.stage.lanes_list = None;
        self.stage.parts_list = None;
        self.stage.menu = None;
        self.stage.shapes_open = false;
        self.stage.list_scroll = 0.0;
    }

    fn end_arranging(&mut self) {
        self.stage.arranging = false;
        self.stage.shapes_open = false;
        if matches!(self.stage.drag, Some(Drag::Lane { .. })) {
            self.stage.drag = None;
        }
    }

    /// The Lanes panel's *Arrange*: arranging the boxes, or not; on a compact screen, the sheet's
    /// *Shape*, which opens the list of shapes.
    fn toggle_arranging(&mut self, compact: bool, model: &Model) {
        if compact {
            self.stage.list_scroll = 0.0;
            self.stage.shapes_open = !self.stage.shapes_open;
            return;
        }
        if self.stage.arranging {
            return self.end_arranging();
        }
        if !model.arrange {
            return;
        }
        if model.shown_count() < 2 {
            return self.hint(say("lanes-arrange-two"));
        }
        if model.every {
            self.press(
                Request::put("/stage/every", json!({ "value": false })),
                |state| with_stage(state, |s| s.every = false),
            );
        }
        self.close_lists();
        self.stage.color = None;
        self.stage.arranging = true;
    }

    /// Opens `list` over the Lanes panel, or closes it when it was the one open (`was`).
    fn open_lanes_list(&mut self, list: LanesList, was: Option<LanesList>) {
        self.stage.shapes_open = false;
        self.stage.list_scroll = 0.0;
        self.stage.lanes_list = (was != Some(list)).then_some(list);
    }

    /// Opens `list` over the Parts panel, or closes it when it was the one open (`was`).
    fn open_parts_list(&mut self, list: PartsList, was: Option<PartsList>) {
        self.stage.list_scroll = 0.0;
        self.stage.parts_list = (was != Some(list)).then_some(list);
    }

    fn unfold(&mut self, letter: Letter) {
        if !self.stage.opened.contains(&letter) {
            self.stage.opened.push(letter);
        }
    }

    /// A press on the Lanes panel's `hit`, as the app's own `lanes_click` answers it.
    fn lanes_hit(&mut self, hit: LanesHit, compact: bool, model: &Model) {
        // A list asks one question and takes one answer, so every press closes it.
        let was = self.stage.lanes_list.take();
        match hit {
            LanesHit::Close => self.frame.panel = None,
            // The panel's Views button: the only way to the views on a touch screen.
            LanesHit::Views => self.open_views(),
            LanesHit::ListClose => {}
            LanesHit::Arrange => self.toggle_arranging(compact, model),
            LanesHit::Slim => self.stage.lanes_slim = !self.stage.lanes_slim,
            LanesHit::Edit => {
                self.stage.edit_off = !self.stage.edit_off;
                // A list hung from what goes away goes with it.
                self.stage.lanes_list = None;
            }
            LanesHit::OpenEvery => {
                let notes: Vec<Letter> = (model.lanes.iter())
                    .filter(|l| l.shows == LaneShows::Notes)
                    .map(|l| l.letter)
                    .collect();
                let every =
                    !notes.is_empty() && notes.iter().all(|l| self.stage.opened.contains(l));
                self.set_opened(if every { Vec::new() } else { notes });
            }
            LanesHit::ToggleOpen(letter) => {
                let mut opened = self.stage.opened.clone();
                if let Some(at) = opened.iter().position(|&l| l == letter) {
                    opened.remove(at);
                } else {
                    opened.push(letter);
                }
                self.set_opened(opened);
            }
            LanesHit::IPlay(letter) => {
                let on = model.lane(letter).is_some_and(|l| l.i_play);
                self.lane_switch(letter, "i-play", !on);
            }
            LanesHit::Solo(letter) => {
                let on = model.lane(letter).is_some_and(|l| l.solo);
                self.lane_switch(letter, "solo", !on);
            }
            LanesHit::Hide(letter) => {
                let on = model.lane(letter).is_some_and(|l| l.hidden);
                self.lane_switch(letter, "hide", !on);
            }
            LanesHit::Settings(letter) => self.open_lanes_list(LanesList::Settings(letter), was),
            LanesHit::Setting(letter, setting) => {
                self.open_lanes_list(LanesList::Setting(letter, setting), was);
            }
            LanesHit::Shows(letter, _)
            | LanesHit::From(letter, _)
            | LanesHit::Drawn(letter, _)
            | LanesHit::Bass(letter, _)
            | LanesHit::Clef(letter, _)
            | LanesHit::Capo(letter, _)
            | LanesHit::Drums(letter, _)
            | LanesHit::Simplify(letter, _) => {
                let setting = match hit {
                    LanesHit::Shows(..) => LaneSetting::Shows,
                    LanesHit::From(..) => LaneSetting::From,
                    LanesHit::Drawn(..) => LaneSetting::Drawn,
                    LanesHit::Bass(..) => LaneSetting::Bass,
                    LanesHit::Clef(..) => LaneSetting::Clef,
                    LanesHit::Capo(..) => LaneSetting::Capo,
                    LanesHit::Drums(..) => LaneSetting::Drums,
                    _ => LaneSetting::Simplify,
                };
                if let Some(id) = hit.option_id() {
                    self.lane_setting(letter, setting, id);
                }
            }
            LanesHit::Wait(letter) => self.set_wait_lane(letter),
            LanesHit::Rename(letter) => self.start_lane_naming(letter),
            LanesHit::Remove(letter) => {
                if self.remove_lane(letter, model) {
                    // Asked once: the list stays open on its row, which now asks "Sure?".
                    self.stage.lanes_list = was;
                }
            }
            LanesHit::AddPart(letter) => self.open_lanes_list(LanesList::AddPart(letter), was),
            LanesHit::Letter(letter) => self.open_lanes_list(LanesList::Letter(letter), was),
            LanesHit::SwapLetters(a, b) => {
                self.finish_lane_naming(true);
                self.press(
                    Request::put(
                        format!("/lanes/{a}/letter"),
                        json!({ "value": b.to_string() }),
                    ),
                    |_| {},
                );
            }
            LanesHit::NewLane => self.open_lanes_list(LanesList::NewLane, was),
            LanesHit::NewLaneWith(with) => {
                let body = match with {
                    NewLaneOf::Part(part) => json!({ "part": part }),
                    NewLaneOf::Chords => json!({ "shows": "chords" }),
                    NewLaneOf::Lyrics => json!({ "shows": "lyrics" }),
                };
                if let Some(free) = model.free {
                    self.unfold(free);
                }
                self.press(Request::post("/lanes", Some(body)), |_| {});
            }
            LanesHit::PartLane(part) => self.open_lanes_list(LanesList::PartLane(part), was),
            LanesHit::ChordPart(part) => self.chord_part(part),
            LanesHit::PutPart { part, on } => {
                self.put_part(part, on);
                self.stage.cursor = Some(part);
                if let PutOn::Lane(letter) = on {
                    self.unfold(letter);
                }
            }
            LanesHit::PartNumber(part) => self.spotlight(part),
            LanesHit::PartSelect(part) => self.pick_part(part),
        }
    }

    /// A press on a lane's menu from its "⋯": answered as the Lanes panel's, a row with a "›"
    /// opening its values in the menu's place.
    fn lane_menu_hit(&mut self, hit: LanesHit, compact: bool, model: &Model) {
        let Some((list, at)) = self.stage.menu.take() else {
            return;
        };
        match hit {
            LanesHit::Setting(letter, setting) => {
                self.stage.list_scroll = 0.0;
                self.stage.menu = Some((LanesList::Setting(letter, setting), at));
            }
            LanesHit::ListClose => {}
            LanesHit::Remove(letter) => {
                if self.remove_lane(letter, model) {
                    self.stage.menu = Some((list, at));
                }
            }
            hit => self.lanes_hit(hit, compact, model),
        }
    }

    /// A press on the Parts panel's `hit`, as the app's own `parts_click` answers it; the color
    /// picker's field and hue bar are [`Remote::color_press`]'s.
    fn parts_hit(&mut self, hit: PartsHit) {
        let was = self.stage.parts_list.take();
        if !matches!(hit, PartsHit::ColorPick { .. }) {
            self.stage.color = None;
        }
        let model = self.model();
        let part_is = |part: usize, f: fn(&PartLine) -> bool| {
            (model.as_ref())
                .and_then(|m| m.parts.get(part))
                .is_some_and(f)
        };
        match hit {
            PartsHit::Close => self.frame.panel = None,
            PartsHit::ColorsOpen => self.open_parts_list(PartsList::Colors, was),
            PartsHit::Scheme(scheme) => self.color_by(scheme),
            PartsHit::Slim => self.stage.parts_slim = !self.stage.parts_slim,
            PartsHit::Solo(part) => {
                let on = part_is(part, |p| p.solo);
                self.part_switch(part, "solo", !on);
            }
            PartsHit::Mute(part) => {
                let on = part_is(part, |p| p.muted);
                self.part_switch(part, "mute", !on);
            }
            PartsHit::More(part) => self.open_parts_list(PartsList::More(part), was),
            PartsHit::Lane(part) => self.open_parts_list(PartsList::PartLane(part), was),
            PartsHit::PutPart { part, on } => {
                self.put_part(part, on);
                self.stage.cursor = Some(part);
            }
            PartsHit::ChordPartOpen => self.open_parts_list(PartsList::ChordPart, was),
            PartsHit::ChordPart(part) => self.chord_part(part),
            PartsHit::ListClose
            | PartsHit::ColorClose
            | PartsHit::ColorField(_)
            | PartsHit::ColorHue(_) => {}
            PartsHit::Number(part) => self.spotlight(part),
            PartsHit::ColorPick { part, color } => {
                if let (Some(picking), Some(color)) = (&mut self.stage.color, color) {
                    (picking.hue, picking.sat, picking.val) = rgb_to_hsv(color);
                }
                self.part_color(part, color);
            }
            PartsHit::Select(part) => self.pick_part(part),
            PartsHit::Reset => self.reset_parts(),
        }
    }

    /// A press on the color picker's field or hue bar at `at`: part `part`'s color, and the drag
    /// that goes on picking.
    fn color_press(&mut self, hit: PartsHit, part: usize, parts: &PartsLayout, at: (f32, f32)) {
        let Some(picking) = &mut self.stage.color else {
            return;
        };
        if matches!(hit, PartsHit::ColorField(_)) {
            let Some((sat, val)) = parts.color_field_at(at.0, at.1) else {
                return;
            };
            (picking.sat, picking.val) = (sat, val);
            self.stage.drag = Some(Drag::ColorField(part));
        } else {
            let Some(hue) = parts.color_hue_at(at.0) else {
                return;
            };
            picking.hue = hue;
            self.stage.drag = Some(Drag::ColorHue(part));
        }
        let color = hsv_to_rgb(picking.hue, picking.sat, picking.val);
        self.steady(Steady::Color { part, color });
    }

    /// Color by `scheme`: the View panel's *Colors*, which the Parts panel's palette also sets.
    fn color_by(&mut self, scheme: Scheme) {
        let id = match scheme {
            Scheme::PitchClass => "pitch",
            Scheme::Part => "part",
            Scheme::Octave => "octave",
        };
        self.press(
            Request::post("/panels/view/controls/colors", Some(json!({ "value": id }))),
            move |state| {
                for panel in state.panels.iter_mut().filter(|p| p.id == "view") {
                    for row in panel.groups.iter_mut().flat_map(|g| &mut g.rows) {
                        if row.id.as_deref() == Some("colors")
                            && let ControlDto::Choice { options, chosen } = &mut row.control
                        {
                            *chosen = options.iter().position(|o| o.id.as_deref() == Some(id));
                        }
                    }
                }
            },
        );
    }

    // -- The routes ------------------------------------------------------------------------------

    /// Lane `letter`'s switch `setting` (`i-play`, `solo`, `hide`) to `on`.
    pub(super) fn lane_switch(&mut self, letter: Letter, setting: &'static str, on: bool) {
        let name = letter.to_string();
        let request = Request::put(
            format!("/lanes/{letter}/settings/{setting}"),
            json!({ "value": on }),
        );
        self.press(request, move |state| {
            with_lane(state, &name, |lane| match setting {
                "i-play" => lane.i_play = on,
                "solo" => lane.solo = on,
                _ => lane.hidden = on,
            });
        });
    }

    /// Lane `letter`'s `setting` to the option `id`.
    fn lane_setting(&mut self, letter: Letter, setting: LaneSetting, id: &'static str) {
        let name = letter.to_string();
        let request = Request::put(
            format!("/lanes/{letter}/settings/{}", setting.name()),
            json!({ "value": id }),
        );
        let key = setting.name();
        self.press(request, move |state| {
            with_lane(state, &name, |lane| {
                if key == "shows" {
                    id.clone_into(&mut lane.shows);
                }
                if let Some(s) = lane.settings.iter_mut().find(|s| s.id == key)
                    && let Some(at) = s.options.iter().position(|o| o.id.as_deref() == Some(id))
                {
                    s.chosen = Some(at);
                    s.value.clone_from(&s.options[at].label);
                }
            });
        });
    }

    /// Lane `letter` the one wait mode waits on.
    fn set_wait_lane(&mut self, letter: Letter) {
        let name = letter.to_string();
        let request = Request::put(
            format!("/lanes/{letter}/settings/wait"),
            json!({ "value": true }),
        );
        self.press(request, move |state| {
            with_stage(state, |stage| {
                for lane in &mut stage.lanes {
                    lane.wait = lane.letter == name;
                }
            });
        });
    }

    /// Starts typing lane `letter`'s name, from the name it has.
    fn start_lane_naming(&mut self, letter: Letter) {
        let name = letter.to_string();
        let Some(lane) =
            (self.copy.stage()).and_then(|s| s.lanes.iter().find(|l| l.letter == name))
        else {
            return;
        };
        self.stage.naming = Some((letter, lane.name.clone()));
        self.hint(say_hint_with(
            "lanes-naming",
            "lanes-naming-touch",
            &[("lane", letter.to_string().into())],
        ));
    }

    /// Ends typing a lane's name: with `keep`, the text typed is sent as its name, empty taking
    /// its name away.
    fn finish_lane_naming(&mut self, keep: bool) {
        let Some((letter, typed)) = self.stage.naming.take() else {
            return;
        };
        if !keep {
            return;
        }
        let name = typed.trim().to_owned();
        let letter_name = letter.to_string();
        let request = Request::put(format!("/lanes/{letter}/name"), json!({ "name": name }));
        self.press(request, move |state| {
            with_lane(state, &letter_name, |lane| {
                lane.name.clone_from(&name);
                lane.called = if name.is_empty() {
                    lane.default_name.clone()
                } else {
                    name.clone()
                };
            });
        });
    }

    /// The lane whose Remove lane waits for its second press.
    fn remove_armed(&self) -> Option<Letter> {
        (self.stage.remove_asked)
            .filter(|(_, at)| at.elapsed() < ASK_AGAIN)
            .map(|(letter, _)| letter)
    }

    /// Whether Reset waits for its second press.
    fn reset_armed(&self) -> bool {
        self.stage
            .reset_asked
            .is_some_and(|at| at.elapsed() < ASK_AGAIN)
    }

    /// Remove lane on lane `letter`: asked twice, as on the app, but for an empty lane of notes,
    /// which goes at once. Returns whether it was only asked.
    fn remove_lane(&mut self, letter: Letter, model: &Model) -> bool {
        let asks = model
            .lane(letter)
            .is_some_and(|l| l.shows != LaneShows::Notes || !l.parts.is_empty());
        if asks && self.remove_armed() != Some(letter) {
            self.stage.remove_asked = Some((letter, Instant::now()));
            self.hint(say_hint_with(
                "lanes-remove-confirm",
                "lanes-remove-confirm-touch",
                &[("letter", letter.to_string().into())],
            ));
            return true;
        }
        self.stage.remove_asked = None;
        self.stage.opened.retain(|&l| l != letter);
        let name = letter.to_string();
        self.press(Request::delete(format!("/lanes/{letter}")), move |state| {
            with_stage(state, |stage| {
                stage.lanes.retain(|l| l.letter != name);
                for part in &mut stage.parts {
                    if part.lane.as_deref() == Some(name.as_str()) {
                        part.lane = None;
                    }
                }
                relayout(stage, |layout| layout.remove(letter));
            });
        });
        false
    }

    /// Reset: asked twice, as on the app.
    fn reset_parts(&mut self) {
        if !self.reset_armed() {
            self.stage.reset_asked = Some(Instant::now());
            self.hint(say_hint_with(
                "remote-reset-confirm",
                "parts-reset-confirm-touch",
                &[],
            ));
            return;
        }
        self.stage.reset_asked = None;
        self.press(Request::post("/parts/reset", None), |_| {});
    }

    /// Part `part` put `on` a lane, on none, or alone on a new one.
    pub(super) fn put_part(&mut self, part: usize, on: PutOn) {
        let value = match on {
            PutOn::None => "none".to_owned(),
            PutOn::New => "new".to_owned(),
            PutOn::Lane(letter) => letter.to_string(),
        };
        let request = Request::put(
            format!("/parts/{part}/settings/lane"),
            json!({ "value": value }),
        );
        self.press(request, move |state| {
            if value == "new" {
                return;
            }
            with_stage(state, |stage| {
                for lane in &mut stage.lanes {
                    lane.parts.retain(|&p| p != part);
                    if lane.letter == value {
                        lane.parts.push(part);
                        lane.parts.sort_unstable();
                    }
                }
                if let Some(p) = stage.parts.get_mut(part) {
                    p.lane = (value != "none").then(|| value.clone());
                    p.chosen = p.lanes.iter().position(|o| o.id.as_deref() == Some(&value));
                }
            });
        });
    }

    /// The song's chord part: `part`, or Auto.
    fn chord_part(&mut self, part: Option<usize>) {
        let id = part.map_or_else(|| "auto".to_owned(), |p| p.to_string());
        let value = part.map_or_else(|| json!("auto"), |p| json!(p));
        self.press(
            Request::put("/parts/chord-part", json!({ "value": value })),
            move |state| {
                with_stage(state, |stage| {
                    if let Some(choice) = &mut stage.chord_part {
                        choice.chosen = choice
                            .options
                            .iter()
                            .position(|o| o.id.as_deref() == Some(&id));
                    }
                });
            },
        );
    }

    /// Part `part`'s own switch `setting` (`mute`, `solo`) to `on`.
    pub(super) fn part_switch(&mut self, part: usize, setting: &'static str, on: bool) {
        let request = Request::put(
            format!("/parts/{part}/settings/{setting}"),
            json!({ "value": on }),
        );
        self.press(request, move |state| {
            with_stage(state, |stage| {
                if let Some(p) = stage.parts.get_mut(part) {
                    if setting == "mute" {
                        p.muted = on;
                    } else {
                        p.solo = on;
                    }
                }
            });
        });
    }

    /// Part `part`'s color, or its own again with `None`.
    fn part_color(&mut self, part: usize, color: Option<Rgb>) {
        let path = format!("/parts/{part}/settings/color");
        let request = match color {
            Some(color) => Request::put(path, json!({ "value": hex(color) })),
            None => put_empty(path),
        };
        self.press(request, move |state| {
            with_stage(state, |stage| {
                if let Some(p) = stage.parts.get_mut(part) {
                    if let Some(color) = color {
                        p.color = hex(color);
                    }
                    p.own_color = color.is_some();
                }
            });
        });
    }

    /// Opens part `part`'s color picker, from its color.
    fn open_color(&mut self, part: usize, model: &Model) {
        let Some(line) = model.parts.get(part) else {
            return;
        };
        let (hue, sat, val) = rgb_to_hsv(line.icon_color);
        self.stage.color = Some(Picking {
            part,
            hue,
            sat,
            val,
        });
    }

    /// Picks part `part` out here and in the app's own panels, as a click on its name: the app
    /// follows the remote's selection.
    fn pick_part(&mut self, part: usize) {
        self.stage.cursor = Some(part);
        self.channel
            .send(Request::post(format!("/parts/{part}/pick"), None));
    }

    /// The lanes unfolded in the Lanes panel now `opened`, here and in the app's own panel: each
    /// lane folded or unfolded is sent.
    fn set_opened(&mut self, opened: Vec<Letter>) {
        let before = std::mem::replace(&mut self.stage.opened, opened);
        let changed: Vec<(Letter, bool)> = (before.iter())
            .filter(|l| !self.stage.opened.contains(l))
            .map(|&l| (l, false))
            .chain(
                (self.stage.opened.iter())
                    .filter(|l| !before.contains(l))
                    .map(|&l| (l, true)),
            )
            .collect();
        for (letter, open) in changed {
            self.channel.send(Request::put(
                format!("/lanes/{letter}/open"),
                json!({ "value": open }),
            ));
        }
    }

    /// Picks part `part` out on the app's screen for two seconds, and here.
    fn spotlight(&mut self, part: usize) {
        self.stage.cursor = Some(part);
        self.press(
            Request::post(format!("/parts/{part}/spotlight"), None),
            |_| {},
        );
    }

    /// Stands the lanes in the shape `text`.
    fn set_layout(&mut self, text: String) {
        let shown = text.clone();
        self.press(
            Request::put("/stage/layout", json!({ "value": text })),
            move |state| {
                with_stage(state, |stage| {
                    stage.layout.clone_from(&shown);
                    let current = Layout::parse(&shown).ok();
                    for shape in &mut stage.shapes {
                        shape.current = Layout::parse(&shape.layout)
                            .ok()
                            .zip(current.as_ref())
                            .is_some_and(|(a, b)| a.same_shape(b));
                    }
                });
            },
        );
    }
}

#[cfg(test)]
mod tests;
