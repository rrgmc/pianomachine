//! The Lanes panel: a row per lane, with Show/Hide, Mute and Solo, which unfolds into a line of
//! the lane's settings (what it shows, a lane of chords' bass, Rename) and the parts on it with
//! full part controls.
//!
//! [`LanesLayout::new`] lays it out with no drawing, so a click is found from the layout that
//! draws it.

use sdl3::render::{FRect, WindowCanvas};
use sm_locale::{Catalog, Locale};

use crate::chord_lane::{LaneBass, LaneType};
use crate::color::{Rgb, mix, text_on};
use crate::frame::PanelId;
use crate::fretted::LaneInstrument;
use crate::grid::{GRID_SIDE, Grid};
use crate::parts::{Role, lay_out_lane_grid, picker_pad};
use crate::pictures;
use crate::screen::{PartKind, PartLine, Screen};
use crate::staff_lane::LaneClef;
use crate::text::Text;
use crate::ui::{self, Align, Glyph, Kind, Layer, Scale, SidePanel, Size, Style, theme};
use crate::view::falling_fill;

/// The color of the note marking the part that plays the sung line.
const NOTE_INK: Rgb = (240, 150, 200);

/// What a click on the Lanes panel hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanesHit {
    /// The header's close button.
    Close,
    /// The header's pin button: the panel beside the notes or over them.
    Pin,
    /// The header's width button: the slim panel, or back to the whole one.
    Slim,
    /// Unfold every lane, or fold every lane once all are open.
    OpenEvery,
    /// The song's views, the picture among the header's buttons.
    Views,
    /// The Layout bar button under the header: opens or closes the Layout popup (Equal boxes and
    /// row heights).
    LayoutOpen,
    /// Anywhere else while the Layout popup is open: closes it and does nothing more.
    LayoutClose,
    /// A row's height stepped in the Layout popup: its share of the height, by
    /// [`SHARE_STEP`](crate::grid::SHARE_STEP) percent, taller where `taller`.
    RowHeight {
        /// Which active row, from 1.
        row: u8,
        /// Whether it grows rather than shrinks.
        taller: bool,
    },
    /// The Layout popup's Even button: every active row as tall as the others.
    RowsEven,
    /// The Layout popup's Equal boxes switch: every lane a box of the same width, or as wide as
    /// its keys ask ([`Grid::equal`]).
    EqualBoxes,
    /// Fold or unfold a lane's parts list, by cell index from 0.
    ToggleOpen(u8),
    /// Show or hide a lane on the stage without deleting it, by lane index from 0.
    ToggleHidden(u8),
    /// Mute or unmute every part on a lane, by lane index from 0.
    Mute(u8),
    /// Solo or unsolo every part on a lane, by lane index from 0.
    Solo(u8),
    /// Start renaming a lane, by lane index from 0.
    Rename(u8),
    /// A lane's type button: what it shows stepped to this, by lane index from 0.
    Type(u8, LaneType),
    /// A lane of chords' Bass button: whether it shows a slash chord's bass stepped to this, by
    /// lane index from 0.
    Bass(u8, LaneBass),
    /// A lane of chords' instrument button: what it is drawn as stepped to this, by lane index
    /// from 0.
    Instrument(u8, LaneInstrument),
    /// A staff chord lane's Clef button: which clef it uses stepped to this, by lane index from 0.
    Clef(u8, LaneClef),
    /// A part's role picked from an unfolded lane's parts list.
    PartRole(usize, Role),
    /// A part's controls opened on a line under it in the slim panel, or closed. A right-click or
    /// hold toggles its Solo.
    PartOpen(usize),
    /// A part's Solo toggled from an unfolded lane's parts list.
    PartSolo(usize),
    /// A part's lane chip clicked: opens or closes the lane picker under it.
    PartLane(usize),
    /// A cell of the lane picker: moves `part` to `lane`, from 0.
    PartLanePick {
        /// The part being moved.
        part: usize,
        /// The target lane, from 0.
        lane: u8,
    },
    /// Anywhere else while the lane picker is open: closes it and does nothing more.
    PartLaneClose,
    /// A part's number clicked: spotlights and selects it.
    PartNumber(usize),
    /// Anywhere else on a part's row: selects it.
    PartSelect(usize),
}

/// One active lane as the Lanes panel shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaneLine {
    /// Its cell index in the 4 × 4 reference grid, from 0 (0..16).
    pub lane: u8,
    /// The lane's custom name (or typed text while renaming); empty for unnamed.
    pub name: String,
    /// Whether this lane's name is currently being typed.
    pub naming: bool,
    /// Whether this lane is hidden on the stage.
    pub hidden: bool,
    /// Whether every part on this lane is muted (`false` when empty).
    pub muted: bool,
    /// Whether every part on this lane is soloed (`false` when empty).
    pub solo: bool,
    /// What the lane shows: its parts' notes, or chords.
    pub kind: LaneType,
    /// Whether, showing chords, the lane shows a slash chord's bass.
    pub bass: LaneBass,
    /// What the lane, showing chords, is drawn as: keys, a fretted instrument's strings, or a staff.
    pub instrument: LaneInstrument,
    /// Which clef a staff chord lane uses.
    pub clef: LaneClef,
    /// The parts currently on this lane, by their index in [`LanesView::parts`].
    pub parts: Vec<usize>,
}

/// What the Lanes panel shows.
#[derive(Debug, Clone, Copy)]
pub struct LanesView<'a> {
    /// One entry per active lane, in reading order.
    pub lanes: &'a [LaneLine],
    /// Every part of the song, indexed by part number.
    pub parts: &'a [PartLine],
    /// The part the cursor is on, if any.
    pub cursor: Option<usize>,
    /// The compacted active grid shape, for the Layout popup's row heights and Equal boxes.
    pub grid: Grid,
    /// Bitmask of occupied cells in the 4 × 4 grid (bit `i` is cell `i` in `0..16`).
    pub occupied: u16,
    /// Whether the Layout popup (row heights and Equal boxes) is open under the Layout bar.
    pub layout_open: bool,
    /// Which lanes have their parts list unfolded, by cell index from 0.
    pub opened: &'a [u8],
    /// The slim panel (the header's width button): narrower width, with each unfolded part's
    /// controls opening on a line under its name.
    pub slim: bool,
    /// The parts whose controls the slim panel shows on a line under them.
    pub parts_opened: &'a [usize],
    /// The part whose 4 × 4 lane picker is open under its lane chip, if any.
    pub lane_open: Option<usize>,
    /// Whether the song has a chart, for a lane to show its chords.
    pub has_chart: bool,
}

/// A popup open over the rows: the Layout popup or a part's 4 × 4 lane picker.
#[derive(Debug, Clone)]
pub struct LanesPicker {
    /// Where it lies.
    pub rect: FRect,
    /// What is on it.
    pub layer: Layer<LanesHit>,
    /// What a click off it hits: closes the popup.
    pub close: LanesHit,
}

/// The Lanes panel laid out.
#[derive(Debug, Clone)]
pub struct LanesLayout {
    /// The panel's frame and header, drawn unclipped.
    pub chrome: Layer<LanesHit>,
    /// The Layout bar under the header, drawn unclipped: stays put while the rows scroll.
    pub head: Layer<LanesHit>,
    /// The popup open over the rows (Layout popup or a part's lane picker).
    pub picker: Option<LanesPicker>,
    /// The lane cards and unfolded part rows, drawn clipped to [`LanesLayout::body`].
    pub rows: Layer<LanesHit>,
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
}

/// Whether every active lane's parts list is unfolded in `view`, and there is at least one lane.
#[must_use]
pub fn all_lanes_opened(view: &LanesView) -> bool {
    !view.lanes.is_empty() && view.lanes.iter().all(|l| view.opened.contains(&l.lane))
}

/// How tall the Layout bar under the header is, with the room below it.
fn layout_bar_h(scale: Scale) -> f32 {
    scale.target() + 2.0 * scale.pt(6.0) + scale.pt(10.0)
}

/// Height of a lane header row.
fn header_row_h(scale: Scale) -> f32 {
    if scale.is_touch() {
        scale.target() + scale.pt(6.0)
    } else {
        scale.pt(38.0)
    }
}

/// Height of a compact part row inside an unfolded lane.
fn part_row_h(scale: Scale) -> f32 {
    if scale.is_touch() {
        scale.target()
    } else {
        scale.pt(34.0)
    }
}

/// Height of small inline controls (roles, Solo, Mute, Hide, Rename).
fn control_h(scale: Scale) -> f32 {
    if scale.is_touch() {
        scale.pt(34.0)
    } else {
        scale.pt(22.0)
    }
}

/// How much taller a part opened in the slim panel is: the line its controls take.
fn part_opened_h(scale: Scale) -> f32 {
    control_h(scale) + scale.pt(8.0)
}

/// Height of the line of a lane's settings, unfolded over its parts.
fn setting_row_h(scale: Scale) -> f32 {
    control_h(scale) + scale.pt(8.0)
}

/// Height of a lane card (header, plus its settings and unfolded parts list when open).
fn card_h(scale: Scale, col: &LaneLine, open: bool, view: &LanesView) -> f32 {
    let base = header_row_h(scale);
    if !open {
        return base;
    }
    let settings = setting_row_h(scale) + scale.pt(6.0);
    let gap = scale.pt(3.0);
    let pad_top = scale.pt(6.0);
    let pad_bottom = scale.pt(8.0);
    let parts_h = if col.parts.is_empty() {
        part_row_h(scale)
    } else {
        let rows_h: f32 = col
            .parts
            .iter()
            .map(|part_idx| {
                let extra = if view.slim && view.parts_opened.contains(part_idx) {
                    part_opened_h(scale)
                } else {
                    0.0
                };
                part_row_h(scale) + extra
            })
            .sum();
        let gaps = (col.parts.len().saturating_sub(1)) as f32 * gap;
        rows_h + gaps
    };
    base + settings + pad_top + parts_h + pad_bottom
}

impl LanesLayout {
    /// The panel's width, `slim` or not, in a window `width` pixels wide.
    #[must_use]
    pub fn width(scale: Scale, slim: bool, width: f32) -> f32 {
        let points = match (slim, scale.is_touch()) {
            (true, true) => 340.0,
            (true, false) => 290.0,
            (false, true) => 480.0,
            (false, false) => 460.0,
        };
        scale.pt(points).min(width * 0.6)
    }

    /// Lays out the Lanes panel at the right of `area`, `over` the stage or beside it, scrolled
    /// down by `scroll` pixels.
    #[must_use]
    pub fn new(
        text: &Text,
        (scale, locale): (Scale, Locale),
        area: FRect,
        view: &LanesView,
        over: bool,
        scroll: f32,
    ) -> Self {
        let s = scale;
        let words = crate::words::messages(locale);
        let width = Self::width(s, view.slim, area.w);
        let panel = SidePanel::at_right(area, width, s, over);
        let mut head = Layer::new(s, crate::ui::THEME);
        let mut rows = Layer::new(s, crate::ui::THEME);
        let mut kinds = Vec::new();
        let mut notes = Vec::new();
        let (x, w) = (panel.body.x, panel.body.w);

        let bar_h = layout_bar_h(s);
        let layout_btn = layout_bar(&mut head, words, (x, panel.body.y, w), view);

        let card_gap = s.pt(6.0);
        let total_h: f32 = if view.lanes.is_empty() {
            header_row_h(s)
        } else {
            view.lanes
                .iter()
                .map(|col| card_h(s, col, view.opened.contains(&col.lane), view) + card_gap)
                .sum::<f32>()
                .max(0.0)
        };
        let room = (panel.body.h - bar_h).max(0.0);
        let scroll = scroll.min((total_h - room).max(0.0));
        let top = panel.body.y + bar_h - scroll;
        let mut y = top;
        let mut chip_spot: Option<FRect> = None;

        if view.lanes.is_empty() {
            let empty_h = header_row_h(s);
            rows.label(
                FRect::new(x + s.pt(8.0), y, (w - s.pt(16.0)).max(0.0), empty_h),
                &words.msg("lanes-none"),
                Size::Small,
                theme::DIM,
                Align::Left,
            );
            y += empty_h;
        } else {
            for col in view.lanes {
                let open = view.opened.contains(&col.lane);
                let h = card_h(s, col, open, view);
                let card = FRect::new(x, y, w, h);
                lay_out_lane_card(
                    &mut rows,
                    text,
                    words,
                    (&mut kinds, &mut notes, &mut chip_spot),
                    card,
                    (col, open),
                    view,
                );
                y += h + card_gap;
            }
        }

        // Over the notes, the panel ends under its rows, the Layout bar counted in.
        let content_h = (y - top).max(0.0);
        let panel = panel.fit(bar_h + content_h, s);
        let mut chrome = Layer::new(s, crate::ui::THEME);
        let title = PanelId::Lanes.name(words);
        let header = panel.header;
        let t = s.target();
        // Every button of the header is a picture: Views, Open every, the pin, the width and Close;
        // set close together on a touch screen, so the name has room.
        let gap = SidePanel::button_gap(s);
        let buttons_w = 5.0f32.mul_add(t, 5.0 * gap);
        let title_w = (text.width(&title) + gap).min((header.w - buttons_w).max(0.0));
        panel.lay_out(&mut chrome, &title, title_w);
        let right = header.x + header.w - t;
        chrome.button(
            FRect::new(right, header.y, t, t),
            ("", Some(Glyph::Close)),
            Style::Plain,
            false,
            LanesHit::Close,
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
            LanesHit::Slim,
        );
        // The pin, its picture alone, lit while pinned.
        let pin_x = right - gap - t;
        chrome.button(
            FRect::new(pin_x, header.y, t, t),
            ("", Some(Glyph::Pin)),
            Style::Plain,
            !over,
            LanesHit::Pin,
        );
        let all_open = all_lanes_opened(view);
        let glyph = if all_open {
            Glyph::Collapse
        } else {
            Glyph::Expand
        };
        let open_x = pin_x - gap - t;
        chrome.button(
            FRect::new(open_x, header.y, t, t),
            ("", Some(glyph)),
            Style::Plain,
            all_open,
            LanesHit::OpenEvery,
        );
        chrome.button(
            FRect::new(open_x - gap - t, header.y, t, t),
            ("", Some(Glyph::Views)),
            Style::Plain,
            false,
            LanesHit::Views,
        );

        let body = FRect::new(
            panel.body.x,
            panel.body.y + bar_h,
            panel.body.w,
            (panel.body.h - bar_h).max(0.0),
        );
        let picker = if view.layout_open {
            Some(layout_picker(
                (text, words),
                s,
                layout_btn,
                panel.rect,
                view,
            ))
        } else {
            view.lane_open.zip(chip_spot).map(|(part, chip)| {
                let chosen = view.parts.get(part).filter(|p| p.played).map(|p| p.lane);
                lane_picker(s, panel.rect, chip, view.occupied, part, chosen)
            })
        };

        Self {
            chrome,
            head,
            picker,
            rows,
            panel,
            body,
            content_h,
            kinds,
            notes,
        }
    }

    /// The farthest the rows scroll, in pixels.
    #[must_use]
    pub fn max_scroll(&self) -> f32 {
        (self.content_h - self.body.h).max(0.0)
    }

    /// What a click at `(x, y)` hit; `None` off the panel's buttons and rows.
    #[must_use]
    pub fn hit(&self, x: f32, y: f32) -> Option<LanesHit> {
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

    /// Whether `(x, y)` is on the panel or on an open popup.
    #[must_use]
    pub fn covers(&self, x: f32, y: f32) -> bool {
        ui::inside(self.panel.rect, x, y)
            || self
                .picker
                .as_ref()
                .is_some_and(|picker| ui::inside(picker.rect, x, y))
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
        if let Some(picker) = &self.picker {
            picker.layer.draw(canvas, text, pointer)?;
        }
        Ok(())
    }
}

/// Lays the Layout bar out at the top of the Lanes panel: its label at the left, and at the right
/// a grid icon button opening [the Layout popup](layout_picker) (row heights and Equal boxes).
fn layout_bar(
    layer: &mut Layer<LanesHit>,
    words: &Catalog,
    (x, y, w): (f32, f32, f32),
    view: &LanesView,
) -> FRect {
    let s = layer.scale;
    let h = layout_bar_h(s) - s.pt(10.0);
    layer.fill(FRect::new(x, y, w, h), theme::STAGE, s.pt(10.0));
    let inner = FRect::new(
        x + s.pt(12.0),
        y + s.pt(6.0),
        w - s.pt(24.0),
        h - 2.0 * s.pt(6.0),
    );
    let t = s.target();
    let picture = BoxesPicture::new(s, view.occupied);
    let btn_w = picture.w + 2.0 * BoxesPicture::pad(s);
    let btn = FRect::new(
        inner.x + inner.w - btn_w,
        inner.y + (inner.h - t) / 2.0,
        btn_w,
        t,
    );
    let active = view.layout_open || view.grid.equal() || !view.grid.even();
    layer.button(btn, ("", None), Style::Mini, active, LanesHit::LayoutOpen);
    picture.draw(layer, btn, view.occupied);
    let line = FRect::new(
        inner.x,
        inner.y + (inner.h - t) / 2.0,
        (btn.x - s.gap() - inner.x).max(0.0),
        t,
    );
    layer.label(
        line,
        &words.msg("panel-layout"),
        Size::Small,
        theme::INK,
        Align::Left,
    );
    btn
}

/// The rows and columns of the 4 × 4 reference grid that the boxes in `occupied` reach, from the
/// top left: `(rows, cols)`, each at least 1, so cell 6 alone is 2 × 2 and an empty grid 1 × 1.
fn boxes_reach(occupied: u16) -> (u8, u8) {
    (0..GRID_SIDE * GRID_SIDE)
        .filter(|cell| occupied & (1u16 << cell) != 0)
        .fold((1, 1), |(rows, cols), cell| {
            (
                rows.max(cell / GRID_SIDE + 1),
                cols.max(cell % GRID_SIDE + 1),
            )
        })
}

/// The Layout button's picture: the cells of the 4 × 4 reference grid that the boxes reach
/// ([`boxes_reach`]), each box in its lane's color and every other cell a flat dark square. The
/// cells fill the button's height, as large as [`BoxesPicture::MAX_CELL`], and the button widens to
/// a picture wider than it is tall.
struct BoxesPicture {
    /// The rows and columns it shows.
    rows: u8,
    cols: u8,
    /// A cell's side, in pixels.
    cell: f32,
    /// How wide it is, in pixels.
    w: f32,
}

impl BoxesPicture {
    /// The most a cell's side is, in points: a picture of one or two rows stays a small one.
    const MAX_CELL: f32 = 9.0;

    /// The room between the picture and the button's edges, in pixels.
    fn pad(scale: Scale) -> f32 {
        scale.pt(4.0)
    }

    /// The gap between two cells, in pixels.
    fn gap(scale: Scale) -> f32 {
        scale.pt(1.5)
    }

    /// The picture of the boxes in `occupied` at `scale`, as tall as a button's target.
    fn new(scale: Scale, occupied: u16) -> Self {
        let (rows, cols) = boxes_reach(occupied);
        let gap = Self::gap(scale);
        let room = scale.target() - 2.0 * Self::pad(scale);
        let cell = ((room - f32::from(rows - 1) * gap) / f32::from(rows))
            .min(scale.pt(Self::MAX_CELL))
            .max(1.0);
        let w = (f32::from(cols) * cell + f32::from(cols - 1) * gap)
            .max(scale.target() - 2.0 * Self::pad(scale));
        Self {
            rows,
            cols,
            cell,
            w,
        }
    }

    /// Draws the picture of `occupied` centered on `btn`.
    fn draw(&self, layer: &mut Layer<LanesHit>, btn: FRect, occupied: u16) {
        let s = layer.scale;
        let (cell, gap) = (self.cell, Self::gap(s));
        let w = f32::from(self.cols) * cell + f32::from(self.cols - 1) * gap;
        let h = f32::from(self.rows) * cell + f32::from(self.rows - 1) * gap;
        let (x, y) = (btn.x + (btn.w - w) / 2.0, btn.y + (btn.h - h) / 2.0);
        let radius = s.pt(1.5);
        for row in 0..self.rows {
            for col in 0..self.cols {
                let lane = row * GRID_SIDE + col;
                let color = if occupied & (1u16 << lane) != 0 {
                    Screen::lane_color(lane, Screen::MAX_LANES)
                } else {
                    theme::LINE
                };
                layer.push(
                    FRect::new(
                        x + f32::from(col) * (cell + gap),
                        y + f32::from(row) * (cell + gap),
                        cell,
                        cell,
                    ),
                    Kind::Fill { color, radius },
                    None,
                );
            }
        }
    }
}

/// The width of [a switch](Layer::switch) at `scale`.
fn layer_switch_w(scale: Scale) -> f32 {
    Layer::<LanesHit>::new(scale, crate::ui::THEME)
        .switch_size()
        .0
}

/// Lays out the compact Layout popup under `button`, inside `panel`: row height steppers + Even
/// when two or more rows are active, and the Equal boxes switch.
fn layout_picker(
    (text, words): (&Text, &Catalog),
    scale: Scale,
    button: FRect,
    panel: FRect,
    view: &LanesView,
) -> LanesPicker {
    let s = scale;
    let pad = picker_pad(s);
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
    let boxes_w = text.small().width(&boxes) + s.gap() + layer_switch_w(s);
    let (inner_w, inner_h) = if heights {
        let name_w = names
            .iter()
            .map(|name| text.small().width(name))
            .fold(0.0, f32::max);
        let lines = (shares.len() + 2) as f32;
        (
            (name_w + s.gap() + ui::stepper_width(s, text, "100%")).max(boxes_w),
            lines * line_h,
        )
    } else {
        (boxes_w, line_h)
    };
    let (box_w, box_h) = (inner_w + 2.0 * pad, inner_h + 2.0 * pad);
    let right = panel.x + panel.w - box_w;
    let x = (button.x + button.w - box_w).clamp((panel.x + s.pt(6.0)).min(right), right);
    let y = button.y + button.h + s.pt(4.0);
    let rect = FRect::new(x, y, box_w, box_h);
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
    let mut top = rect.y + pad;
    let x = rect.x + pad;
    if heights {
        for (row, (share, name)) in shares.iter().zip(&names).enumerate() {
            let line = FRect::new(x, top, inner_w, line_h);
            layer.label(line, name, Size::Small, theme::INK, Align::Left);
            let row = row as u8 + 1;
            layer.stepper(
                text,
                line,
                &format!("{share}%"),
                (
                    LanesHit::RowHeight { row, taller: false },
                    LanesHit::RowHeight { row, taller: true },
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
            LanesHit::RowsEven,
        );
    }
    let line = FRect::new(x, rect.y + box_h - pad - line_h, inner_w, line_h);
    layer.label(line, &boxes, Size::Small, theme::INK, Align::Left);
    layer.switch(line, view.grid.equal(), LanesHit::EqualBoxes);
    LanesPicker {
        rect,
        layer,
        close: LanesHit::LayoutClose,
    }
}

/// Lays out one lane card: its header row (chevron, number, name, type, Rename, Hide/Show, Mute,
/// Solo) and, when `open`, its foldable list of parts with full controls.
fn lay_out_lane_card(
    layer: &mut Layer<LanesHit>,
    text: &Text,
    words: &Catalog,
    (kinds, notes, chip_spot): (
        &mut Vec<(FRect, PartKind)>,
        &mut Vec<FRect>,
        &mut Option<FRect>,
    ),
    card: FRect,
    (col, open): (&LaneLine, bool),
    view: &LanesView,
) {
    let col_idx = col.lane;
    let s = layer.scale;
    let radius = s.pt(10.0);
    let pad = s.pt(8.0);
    let ch = control_h(s);
    let hh = header_row_h(s);

    // Card background.
    layer.push(
        card,
        Kind::Fill {
            color: theme::STAGE,
            radius,
        },
        None,
    );
    if col.naming {
        layer.push(
            card,
            Kind::Outline {
                color: theme::ACCENT,
                radius,
            },
            None,
        );
    }

    // Header hit area: clicking anywhere on the header (outside the right-side action buttons)
    // folds or unfolds the lane's parts list.
    let header_rect = FRect::new(card.x, card.y, card.w, hh);
    layer.push(
        header_rect,
        Kind::Fill {
            color: theme::STAGE,
            radius,
        },
        Some(LanesHit::ToggleOpen(col_idx)),
    );

    let inner = FRect::new(card.x + pad, card.y, card.w - 2.0 * pad, hh);
    let ctrl_y = inner.y + (inner.h - ch) / 2.0;

    // Right-side lane buttons, laid out right to left: Solo, Mute, Show/Hide.
    let mut right = inner.x + inner.w;
    let btn_gap = s.pt(4.0);

    // Solo
    right -= ch;
    layer.button(
        FRect::new(right, ctrl_y, ch, ch),
        ("", Some(Glyph::Solo)),
        Style::Mini,
        col.solo,
        LanesHit::Solo(col_idx),
    );
    right -= btn_gap;

    // Mute
    right -= ch;
    layer.button(
        FRect::new(right, ctrl_y, ch, ch),
        ("", Some(Glyph::Off)),
        if col.muted {
            Style::SegmentTint(theme::OFF)
        } else {
            Style::Mini
        },
        col.muted,
        LanesHit::Mute(col_idx),
    );
    right -= btn_gap;

    // Show / Hide (without deleting)
    right -= ch;
    let visible = !col.hidden;
    layer.button(
        FRect::new(right, ctrl_y, ch, ch),
        ("", Some(Glyph::View)),
        if visible {
            Style::SegmentTint(theme::SHOWN)
        } else {
            Style::Mini
        },
        visible,
        LanesHit::ToggleHidden(col_idx),
    );
    right -= btn_gap;

    // Left side: fold chevron, lane number square, lane name.
    let mut left = inner.x;
    let chev_side = s.pt(14.0).min(inner.h);
    layer.push(
        FRect::new(
            left,
            inner.y + (inner.h - chev_side) / 2.0,
            chev_side,
            chev_side,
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
    left += chev_side + s.pt(6.0);

    let badge_side = s.pt(24.0);
    let badge = FRect::new(
        left,
        inner.y + (inner.h - badge_side) / 2.0,
        badge_side,
        badge_side,
    );
    let color = Screen::lane_color(col_idx, Screen::MAX_LANES);
    let fill = if col.hidden {
        mix(color, theme::STAGE, 0.7)
    } else {
        color
    };
    layer.push(
        badge,
        Kind::Fill {
            color: fill,
            radius: s.pt(6.0),
        },
        None,
    );
    layer.label(
        badge,
        &(u32::from(col_idx) + 1).to_string(),
        Size::Small,
        text_on(fill),
        Align::Center,
    );
    if col.hidden {
        layer.push(
            badge,
            Kind::Picture {
                glyph: Glyph::Close,
                color: theme::OFF,
            },
            None,
        );
    }
    left += badge_side + s.pt(8.0);

    // The lane's light, after its number: lit while any of its parts sounds, as each part's own
    // light is; none with the lights off (every part's `sounding` is `None`).
    let lights = col
        .parts
        .iter()
        .filter_map(|&i| view.parts.get(i)?.sounding);
    if let Some(sounding) = lights.reduce(|a, b| a || b) {
        let dot_side = s.pt(8.0);
        let dot = FRect::new(
            left,
            inner.y + (inner.h - dot_side) / 2.0,
            dot_side,
            dot_side,
        );
        let dot_color = if sounding {
            theme::CONNECTED
        } else {
            theme::LINE
        };
        layer.push(dot, Kind::Dot { color: dot_color }, None);
        left += dot_side + s.pt(8.0);
    }

    let name_w = (right - s.pt(6.0) - left).max(0.0);
    let (label_text, ink) = if col.naming {
        (format!("{}|", col.name), theme::ACCENT)
    } else if !col.name.is_empty() {
        (
            col.name.clone(),
            if col.hidden { theme::DIM } else { theme::INK },
        )
    } else {
        let fallback = words
            .msg_with("panel-lane", &[("lane", (u32::from(col_idx) + 1).into())])
            .into_owned();
        (fallback, theme::DIM)
    };
    // A lane of chords says so after its name, in the accent, the name giving way first.
    let tag = col.kind.chords().then(|| words.msg(type_key(col.kind)));
    let tag_w = tag.as_ref().map_or(0.0, |t| {
        (text.small().width(t) + s.pt(6.0)).min(name_w * 0.5)
    });
    let fitted = ui::fit(text.small(), &label_text, (name_w - tag_w).max(0.0));
    let fitted_w = text.small().width(&fitted);
    layer.label(
        FRect::new(left, inner.y, name_w - tag_w, inner.h),
        &fitted,
        Size::Small,
        ink,
        Align::Left,
    );
    if let Some(tag) = tag {
        let x = left + fitted_w + s.pt(6.0);
        let w = (left + name_w - x).max(0.0);
        let tag = ui::fit(text.small(), &tag, w);
        layer.label(
            FRect::new(x, inner.y, w, inner.h),
            &tag,
            Size::Small,
            theme::ACCENT,
            Align::Left,
        );
    }

    if !open {
        return;
    }

    // Subtle divider between the lane header and its parts list.
    let div_y = card.y + hh;
    layer.fill(
        FRect::new(card.x + pad, div_y, card.w - 2.0 * pad, s.pt(1.0)),
        theme::LINE,
        0.0,
    );

    let row_x = card.x + pad;
    let row_w = card.w - 2.0 * pad;
    let mut py = div_y + s.pt(6.0);
    py = lay_out_lane_settings(
        layer,
        text,
        words,
        FRect::new(row_x, py, row_w, 0.0),
        (col_idx, col),
        view.has_chart,
    );
    layer.fill(
        FRect::new(card.x + pad, py, card.w - 2.0 * pad, s.pt(1.0)),
        theme::LINE,
        0.0,
    );
    py += s.pt(6.0);
    let prh = part_row_h(s);

    if col.parts.is_empty() {
        let empty = words.msg("lanes-empty");
        layer.label(
            FRect::new(row_x + s.pt(8.0), py, (row_w - s.pt(16.0)).max(0.0), prh),
            &empty,
            Size::Small,
            theme::DIM,
            Align::Left,
        );
        return;
    }

    for &part_idx in &col.parts {
        let Some(part) = view.parts.get(part_idx) else {
            continue;
        };
        let part_open = view.slim && view.parts_opened.contains(&part_idx);
        let row_h = prh + if part_open { part_opened_h(s) } else { 0.0 };
        let rect = FRect::new(row_x, py, row_w, row_h);
        lay_out_part_row(
            layer,
            text,
            (kinds, notes, chip_spot),
            rect,
            (part_idx, part),
            (
                view.cursor == Some(part_idx),
                view.lane_open == Some(part_idx),
                view.slim,
                part_open,
            ),
        );
        py += row_h + s.pt(3.0);
    }
}

/// The catalog key naming lane type `kind`.
fn type_key(kind: LaneType) -> &'static str {
    match kind {
        LaneType::Notes => "lanes-type-notes",
        LaneType::Chart => "lanes-type-chart",
        LaneType::Parts | LaneType::Detected => "lanes-type-parts",
        LaneType::ChordPart => "lanes-type-chord-part",
    }
}

/// What a lane's type button steps to from `kind`: notes, then the chart's chords when the song
/// has a chart, then its parts' chords, then the chord part's, and round.
fn next_type(kind: LaneType, has_chart: bool) -> LaneType {
    match kind {
        LaneType::Notes if has_chart => LaneType::Chart,
        LaneType::Notes | LaneType::Chart => LaneType::Parts,
        LaneType::Parts | LaneType::Detected => LaneType::ChordPart,
        LaneType::ChordPart => LaneType::Notes,
    }
}

/// What a lane of chords' Bass button steps to from `bass`: auto, on, off, and round.
fn next_bass(bass: LaneBass) -> LaneBass {
    match bass {
        LaneBass::Auto => LaneBass::On,
        LaneBass::On => LaneBass::Off,
        LaneBass::Off => LaneBass::Auto,
    }
}

/// What a lane of chords' instrument button steps to from `instrument`: keys, guitar, ukulele,
/// staff, names, and round.
fn next_instrument(instrument: LaneInstrument) -> LaneInstrument {
    match instrument {
        LaneInstrument::Keys => LaneInstrument::Guitar,
        LaneInstrument::Guitar => LaneInstrument::Ukulele,
        LaneInstrument::Ukulele => LaneInstrument::Staff,
        LaneInstrument::Staff => LaneInstrument::Names,
        LaneInstrument::Names => LaneInstrument::Keys,
    }
}

/// The next clef setting in the Lanes panel's cycle: auto, treble, bass and round.
fn next_clef(clef: LaneClef) -> LaneClef {
    match clef {
        LaneClef::Auto => LaneClef::Treble,
        LaneClef::Treble => LaneClef::Bass,
        LaneClef::Bass => LaneClef::Auto,
    }
}

/// Lays out an unfolded lane's settings on one line from the top of `at`, `at.w` wide, as
/// buttons that step, lined up at the right: a lane of chords' bass (on keys) and instrument in
/// tiny words, what it shows, and Rename. Where the next thing goes.
fn lay_out_lane_settings(
    layer: &mut Layer<LanesHit>,
    text: &Text,
    words: &Catalog,
    at: FRect,
    (col_idx, col): (u8, &LaneLine),
    has_chart: bool,
) -> f32 {
    let s = layer.scale;
    let ch = control_h(s);
    let rh = setting_row_h(s);
    let y = at.y + (rh - ch) / 2.0;
    let gap = s.pt(4.0);

    // Laid out from the right, so the buttons line up under the header's: Rename, then what it
    // shows, then a lane of chords' bass, which comes and goes left of the type button rather
    // than moving it.
    let mut right = at.x + at.w - ch;
    layer.button(
        FRect::new(right, y, ch, ch),
        ("", Some(Glyph::Rename)),
        Style::Mini,
        col.naming,
        LanesHit::Rename(col_idx),
    );
    right -= gap;

    // What it shows.
    let kind = words.msg(type_key(col.kind));
    let kind_w = ui::button_width(text, s, &kind, None).min((right - at.x).max(0.0));
    layer.button(
        FRect::new(right - kind_w, y, kind_w, ch),
        (&kind, None),
        if col.kind.chords() {
            Style::SegmentTint(theme::ACCENT)
        } else {
            Style::Mini
        },
        col.kind.chords(),
        LanesHit::Type(col_idx, next_type(col.kind, has_chart)),
    );
    right -= kind_w + gap;

    if !col.kind.chords() {
        return at.y + rh;
    }
    // A lane of chords' instrument, its words tiny so the button stays small.
    let instrument = words.msg(match col.instrument {
        LaneInstrument::Keys => "lanes-instrument-keys",
        LaneInstrument::Guitar => "lanes-instrument-guitar",
        LaneInstrument::Ukulele => "lanes-instrument-ukulele",
        LaneInstrument::Staff => "lanes-instrument-staff",
        LaneInstrument::Names => "lanes-instrument-names",
    });
    right = lay_out_tiny_step(
        layer,
        text,
        (at.x, right, y),
        &instrument,
        (
            col.instrument != LaneInstrument::Keys,
            LanesHit::Instrument(col_idx, next_instrument(col.instrument)),
        ),
    ) - gap;
    // Its clef, on a staff.
    let mut row_y = at.y;
    if col.instrument == LaneInstrument::Staff {
        let clef = words.msg(match col.clef {
            LaneClef::Auto => "lanes-clef-auto",
            LaneClef::Treble => "lanes-clef-treble",
            LaneClef::Bass => "lanes-clef-bass",
        });
        let need = tiny_step_width(text, s, &clef);
        if right - need < at.x {
            row_y += rh;
            right = at.x + at.w;
        }
        let cy = row_y + (rh - ch) / 2.0;
        right = lay_out_tiny_step(
            layer,
            text,
            (at.x, right, cy),
            &clef,
            (
                col.clef != LaneClef::Auto,
                LanesHit::Clef(col_idx, next_clef(col.clef)),
            ),
        ) - gap;
    }
    // Its bass, on keys or a staff: a shape held on strings has its bass in it.
    if matches!(col.instrument, LaneInstrument::Keys | LaneInstrument::Staff) {
        let bass = words.msg(match col.bass {
            LaneBass::Auto => "lanes-bass-auto",
            LaneBass::On => "lanes-bass-on",
            LaneBass::Off => "lanes-bass-off",
        });
        let need = tiny_step_width(text, s, &bass);
        if right - need < at.x {
            row_y += rh;
            right = at.x + at.w;
        }
        let by = row_y + (rh - ch) / 2.0;
        lay_out_tiny_step(
            layer,
            text,
            (at.x, right, by),
            &bass,
            (
                col.bass != LaneBass::Auto,
                LanesHit::Bass(col_idx, next_bass(col.bass)),
            ),
        );
    }
    row_y + rh
}

/// The width a tiny step button needs for `words`.
fn tiny_step_width(text: &Text, s: Scale, words: &str) -> f32 {
    text.tiny().width(words) + s.pt(14.0)
}

/// Lays out a button that steps a setting, its `words` tiny so it stays small, ending at
/// `right` on the line at `y` and starting no further left than `least`: tinted while `set`
/// (not at its default), `hit` when clicked. Where it starts.
fn lay_out_tiny_step(
    layer: &mut Layer<LanesHit>,
    text: &Text,
    (least, right, y): (f32, f32, f32),
    words: &str,
    (set, hit): (bool, LanesHit),
) -> f32 {
    let s = layer.scale;
    let ch = control_h(s);
    let w = (text.tiny().width(words) + s.pt(14.0)).min((right - least).max(0.0));
    let rect = FRect::new(right - w, y, w, ch);
    layer.button(
        rect,
        ("", None),
        if set {
            Style::SegmentTint(theme::ACCENT)
        } else {
            Style::Mini
        },
        set,
        hit,
    );
    let ink = if set {
        text_on(theme::ACCENT)
    } else {
        theme::INK
    };
    let fitted = ui::fit(text.tiny(), words, w - s.pt(6.0));
    layer.label(rect, &fitted, Size::Tiny, ink, Align::Center);
    rect.x
}

/// Lays out one part row inside an unfolded lane card, with full controls (4 role buttons,
/// lane chip, Solo) in the whole panel or a single role button that opens them on a line under
/// the name in the slim panel.
fn lay_out_part_row(
    layer: &mut Layer<LanesHit>,
    text: &Text,
    (kinds, notes, chip_spot): (
        &mut Vec<(FRect, PartKind)>,
        &mut Vec<FRect>,
        &mut Option<FRect>,
    ),
    rect: FRect,
    (index, part): (usize, &PartLine),
    (here, picker_open, slim, part_open): (bool, bool, bool, bool),
) {
    let s = layer.scale;
    let radius = s.pt(8.0);
    layer.push(
        rect,
        Kind::Fill {
            color: if here { theme::CHOSEN } else { theme::PANEL },
            radius,
        },
        Some(LanesHit::PartSelect(index)),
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
    let pad = s.pt(6.0);
    let ch = control_h(s);
    let line = FRect::new(rect.x + pad, rect.y, rect.w - 2.0 * pad, part_row_h(s));
    let ctrl_y = line.y + (line.h - ch) / 2.0;

    let role = Role::of(part.played, part.muted);
    let mut right = line.x + line.w;

    if slim {
        // One button drawn as the part's role, opening its controls on a line under the name.
        layer.button(
            FRect::new(right - ch, ctrl_y, ch, ch),
            ("", Some(role.glyph())),
            role.tint().map_or(Style::Segment, Style::SegmentTint),
            true,
            LanesHit::PartOpen(index),
        );
        right -= ch + s.pt(4.0);
        // Lane chip's room is kept on every row so names line up; square so 10–16 fit cleanly.
        let chip_w = ch;
        right -= chip_w;
        if part.played {
            let chip = FRect::new(right, ctrl_y, chip_w, ch);
            lay_out_part_chip(layer, chip, (index, part), picker_open, chip_spot);
        }
        if part_open {
            // On their own line under the name: the four roles as pictures, and Solo at the right.
            let y = line.y + line.h;
            let end = line.x + line.w;
            layer.button(
                FRect::new(end - ch, y, ch, ch),
                ("", Some(Glyph::Solo)),
                Style::Mini,
                part.solo,
                LanesHit::PartSolo(index),
            );
            let items: Vec<(&str, Option<Glyph>)> =
                Role::ALL.iter().map(|r| ("", Some(r.glyph()))).collect();
            let seg_w = layer.segments_width(text, &items);
            let chosen = Role::ALL.iter().position(|&r| r == role);
            layer.segments(
                text,
                FRect::new(end - ch - s.pt(6.0) - seg_w, y, seg_w, ch),
                (&items, chosen),
                |i| Role::ALL[i].tint(),
                |i| LanesHit::PartRole(index, Role::ALL[i]),
            );
        }
    } else {
        // Right-side full controls: Solo, lane chip, 4 role segments.
        right -= ch;
        layer.button(
            FRect::new(right, ctrl_y, ch, ch),
            ("", Some(Glyph::Solo)),
            Style::Mini,
            part.solo,
            LanesHit::PartSolo(index),
        );

        let chip_w = ch;
        right -= chip_w + s.pt(4.0);
        if part.played {
            let chip = FRect::new(right, ctrl_y, chip_w, ch);
            lay_out_part_chip(layer, chip, (index, part), picker_open, chip_spot);
        }

        let items: Vec<(&str, Option<Glyph>)> =
            Role::ALL.iter().map(|r| ("", Some(r.glyph()))).collect();
        let seg_w = layer.segments_width(text, &items);
        right -= seg_w + s.pt(6.0);
        let chosen = Role::ALL.iter().position(|&r| r == role);
        layer.segments(
            text,
            FRect::new(right, ctrl_y, seg_w, ch),
            (&items, chosen),
            |i| Role::ALL[i].tint(),
            |i| LanesHit::PartRole(index, Role::ALL[i]),
        );
    }

    // Left side: part number square, sounding dot, solo indicator (slim), kind icon, name, note.
    let color = part.color.map(falling_fill);
    let swatch = color.unwrap_or(theme::RAISED);
    let mut left = line.x;
    let side = s.pt(22.0);
    let square = FRect::new(left, line.y + (line.h - side) / 2.0, side, side);
    layer.push(
        square,
        Kind::Fill {
            color: swatch,
            radius: s.pt(6.0),
        },
        Some(LanesHit::PartNumber(index)),
    );
    layer.label(
        square,
        &(index + 1).to_string(),
        Size::Small,
        text_on(swatch),
        Align::Center,
    );
    left += side + s.pt(6.0);

    let small_line = text.small().line_height();
    if let Some(sounding) = part.sounding {
        let dot_side = s.pt(8.0);
        let dot = FRect::new(left, line.y + (line.h - dot_side) / 2.0, dot_side, dot_side);
        let dot_color = if sounding {
            theme::CONNECTED
        } else {
            theme::LINE
        };
        layer.push(dot, Kind::Dot { color: dot_color }, None);
        left += dot_side + s.pt(6.0);
    }

    if slim && part.solo {
        let solo_side = s.pt(12.0).min(line.h);
        layer.push(
            FRect::new(
                left,
                line.y + (line.h - solo_side) / 2.0,
                solo_side,
                solo_side,
            ),
            Kind::Picture {
                glyph: Glyph::Solo,
                color: theme::ACCENT,
            },
            None,
        );
        left += solo_side + s.pt(4.0);
    }

    if !slim && !s.is_touch() {
        let kind_side = (small_line * 0.9).max(s.pt(12.0)).min(line.h);
        kinds.push((
            FRect::new(
                left,
                line.y + (line.h - kind_side) / 2.0,
                kind_side,
                kind_side,
            ),
            part.kind,
        ));
        left += kind_side + s.pt(6.0);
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
    let name = ui::fit(text.small(), &part.name, name_w);
    layer.label(
        FRect::new(left, line.y, name_w, line.h),
        &name,
        Size::Small,
        ink,
        Align::Left,
    );
    if part.sings {
        let nx = left + text.small().width(&name).min(name_w) + s.pt(4.0);
        notes.push(FRect::new(
            nx,
            line.y + (line.h - note_side) / 2.0,
            note_side,
            note_side,
        ));
    }
}

/// Lays out a part's lane chip in `chip`, recording its spot when its lane picker is open.
fn lay_out_part_chip(
    layer: &mut Layer<LanesHit>,
    chip: FRect,
    (index, part): (usize, &PartLine),
    picker_open: bool,
    chip_spot: &mut Option<FRect>,
) {
    let s = layer.scale;
    let color = Screen::lane_color(part.lane, Screen::MAX_LANES);
    let fill = if part.off_lane {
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
        Some(LanesHit::PartLane(index)),
    );
    layer.label(
        chip,
        &(u32::from(part.lane) + 1).to_string(),
        Size::Small,
        text_on(fill),
        Align::Center,
    );
    if part.off_lane {
        layer.push(
            chip,
            Kind::Picture {
                glyph: Glyph::Close,
                color: theme::OFF,
            },
            None,
        );
    }
    if picker_open {
        *chip_spot = Some(chip);
    }
}

/// The full 4 × 4 lane picker popup under a part's lane chip.
fn lane_picker(
    scale: Scale,
    bounds: FRect,
    chip: FRect,
    occupied: u16,
    part: usize,
    chosen: Option<u8>,
) -> LanesPicker {
    let (rect, layer) = lay_out_lane_grid(scale, chip, bounds, occupied, chosen, |lane| {
        LanesHit::PartLanePick { part, lane }
    });
    LanesPicker {
        rect,
        layer,
        close: LanesHit::PartLaneClose,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_parts() -> Vec<PartLine> {
        vec![
            PartLine {
                key: Some('1'),
                name: "Piano".into(),
                played: true,
                muted: false,
                solo: false,
                lane: 0,
                off_lane: false,
                color: Some((80, 140, 220)),
                icon_color: (80, 140, 220),
                sounding: Some(false),
                kind: PartKind::Keys,
                sings: false,
                chords: false,
            },
            PartLine {
                key: Some('2'),
                name: "Bass".into(),
                played: true,
                muted: true,
                solo: false,
                lane: 1,
                off_lane: false,
                color: Some((220, 120, 80)),
                icon_color: (220, 120, 80),
                sounding: Some(true),
                kind: PartKind::Bass,
                sings: false,
                chords: false,
            },
        ]
    }

    #[test]
    fn the_slim_panel_s_name_has_as_much_room_on_a_touch_screen_as_with_a_mouse() {
        // Five buttons a finger's size, with the usual gap between them, left "Lanes" cut to
        // "La…" on an iPad. The debug font is wider than any name, so the room is all it gets.
        let parts = sample_parts();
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
                    lanes: &[],
                    parts: &parts,
                    cursor: None,
                    grid: Grid::of(1, 0),
                    occupied: 0,
                    layout_open: false,
                    opened: &[],
                    slim: true,
                    parts_opened: &[],
                    lane_open: None,
                    has_chart: false,
                },
                false,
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
    fn the_layout_picture_reaches_only_as_far_as_the_boxes() {
        assert_eq!(boxes_reach(0), (1, 1));
        assert_eq!(boxes_reach(1 << 0), (1, 1));
        // Cell 6 alone is the first 2 × 2.
        assert_eq!(boxes_reach(1 << 5), (2, 2));
        // Cells 3 and 8: two rows, four columns.
        assert_eq!(boxes_reach(1 << 2 | 1 << 7), (2, 4));
        assert_eq!(boxes_reach(1 << 12), (4, 1));
        assert_eq!(boxes_reach(u16::MAX), (4, 4));
    }

    #[test]
    fn the_layout_button_shows_the_boxes_in_their_colors() {
        let parts = sample_parts();
        let occupied = 1 << 2 | 1 << 7;
        let layout = LanesLayout::new(
            &Text::debug(),
            (Scale::mouse(1.0), Locale::ALL[0]),
            FRect::new(0.0, 0.0, 1180.0, 700.0),
            &LanesView {
                lanes: &[],
                parts: &parts,
                cursor: None,
                grid: Grid::from_mask(occupied),
                occupied,
                layout_open: false,
                opened: &[],
                slim: false,
                parts_opened: &[],
                lane_open: None,
                has_chart: false,
            },
            false,
            0.0,
        );
        let btn = layout
            .head
            .widgets
            .iter()
            .find(|w| w.hit == Some(LanesHit::LayoutOpen))
            .expect("the Layout button")
            .rect;
        let cells: Vec<Rgb> = layout
            .head
            .widgets
            .iter()
            .filter(|w| w.hit.is_none() && ui::inside(btn, w.rect.x, w.rect.y))
            .filter_map(|w| match w.kind {
                Kind::Fill { color, .. } => Some(color),
                _ => None,
            })
            .collect();
        assert_eq!(cells.len(), 8, "two rows of four");
        for (cell, color) in cells.iter().enumerate() {
            // Four columns, as the grid has: the picture's cells are the grid's own numbers.
            let lane = cell as u8;
            if occupied & (1 << lane) == 0 {
                assert_eq!(*color, theme::LINE, "cell {}", lane + 1);
            } else {
                assert_eq!(*color, Screen::lane_color(lane, Screen::MAX_LANES));
            }
        }
        let (x, y) = (btn.x + btn.w / 2.0, btn.y + btn.h / 2.0);
        assert_eq!(layout.hit(x, y), Some(LanesHit::LayoutOpen));
    }

    fn center_of(layout: &LanesLayout, hit: LanesHit) -> Option<(f32, f32)> {
        layout
            .chrome
            .widgets
            .iter()
            .chain(&layout.head.widgets)
            .chain(&layout.rows.widgets)
            .chain(layout.picker.iter().flat_map(|p| &p.layer.widgets))
            .find(|w| w.hit == Some(hit))
            .map(|w| (w.rect.x + w.rect.w / 2.0, w.rect.y + w.rect.h / 2.0))
    }

    #[test]
    fn lane_controls_and_foldable_parts_lay_out_and_hit() {
        let text = Text::debug();
        let parts = sample_parts();
        let lanes = vec![
            LaneLine {
                lane: 0,
                name: "Keys".into(),
                naming: false,
                hidden: false,
                muted: false,
                solo: false,
                kind: LaneType::Notes,
                bass: LaneBass::Auto,
                instrument: LaneInstrument::Keys,
                clef: LaneClef::Auto,
                parts: vec![0],
            },
            LaneLine {
                lane: 1,
                name: String::new(),
                naming: false,
                hidden: true,
                muted: true,
                solo: false,
                kind: LaneType::Notes,
                bass: LaneBass::Auto,
                instrument: LaneInstrument::Keys,
                clef: LaneClef::Auto,
                parts: vec![1],
            },
        ];
        let area = FRect::new(0.0, 48.0, 1280.0, 620.0);

        // Folded: lane controls are present, part controls are hidden.
        let folded = LanesLayout::new(
            &text,
            (Scale::default(), Locale::English),
            area,
            &LanesView {
                lanes: &lanes,
                parts: &parts,
                cursor: None,
                grid: Grid::of(2, 0),
                occupied: 0b11,
                layout_open: false,
                opened: &[],
                slim: false,
                parts_opened: &[],
                lane_open: None,
                has_chart: false,
            },
            false,
            0.0,
        );
        for hit in [
            LanesHit::LayoutOpen,
            LanesHit::ToggleOpen(0),
            LanesHit::ToggleHidden(0),
            LanesHit::Mute(0),
            LanesHit::Solo(0),
            LanesHit::ToggleHidden(1),
            LanesHit::OpenEvery,
            LanesHit::Slim,
            LanesHit::Views,
        ] {
            let (x, y) = center_of(&folded, hit).unwrap_or_else(|| panic!("missing {hit:?}"));
            assert_eq!(folded.hit(x, y), Some(hit));
        }
        assert!(center_of(&folded, LanesHit::PartRole(0, Role::Play)).is_none());
        // A lane's settings are in it, unfolded, not on its header.
        assert!(center_of(&folded, LanesHit::Rename(0)).is_none());
        assert!(center_of(&folded, LanesHit::Type(0, LaneType::Parts)).is_none());
        let (views_x, views_y) = center_of(&folded, LanesHit::Views).expect("views");
        let (every_x, every_y) = center_of(&folded, LanesHit::OpenEvery).expect("open every");
        assert_eq!(views_y, every_y, "Views is in the header, with its buttons");
        assert!(views_x < every_x, "left of them");
        for hit in [LanesHit::Views, LanesHit::Pin] {
            assert!(
                folded.chrome.widgets.iter().any(|w| w.hit == Some(hit)
                    && matches!(&w.kind, Kind::Button { label, .. } if label.is_empty())),
                "{hit:?} is its picture alone"
            );
        }

        // Unfolded: lane 0 shows full controls for part 0, lane 1 stays folded.
        let opened = LanesLayout::new(
            &text,
            (Scale::default(), Locale::English),
            area,
            &LanesView {
                lanes: &lanes,
                parts: &parts,
                cursor: Some(0),
                grid: Grid::of(2, 0),
                occupied: 0b11,
                layout_open: false,
                opened: &[0],
                slim: false,
                parts_opened: &[],
                lane_open: None,
                has_chart: false,
            },
            false,
            0.0,
        );
        for hit in [
            LanesHit::PartRole(0, Role::Play),
            LanesHit::PartRole(0, Role::Shown),
            LanesHit::PartRole(0, Role::Heard),
            LanesHit::PartRole(0, Role::Off),
            LanesHit::PartSolo(0),
            LanesHit::PartLane(0),
            LanesHit::PartNumber(0),
            LanesHit::Type(0, LaneType::Parts),
            LanesHit::Rename(0),
        ] {
            let (x, y) = center_of(&opened, hit).unwrap_or_else(|| panic!("missing {hit:?}"));
            assert_eq!(opened.hit(x, y), Some(hit));
        }
        assert!(center_of(&opened, LanesHit::PartRole(1, Role::Play)).is_none());
        // No chart: notes step to the parts' chords. A lane of notes has no bass.
        assert!(center_of(&opened, LanesHit::Type(0, LaneType::Chart)).is_none());
        assert!(center_of(&opened, LanesHit::Bass(0, LaneBass::On)).is_none());
        assert!(opened.content_h > folded.content_h);

        // A lane of the chart's chords steps on to its parts', and its bass from auto to on.
        let mut chords = lanes.clone();
        chords[0].kind = LaneType::Chart;
        let with_bass = LanesLayout::new(
            &text,
            (Scale::default(), Locale::English),
            area,
            &LanesView {
                lanes: &chords,
                parts: &parts,
                cursor: None,
                grid: Grid::of(2, 0),
                occupied: 0b11,
                layout_open: false,
                opened: &[0],
                slim: true,
                parts_opened: &[],
                lane_open: None,
                has_chart: true,
            },
            false,
            0.0,
        );
        for hit in [
            LanesHit::Type(0, LaneType::Parts),
            LanesHit::Instrument(0, LaneInstrument::Guitar),
            LanesHit::Bass(0, LaneBass::On),
        ] {
            let (x, y) = center_of(&with_bass, hit).unwrap_or_else(|| panic!("missing {hit:?}"));
            assert_eq!(with_bass.hit(x, y), Some(hit));
        }
        assert!(center_of(&opened, LanesHit::Instrument(0, LaneInstrument::Guitar)).is_none());

        // On a guitar it steps on to a ukulele, and has no bass to set.
        chords[0].instrument = LaneInstrument::Guitar;
        let on_guitar = LanesLayout::new(
            &text,
            (Scale::default(), Locale::English),
            area,
            &LanesView {
                lanes: &chords,
                parts: &parts,
                cursor: None,
                grid: Grid::of(2, 0),
                occupied: 0b11,
                layout_open: false,
                opened: &[0],
                slim: true,
                parts_opened: &[],
                lane_open: None,
                has_chart: true,
            },
            false,
            0.0,
        );
        let hit = LanesHit::Instrument(0, LaneInstrument::Ukulele);
        let (x, y) = center_of(&on_guitar, hit).unwrap_or_else(|| panic!("missing {hit:?}"));
        assert_eq!(on_guitar.hit(x, y), Some(hit));
        assert!(center_of(&on_guitar, LanesHit::Bass(0, LaneBass::On)).is_none());
        assert!(center_of(&on_guitar, LanesHit::Clef(0, LaneClef::Treble)).is_none());

        // On a staff, both Clef and Bass are offered, and Instrument steps back to Keys.
        chords[0].instrument = LaneInstrument::Staff;
        let on_staff = LanesLayout::new(
            &text,
            (Scale::default(), Locale::English),
            area,
            &LanesView {
                lanes: &chords,
                parts: &parts,
                cursor: None,
                grid: Grid::of(2, 0),
                occupied: 0b11,
                layout_open: false,
                opened: &[0],
                slim: true,
                parts_opened: &[],
                lane_open: None,
                has_chart: true,
            },
            false,
            0.0,
        );
        for hit in [
            LanesHit::Instrument(0, LaneInstrument::Names),
            LanesHit::Clef(0, LaneClef::Treble),
            LanesHit::Bass(0, LaneBass::On),
        ] {
            let (x, y) = center_of(&on_staff, hit).unwrap_or_else(|| panic!("missing {hit:?}"));
            assert_eq!(on_staff.hit(x, y), Some(hit));
        }
    }

    #[test]
    fn a_lane_s_light_is_lit_while_any_of_its_parts_sounds() {
        let text = Text::debug();
        let lane = |lane: u8, parts: Vec<usize>| LaneLine {
            lane,
            name: String::new(),
            naming: false,
            hidden: false,
            muted: false,
            solo: false,
            kind: LaneType::Notes,
            bass: LaneBass::Auto,
            instrument: LaneInstrument::Keys,
            clef: LaneClef::Auto,
            parts,
        };
        // Lane 1 holds the quiet Piano alone; lane 2 holds it with the sounding Bass.
        let lanes = vec![lane(0, vec![0]), lane(1, vec![0, 1])];
        let dots = |parts: &[PartLine]| -> Vec<Rgb> {
            let layout = LanesLayout::new(
                &text,
                (Scale::default(), Locale::English),
                FRect::new(0.0, 48.0, 1280.0, 620.0),
                &LanesView {
                    lanes: &lanes,
                    parts,
                    cursor: None,
                    grid: Grid::of(2, 0),
                    occupied: 0b11,
                    layout_open: false,
                    opened: &[],
                    slim: false,
                    parts_opened: &[],
                    lane_open: None,
                    has_chart: false,
                },
                false,
                0.0,
            );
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
        let mut parts = sample_parts();
        assert_eq!(dots(&parts), [theme::LINE, theme::CONNECTED]);
        for part in &mut parts {
            part.sounding = None;
        }
        assert!(dots(&parts).is_empty(), "no lights while they are off");
    }

    #[test]
    fn lane_settings_step_round() {
        assert_eq!(next_type(LaneType::Notes, true), LaneType::Chart);
        assert_eq!(next_type(LaneType::Chart, true), LaneType::Parts);
        assert_eq!(next_type(LaneType::Parts, true), LaneType::ChordPart);
        assert_eq!(next_type(LaneType::ChordPart, true), LaneType::Notes);
        assert_eq!(next_type(LaneType::Notes, false), LaneType::Parts);
        assert_eq!(next_bass(LaneBass::Auto), LaneBass::On);
        assert_eq!(next_bass(LaneBass::On), LaneBass::Off);
        assert_eq!(next_bass(LaneBass::Off), LaneBass::Auto);
        assert_eq!(next_clef(LaneClef::Auto), LaneClef::Treble);
        assert_eq!(next_clef(LaneClef::Treble), LaneClef::Bass);
        assert_eq!(next_clef(LaneClef::Bass), LaneClef::Auto);
        for i in LaneInstrument::ALL {
            let back = (0..LaneInstrument::ALL.len()).fold(i, |i, _| next_instrument(i));
            assert_eq!(back, i, "every instrument once round");
        }
        assert_eq!(
            next_instrument(LaneInstrument::Keys),
            LaneInstrument::Guitar
        );
    }

    #[test]
    fn lane_picker_opens_under_part_chip() {
        let text = Text::debug();
        let parts = sample_parts();
        let lanes = vec![
            LaneLine {
                lane: 0,
                name: String::new(),
                naming: false,
                hidden: false,
                muted: false,
                solo: false,
                kind: LaneType::Notes,
                bass: LaneBass::Auto,
                instrument: LaneInstrument::Keys,
                clef: LaneClef::Auto,
                parts: vec![0],
            },
            LaneLine {
                lane: 8,
                name: String::new(),
                naming: false,
                hidden: false,
                muted: false,
                solo: false,
                kind: LaneType::Notes,
                bass: LaneBass::Auto,
                instrument: LaneInstrument::Keys,
                clef: LaneClef::Auto,
                parts: vec![1],
            },
        ];
        let area = FRect::new(0.0, 48.0, 1280.0, 620.0);
        let layout = LanesLayout::new(
            &text,
            (Scale::default(), Locale::English),
            area,
            &LanesView {
                lanes: &lanes,
                parts: &parts,
                cursor: None,
                grid: Grid::from_active(&[0, 8]),
                occupied: (1 << 0) | (1 << 8),
                layout_open: false,
                opened: &[0],
                slim: false,
                parts_opened: &[],
                lane_open: Some(0),
                has_chart: false,
            },
            false,
            0.0,
        );
        assert!(layout.picker.is_some());
        let target = LanesHit::PartLanePick { part: 0, lane: 15 };
        let (x, y) = center_of(&layout, target).expect("4x4 cell 16");
        assert_eq!(layout.hit(x, y), Some(target));
        assert_eq!(
            layout.hit(area.x + 5.0, area.y + 5.0),
            Some(LanesHit::PartLaneClose)
        );
    }

    #[test]
    fn layout_popup_offers_row_heights_even_and_equal_boxes() {
        let text = Text::debug();
        let parts = sample_parts();
        let area = FRect::new(0.0, 48.0, 1280.0, 620.0);
        let lay = |grid: Grid| {
            LanesLayout::new(
                &text,
                (Scale::default(), Locale::English),
                area,
                &LanesView {
                    lanes: &[],
                    parts: &parts,
                    cursor: None,
                    grid,
                    occupied: 0,
                    layout_open: true,
                    opened: &[],
                    slim: false,
                    parts_opened: &[],
                    lane_open: None,
                    has_chart: false,
                },
                false,
                0.0,
            )
        };
        // One row: Equal boxes only, no row height steppers.
        let one = lay(Grid::from_active(&[0, 3]));
        assert!(center_of(&one, LanesHit::EqualBoxes).is_some());
        assert!(center_of(&one, LanesHit::RowsEven).is_none());
        // Two rows: row height steppers, Even, and Equal boxes.
        let two = lay(Grid::from_active(&[0, 8])
            .with_shares(&[70, 30])
            .with_equal(true));
        for hit in [
            LanesHit::RowHeight {
                row: 1,
                taller: false,
            },
            LanesHit::RowHeight {
                row: 1,
                taller: true,
            },
            LanesHit::RowHeight {
                row: 2,
                taller: false,
            },
            LanesHit::RowHeight {
                row: 2,
                taller: true,
            },
            LanesHit::RowsEven,
            LanesHit::EqualBoxes,
        ] {
            let (x, y) = center_of(&two, hit).unwrap_or_else(|| panic!("missing {hit:?}"));
            assert_eq!(two.hit(x, y), Some(hit));
        }
        assert_eq!(
            two.hit(area.x + 5.0, area.y + 5.0),
            Some(LanesHit::LayoutClose)
        );
    }

    #[test]
    fn slim_mode_narrows_panel_and_opens_part_controls_below_name() {
        let text = Text::debug();
        let parts = sample_parts();
        let lanes = vec![LaneLine {
            lane: 0,
            name: "Keys".into(),
            naming: false,
            hidden: false,
            muted: false,
            solo: false,
            kind: LaneType::Notes,
            bass: LaneBass::Auto,
            instrument: LaneInstrument::Keys,
            clef: LaneClef::Auto,
            parts: vec![0],
        }];
        let area = FRect::new(0.0, 48.0, 1280.0, 620.0);

        let whole = LanesLayout::new(
            &text,
            (Scale::default(), Locale::English),
            area,
            &LanesView {
                lanes: &lanes,
                parts: &parts,
                cursor: None,
                grid: Grid::of(2, 0),
                occupied: 0b01,
                layout_open: false,
                opened: &[0],
                slim: false,
                parts_opened: &[],
                lane_open: None,
                has_chart: false,
            },
            false,
            0.0,
        );
        let slim_closed = LanesLayout::new(
            &text,
            (Scale::default(), Locale::English),
            area,
            &LanesView {
                lanes: &lanes,
                parts: &parts,
                cursor: None,
                grid: Grid::of(2, 0),
                occupied: 0b01,
                layout_open: false,
                opened: &[0],
                slim: true,
                parts_opened: &[],
                lane_open: None,
                has_chart: false,
            },
            false,
            0.0,
        );
        assert!(slim_closed.panel.rect.w < whole.panel.rect.w);
        for hit in [
            LanesHit::Slim,
            LanesHit::Pin,
            LanesHit::OpenEvery,
            LanesHit::PartOpen(0),
            LanesHit::PartLane(0),
        ] {
            let (x, y) = center_of(&slim_closed, hit).unwrap_or_else(|| panic!("missing {hit:?}"));
            assert_eq!(slim_closed.hit(x, y), Some(hit));
        }
        assert!(center_of(&slim_closed, LanesHit::PartRole(0, Role::Play)).is_none());
        assert!(center_of(&slim_closed, LanesHit::PartSolo(0)).is_none());

        let slim_opened = LanesLayout::new(
            &text,
            (Scale::default(), Locale::English),
            area,
            &LanesView {
                lanes: &lanes,
                parts: &parts,
                cursor: None,
                grid: Grid::of(2, 0),
                occupied: 0b01,
                layout_open: false,
                opened: &[0],
                slim: true,
                parts_opened: &[0],
                lane_open: None,
                has_chart: false,
            },
            false,
            0.0,
        );
        assert!(slim_opened.content_h > slim_closed.content_h);
        for hit in [
            LanesHit::PartOpen(0),
            LanesHit::PartRole(0, Role::Play),
            LanesHit::PartRole(0, Role::Shown),
            LanesHit::PartRole(0, Role::Heard),
            LanesHit::PartRole(0, Role::Off),
            LanesHit::PartSolo(0),
            LanesHit::PartLane(0),
        ] {
            let (x, y) = center_of(&slim_opened, hit).unwrap_or_else(|| panic!("missing {hit:?}"));
            assert_eq!(slim_opened.hit(x, y), Some(hit));
        }
    }
}
