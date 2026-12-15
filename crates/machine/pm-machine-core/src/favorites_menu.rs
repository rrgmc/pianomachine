//! The favorites folders' lists, three of them drawn alike:
//!
//! - **A song's**, opened by its star: which folders the song is in, to put it in one or take it
//!   out, and a new folder to make for it. Nothing else: what is done to a folder is in its own.
//! - **A folder's**, opened from its filter chip: showing it as a QR code for another device's
//!   camera (see `share`), scanning one into it with the computer's camera (see `scan`),
//!   exporting it as a file or importing one into it (see `backup`), renaming and deleting it;
//!   and, last, exporting and importing every folder at once, a backup.
//! - **A folder received**, read off a QR code: which folder its songs go into.
//!
//! Only what is shown and which line is chosen: the app does what a line asks (see
//! `SongList::favorites_key`). Drawn as the screen's `ChoiceList`, as the Views list is.

use std::sync::Arc;
use std::time::{Duration, Instant};

use pm_display::{ChoiceList, QrMatrix};

use crate::settings::FavoriteFolder;
use crate::words::{say, say_hint, say_with};

/// How long a first Delete waits for the second that confirms it, here and in the full app's
/// Views list.
pub const DELETE_CONFIRM_FOR: Duration = Duration::from_millis(2500);

/// What a line of a list does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    /// A song's list: puts the song in the folder, by its index, or takes it out.
    Folder(usize),
    /// A song's list: makes a folder, named as typed, and puts the song in it.
    New,
    /// A folder's list: shows it as a QR code.
    Share,
    /// A folder's list: opens the camera to read a folder's code into it.
    Scan,
    /// A folder's list: writes it alone into a file asked for now.
    Export,
    /// A folder's list: puts every song of a file asked for now into it.
    Import,
    /// A folder's list: types its new name.
    Rename,
    /// A folder's list: deletes it, on the second ask.
    Delete,
    /// A folder's list: writes every folder into a file asked for now.
    ExportAll,
    /// A folder's list: adds the folders of a file asked for now, as they are in it.
    ImportAll,
    /// Closes the code shown.
    Done,
    /// Adds the songs of a folder received to the folder chosen: the list asking which.
    ReceiveInto(Target),
}

/// The folder a received folder's songs go into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// A new folder, of the received folder's name.
    New,
    /// A folder here, by its index.
    Folder(usize),
}

/// A favorites folder read off a QR code (see `share`), while the list asks which folder its
/// songs go into.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receive {
    /// The folder's name on the device that showed it, as that device showed it.
    pub name: String,
    /// Its songs found here, by catalog key.
    pub songs: Vec<String>,
    /// How many of its songs are not here.
    pub missing: usize,
    /// Whether the list offers, first, a new folder of its name: none here has it.
    pub new: bool,
}

/// What a list is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Of {
    /// The song whose star opened it, by its catalog key.
    Song(String),
    /// The folder whose chip opened it, by its index.
    Folder(usize),
    /// A folder received, asking which folder its songs go into.
    Receive(Receive),
}

/// A folder's code, shown in place of its list.
#[derive(Debug, Clone)]
pub struct Showing {
    /// The folder's name as the list shows it.
    pub name: String,
    /// How many of its songs the code carries.
    pub songs: usize,
    /// How many it leaves out, having no hash to be found by on another device.
    pub left_out: usize,
    /// The code.
    pub qr: Arc<QrMatrix>,
}

/// What is being typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Naming {
    /// A new folder's name, in a song's list.
    New(String),
    /// The folder's new name, in its list.
    Rename(String),
}

/// A list open.
#[derive(Debug, Clone)]
pub struct Menu {
    /// What it is for.
    pub of: Of,
    /// The line the arrows are on.
    pub selected: usize,
    /// A name being typed.
    pub naming: Option<Naming>,
    /// When a first Delete asked to delete the folder.
    delete_asked: Option<Instant>,
    /// A folder's code, shown in place of its list.
    pub share: Option<Showing>,
    /// Whether a folder's list offers to scan a code into it: the app has a camera to read with.
    scan: bool,
    /// Whether a folder's list offers what reads or writes this device's files and codes (its
    /// QR code, a file exported or imported): not on another app's remote, whose folders are
    /// that app's.
    files: bool,
}

impl Menu {
    /// The list for the song keyed `key`, on the first folder.
    pub fn song(key: String) -> Self {
        Self::of(Of::Song(key), false)
    }

    /// The list for folder `folder`, on its first line; with `scan`, it offers to scan a code
    /// into it.
    pub fn folder(folder: usize, scan: bool) -> Self {
        Self::of(Of::Folder(folder), scan)
    }

    /// The list for folder `folder` of another app, on its remote: only Rename and Delete, as the
    /// API offers them; nothing of this device's files or codes.
    pub fn remote_folder(folder: usize) -> Self {
        Self {
            files: false,
            ..Self::of(Of::Folder(folder), false)
        }
    }

    fn of(of: Of, scan: bool) -> Self {
        Self {
            of,
            selected: 0,
            naming: None,
            delete_asked: None,
            share: None,
            scan,
            files: true,
        }
    }

    /// The list asking which of `folders` the songs of a folder received go into: the folder of
    /// its name (the first folder, when it was the other device's `first`), else a new folder of
    /// its name, comes first chosen. `songs` are its songs found here, and `missing` how many are not.
    pub fn receiving(
        name: String,
        first: bool,
        songs: Vec<String>,
        missing: usize,
        folders: &[FavoriteFolder],
    ) -> Self {
        let found = find_folder(folders, &name, first);
        let mut menu = Self::of(
            Of::Receive(Receive {
                name,
                songs,
                missing,
                new: found.is_none(),
            }),
            false,
        );
        menu.selected = found.unwrap_or(0);
        menu
    }

    /// The song a song's list is for, by its catalog key.
    pub fn song_key(&self) -> Option<&str> {
        match &self.of {
            Of::Song(key) => Some(key),
            _ => None,
        }
    }

    /// The folder a folder's list is for, by its index.
    pub fn folder_index(&self) -> Option<usize> {
        match self.of {
            Of::Folder(folder) => Some(folder),
            _ => None,
        }
    }

    /// What a folder's list holds, in order: rules go before Rename and Export all.
    fn folder_lines(&self) -> Vec<Line> {
        if !self.files {
            return vec![Line::Rename, Line::Delete];
        }
        [Line::Share]
            .into_iter()
            .chain(self.scan.then_some(Line::Scan))
            .chain([
                Line::Export,
                Line::Import,
                Line::Rename,
                Line::Delete,
                Line::ExportAll,
                Line::ImportAll,
            ])
            .collect()
    }

    /// How many lines the list shows now, with `folders` folders.
    fn lines(&self, folders: usize) -> usize {
        if self.share.is_some() {
            return 1;
        }
        match &self.of {
            Of::Song(_) => folders + 1,
            Of::Folder(_) => self.folder_lines().len(),
            Of::Receive(receive) => folders + usize::from(receive.new),
        }
    }

    /// Moves the arrows' line by `delta`, held to the lines there are with `folders` folders.
    pub fn move_by(&mut self, delta: isize, folders: usize) {
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(self.lines(folders).saturating_sub(1));
        self.delete_asked = None;
    }

    /// What line `line` does now, with `folders` folders.
    pub fn line(&self, line: usize, folders: usize) -> Option<Line> {
        if self.share.is_some() {
            return (line == 0).then_some(Line::Done);
        }
        match &self.of {
            Of::Song(_) => match line {
                l if l < folders => Some(Line::Folder(l)),
                l if l == folders => Some(Line::New),
                _ => None,
            },
            Of::Folder(_) => self.folder_lines().get(line).copied(),
            Of::Receive(receive) => {
                let target = match (receive.new, line) {
                    (true, 0) => Target::New,
                    (true, l) => Target::Folder(l - 1),
                    (false, l) => Target::Folder(l),
                };
                match target {
                    Target::Folder(f) if f >= folders => None,
                    target => Some(Line::ReceiveInto(target)),
                }
            }
        }
    }

    /// The line of a folder's list that does `wanted`, if it has one.
    fn line_of(&self, wanted: Line) -> Option<usize> {
        self.folder_lines().iter().position(|&l| l == wanted)
    }

    /// Shows a folder's code in place of its list.
    pub fn show_code(&mut self, showing: Showing) {
        self.share = Some(showing);
        self.selected = 0;
        self.naming = None;
        self.delete_asked = None;
    }

    /// Back from the code shown to the folder's list, on its Share line.
    pub fn end_share(&mut self) {
        self.share = None;
        self.selected = self.line_of(Line::Share).unwrap_or(0);
    }

    /// Starts typing a name: with `rename`, the folder's new name, starting from its name now,
    /// on the Rename line; else a new folder's, on the New folder line of a song's list with
    /// `folders` folders.
    pub fn start_naming(&mut self, rename: Option<String>, folders: usize) {
        self.naming = Some(match rename {
            Some(name) => {
                self.selected = self.line_of(Line::Rename).unwrap_or(0);
                Naming::Rename(name)
            }
            None => {
                self.selected = folders;
                Naming::New(String::new())
            }
        });
        self.delete_asked = None;
    }

    /// Adds `text` to the name being typed.
    pub fn type_text(&mut self, text: &str) {
        if let Some(Naming::New(name) | Naming::Rename(name)) = &mut self.naming {
            name.push_str(text);
        }
    }

    /// Takes the last letter off the name being typed, or with `all` the whole name
    /// ([`crate::typing`]).
    pub fn backspace(&mut self, all: bool) {
        if let Some(Naming::New(name) | Naming::Rename(name)) = &mut self.naming {
            crate::typing::backspace(name, all);
        }
    }

    /// A first Delete in a folder's list, selecting its line: the second within
    /// [`DELETE_CONFIRM_FOR`] deletes it.
    pub fn ask_delete(&mut self) {
        self.selected = self.line_of(Line::Delete).unwrap_or(self.selected);
        self.naming = None;
        self.delete_asked = Some(Instant::now());
    }

    /// Whether a first Delete waits for the second.
    pub fn delete_armed(&self) -> bool {
        self.delete_asked
            .is_some_and(|at| at.elapsed() < DELETE_CONFIRM_FOR)
    }

    /// The list as the screen draws it, over `folders`.
    pub fn view(&self, folders: &[FavoriteFolder]) -> ChoiceList {
        if let Some(showing) = &self.share {
            return code_view(showing);
        }
        match &self.of {
            Of::Song(key) => self.song_view(key, folders),
            Of::Folder(folder) => self.folder_view(folders.get(*folder)),
            Of::Receive(receive) => receive_view(receive, self.selected, folders),
        }
    }

    /// A song's list: the folders, each the song keyed `key` is in marked, then New folder.
    fn song_view(&self, key: &str, folders: &[FavoriteFolder]) -> ChoiceList {
        let mut items: Vec<String> = folders.iter().map(FavoriteFolder::shown_name).collect();
        items.push(match &self.naming {
            Some(Naming::New(name)) => format!("{name}\u{258f}"),
            _ => say("favorites-new-folder"),
        });
        let marked = folders
            .iter()
            .enumerate()
            .filter(|(_, f)| f.songs.iter().any(|k| k == key))
            .map(|(i, _)| i)
            .collect();
        let hint = if self.naming.is_some() {
            say_hint("favorites-hint-naming", "favorites-hint-naming-touch")
        } else {
            say_hint("favorites-hint", "favorites-hint-touch")
        };
        ChoiceList {
            marked,
            title: say("favorites-title"),
            items,
            selected: self.selected,
            hint,
            separators: vec![folders.len()],
            ..ChoiceList::default()
        }
    }

    /// A folder's list, for `folder`.
    fn folder_view(&self, folder: Option<&FavoriteFolder>) -> ChoiceList {
        let name = folder.map(FavoriteFolder::shown_name).unwrap_or_default();
        let lines = self.folder_lines();
        let items = lines
            .iter()
            .map(|line| match (line, &self.naming) {
                (Line::Rename, Some(Naming::Rename(typed))) => format!("{typed}\u{258f}"),
                (Line::Share, _) => say("folder-share"),
                (Line::Scan, _) => say("folder-scan"),
                (Line::Export, _) => say("folder-export"),
                (Line::Import, _) => say("folder-import"),
                (Line::Rename, _) => say("folder-rename"),
                (Line::Delete, _) => say("folder-delete"),
                (Line::ExportAll, _) => say("folder-export-all"),
                (Line::ImportAll, _) => say("folder-import-all"),
                _ => String::new(),
            })
            .collect();
        let hint = if self.naming.is_some() {
            say_hint("favorites-hint-naming", "favorites-hint-naming-touch")
        } else if self.delete_armed() {
            say_with("favorites-hint-delete", &[("name", name.as_str().into())])
        } else {
            say_hint("folder-hint", "folder-hint-touch")
        };
        let rules = [Line::Rename, Line::ExportAll];
        ChoiceList {
            title: say_with("folder-title", &[("name", name.into())]),
            items,
            selected: self.selected,
            hint,
            // No rule over the first line.
            separators: (rules.iter())
                .filter_map(|&l| self.line_of(l))
                .filter(|&at| at > 0)
                .collect(),
            ..ChoiceList::default()
        }
    }
}

/// The folder of `folders` that a folder named `name` from elsewhere is: the first folder when
/// it was the other's `first`, else the one of its name, case aside.
pub fn find_folder(folders: &[FavoriteFolder], name: &str, first: bool) -> Option<usize> {
    let wanted = name.trim().to_lowercase();
    folders.iter().position(|f| match first {
        true => f.is_first(),
        false => f.shown_name().to_lowercase() == wanted,
    })
}

/// A folder's code, shown with Done.
fn code_view(showing: &Showing) -> ChoiceList {
    let hint = match showing.left_out {
        0 => say("share-scan-hint"),
        n => say_with("favorites-share-left-out", &[("count", n.into())]),
    };
    ChoiceList {
        title: say_with(
            "favorites-share-showing",
            &[
                ("name", showing.name.as_str().into()),
                ("songs", showing.songs.into()),
            ],
        ),
        items: vec![say("share-done")],
        hint,
        qr: Some(Arc::clone(&showing.qr)),
        ..ChoiceList::default()
    }
}

/// The list asking which of `folders` the songs of `receive` go into, on line `selected`.
fn receive_view(receive: &Receive, selected: usize, folders: &[FavoriteFolder]) -> ChoiceList {
    let new = receive.new.then(|| {
        say_with(
            "favorites-receive-new",
            &[("name", receive.name.as_str().into())],
        )
    });
    let items: Vec<String> = new
        .into_iter()
        .chain(folders.iter().map(FavoriteFolder::shown_name))
        .collect();
    // How many songs are not here is said once they are added.
    let hint = say_hint("favorites-receive-hint", "favorites-receive-hint-touch");
    ChoiceList {
        title: say_with(
            "favorites-receive-title",
            &[
                ("name", receive.name.as_str().into()),
                ("songs", receive.songs.len().into()),
            ],
        ),
        items,
        selected,
        hint,
        separators: if receive.new { vec![1] } else { Vec::new() },
        ..ChoiceList::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folders() -> Vec<FavoriteFolder> {
        ["Favorites", "Bach", "To learn"]
            .iter()
            .enumerate()
            .map(|(i, &name)| FavoriteFolder {
                name: name.into(),
                songs: if i == 1 { Vec::new() } else { vec!["k".into()] },
            })
            .collect()
    }

    #[test]
    fn the_first_folder_is_listed_by_its_name_in_the_language() {
        let mut folders = folders();
        folders[0] = FavoriteFolder::first(vec!["k".into()]);
        let list = Menu::song("k".into()).view(&folders);
        assert_eq!(list.items[0], folders[0].shown_name());
        assert!(!list.items[0].is_empty());
        assert_eq!(list.marked, [0, 2]);
    }

    #[test]
    fn a_songs_list_marks_the_folders_it_is_in_and_ends_with_a_new_one_and_nothing_else() {
        let menu = Menu::song("k".into());
        let list = menu.view(&folders());
        assert_eq!(
            list.items,
            ["Favorites", "Bach", "To learn", "New folder\u{2026}"]
        );
        assert_eq!(list.marked, [0, 2]);
        assert_eq!(list.separators, [3], "a rule above New folder");
        assert_eq!(menu.line(1, 3), Some(Line::Folder(1)));
        assert_eq!(menu.line(3, 3), Some(Line::New));
        assert_eq!(menu.line(4, 3), None);
        assert!(!list.hint.contains("F2"), "{}", list.hint);
    }

    #[test]
    fn a_folders_list_holds_what_is_done_to_it_then_every_folder_at_once() {
        let menu = Menu::folder(1, true);
        let list = menu.view(&folders());
        assert!(list.title.contains("Bach"), "{}", list.title);
        assert_eq!(
            list.items,
            [
                "Show as a QR code",
                "Scan a QR code into this folder\u{2026}",
                "Export this folder to a file\u{2026}",
                "Import a file into this folder\u{2026}",
                "Rename",
                "Delete",
                "Export all folders to a file\u{2026}",
                "Import folders from a file\u{2026}",
            ]
        );
        assert_eq!(list.separators, [4, 6], "rules above Rename and Export all");
        assert!(list.marked.is_empty());
        assert_eq!(menu.line(1, 3), Some(Line::Scan));
        assert_eq!(menu.line(7, 3), Some(Line::ImportAll));
        assert_eq!(menu.line(8, 3), None);
        assert_eq!(menu.folder_index(), Some(1));
        assert_eq!(menu.song_key(), None);
    }

    #[test]
    fn without_a_camera_a_folders_list_offers_no_scan() {
        let menu = Menu::folder(0, false);
        assert_eq!(menu.line(1, 3), Some(Line::Export));
        assert_eq!(menu.view(&folders()).separators, [3, 5]);
    }

    #[test]
    fn another_apps_folder_offers_only_rename_and_delete() {
        let menu = Menu::remote_folder(1);
        let list = menu.view(&folders());
        assert_eq!(list.items, ["Rename", "Delete"]);
        assert!(list.separators.is_empty());
        assert_eq!(menu.line(0, 3), Some(Line::Rename));
        assert_eq!(menu.line(1, 3), Some(Line::Delete));
        assert_eq!(menu.line(2, 3), None);
    }

    #[test]
    fn a_folders_code_shows_in_place_of_its_list_and_goes_back_to_share() {
        let mut menu = Menu::folder(1, true);
        menu.move_by(3, 3);
        menu.show_code(Showing {
            name: "Bach".into(),
            songs: 12,
            left_out: 2,
            qr: Arc::new(
                QrMatrix::encode_with_level("pianomachine://f/1", pm_display::EcLevel::L).unwrap(),
            ),
        });
        let shown = menu.view(&folders());
        assert!(shown.qr.is_some());
        assert_eq!(shown.items.len(), 1);
        assert!(
            shown.title.contains("Bach") && shown.title.contains("12"),
            "{}",
            shown.title
        );
        assert!(shown.hint.contains('2'), "{}", shown.hint);
        assert_eq!(menu.line(0, 3), Some(Line::Done));
        menu.move_by(5, 3);
        assert_eq!(menu.selected, 0, "Done alone");
        menu.end_share();
        assert!(menu.share.is_none());
        assert_eq!(menu.line(menu.selected, 3), Some(Line::Share));
    }

    #[test]
    fn a_name_being_typed_shows_in_its_line() {
        let mut menu = Menu::song("k".into());
        menu.move_by(10, 3);
        assert_eq!(menu.selected, 3, "the last line");
        menu.start_naming(None, 3);
        menu.type_text("Cho");
        menu.type_text("pinx");
        menu.backspace(false);
        assert_eq!(menu.view(&folders()).items[3], "Chopin\u{258f}");

        let mut menu = Menu::folder(1, false);
        menu.start_naming(Some("Bach".into()), 3);
        menu.type_text(" fugues");
        let list = menu.view(&folders());
        assert_eq!(menu.line(menu.selected, 3), Some(Line::Rename));
        assert_eq!(list.items[menu.selected], "Bach fugues\u{258f}");
        assert!(list.hint.contains("Enter keeps"), "{}", list.hint);
    }

    #[test]
    fn a_delete_waits_for_the_second_and_moving_forgets_it() {
        let mut menu = Menu::folder(2, true);
        menu.ask_delete();
        assert!(menu.delete_armed());
        assert_eq!(menu.line(menu.selected, 3), Some(Line::Delete));
        assert!(menu.view(&folders()).hint.contains("To learn"));
        menu.move_by(-1, 3);
        assert!(!menu.delete_armed());
    }

    #[test]
    fn a_folder_received_asks_which_folder_on_the_one_of_its_name() {
        let menu = Menu::receiving("bach".into(), false, vec!["k".into()], 0, &folders());
        assert_eq!(menu.selected, 1);
        assert_eq!(menu.line(1, 3), Some(Line::ReceiveInto(Target::Folder(1))));
        let menu = Menu::receiving("Chopin".into(), false, vec!["k".into()], 0, &folders());
        assert_eq!(menu.line(0, 3), Some(Line::ReceiveInto(Target::New)));
        assert_eq!(menu.view(&folders()).items.len(), 4);
    }
}
