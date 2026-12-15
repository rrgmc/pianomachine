//! The remote's Practice, View and Settings panels, and the song's Views (see
//! `docs/architecture/remote.md`).
//!
//! **A panel is the app's description of it, laid out with the app's own rows**: the copy keeps
//! each `PanelDto` current from the `panel` events, read back into `pm-display`'s
//! [`PanelDescription`] and laid out by [`SidePanelLayout::from_description`] at the right of the
//! stage, as the app docks its own (on a compact screen, a sheet at a time over the stage,
//! [`PanelDescription::sheet`] and [`SidePanelLayout::sheet_from_description`]). A click is the
//! [`SideHit`] the app's own panel would answer, sent with `pm-api`'s [`control_request`] as
//! `POST /panels/{panel}/controls/{control}`, and shown at once ([`Remote::press`]): a switch
//! turned over, a choice's option lit, a stepper's number stepped, until the app's state has it.
//!
//! **What is the panel's own stays here**: Close, a heading's fold and Collapse/Expand all, and
//! the scroll (the wheel, or a drag from a place on the panel no control takes). The sections
//! folded are kept for the remote's run, apart from the app's own.
//!
//! **A choice the app lists opens a list here, never on the app's screen**: the language and MIDI
//! out and in, which the API describes as choices of their lists' lines (`offer_choice`), are drawn
//! as the app draws them, the row with its *Change* button, which opens the same kind of list the
//! app opens ([`ChoiceList`]) over this screen; a line picked sets the choice by its place.
//!
//! **Views** are the song's, from `song.views`, in the app's Views list (`views_menu` in the app):
//! a view picked is put back, a view changed since can be saved again, and a new one saved; F2
//! renames the view selected, typed here, and Delete (or a right-click) deletes it on a second ask,
//! each a `/song/views/…` route. Importing, exporting and showing them as a QR code pick a path or
//! show on the app's own screen, and are not here. V opens it, as on the app; the Lanes panel's
//! Views button calls [`Remote::open_views`].

use std::time::Instant;

use pm_api::described::control_request;
use pm_api::dto::{ControlDto, SongDto, StateDto};
use pm_display::menu::Item as MenuItem;
use pm_display::{
    ChoiceHit, ChoiceList, DescribedControl, PanelDescription, PanelId, PanelSection, Sheet,
    SideHit, SidePanelLayout, SongFrame,
};
use sdl3::keyboard::{Keycode, Mod};
use sdl3::render::{FRect, WindowCanvas};
use serde_json::json;

use super::client::Request;
use super::{Look, Remote};
use crate::favorites_menu::DELETE_CONFIRM_FOR;
use crate::typing;
use crate::words::{self, say, say_hint, say_with};

/// What the panels keep between frames: the sections folded, the scroll, the sheet shown on a
/// compact screen, a drag scrolling, and a list open.
#[derive(Debug, Default)]
pub(super) struct Panels {
    /// The sections folded to their heading, for this run of the remote.
    folded: Vec<PanelSection>,
    /// How far the panel shown is scrolled, in pixels, and which panel and sheet that is: another
    /// shows from its top.
    scroll: (f32, Option<(PanelId, Option<Sheet>)>),
    /// The sheet a compact screen's menu chose last.
    sheet: Option<Sheet>,
    /// Where a drag scrolling the panel was last, in the window's pixels.
    drag: Option<f32>,
    /// A list open over the screen.
    list: Option<List>,
}

/// A list open over the remote's screen.
#[derive(Debug, Clone, PartialEq, Eq)]
enum List {
    /// The lines of a choice the app lists, opened by its row's button.
    Choice {
        /// The panel of the row.
        panel: PanelId,
        /// The row's button: [`SideHit::Language`], [`SideHit::MidiOut`] or [`SideHit::MidiIn`].
        button: SideHit,
        /// The line the arrows are on.
        selected: usize,
    },
    /// The song's views.
    Views {
        /// The line the arrows are on.
        selected: usize,
        /// The name being typed for the view selected, while it is renamed.
        renaming: Option<String>,
        /// The view a first Delete asked to delete, and when.
        delete_asked: Option<(usize, Instant)>,
    },
}

/// A line of the Views list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ViewLine {
    /// Puts back the view, by its place.
    View(usize),
    /// Saves the parts into the view put back, by its place: only while they have changed since.
    Update(usize),
    /// Saves the parts as a new view.
    Save,
}

/// What a press shows of a control before the app has it.
#[derive(Debug, Clone, Copy)]
enum Shows {
    /// A switch turned to this.
    Switch(bool),
    /// A choice's option, by its place.
    Chosen(usize),
    /// A stepper's number a step up (`true`) or down.
    Step(bool),
    /// Nothing until the app says: a button.
    Nothing,
}

/// The button whose list chooses among a choice's lines on the app's screen, `hit` one of the
/// lines: the language's, MIDI out's or MIDI in's *Change*. What the API offered as a choice of
/// the lines (`PanelDescription::offer_choice`), read back.
fn list_button(hit: SideHit) -> Option<SideHit> {
    match hit {
        SideHit::SetLanguage(_) => Some(SideHit::Language),
        SideHit::MidiOutLine(_) => Some(SideHit::MidiOut),
        SideHit::MidiInLine(_) => Some(SideHit::MidiIn),
        _ => None,
    }
}

/// `described` as the app draws it: a choice the app lists is its row's `change` button.
fn as_drawn(described: &PanelDescription, change: &str) -> PanelDescription {
    let mut drawn = described.clone();
    for row in drawn.groups.iter_mut().flat_map(|g| &mut g.rows) {
        if let DescribedControl::Choice { hits, .. } = &row.control
            && let Some(button) = hits.first().copied().and_then(list_button)
        {
            row.control = DescribedControl::Button {
                label: change.to_owned(),
                hit: button,
            };
        }
    }
    drawn
}

/// A choice the app lists, as its row describes it.
struct Listed<'a> {
    /// Its lines' words.
    options: &'a [String],
    /// The line chosen now.
    chosen: Option<usize>,
    /// What chooses each line.
    hits: &'a [SideHit],
}

/// The row of `described` whose choice `button` lists.
fn listed(described: &PanelDescription, button: SideHit) -> Option<Listed<'_>> {
    (described.groups.iter().flat_map(|g| &g.rows)).find_map(|row| match &row.control {
        DescribedControl::Choice {
            options,
            chosen,
            hits,
        } if hits.first().copied().and_then(list_button) == Some(button) => Some(Listed {
            options,
            chosen: *chosen,
            hits,
        }),
        _ => None,
    })
}

/// The Views list's lines for `song`: its views, saving the changes to the view put back when
/// they have changed, and saving a new one.
fn view_lines(song: &SongDto) -> Vec<ViewLine> {
    let changed = song.view.filter(|_| song.view_changed);
    (0..song.views.len())
        .map(ViewLine::View)
        .chain(changed.map(ViewLine::Update))
        .chain([ViewLine::Save])
        .collect()
}

/// The view a number key stands for: 1 is the first.
fn number_key(key: Keycode) -> Option<usize> {
    const KEYS: [(Keycode, Keycode); 9] = [
        (Keycode::_1, Keycode::Kp1),
        (Keycode::_2, Keycode::Kp2),
        (Keycode::_3, Keycode::Kp3),
        (Keycode::_4, Keycode::Kp4),
        (Keycode::_5, Keycode::Kp5),
        (Keycode::_6, Keycode::Kp6),
        (Keycode::_7, Keycode::Kp7),
        (Keycode::_8, Keycode::Kp8),
        (Keycode::_9, Keycode::Kp9),
    ];
    KEYS.iter().position(|&(a, b)| key == a || key == b)
}

/// Shows `shows` of control `control` of panel `panel` in `state`, as the app will once it has
/// the press.
fn show_press(state: &mut StateDto, panel: &str, control: &str, shows: Shows) {
    let Some(row) = (state.panels.iter_mut())
        .filter(|p| p.id == panel)
        .flat_map(|p| p.groups.iter_mut().flat_map(|g| &mut g.rows))
        .find(|row| row.id.as_deref() == Some(control))
    else {
        return;
    };
    match (&mut row.control, shows) {
        (ControlDto::Switch { on }, Shows::Switch(to)) => *on = to,
        (ControlDto::Choice { chosen, .. }, Shows::Chosen(at)) => *chosen = Some(at),
        (
            ControlDto::Stepper {
                value,
                number: Some(number),
            },
            Shows::Step(up),
        ) => {
            let step = if up { number.step } else { -number.step };
            let next = (number.value + step).clamp(number.min, number.max);
            // The number as the panel words it, where it does: "80%" becomes "85%".
            let (was, now) = (number.value.to_string(), next.to_string());
            if value.contains(&was) {
                *value = value.replacen(&was, &now, 1);
            }
            number.value = next;
        }
        _ => {}
    }
}

impl Remote {
    /// The sheet shown on a compact screen for the panel open: the one the menu chose, while it
    /// is that panel's, else the panel's first, as the app shows them.
    pub(super) fn shown_sheet(&self) -> Option<Sheet> {
        let panel = self.frame.panel?;
        if let Some(sheet) = self.panels.sheet.filter(|s| s.panel() == panel) {
            return Some(sheet);
        }
        match panel {
            PanelId::Practice => Some(Sheet::SpeedLoop),
            PanelId::View => Some(Sheet::View),
            PanelId::Settings => Some(Sheet::Sound),
            PanelId::Lanes | PanelId::Parts => None,
        }
    }

    /// The compact menu's `sheet`: opened, or closed when it is the one shown, as the app's menu
    /// does.
    pub(super) fn menu_sheet(&mut self, sheet: Sheet) {
        let id = sheet.panel();
        if self.frame.panel == Some(id) && self.shown_sheet() == Some(sheet) {
            self.frame.panel = None;
        } else {
            self.frame.panel = Some(id);
            self.panels.sheet = Some(sheet);
        }
    }

    /// Opens `panel`, and on a compact screen `sheet` of it, as `--panel` asks for a screenshot.
    pub fn show_panel(&mut self, panel: Option<PanelId>, sheet: Option<Sheet>) {
        self.frame.panel = panel;
        self.panels.sheet = sheet;
    }

    /// The Practice, View or Settings panel open, as the app describes it, if it does.
    fn described(&self) -> Option<PanelDescription> {
        let id = self
            .frame
            .panel
            .filter(|id| matches!(id, PanelId::Practice | PanelId::View | PanelId::Settings))?;
        self.copy.panel(id.key())?.to_description()
    }

    /// The language the app controlled speaks: its panels' words are in it.
    fn apps_locale(&self) -> sm_locale::Locale {
        (self.copy.state())
            .and_then(|s| sm_locale::Locale::best_match(&s.app.locale))
            .unwrap_or_else(words::locale)
    }

    /// Which panel and sheet the panel shown is, for its scroll.
    fn scrolled(&self, look: &Look) -> Option<(PanelId, Option<Sheet>)> {
        let id = self.frame.panel?;
        Some((
            id,
            if look.compact {
                self.shown_sheet()
            } else {
                None
            },
        ))
    }

    /// The panel shown laid out in `frame`, and its description, which the clicks are sent by.
    fn panel_layout(
        &self,
        look: &Look,
        frame: &SongFrame,
    ) -> Option<(SidePanelLayout, PanelDescription)> {
        let whole = self.described()?;
        let locale = self.apps_locale();
        let change = pm_display::words::messages(locale).msg("panel-change");
        let (scroll, of) = self.panels.scroll;
        let scroll = if of == self.scrolled(look) {
            scroll
        } else {
            0.0
        };
        let folded = &self.panels.folded;
        if look.compact {
            let sheet = self.shown_sheet()?;
            let piece = whole.sheet(sheet, &MenuItem::Sheet(sheet).words(locale))?;
            let layout = SidePanelLayout::sheet_from_description(
                look.text,
                look.scale,
                frame.body,
                &as_drawn(&piece, &change),
                folded,
                scroll,
            );
            return Some((layout, piece));
        }
        let layout = SidePanelLayout::from_description(
            look.text,
            look.scale,
            frame.body,
            &as_drawn(&whole, &change),
            folded,
            scroll,
        );
        Some((layout, whole))
    }

    /// The Practice, View or Settings panel's width, while one is open; `None` draws none.
    pub(super) fn panel_width(&self, look: &Look) -> Option<f32> {
        self.described()?;
        Some(SidePanelLayout::width(look.scale, look.size.0))
    }

    /// Draws the Practice, View or Settings panel, while one is open.
    pub(super) fn draw_panel(
        &self,
        canvas: &mut WindowCanvas,
        look: &Look,
        frame: &SongFrame,
    ) -> Result<(), sdl3::Error> {
        match self.panel_layout(look, frame) {
            Some((layout, _)) => layout.draw(canvas, look.text, look.pointer),
            None => Ok(()),
        }
    }

    /// A press at `at` on the panel open: whether it took it.
    pub(super) fn press_panel(&mut self, look: &Look, frame: &SongFrame, at: (f32, f32)) -> bool {
        let Some((layout, described)) = self.panel_layout(look, frame) else {
            return false;
        };
        if !layout.covers(at.0, at.1) {
            return false;
        }
        match layout.hit(at.0, at.1) {
            Some(hit) => self.panel_hit(look, &described, hit),
            // Off the controls, a press starts a drag that scrolls.
            None => self.panels.drag = Some(at.1),
        }
        true
    }

    /// A press on `hit` of the panel `described`.
    fn panel_hit(&mut self, look: &Look, described: &PanelDescription, hit: SideHit) {
        let id = described.id;
        match hit {
            SideHit::Close => self.frame.panel = None,
            SideHit::Fold(section) => {
                if let Some(at) = self.panels.folded.iter().position(|&s| s == section) {
                    self.panels.folded.remove(at);
                } else {
                    self.panels.folded.push(section);
                }
            }
            SideHit::FoldAll(fold) => {
                self.panels.folded.retain(|s| s.panel() != id);
                if fold {
                    (self.panels.folded)
                        .extend(PanelSection::ALL.into_iter().filter(|s| s.panel() == id));
                }
                self.panels.scroll = (0.0, self.scrolled(look));
            }
            SideHit::Language | SideHit::MidiOut | SideHit::MidiIn => self.open_list(id, hit),
            hit => self.send_hit(described, hit),
        }
    }

    /// Sends a press on `hit` of `described` to the app, shown at once.
    fn send_hit(&mut self, described: &PanelDescription, hit: SideHit) {
        let Some(request) = control_request(described, hit) else {
            return;
        };
        let row = (described.groups.iter().flat_map(|g| &g.rows))
            .find(|row| row.control.hits().contains(&hit));
        let shows = match row.map(|r| &r.control) {
            Some(DescribedControl::Switch { on, .. }) => Shows::Switch(!on),
            Some(DescribedControl::Choice { hits, .. }) => hits
                .iter()
                .position(|&h| h == hit)
                .map_or(Shows::Nothing, Shows::Chosen),
            Some(DescribedControl::Stepper { up, .. }) => Shows::Step(hit == *up),
            _ => Shows::Nothing,
        };
        let panel = described.id.key();
        let control = hit.control_id();
        let body = serde_json::to_value(&request.body).ok();
        self.press(Request::post(request.path, body), move |state| {
            show_press(state, panel, control, shows);
        });
    }

    /// The wheel over the panel open: whether it took it.
    pub(super) fn wheel_panel(
        &mut self,
        look: &Look,
        frame: &SongFrame,
        at: (f32, f32),
        steps: isize,
    ) -> bool {
        if self.panels.list.is_some() {
            return true;
        }
        let Some((layout, _)) = self.panel_layout(look, frame) else {
            return false;
        };
        if !layout.covers(at.0, at.1) {
            return false;
        }
        let line = look.text.small().line_height() * 3.0;
        self.scroll_panel(look, &layout, -(steps as f32) * line);
        true
    }

    /// Scrolls the panel shown, laid out as `layout`, down by `pixels`, held to its rows.
    fn scroll_panel(&mut self, look: &Look, layout: &SidePanelLayout, pixels: f32) {
        let of = self.scrolled(look);
        let (scroll, was) = self.panels.scroll;
        let scroll = if was == of { scroll } else { 0.0 };
        self.panels.scroll = ((scroll + pixels).clamp(0.0, layout.max_scroll()), of);
    }

    /// The pointer held moved to `at`: whether a drag on the panel scrolled it.
    pub(super) fn drag_panel(&mut self, look: &Look, frame: &SongFrame, at: (f32, f32)) -> bool {
        let Some(last) = self.panels.drag else {
            return false;
        };
        let Some((layout, _)) = self.panel_layout(look, frame) else {
            self.panels.drag = None;
            return false;
        };
        self.scroll_panel(look, &layout, last - at.1);
        self.panels.drag = Some(at.1);
        true
    }

    /// The pointer let go: a drag on the panel ends.
    pub(super) fn release_panel(&mut self) {
        self.panels.drag = None;
    }

    // -- The lists ------------------------------------------------------------------------------

    /// Opens the list of the choice `button` lists, of panel `panel`, on its line chosen.
    fn open_list(&mut self, panel: PanelId, button: SideHit) {
        let chosen = (self.copy.panel(panel.key()))
            .and_then(|p| p.to_description())
            .and_then(|d| listed(&d, button).map(|l| l.chosen));
        if let Some(chosen) = chosen {
            self.panels.list = Some(List::Choice {
                panel,
                button,
                selected: chosen.unwrap_or(0),
            });
        }
    }

    /// The title row's MIDI tag `index` pressed: the ports it names listed, as the app's click
    /// lists them, from the Settings row its tag `opens`.
    pub(super) fn midi_tag(&mut self, index: usize) {
        let opens = (self.copy.state())
            .and_then(|s| s.midi.as_ref())
            .and_then(|m| m.tags.get(index))
            .and_then(|t| t.opens.clone());
        // By the control's name, `midi-out` or `midi-in`.
        let button = [SideHit::MidiOut, SideHit::MidiIn]
            .into_iter()
            .find(|button| opens.as_deref() == Some(button.control_id()));
        if let Some(button) = button {
            self.open_list(PanelId::Settings, button);
        }
    }

    /// Opens the Views list over the song: V, or the Lanes panel's Views button.
    pub fn open_views(&mut self) {
        if self.copy.song().is_some() {
            self.panels.list = Some(List::Views {
                selected: 0,
                renaming: None,
                delete_asked: None,
            });
        }
    }

    /// The list open, as the screen draws it.
    fn list_view(&self) -> Option<ChoiceList> {
        match self.panels.list.as_ref()? {
            List::Choice {
                panel,
                button,
                selected,
            } => {
                let described = self.copy.panel(panel.key())?.to_description()?;
                let Listed {
                    options, chosen, ..
                } = listed(&described, *button)?;
                // The app's own list's title, as its button opens it.
                let title = match button {
                    SideHit::MidiOut => "midi-list-out",
                    SideHit::MidiIn => "midi-list-in",
                    _ => "language-title",
                };
                Some(ChoiceList {
                    title: say(title),
                    items: options.to_vec(),
                    selected: (*selected).min(options.len().saturating_sub(1)),
                    current: chosen,
                    hint: say_hint("list-hint", "list-hint-touch"),
                    ..ChoiceList::default()
                })
            }
            List::Views {
                selected, renaming, ..
            } => {
                let song = self.copy.song()?;
                let lines = view_lines(song);
                let selected = (*selected).min(lines.len() - 1);
                let changed = song.view.filter(|_| song.view_changed);
                let items = (lines.iter())
                    .map(|line| match *line {
                        ViewLine::View(i) => {
                            let number = if i < 9 {
                                format!("{}  ", i + 1)
                            } else {
                                "   ".to_owned()
                            };
                            let name = &song.views[i];
                            match renaming {
                                Some(typed) if selected == i => format!("{number}{typed}\u{258f}"),
                                _ if changed == Some(i) => format!("{number}{name} *"),
                                _ => format!("{number}{name}"),
                            }
                        }
                        ViewLine::Update(i) => {
                            say_with("views-update", &[("name", song.views[i].as_str().into())])
                        }
                        ViewLine::Save => say("views-save"),
                    })
                    .collect();
                let hint = if renaming.is_some() {
                    say("views-hint-rename")
                } else if let Some(view) = self.delete_armed() {
                    let name = song.views.get(view).map_or("", String::as_str);
                    say_with("views-hint-delete", &[("name", name.into())])
                } else if song.views.is_empty() {
                    say_hint("views-hint-empty", "views-hint-empty-touch")
                } else {
                    say_hint("views-hint", "views-hint-touch")
                };
                Some(ChoiceList {
                    title: say("views-title"),
                    items,
                    selected,
                    current: song.view,
                    hint,
                    ..ChoiceList::default()
                })
            }
        }
    }

    /// The view a first Delete asked for, while it waits for the second.
    fn delete_armed(&self) -> Option<usize> {
        match &self.panels.list {
            Some(List::Views {
                delete_asked: Some((view, at)),
                ..
            }) if at.elapsed() < DELETE_CONFIRM_FOR => Some(*view),
            _ => None,
        }
    }

    /// Where a list lies: over the stage, the room the frame and a docked panel leave, in
    /// whole pixels, as the app's lists lie over its notes.
    fn list_room(&self, look: &Look) -> FRect {
        let stage = self.song_frame(look, Instant::now()).stage;
        FRect::new(
            stage.x.trunc(),
            stage.y.trunc(),
            stage.w.max(1.0),
            stage.h.max(1.0),
        )
    }

    /// What a press at `at` hits of `list`.
    fn list_hit(&self, look: &Look, list: &ChoiceList, at: (f32, f32)) -> ChoiceHit {
        let room = self.list_room(look);
        let size = ((room.w, room.h), look.scale);
        pm_display::browser_choice_hit(look.text, size, list, at.0 - room.x, at.1 - room.y)
    }

    /// Draws the list open, over everything.
    pub(super) fn draw_list(
        &self,
        canvas: &mut WindowCanvas,
        look: &Look,
    ) -> Result<(), sdl3::Error> {
        let Some(list) = self.list_view() else {
            return Ok(());
        };
        let room = self.list_room(look);
        crate::window::draw_in(canvas, room, |canvas| {
            pm_display::draw_choice_list(canvas, look.text, ((room.w, room.h), look.scale), &list)
        })
    }

    /// A press at `at` while a list is open: whether one was, to take it. A line picks, outside
    /// closes it.
    pub(super) fn press_list(&mut self, look: &Look, at: (f32, f32)) -> bool {
        let Some(list) = self.list_view() else {
            self.panels.list = None;
            return false;
        };
        match self.list_hit(look, &list, at) {
            ChoiceHit::Item(line) => self.pick(line),
            ChoiceHit::Outside => self.close_list(),
            ChoiceHit::Inside => {}
        }
        true
    }

    /// A right-click at `at`: on a view's line of the Views list, Delete, as on the app.
    pub fn press_right(&mut self, look: &Look, at: (f32, f32)) {
        let Some(list) = self.list_view() else {
            return;
        };
        let hit = self.list_hit(look, &list, at);
        let views = self.copy.song().map_or(0, |s| s.views.len());
        if let (ChoiceHit::Item(line), Some(List::Views { .. })) = (hit, &self.panels.list)
            && line < views
        {
            self.delete_view(line);
        }
    }

    /// Whether a list is open over the screen (a choice's, the Views list).
    pub(super) fn panels_list_open(&self) -> bool {
        self.panels.list.is_some()
    }

    /// Closes the list open, keeping a view's name being typed.
    fn close_list(&mut self) {
        self.finish_rename(true);
        self.panels.list = None;
    }

    /// Line `line` of the list open picked, by Enter or a press.
    fn pick(&mut self, line: usize) {
        match self.panels.list.clone() {
            Some(List::Choice { panel, button, .. }) => {
                self.panels.list = None;
                let Some(described) = self
                    .copy
                    .panel(panel.key())
                    .and_then(|p| p.to_description())
                else {
                    return;
                };
                let hit = listed(&described, button).and_then(|l| l.hits.get(line).copied());
                if let Some(hit) = hit {
                    self.send_hit(&described, hit);
                }
            }
            Some(List::Views { .. }) => {
                self.finish_rename(true);
                let lines = self.copy.song().map(view_lines).unwrap_or_default();
                match lines.get(line) {
                    Some(&ViewLine::View(view)) => self.apply_view(view),
                    Some(&ViewLine::Update(view)) => self.update_view(view),
                    Some(ViewLine::Save) => self.save_view(),
                    None => {}
                }
            }
            None => {}
        }
    }

    /// A key while a list is open, or V on the song's screen: whether it was taken. An open list
    /// takes every key.
    pub(super) fn panels_key(&mut self, key: Keycode, keymod: Mod) -> bool {
        let lines = match &self.panels.list {
            None => {
                if key == Keycode::V {
                    self.open_views();
                    return true;
                }
                return false;
            }
            Some(_) => self.list_view().map_or(0, |l| l.items.len()),
        };
        let count = self.copy.song().map_or(0, |s| s.views.len());
        let Some(list) = &mut self.panels.list else {
            return false;
        };
        if let List::Views {
            renaming: Some(typed),
            ..
        } = list
        {
            match key {
                Keycode::Return | Keycode::KpEnter => self.finish_rename(true),
                Keycode::Escape => self.finish_rename(false),
                Keycode::Backspace => typing::backspace(typed, typing::erases_all(keymod)),
                _ => {}
            }
            return true;
        }
        let (List::Choice { selected, .. } | List::Views { selected, .. }) = list;
        let last = lines.saturating_sub(1);
        *selected = (*selected).min(last);
        let mut moved = true;
        match key {
            Keycode::Up => *selected = selected.saturating_sub(1).min(last),
            Keycode::Down => *selected = (*selected + 1).min(last),
            Keycode::PageUp | Keycode::Home => *selected = 0,
            Keycode::PageDown | Keycode::End => *selected = last,
            _ => moved = false,
        }
        if moved {
            if let List::Views { delete_asked, .. } = list {
                *delete_asked = None;
            }
            return true;
        }
        let selected = *selected;
        let views = matches!(list, List::Views { .. });
        match key {
            Keycode::Return | Keycode::KpEnter => self.pick(selected),
            Keycode::Escape => self.panels.list = None,
            Keycode::V if views => self.panels.list = None,
            Keycode::F2 if views && selected < count => {
                let name = self.copy.song().map(|s| s.views[selected].clone());
                if let Some(List::Views {
                    renaming,
                    delete_asked,
                    ..
                }) = &mut self.panels.list
                {
                    *renaming = name;
                    *delete_asked = None;
                }
            }
            Keycode::Delete if views && selected < count => self.delete_view(selected),
            key if views => {
                if let Some(view) = number_key(key).filter(|&v| v < count) {
                    self.apply_view(view);
                }
            }
            _ => {}
        }
        true
    }

    /// Whether a view's name is being typed: the system's keyboard shows on a touch screen.
    pub(super) fn naming_view(&self) -> bool {
        matches!(
            self.panels.list,
            Some(List::Views {
                renaming: Some(_),
                ..
            })
        )
    }

    /// Text typed while a view's name is: whether it took it.
    pub(super) fn type_view_name(&mut self, text: &str) -> bool {
        if let Some(List::Views {
            renaming: Some(typed),
            ..
        }) = &mut self.panels.list
        {
            typed.push_str(text);
            return true;
        }
        false
    }

    // -- The song's views, as their routes --------------------------------------------------------

    /// Ends the typing of a view's name: with `keep`, the view selected takes it.
    fn finish_rename(&mut self, keep: bool) {
        let Some(List::Views {
            selected, renaming, ..
        }) = &mut self.panels.list
        else {
            return;
        };
        let (view, typed) = (*selected, renaming.take());
        let Some(typed) = typed.filter(|_| keep) else {
            return;
        };
        let name = typed.trim().to_owned();
        let same = self.copy.song().and_then(|s| s.views.get(view)) == Some(&name);
        if name.is_empty() || same || self.copy.song().is_none_or(|s| view >= s.views.len()) {
            return;
        }
        let shown = name.clone();
        self.press(
            Request::put(format!("/song/views/{view}/name"), json!({ "name": name })),
            move |state| {
                if let Some(slot) = state.song.as_mut().and_then(|s| s.views.get_mut(view)) {
                    slot.clone_from(&shown);
                }
            },
        );
    }

    /// Puts view `view` back, and closes the list, as the app does.
    fn apply_view(&mut self, view: usize) {
        self.panels.list = None;
        self.press(
            Request::post(format!("/song/views/{view}/apply"), None),
            move |state| {
                if let Some(song) = &mut state.song {
                    song.view = Some(view);
                    song.view_changed = false;
                }
            },
        );
    }

    /// Saves the parts as they are into view `view`.
    fn update_view(&mut self, view: usize) {
        self.press(
            Request::post(format!("/song/views/{view}/update"), None),
            |state| {
                if let Some(song) = &mut state.song {
                    song.view_changed = false;
                }
            },
        );
    }

    /// Saves the parts as they are as a new view, named by the app, and selects it.
    fn save_view(&mut self) {
        let next = self.copy.song().map_or(0, |s| s.views.len());
        if let Some(List::Views { selected, .. }) = &mut self.panels.list {
            *selected = next;
        }
        self.press(Request::post("/song/views/save", None), |_| {});
    }

    /// Deletes view `view` on the second ask within [`DELETE_CONFIRM_FOR`]; the first only asks,
    /// selecting it, and the list's hint says how to confirm.
    fn delete_view(&mut self, view: usize) {
        if self.delete_armed() != Some(view) {
            if let Some(List::Views {
                selected,
                renaming,
                delete_asked,
            }) = &mut self.panels.list
            {
                *selected = view;
                *renaming = None;
                *delete_asked = Some((view, Instant::now()));
            }
            return;
        }
        if let Some(List::Views {
            selected,
            delete_asked,
            ..
        }) = &mut self.panels.list
        {
            // The line after it moves up into its place; the list holds it to the lines left.
            *selected = view;
            *delete_asked = None;
        }
        self.press(
            Request::delete(format!("/song/views/{view}")),
            move |state| {
                let Some(song) = &mut state.song else {
                    return;
                };
                if view < song.views.len() {
                    song.views.remove(view);
                }
                song.view = match song.view {
                    Some(put) if put == view => None,
                    Some(put) if put > view => Some(put - 1),
                    other => other,
                };
            },
        );
    }
}

#[cfg(test)]
mod tests;
