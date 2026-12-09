//! The favorites folders' list: which folders a song is in, to put it in one or take it out;
//! making, renaming and deleting folders; and exporting and importing them as a file (see
//! `backup`). Opened by a song's star.
//!
//! Only what is shown and which line is chosen: the app does what a line asks (see
//! `App::favorites_key`). Drawn as the screen's `ChoiceList`, as the Views list is.

use std::time::{Duration, Instant};

use pm_display::ChoiceList;

use crate::settings::FavoriteFolder;
use crate::words::{say, say_hint, say_with};

/// How long a first Delete waits for the second that confirms it, here and in the full app's
/// Views list.
pub const DELETE_CONFIRM_FOR: Duration = Duration::from_millis(2500);

/// What a line of the list does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    /// Puts the song in the folder, by its index, or takes it out.
    Folder(usize),
    /// Makes a folder, named as typed, and puts the song in it.
    New,
    /// Writes every folder into a file asked for now.
    Export,
    /// Adds the folders of a file asked for now.
    Import,
}

/// How many lines the list has with `folders` folders: theirs, New folder, Export and Import.
pub fn len(folders: usize) -> usize {
    folders + 3
}

/// What is being typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Naming {
    /// A new folder's name.
    New(String),
    /// The selected folder's new name.
    Rename(String),
}

/// The list open for a song.
#[derive(Debug, Clone)]
pub struct Menu {
    /// The song whose star opened it, by its catalog key.
    pub key: String,
    /// The line the arrows are on.
    pub selected: usize,
    /// A name being typed.
    pub naming: Option<Naming>,
    /// The folder a first Delete asked to delete, and when.
    delete_asked: Option<(usize, Instant)>,
}

impl Menu {
    /// The list for the song keyed `key`, on the first folder.
    pub fn new(key: String) -> Self {
        Self {
            key,
            selected: 0,
            naming: None,
            delete_asked: None,
        }
    }

    /// Moves the arrows' line by `delta`, held to the lines there are with `folders` folders.
    pub fn move_by(&mut self, delta: isize, folders: usize) {
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(len(folders) - 1);
        self.delete_asked = None;
    }

    /// Starts typing a name: a new folder's, or `rename`, the selected folder's name now.
    pub fn start_naming(&mut self, rename: Option<String>) {
        self.naming = Some(match rename {
            Some(name) => Naming::Rename(name),
            None => Naming::New(String::new()),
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

    /// A first Delete for folder `folder`, selecting it: the second within
    /// [`DELETE_CONFIRM_FOR`] deletes it.
    pub fn ask_delete(&mut self, folder: usize) {
        self.selected = folder;
        self.naming = None;
        self.delete_asked = Some((folder, Instant::now()));
    }

    /// The folder a first Delete asked for, while it waits for the second.
    pub fn delete_armed(&self) -> Option<usize> {
        match self.delete_asked {
            Some((folder, at)) if at.elapsed() < DELETE_CONFIRM_FOR => Some(folder),
            _ => None,
        }
    }

    /// The list as the screen draws it, over `folders`: each folder the song is in marked.
    pub fn view(&self, folders: &[FavoriteFolder]) -> ChoiceList {
        let mut items: Vec<String> = folders
            .iter()
            .enumerate()
            .map(|(i, folder)| match &self.naming {
                Some(Naming::Rename(name)) if self.selected == i => format!("{name}\u{258f}"),
                _ => folder.shown_name(),
            })
            .collect();
        items.push(match &self.naming {
            Some(Naming::New(name)) => format!("{name}\u{258f}"),
            _ => say("favorites-new-folder"),
        });
        items.push(say("favorites-export"));
        items.push(say("favorites-import"));
        let marked = folders
            .iter()
            .enumerate()
            .filter(|(_, f)| f.songs.contains(&self.key))
            .map(|(i, _)| i)
            .collect();
        let hint = if self.naming.is_some() {
            say_hint("favorites-hint-naming", "favorites-hint-naming-touch")
        } else if let Some(folder) = self.delete_armed() {
            let name = folders.get(folder).map(FavoriteFolder::shown_name);
            say_with(
                "favorites-hint-delete",
                &[("name", name.unwrap_or_default().into())],
            )
        } else {
            say_hint("favorites-hint", "favorites-hint-touch")
        };
        ChoiceList {
            headings: Vec::new(),
            marked,
            title: say("favorites-title"),
            items,
            selected: self.selected,
            current: None,
            hint,
            separators: vec![folders.len(), folders.len() + 1],
        }
    }
}

/// What line `line` of the list does, with `folders` folders.
pub fn line(line: usize, folders: usize) -> Option<Line> {
    match line {
        l if l < folders => Some(Line::Folder(l)),
        l if l == folders => Some(Line::New),
        l if l == folders + 1 => Some(Line::Export),
        l if l == folders + 2 => Some(Line::Import),
        _ => None,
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
        let list = Menu::new("k".into()).view(&folders);
        assert_eq!(list.items[0], folders[0].shown_name());
        assert!(!list.items[0].is_empty());
        assert_eq!(list.marked, [0, 2]);
    }

    #[test]
    fn the_list_marks_the_folders_the_song_is_in_and_ends_with_a_new_one() {
        let list = Menu::new("k".into()).view(&folders());
        assert_eq!(
            list.items,
            [
                "Favorites",
                "Bach",
                "To learn",
                "New folder\u{2026}",
                "Export favorites to a file\u{2026}",
                "Import favorites from a file\u{2026}",
            ]
        );
        assert_eq!(list.marked, [0, 2]);
        assert_eq!(
            list.separators,
            [3, 4],
            "rules above New folder and the files"
        );
        assert_eq!(line(1, 3), Some(Line::Folder(1)));
        assert_eq!(line(3, 3), Some(Line::New));
        assert_eq!(line(4, 3), Some(Line::Export));
        assert_eq!(line(5, 3), Some(Line::Import));
        assert_eq!(line(6, 3), None);
    }

    #[test]
    fn a_name_being_typed_shows_in_its_line() {
        let mut menu = Menu::new("k".into());
        menu.move_by(10, 3);
        assert_eq!(menu.selected, 5, "the last line");
        menu.selected = 3;
        menu.start_naming(None);
        menu.type_text("Cho");
        menu.type_text("pinx");
        menu.backspace(false);
        assert_eq!(menu.view(&folders()).items[3], "Chopin\u{258f}");
        menu.selected = 1;
        menu.start_naming(Some("Bach".into()));
        menu.type_text(" fugues");
        let list = menu.view(&folders());
        assert_eq!(list.items[1], "Bach fugues\u{258f}");
        assert!(list.hint.contains("Enter keeps"), "{}", list.hint);
    }

    #[test]
    fn a_delete_waits_for_the_second_and_moving_forgets_it() {
        let mut menu = Menu::new("k".into());
        menu.ask_delete(2);
        assert_eq!((menu.selected, menu.delete_armed()), (2, Some(2)));
        assert!(menu.view(&folders()).hint.contains("To learn"));
        menu.move_by(-1, 3);
        assert_eq!(menu.delete_armed(), None);
    }
}
