//! The Columns panel: a row per column, with Show/Hide, Mute, Solo and Rename, and a foldable
//! list of the parts on each column with full part controls.
//!
//! [`ColumnsLayout::new`] lays it out with no drawing, so a click is found from the layout that
//! draws it.

use pm_locale::{Catalog, Locale};
use sdl3::render::{FRect, WindowCanvas};

use crate::color::{Rgb, mix, text_on};
use crate::frame::PanelId;
use crate::grid::{GRID_SIDE, Grid};
use crate::parts::Role;
use crate::pictures;
use crate::screen::{PartKind, PartLine, Screen};
use crate::text::Text;
use crate::ui::{self, Align, Glyph, Kind, Layer, Scale, SidePanel, Size, Style, theme};
use crate::view::falling_fill;

/// The color of the note marking the part that plays the sung line.
const NOTE_INK: Rgb = (240, 150, 200);

/// What a click on the Columns panel hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnsHit {
    /// The header's close button.
    Close,
    /// The header's pin button: the panel beside the notes or over them.
    Pin,
    /// The header's width button: the slim panel, or back to the whole one.
    Slim,
    /// Unfold every column, or fold every column once all are open.
    OpenEvery,
    /// Fold or unfold a column's parts list, by column index from 0.
    ToggleOpen(u8),
    /// Show or hide a column on the stage without deleting it, by column index from 0.
    ToggleHidden(u8),
    /// Mute or unmute every part on a column, by column index from 0.
    Mute(u8),
    /// Solo or unsolo every part on a column, by column index from 0.
    Solo(u8),
    /// Start renaming a column, by column index from 0.
    Rename(u8),
    /// A part's role picked from an unfolded column's parts list.
    PartRole(usize, Role),
    /// A part's controls opened on a line under it in the slim panel, or closed. A right-click or
    /// hold toggles its Solo.
    PartOpen(usize),
    /// A part's Solo toggled from an unfolded column's parts list.
    PartSolo(usize),
    /// A part's column chip clicked: opens or closes the column picker under it.
    PartColumn(usize),
    /// A cell of the column picker: moves `part` to `column`, from 0.
    PartColumnPick {
        /// The part being moved.
        part: usize,
        /// The target column, from 0.
        column: u8,
    },
    /// Anywhere else while the column picker is open: closes it and does nothing more.
    PartColumnClose,
    /// A part's number clicked: spotlights and selects it.
    PartNumber(usize),
    /// Anywhere else on a part's row: selects it.
    PartSelect(usize),
}

/// One column as the Columns panel shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnLine {
    /// The column's custom name (or typed text while renaming); empty for unnamed.
    pub name: String,
    /// Whether this column's name is currently being typed.
    pub naming: bool,
    /// Whether this column is hidden on the stage.
    pub hidden: bool,
    /// Whether every part on this column is muted (`false` when empty).
    pub muted: bool,
    /// Whether every part on this column is soloed (`false` when empty).
    pub solo: bool,
    /// The parts currently on this column, by their index in [`ColumnsView::parts`].
    pub parts: Vec<usize>,
}

/// What the Columns panel shows.
#[derive(Debug, Clone, Copy)]
pub struct ColumnsView<'a> {
    /// One entry per column, from 0.
    pub columns: &'a [ColumnLine],
    /// Every part of the song, indexed by part number.
    pub parts: &'a [PartLine],
    /// The part the cursor is on, if any.
    pub cursor: Option<usize>,
    /// The shape the columns stand in, for the part column picker.
    pub grid: Grid,
    /// Which columns have their parts list unfolded, by column index from 0.
    pub opened: &'a [u8],
    /// The slim panel (the header's width button): narrower width, with each unfolded part's
    /// controls opening on a line under its name.
    pub slim: bool,
    /// The parts whose controls the slim panel shows on a line under them.
    pub parts_opened: &'a [usize],
    /// The part whose column picker is open under its column chip, if any.
    pub column_open: Option<usize>,
}

/// A column picker open under a part's column chip, over the rows.
#[derive(Debug, Clone)]
pub struct ColumnsPicker {
    /// Where it lies.
    pub rect: FRect,
    /// What is on it.
    pub layer: Layer<ColumnsHit>,
    /// What a click off it hits: closes the picker.
    pub close: ColumnsHit,
}

/// The Columns panel laid out.
#[derive(Debug, Clone)]
pub struct ColumnsLayout {
    /// The panel's frame and header, drawn unclipped.
    pub chrome: Layer<ColumnsHit>,
    /// The column picker open under a part's column chip, drawn over the rows.
    pub picker: Option<ColumnsPicker>,
    /// The column cards and unfolded part rows, drawn clipped to [`ColumnsLayout::body`].
    pub rows: Layer<ColumnsHit>,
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

/// Whether every column's parts list is unfolded in `view`, and there is at least one column.
#[must_use]
pub fn all_columns_opened(view: &ColumnsView) -> bool {
    !view.columns.is_empty() && (0..view.columns.len() as u8).all(|c| view.opened.contains(&c))
}

/// Height of a column header row.
fn header_row_h(scale: Scale) -> f32 {
    if scale.touch {
        scale.target() + scale.pt(6.0)
    } else {
        scale.pt(38.0)
    }
}

/// Height of a compact part row inside an unfolded column.
fn part_row_h(scale: Scale) -> f32 {
    if scale.touch {
        scale.target()
    } else {
        scale.pt(34.0)
    }
}

/// Height of small inline controls (roles, Solo, Mute, Hide, Rename).
fn control_h(scale: Scale) -> f32 {
    if scale.touch {
        scale.pt(34.0)
    } else {
        scale.pt(22.0)
    }
}

/// How much taller a part opened in the slim panel is: the line its controls take.
fn part_opened_h(scale: Scale) -> f32 {
    control_h(scale) + scale.pt(8.0)
}

/// Height of a column card (header, plus unfolded parts list when open).
fn card_h(scale: Scale, col: &ColumnLine, open: bool, view: &ColumnsView) -> f32 {
    let base = header_row_h(scale);
    if !open {
        return base;
    }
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
    base + pad_top + parts_h + pad_bottom
}

impl ColumnsLayout {
    /// The panel's width, `slim` or not, in a window `width` pixels wide.
    #[must_use]
    pub fn width(scale: Scale, slim: bool, width: f32) -> f32 {
        let points = match (slim, scale.touch) {
            (true, true) => 320.0,
            (true, false) => 270.0,
            (false, true) => 480.0,
            (false, false) => 460.0,
        };
        scale.pt(points).min(width * 0.6)
    }

    /// Lays out the Columns panel at the right of `area`, `over` the stage or beside it, scrolled
    /// down by `scroll` pixels.
    #[must_use]
    pub fn new(
        text: &Text,
        (scale, locale): (Scale, Locale),
        area: FRect,
        view: &ColumnsView,
        over: bool,
        scroll: f32,
    ) -> Self {
        let s = scale;
        let words = crate::words::messages(locale);
        let width = Self::width(s, view.slim, area.w);
        let panel = SidePanel::at_right(area, width, s, over);
        let mut rows = Layer::new(s);
        let mut kinds = Vec::new();
        let mut notes = Vec::new();
        let (x, w) = (panel.body.x, panel.body.w);

        let card_gap = s.pt(6.0);
        let total_h: f32 = view
            .columns
            .iter()
            .enumerate()
            .map(|(i, col)| card_h(s, col, view.opened.contains(&(i as u8)), view) + card_gap)
            .sum::<f32>()
            .max(0.0);
        let scroll = scroll.min((total_h - panel.body.h).max(0.0));
        let top = panel.body.y - scroll;
        let mut y = top;
        let total_cols = view.columns.len().max(1) as u8;
        let mut chip_spot: Option<FRect> = None;

        for (idx, col) in view.columns.iter().enumerate() {
            let col_u8 = idx as u8;
            let open = view.opened.contains(&col_u8);
            let h = card_h(s, col, open, view);
            let card = FRect::new(x, y, w, h);
            lay_out_column_card(
                &mut rows,
                text,
                words,
                (&mut kinds, &mut notes, &mut chip_spot),
                card,
                (col_u8, total_cols, col, open),
                view,
            );
            y += h + card_gap;
        }

        // Over the notes, the panel ends under its rows.
        let content_h = (y - top).max(0.0);
        let panel = panel.fit(content_h, s);
        let mut chrome = Layer::new(s);
        let title = PanelId::Columns.name(words);
        let header = panel.header;
        let t = s.target();
        let pin_words = if over { "panel-pin" } else { "panel-pinned" };
        let pin_w = if view.slim {
            t
        } else {
            ui::button_width(text, s, &words.msg(pin_words), Some(Glyph::Pin))
        };
        let buttons_w = 3.0f32.mul_add(t, pin_w) + 4.0 * s.gap();
        let title_w = (text.width(&title) + s.gap()).min((header.w - buttons_w).max(0.0));
        panel.lay_out(&mut chrome, &title, title_w);
        let right = header.x + header.w - t;
        chrome.button(
            FRect::new(right, header.y, t, t),
            ("", Some(Glyph::Close)),
            Style::Plain,
            false,
            ColumnsHit::Close,
        );
        // Beside Close, the panel slim or whole: arrows toward the edge it shrinks to, or away.
        let right = right - s.gap() - t;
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
            ColumnsHit::Slim,
        );
        let pin_x = if view.slim {
            // Too narrow for the pin's words: its picture, lit while pinned.
            let pin = FRect::new(right - s.gap() - t, header.y, t, t);
            chrome.button(
                pin,
                ("", Some(Glyph::Pin)),
                Style::Plain,
                !over,
                ColumnsHit::Pin,
            );
            pin.x
        } else {
            panel.pin(
                &mut chrome,
                text,
                &words.msg(pin_words),
                right,
                ColumnsHit::Pin,
            )
        };
        let all_open = all_columns_opened(view);
        let glyph = if all_open {
            Glyph::Collapse
        } else {
            Glyph::Expand
        };
        chrome.button(
            FRect::new(pin_x - s.gap() - t, header.y, t, t),
            ("", Some(glyph)),
            Style::Plain,
            all_open,
            ColumnsHit::OpenEvery,
        );

        let picker = view.column_open.zip(chip_spot).map(|(part, chip)| {
            let chosen = view.parts.get(part).map_or(0, |p| p.column);
            column_picker(s, area, chip, view.grid, part, chosen)
        });

        Self {
            chrome,
            picker,
            rows,
            panel,
            body: panel.body,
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
    pub fn hit(&self, x: f32, y: f32) -> Option<ColumnsHit> {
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

    /// Whether `(x, y)` is on the panel or on an open column picker.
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

/// Lays out one column card: its header row (chevron, number, name, Rename, Hide/Show, Mute,
/// Solo) and, when `open`, its foldable list of parts with full controls.
fn lay_out_column_card(
    layer: &mut Layer<ColumnsHit>,
    text: &Text,
    words: &Catalog,
    (kinds, notes, chip_spot): (
        &mut Vec<(FRect, PartKind)>,
        &mut Vec<FRect>,
        &mut Option<FRect>,
    ),
    card: FRect,
    (col_idx, total_cols, col, open): (u8, u8, &ColumnLine, bool),
    view: &ColumnsView,
) {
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
    // folds or unfolds the column's parts list.
    let header_rect = FRect::new(card.x, card.y, card.w, hh);
    layer.push(
        header_rect,
        Kind::Fill {
            color: theme::STAGE,
            radius,
        },
        Some(ColumnsHit::ToggleOpen(col_idx)),
    );

    let inner = FRect::new(card.x + pad, card.y, card.w - 2.0 * pad, hh);
    let ctrl_y = inner.y + (inner.h - ch) / 2.0;

    // Right-side column buttons, laid out right to left: Solo, Mute, Show/Hide, Rename.
    let mut right = inner.x + inner.w;
    let btn_gap = s.pt(4.0);

    // Solo
    right -= ch;
    layer.button(
        FRect::new(right, ctrl_y, ch, ch),
        ("", Some(Glyph::Solo)),
        Style::Mini,
        col.solo,
        ColumnsHit::Solo(col_idx),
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
        ColumnsHit::Mute(col_idx),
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
        ColumnsHit::ToggleHidden(col_idx),
    );
    right -= btn_gap;

    // Rename
    right -= ch;
    layer.button(
        FRect::new(right, ctrl_y, ch, ch),
        ("", Some(Glyph::Rename)),
        Style::Mini,
        col.naming,
        ColumnsHit::Rename(col_idx),
    );

    // Left side: fold chevron, column number square, column name.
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
    let color = Screen::column_color(col_idx, total_cols);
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
            .msg_with(
                "panel-column",
                &[("column", (u32::from(col_idx) + 1).into())],
            )
            .into_owned();
        (fallback, theme::DIM)
    };
    let fitted = ui::fit(text.small(), &label_text, name_w);
    layer.label(
        FRect::new(left, inner.y, name_w, inner.h),
        &fitted,
        Size::Small,
        ink,
        Align::Left,
    );

    if !open {
        return;
    }

    // Subtle divider between the column header and its parts list.
    let div_y = card.y + hh;
    layer.fill(
        FRect::new(card.x + pad, div_y, card.w - 2.0 * pad, s.pt(1.0)),
        theme::LINE,
        0.0,
    );

    let mut py = div_y + s.pt(6.0);
    let row_x = card.x + pad;
    let row_w = card.w - 2.0 * pad;
    let prh = part_row_h(s);

    if col.parts.is_empty() {
        let empty = words.msg("columns-empty");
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
            (part_idx, part, total_cols),
            (
                view.cursor == Some(part_idx),
                view.column_open == Some(part_idx),
                view.slim,
                part_open,
            ),
        );
        py += row_h + s.pt(3.0);
    }
}

/// Lays out one part row inside an unfolded column card, with full controls (4 role buttons,
/// column chip, Solo) in the whole panel or a single role button that opens them on a line under
/// the name in the slim panel.
fn lay_out_part_row(
    layer: &mut Layer<ColumnsHit>,
    text: &Text,
    (kinds, notes, chip_spot): (
        &mut Vec<(FRect, PartKind)>,
        &mut Vec<FRect>,
        &mut Option<FRect>,
    ),
    rect: FRect,
    (index, part, total_cols): (usize, &PartLine, u8),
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
        Some(ColumnsHit::PartSelect(index)),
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
            ColumnsHit::PartOpen(index),
        );
        right -= ch + s.pt(4.0);
        // Column chip's room is kept on every row so names line up.
        let chip_w = ch * 0.8;
        right -= chip_w;
        if part.played {
            let chip = FRect::new(right, ctrl_y, chip_w, ch);
            lay_out_part_chip(
                layer,
                chip,
                (index, part, total_cols),
                picker_open,
                chip_spot,
            );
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
                ColumnsHit::PartSolo(index),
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
                |i| ColumnsHit::PartRole(index, Role::ALL[i]),
            );
        }
    } else {
        // Right-side full controls: Solo, column chip, 4 role segments.
        right -= ch;
        layer.button(
            FRect::new(right, ctrl_y, ch, ch),
            ("", Some(Glyph::Solo)),
            Style::Mini,
            part.solo,
            ColumnsHit::PartSolo(index),
        );

        let chip_w = ch * 0.8;
        right -= chip_w + s.pt(4.0);
        if part.played {
            let chip = FRect::new(right, ctrl_y, chip_w, ch);
            lay_out_part_chip(
                layer,
                chip,
                (index, part, total_cols),
                picker_open,
                chip_spot,
            );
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
            |i| ColumnsHit::PartRole(index, Role::ALL[i]),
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
        Some(ColumnsHit::PartNumber(index)),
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

    if !slim && !s.touch {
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

/// Lays out a part's column chip in `chip`, recording its spot when its column picker is open.
fn lay_out_part_chip(
    layer: &mut Layer<ColumnsHit>,
    chip: FRect,
    (index, part, total_cols): (usize, &PartLine, u8),
    picker_open: bool,
    chip_spot: &mut Option<FRect>,
) {
    let s = layer.scale;
    let color = Screen::column_color(part.column, total_cols);
    let fill = if part.off_column {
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
        Some(ColumnsHit::PartColumn(index)),
    );
    layer.label(
        chip,
        &(u32::from(part.column) + 1).to_string(),
        Size::Small,
        text_on(fill),
        Align::Center,
    );
    if part.off_column {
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

/// The column picker popup under a part's column chip.
fn column_picker(
    scale: Scale,
    area: FRect,
    chip: FRect,
    grid: Grid,
    part: usize,
    chosen: u8,
) -> ColumnsPicker {
    let s = scale;
    let cell = if s.touch { s.pt(32.0) } else { s.pt(22.0) };
    let gap = s.pt(if s.touch { 5.0 } else { 3.0 });
    let pad = s.pt(10.0);
    let cols = f32::from(grid.across().max(1));
    let rows_n = grid.rows().len().max(1) as f32;
    let pw = cols * cell + (cols - 1.0) * gap + 2.0 * pad;
    let ph = rows_n * cell + (rows_n - 1.0) * gap + 2.0 * pad;
    let mut px = chip.x + chip.w - pw;
    let mut py = chip.y + chip.h + s.pt(4.0);
    if px < area.x + s.pt(4.0) {
        px = area.x + s.pt(4.0);
    }
    if py + ph > area.y + area.h - s.pt(4.0) {
        py = (chip.y - ph - s.pt(4.0)).max(area.y + s.pt(4.0));
    }
    let rect = FRect::new(px, py, pw, ph);
    let mut layer = Layer::new(s);
    let radius = s.pt(10.0);
    layer.fill(rect, theme::PANEL, radius);
    layer.push(
        rect,
        Kind::Outline {
            color: theme::LINE,
            radius,
        },
        None,
    );
    let total = grid.columns();
    let mut num: u8 = 0;
    for (r, &count) in grid.rows().iter().enumerate() {
        for c in 0..count.min(GRID_SIDE) {
            let at = FRect::new(
                rect.x + pad + f32::from(c) * (cell + gap),
                rect.y + pad + r as f32 * (cell + gap),
                cell,
                cell,
            );
            let color = Screen::column_color(num, total);
            layer.push(
                at,
                Kind::Fill {
                    color,
                    radius: s.pt(4.0),
                },
                Some(ColumnsHit::PartColumnPick { part, column: num }),
            );
            layer.label(
                at,
                &(u32::from(num) + 1).to_string(),
                Size::Small,
                text_on(color),
                Align::Center,
            );
            if num == chosen {
                layer.push(
                    at,
                    Kind::Outline {
                        color: theme::INK,
                        radius: s.pt(4.0),
                    },
                    None,
                );
            }
            num += 1;
        }
    }
    ColumnsPicker {
        rect,
        layer,
        close: ColumnsHit::PartColumnClose,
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
                column: 0,
                off_column: false,
                color: Some((80, 140, 220)),
                icon_color: (80, 140, 220),
                sounding: Some(false),
                kind: PartKind::Keys,
                sings: false,
            },
            PartLine {
                key: Some('2'),
                name: "Bass".into(),
                played: true,
                muted: true,
                solo: false,
                column: 1,
                off_column: false,
                color: Some((220, 120, 80)),
                icon_color: (220, 120, 80),
                sounding: Some(true),
                kind: PartKind::Bass,
                sings: false,
            },
        ]
    }

    fn center_of(layout: &ColumnsLayout, hit: ColumnsHit) -> Option<(f32, f32)> {
        layout
            .chrome
            .widgets
            .iter()
            .chain(&layout.rows.widgets)
            .chain(layout.picker.iter().flat_map(|p| &p.layer.widgets))
            .find(|w| w.hit == Some(hit))
            .map(|w| (w.rect.x + w.rect.w / 2.0, w.rect.y + w.rect.h / 2.0))
    }

    #[test]
    fn column_controls_and_foldable_parts_lay_out_and_hit() {
        let text = Text::debug();
        let parts = sample_parts();
        let columns = vec![
            ColumnLine {
                name: "Keys".into(),
                naming: false,
                hidden: false,
                muted: false,
                solo: false,
                parts: vec![0],
            },
            ColumnLine {
                name: String::new(),
                naming: false,
                hidden: true,
                muted: true,
                solo: false,
                parts: vec![1],
            },
        ];
        let area = FRect::new(0.0, 48.0, 1280.0, 620.0);

        // Folded: column controls are present, part controls are hidden.
        let folded = ColumnsLayout::new(
            &text,
            (Scale::default(), Locale::English),
            area,
            &ColumnsView {
                columns: &columns,
                parts: &parts,
                cursor: None,
                grid: Grid::of(2, 0),
                opened: &[],
                slim: false,
                parts_opened: &[],
                column_open: None,
            },
            false,
            0.0,
        );
        for hit in [
            ColumnsHit::ToggleOpen(0),
            ColumnsHit::ToggleHidden(0),
            ColumnsHit::Mute(0),
            ColumnsHit::Solo(0),
            ColumnsHit::Rename(0),
            ColumnsHit::ToggleHidden(1),
            ColumnsHit::OpenEvery,
            ColumnsHit::Slim,
        ] {
            let (x, y) = center_of(&folded, hit).unwrap_or_else(|| panic!("missing {hit:?}"));
            assert_eq!(folded.hit(x, y), Some(hit));
        }
        assert!(center_of(&folded, ColumnsHit::PartRole(0, Role::Play)).is_none());

        // Unfolded: column 0 shows full controls for part 0, column 1 stays folded.
        let opened = ColumnsLayout::new(
            &text,
            (Scale::default(), Locale::English),
            area,
            &ColumnsView {
                columns: &columns,
                parts: &parts,
                cursor: Some(0),
                grid: Grid::of(2, 0),
                opened: &[0],
                slim: false,
                parts_opened: &[],
                column_open: None,
            },
            false,
            0.0,
        );
        for hit in [
            ColumnsHit::PartRole(0, Role::Play),
            ColumnsHit::PartRole(0, Role::Shown),
            ColumnsHit::PartRole(0, Role::Heard),
            ColumnsHit::PartRole(0, Role::Off),
            ColumnsHit::PartSolo(0),
            ColumnsHit::PartColumn(0),
            ColumnsHit::PartNumber(0),
        ] {
            let (x, y) = center_of(&opened, hit).unwrap_or_else(|| panic!("missing {hit:?}"));
            assert_eq!(opened.hit(x, y), Some(hit));
        }
        assert!(center_of(&opened, ColumnsHit::PartRole(1, Role::Play)).is_none());
        assert!(opened.content_h > folded.content_h);
    }

    #[test]
    fn column_picker_opens_under_part_chip() {
        let text = Text::debug();
        let parts = sample_parts();
        let columns = vec![
            ColumnLine {
                name: String::new(),
                naming: false,
                hidden: false,
                muted: false,
                solo: false,
                parts: vec![0],
            },
            ColumnLine {
                name: String::new(),
                naming: false,
                hidden: false,
                muted: false,
                solo: false,
                parts: vec![1],
            },
        ];
        let area = FRect::new(0.0, 48.0, 1280.0, 620.0);
        let layout = ColumnsLayout::new(
            &text,
            (Scale::default(), Locale::English),
            area,
            &ColumnsView {
                columns: &columns,
                parts: &parts,
                cursor: None,
                grid: Grid::of(2, 0),
                opened: &[0],
                slim: false,
                parts_opened: &[],
                column_open: Some(0),
            },
            false,
            0.0,
        );
        assert!(layout.picker.is_some());
        let target = ColumnsHit::PartColumnPick { part: 0, column: 1 };
        let (x, y) = center_of(&layout, target).expect("column picker cell");
        assert_eq!(layout.hit(x, y), Some(target));
        assert_eq!(
            layout.hit(area.x + 5.0, area.y + 5.0),
            Some(ColumnsHit::PartColumnClose)
        );
    }

    #[test]
    fn slim_mode_narrows_panel_and_opens_part_controls_below_name() {
        let text = Text::debug();
        let parts = sample_parts();
        let columns = vec![ColumnLine {
            name: "Keys".into(),
            naming: false,
            hidden: false,
            muted: false,
            solo: false,
            parts: vec![0],
        }];
        let area = FRect::new(0.0, 48.0, 1280.0, 620.0);

        let whole = ColumnsLayout::new(
            &text,
            (Scale::default(), Locale::English),
            area,
            &ColumnsView {
                columns: &columns,
                parts: &parts,
                cursor: None,
                grid: Grid::of(2, 0),
                opened: &[0],
                slim: false,
                parts_opened: &[],
                column_open: None,
            },
            false,
            0.0,
        );
        let slim_closed = ColumnsLayout::new(
            &text,
            (Scale::default(), Locale::English),
            area,
            &ColumnsView {
                columns: &columns,
                parts: &parts,
                cursor: None,
                grid: Grid::of(2, 0),
                opened: &[0],
                slim: true,
                parts_opened: &[],
                column_open: None,
            },
            false,
            0.0,
        );
        assert!(slim_closed.panel.rect.w < whole.panel.rect.w);
        for hit in [
            ColumnsHit::Slim,
            ColumnsHit::Pin,
            ColumnsHit::OpenEvery,
            ColumnsHit::PartOpen(0),
            ColumnsHit::PartColumn(0),
        ] {
            let (x, y) = center_of(&slim_closed, hit).unwrap_or_else(|| panic!("missing {hit:?}"));
            assert_eq!(slim_closed.hit(x, y), Some(hit));
        }
        assert!(center_of(&slim_closed, ColumnsHit::PartRole(0, Role::Play)).is_none());
        assert!(center_of(&slim_closed, ColumnsHit::PartSolo(0)).is_none());

        let slim_opened = ColumnsLayout::new(
            &text,
            (Scale::default(), Locale::English),
            area,
            &ColumnsView {
                columns: &columns,
                parts: &parts,
                cursor: None,
                grid: Grid::of(2, 0),
                opened: &[0],
                slim: true,
                parts_opened: &[0],
                column_open: None,
            },
            false,
            0.0,
        );
        assert!(slim_opened.content_h > slim_closed.content_h);
        for hit in [
            ColumnsHit::PartOpen(0),
            ColumnsHit::PartRole(0, Role::Play),
            ColumnsHit::PartRole(0, Role::Shown),
            ColumnsHit::PartRole(0, Role::Heard),
            ColumnsHit::PartRole(0, Role::Off),
            ColumnsHit::PartSolo(0),
            ColumnsHit::PartColumn(0),
        ] {
            let (x, y) = center_of(&slim_opened, hit).unwrap_or_else(|| panic!("missing {hit:?}"));
            assert_eq!(slim_opened.hit(x, y), Some(hit));
        }
    }
}
