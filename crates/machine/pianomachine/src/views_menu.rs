//! The Views list: the song's views to pick from, and saving, renaming, deleting, exporting and
//! importing them; showing them as a QR code for another device's camera (see `share`); reading
//! one off this computer's camera, where the app scans (see `scan`); and the
//! question an import asks when this device's views differ. The views folder is chosen in the
//! Settings list (see `settings_menu`).
//!
//! Only what is shown and which line is chosen: the app does what a line asks (see
//! `App::views_key`). Drawn as the screen's `ChoiceList`, as the MIDI port list is.

use std::sync::Arc;
use std::time::Instant;

use pm_display::{ChoiceList, QrMatrix};

use crate::views::{ImportPlan, SongViews};
use crate::words::{say, say_hint, say_with};

/// How long a first Delete waits for the second that confirms it, as in the favorites' list.
pub use pm_machine_core::favorites_menu::DELETE_CONFIRM_FOR;

/// What a line of the Views list does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    /// Puts back the view, by its index.
    View(usize),
    /// Saves the parts as they are now into the view put back, by its index: only while they
    /// have changed since.
    Update(usize),
    /// Saves the parts as they are as a new view.
    Save,
    /// Writes every song's views into a folder asked for now: Export all views to.
    SaveTo,
    /// Reads the views of a folder asked for now: Import views from.
    LoadFrom,
    /// Shows the song's views as a QR code: only while it has some.
    Share,
    /// Reads a code off the camera: only where the app scans (see `pm_machine_core::scan`).
    Scan,
}

/// What a folder asked of the system is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderFor {
    /// Writing every song's views into it: Save to another folder.
    Export,
    /// Reading its views: Load from another folder.
    Import,
    /// Keeping the views in it from now on.
    Choose,
}

/// What a line of the import question does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Adds the imported views to this device's.
    Append,
    /// Replaces this device's views with the imported ones.
    Overwrite,
    /// Imports nothing.
    Cancel,
}

/// The answers, in the order the question lists them.
const ANSWERS: [Answer; 3] = [Answer::Append, Answer::Overwrite, Answer::Cancel];

/// The list open over the song.
#[derive(Debug, Clone)]
pub enum Menu {
    /// The song's views and what can be done with them.
    List {
        /// The line the arrows are on.
        selected: usize,
        /// The name being typed for the view selected, while it is renamed.
        renaming: Option<String>,
        /// The view a first Delete asked to delete, and when.
        delete_asked: Option<(usize, Instant)>,
    },
    /// Views to bring in, waiting for append, overwrite or cancel: from a folder loaded, or from
    /// the old views folder when another was chosen.
    Import {
        /// What the folder brought.
        plan: ImportPlan,
        /// The line the arrows are on.
        selected: usize,
        /// Whether the views come from the old views folder.
        moving: bool,
    },
    /// The song's views as a QR code, for another device's camera; any line or Esc goes back.
    Share {
        /// The song's title.
        title: String,
        /// How many views the code carries.
        count: usize,
        /// The code.
        qr: Arc<QrMatrix>,
    },
}

impl Menu {
    /// The Views list, on its first line.
    pub fn list() -> Self {
        Self::List {
            selected: 0,
            renaming: None,
            delete_asked: None,
        }
    }

    /// The Views list on `line`.
    pub fn list_at(line: usize) -> Self {
        Self::List {
            selected: line,
            renaming: None,
            delete_asked: None,
        }
    }

    /// The question for `plan`, loaded from a folder, on Append.
    pub fn import(plan: ImportPlan) -> Self {
        Self::Import {
            plan,
            selected: 0,
            moving: false,
        }
    }

    /// The question for `plan`, the old views folder's views, when another was chosen: bring them
    /// along or leave them.
    pub fn moving(plan: ImportPlan) -> Self {
        Self::Import {
            plan,
            selected: 0,
            moving: true,
        }
    }

    /// How many lines there are, the Views list having `list` lines.
    fn len(&self, list: usize) -> usize {
        match self {
            Self::List { .. } => list,
            Self::Import { .. } => ANSWERS.len(),
            Self::Share { .. } => 1,
        }
    }

    /// Moves the arrows' line by `delta`, held to the lines there are, the Views list having
    /// `list` lines.
    pub fn move_by(&mut self, delta: isize, list: usize) {
        let last = self.len(list).saturating_sub(1);
        match self {
            Self::List {
                selected,
                delete_asked,
                ..
            } => {
                *selected = selected.saturating_add_signed(delta).min(last);
                *delete_asked = None;
            }
            Self::Import { selected, .. } => {
                *selected = selected.saturating_add_signed(delta).min(last)
            }
            Self::Share { .. } => {}
        }
    }

    /// The line the arrows are on.
    pub fn selected(&self) -> usize {
        match self {
            Self::List { selected, .. } | Self::Import { selected, .. } => *selected,
            Self::Share { .. } => 0,
        }
    }

    /// Whether a name is being typed.
    pub fn renaming(&self) -> bool {
        matches!(
            self,
            Self::List {
                renaming: Some(_),
                ..
            }
        )
    }

    /// Starts typing a new name for the view selected, from `name`.
    pub fn start_rename(&mut self, name: String) {
        if let Self::List {
            renaming,
            delete_asked,
            ..
        } = self
        {
            *renaming = Some(name);
            *delete_asked = None;
        }
    }

    /// Ends the typing, giving the name typed.
    pub fn end_rename(&mut self) -> Option<String> {
        match self {
            Self::List { renaming, .. } => renaming.take(),
            Self::Import { .. } | Self::Share { .. } => None,
        }
    }

    /// Adds `text` to the name being typed.
    pub fn type_text(&mut self, text: &str) {
        if let Self::List {
            renaming: Some(name),
            ..
        } = self
        {
            name.push_str(text);
        }
    }

    /// Takes the last letter off the name being typed, or with `all` the whole name
    /// ([`pm_machine_core::typing`]).
    pub fn backspace(&mut self, all: bool) {
        if let Self::List {
            renaming: Some(name),
            ..
        } = self
        {
            pm_machine_core::typing::backspace(name, all);
        }
    }

    /// A first Delete for view `view`, selecting it: the second within
    /// [`DELETE_CONFIRM_FOR`] deletes it.
    pub fn ask_delete(&mut self, view: usize) {
        if let Self::List {
            selected,
            delete_asked,
            renaming,
        } = self
        {
            *selected = view;
            *renaming = None;
            *delete_asked = Some((view, Instant::now()));
        }
    }

    /// The view a first Delete asked for, while it waits for the second.
    pub fn delete_armed(&self) -> Option<usize> {
        match self {
            Self::List {
                delete_asked: Some((view, at)),
                ..
            } if at.elapsed() < DELETE_CONFIRM_FOR => Some(*view),
            _ => None,
        }
    }

    /// The list as the screen draws it, for the song's `views`; `applied` is the view last put
    /// back, marked.
    pub fn view(&self, views: &SongViews, applied: Option<usize>, changed: bool) -> ChoiceList {
        match self {
            Self::List {
                selected, renaming, ..
            } => {
                let changed_view = applied.filter(|_| changed);
                let items = lines(views.views.len(), changed_view)
                    .into_iter()
                    .map(|line| match line {
                        Line::View(i) => {
                            let number = if i < 9 {
                                format!("{}  ", i + 1)
                            } else {
                                "   ".to_owned()
                            };
                            match renaming {
                                Some(name) if *selected == i => format!("{number}{name}\u{258f}"),
                                _ if changed_view == Some(i) => {
                                    format!("{number}{} *", views.views[i].name)
                                }
                                _ => format!("{number}{}", views.views[i].name),
                            }
                        }
                        Line::Update(i) => say_with(
                            "views-update",
                            &[("name", views.views[i].name.as_str().into())],
                        ),
                        Line::Save => say("views-save"),
                        Line::LoadFrom => say("views-import"),
                        Line::SaveTo => say("views-export"),
                        Line::Share => say("views-share"),
                        Line::Scan => say("scan-open"),
                    })
                    .collect();
                // A rule above importing.
                let separators = lines(views.views.len(), changed_view)
                    .iter()
                    .enumerate()
                    .filter(|(_, line)| matches!(line, Line::LoadFrom))
                    .map(|(i, _)| i)
                    .collect();
                let hint = if renaming.is_some() {
                    say("views-hint-rename")
                } else if let Some(view) = self.delete_armed() {
                    let name = views.views.get(view).map_or("", |v| v.name.as_str());
                    say_with("views-hint-delete", &[("name", name.into())])
                } else if pm_machine_core::tv::is_tv() && views.views.is_empty() {
                    say("views-hint-empty-tv")
                } else if pm_machine_core::tv::is_tv() {
                    say("views-hint-tv")
                } else if views.views.is_empty() {
                    say_hint("views-hint-empty", "views-hint-empty-touch")
                } else {
                    say_hint("views-hint", "views-hint-touch")
                };
                ChoiceList {
                    qr: None,
                    picture: None,
                    beside: None,
                    headings: Vec::new(),
                    marked: Vec::new(),
                    title: say("views-title"),
                    items,
                    selected: *selected,
                    current: applied,
                    hint,
                    separators,
                }
            }
            Self::Import {
                plan,
                selected,
                moving: true,
            } => {
                let songs = plan.new.len() + plan.differ.len();
                ChoiceList {
                    qr: None,
                    picture: None,
                    beside: None,
                    headings: Vec::new(),
                    marked: Vec::new(),
                    title: say_with("views-moving-title", &[("count", songs.into())]),
                    items: vec![
                        say("views-moving-append"),
                        say("views-moving-overwrite"),
                        say("views-moving-leave"),
                    ],
                    selected: *selected,
                    current: None,
                    hint: say_with("views-moving-hint", &[("count", plan.differ.len().into())]),
                    separators: Vec::new(),
                }
            }
            Self::Import {
                plan,
                selected,
                moving: false,
            } => {
                let songs = plan.differ.len();
                ChoiceList {
                    qr: None,
                    picture: None,
                    beside: None,
                    headings: Vec::new(),
                    marked: Vec::new(),
                    title: say_with("views-import-title", &[("count", songs.into())]),
                    items: vec![
                        say("views-import-append"),
                        say("views-import-overwrite"),
                        say("views-import-cancel"),
                    ],
                    selected: *selected,
                    current: None,
                    hint: say_with(
                        "views-import-hint",
                        &[("new", plan.new.len().into()), ("same", plan.same.into())],
                    ),
                    separators: Vec::new(),
                }
            }
            Self::Share { title, count, qr } => ChoiceList {
                title: say_with(
                    "views-share-showing",
                    &[("title", title.as_str().into()), ("count", (*count).into())],
                ),
                items: vec![say("share-done")],
                hint: say("share-scan-hint"),
                qr: Some(Arc::clone(qr)),
                ..ChoiceList::default()
            },
        }
    }
}

/// The Views list's lines, with `views` saved for the song: the views, saving the changes to the
/// view put back when `changed` names it, and saving a new one; importing and exporting; with
/// views to show, showing them as a QR code; and, where the app scans, reading one off the camera.
pub fn lines(views: usize, changed: Option<usize>) -> Vec<Line> {
    // A television's remote puts a view back; making, sharing and bringing them in are the
    // page's, on a phone or a computer.
    if pm_machine_core::tv::is_tv() {
        return (0..views).map(Line::View).collect();
    }
    (0..views)
        .map(Line::View)
        .chain(changed.map(Line::Update))
        .chain([Line::Save, Line::LoadFrom, Line::SaveTo])
        .chain((views > 0).then_some(Line::Share))
        .chain(pm_machine_core::scan::AVAILABLE.then_some(Line::Scan))
        .collect()
}

/// What line `line` of the import question answers.
pub fn answer(line: usize) -> Answer {
    ANSWERS.get(line).copied().unwrap_or(Answer::Cancel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::View;

    fn song(names: &[&str]) -> SongViews {
        SongViews {
            views: names
                .iter()
                .map(|&name| View {
                    name: name.into(),
                    by_channel: false,
                    lanes: Vec::new(),
                    layout: None,
                    wait_lane: None,
                    both_hands: false,
                    second_wait_lane: None,
                    parts: Vec::new(),
                    drum_muted: Vec::new(),
                    drum_solo: Vec::new(),
                })
                .collect(),
            ..SongViews::default()
        }
    }

    #[test]
    fn the_list_has_the_views_then_import_and_export() {
        let list = Menu::list().view(&song(&["Hands", "Bass"]), Some(1), false);
        assert_eq!(
            list.items,
            [
                "1  Hands",
                "2  Bass",
                "Save as new view",
                "Import views from\u{2026}",
                "Export all views to\u{2026}",
                "Show these views as a QR code\u{2026}",
                "Scan a QR code with the camera\u{2026}",
            ]
        );
        assert_eq!(list.separators, [3], "a rule above importing");
        assert_eq!(list.current, Some(1));
        let none = Menu::list().view(&song(&[]), None, false);
        assert_eq!(none.separators, [1]);
        assert_eq!(
            lines(0, None),
            [Line::Save, Line::LoadFrom, Line::SaveTo, Line::Scan],
            "no code of no views"
        );
        assert_eq!(
            lines(2, None),
            [
                Line::View(0),
                Line::View(1),
                Line::Save,
                Line::LoadFrom,
                Line::SaveTo,
                Line::Share,
                Line::Scan,
            ]
        );
    }

    #[test]
    fn the_code_shows_with_one_line_to_close_it() {
        let menu = Menu::Share {
            title: "Hey Jude".into(),
            count: 2,
            qr: Arc::new(
                QrMatrix::encode_with_level("pianomachine://v/1", pm_display::EcLevel::L).unwrap(),
            ),
        };
        let list = menu.view(&song(&["Hands", "Bass"]), None, false);
        assert!(list.qr.is_some());
        assert_eq!(list.items, ["Done"]);
        assert!(list.title.contains("Hey Jude") && list.title.contains('2'));
        assert_eq!(menu.selected(), 0);
    }

    #[test]
    fn a_view_changed_since_it_was_put_back_has_a_star_and_a_line_to_save_it() {
        let list = Menu::list().view(&song(&["Hands", "Bass"]), Some(1), true);
        assert_eq!(list.items[1], "2  Bass *");
        assert_eq!(list.items[0], "1  Hands");
        assert_eq!(list.items[2], "Save changes to \u{201c}Bass\u{201d}");
        assert_eq!(list.separators, [4], "the save lines stay with the views");
        assert_eq!(lines(2, Some(1))[2], Line::Update(1));
    }

    #[test]
    fn the_arrows_stay_in_the_list_and_forget_a_delete_asked() {
        let mut menu = Menu::List {
            selected: 0,
            renaming: None,
            delete_asked: Some((0, Instant::now())),
        };
        assert_eq!(menu.delete_armed(), Some(0));
        menu.move_by(10, 5);
        assert_eq!(menu.selected(), 4, "the last line");
        assert_eq!(menu.delete_armed(), None);
        menu.move_by(-10, 5);
        assert_eq!(menu.selected(), 0);
    }

    #[test]
    fn a_name_being_typed_shows_in_its_line() {
        let menu = Menu::List {
            selected: 0,
            renaming: Some("Left ha".into()),
            delete_asked: None,
        };
        assert!(menu.renaming());
        let list = menu.view(&song(&["Hands"]), None, false);
        assert!(list.items[0].starts_with("1  Left ha"));
        assert!(list.hint.contains("Enter keeps"));
    }

    #[test]
    fn the_import_question_counts_the_songs_that_differ() {
        let plan = ImportPlan {
            differ: vec![("a".into(), song(&["X"])), ("b".into(), song(&["Y"]))],
            ..ImportPlan::default()
        };
        let list = Menu::import(plan).view(&SongViews::default(), None, false);
        assert!(list.title.starts_with("2 songs have"));
        let moving = Menu::moving(ImportPlan {
            new: vec![("c".into(), song(&["Z"]))],
            ..ImportPlan::default()
        })
        .view(&SongViews::default(), None, false);
        assert!(
            moving
                .title
                .contains("old views folder has views of 1 song")
        );
        assert!(moving.items[2].starts_with("Leave them"));
        assert_eq!(answer(0), Answer::Append);
        assert_eq!(answer(1), Answer::Overwrite);
        assert_eq!(answer(2), Answer::Cancel);
    }
}
