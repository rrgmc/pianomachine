//! The favorites folders' list: which folders a song is in, to put it in one or take it out;
//! making, renaming and deleting folders; exporting and importing them as a file (see `backup`);
//! showing one as a QR code for another device's camera (see `share`); where the app scans,
//! reading one off this computer's camera (see `scan`); and asking which folder a folder read off
//! a code goes into. Opened by a song's star, or by a folder's code received.
//!
//! Only what is shown and which line is chosen: the app does what a line asks (see
//! `App::favorites_key`). Drawn as the screen's `ChoiceList`, as the Views list is.

use std::sync::Arc;
use std::time::{Duration, Instant};

use pm_display::{ChoiceList, QrMatrix};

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
    /// Asks which folder to show as a QR code.
    Share,
    /// Shows the folder, by its index, as a QR code: the list asking which.
    ShareFolder(usize),
    /// Closes the code shown.
    Done,
    /// Reads a code off the camera: only where the app scans (see `crate::scan`).
    Scan,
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

/// How many lines the list has with `folders` folders: theirs, New folder, Export, Import, Share
/// and, with `scans`, Scan.
pub fn len(folders: usize, scans: bool) -> usize {
    folders + 4 + usize::from(scans)
}

/// A folder shown as a QR code, or the question which.
#[derive(Debug, Clone)]
pub enum Share {
    /// Which folder to show: the list holds only the folders.
    Picking,
    /// A folder's code, shown.
    Showing {
        /// The folder's name as the list shows it.
        name: String,
        /// How many of its songs the code carries.
        songs: usize,
        /// How many it leaves out, having no hash to be found by on another device.
        left_out: usize,
        /// The code.
        qr: Arc<QrMatrix>,
    },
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
    /// A folder shown as a QR code, or the question which, in place of the list.
    pub share: Option<Share>,
    /// Whether the list offers to read a code off the camera.
    pub scans: bool,
    /// A folder received, the list asking which folder its songs go into, in place of the list.
    pub receive: Option<Receive>,
}

impl Menu {
    /// The list for the song keyed `key`, on the first folder.
    pub fn new(key: String) -> Self {
        Self {
            key,
            selected: 0,
            naming: None,
            delete_asked: None,
            share: None,
            scans: false,
            receive: None,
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
        let wanted = name.trim().to_lowercase();
        let found = folders.iter().position(|f| match first {
            true => f.is_first(),
            false => f.shown_name().to_lowercase() == wanted,
        });
        let mut menu = Self::new(String::new());
        menu.selected = found.unwrap_or(0);
        menu.receive = Some(Receive {
            name,
            songs,
            missing,
            new: found.is_none(),
        });
        menu
    }

    /// How many lines the list shows now, with `folders` folders.
    fn lines(&self, folders: usize) -> usize {
        if let Some(receive) = &self.receive {
            return folders + usize::from(receive.new);
        }
        match self.share {
            None => len(folders, self.scans),
            Some(Share::Picking) => folders,
            Some(Share::Showing { .. }) => 1,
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
        if let Some(receive) = &self.receive {
            let target = match (receive.new, line) {
                (true, 0) => Target::New,
                (true, l) => Target::Folder(l - 1),
                (false, l) => Target::Folder(l),
            };
            return match target {
                Target::Folder(f) if f >= folders => None,
                target => Some(Line::ReceiveInto(target)),
            };
        }
        match self.share {
            None => self::line(line, folders, self.scans),
            Some(Share::Picking) => (line < folders).then_some(Line::ShareFolder(line)),
            Some(Share::Showing { .. }) => (line == 0).then_some(Line::Done),
        }
    }

    /// Asks which folder to show as a QR code, on the first.
    pub fn start_share(&mut self) {
        self.share = Some(Share::Picking);
        self.selected = 0;
        self.naming = None;
        self.delete_asked = None;
    }

    /// Back from the question or the code to the list, on the Share line, with `folders` folders.
    pub fn end_share(&mut self, folders: usize) {
        self.share = None;
        self.selected = folders + 3;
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
        if let Some(receive) = &self.receive {
            return receive_view(receive, self.selected, folders);
        }
        match &self.share {
            None => {}
            Some(Share::Picking) => {
                return ChoiceList {
                    title: say("favorites-share-title"),
                    items: folders.iter().map(FavoriteFolder::shown_name).collect(),
                    selected: self.selected,
                    hint: say_hint("favorites-share-hint", "favorites-share-hint-touch"),
                    ..ChoiceList::default()
                };
            }
            Some(Share::Showing {
                name,
                songs,
                left_out,
                qr,
            }) => {
                let hint = match left_out {
                    0 => say("share-scan-hint"),
                    n => say_with("favorites-share-left-out", &[("count", (*n).into())]),
                };
                return ChoiceList {
                    title: say_with(
                        "favorites-share-showing",
                        &[("name", name.as_str().into()), ("songs", (*songs).into())],
                    ),
                    items: vec![say("share-done")],
                    hint,
                    qr: Some(Arc::clone(qr)),
                    ..ChoiceList::default()
                };
            }
        }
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
        items.push(say("favorites-share"));
        if self.scans {
            items.push(say("scan-open"));
        }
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
            qr: None,
            picture: None,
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

/// What line `line` of the list does, with `folders` folders, and Scan with `scans`.
pub fn line(line: usize, folders: usize, scans: bool) -> Option<Line> {
    match line {
        l if l < folders => Some(Line::Folder(l)),
        l if l == folders => Some(Line::New),
        l if l == folders + 1 => Some(Line::Export),
        l if l == folders + 2 => Some(Line::Import),
        l if l == folders + 3 => Some(Line::Share),
        l if l == folders + 4 && scans => Some(Line::Scan),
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
                "Show a folder as a QR code\u{2026}",
            ]
        );
        assert_eq!(list.marked, [0, 2]);
        assert_eq!(
            list.separators,
            [3, 4],
            "rules above New folder and the files"
        );
        assert_eq!(line(1, 3, false), Some(Line::Folder(1)));
        assert_eq!(line(3, 3, false), Some(Line::New));
        assert_eq!(line(4, 3, false), Some(Line::Export));
        assert_eq!(line(5, 3, false), Some(Line::Import));
        assert_eq!(line(6, 3, false), Some(Line::Share));
        assert_eq!(line(7, 3, false), None);
    }

    #[test]
    fn where_the_app_scans_the_list_ends_with_scan() {
        let mut menu = Menu::new("k".into());
        menu.scans = true;
        let list = menu.view(&folders());
        assert_eq!(list.items.len(), 8);
        assert_eq!(list.items[7], "Scan a QR code with the camera\u{2026}");
        assert_eq!(menu.line(7, 3), Some(Line::Scan));
        assert_eq!(line(7, 3, true), Some(Line::Scan));
        menu.move_by(10, 3);
        assert_eq!(menu.selected, 7, "the last line is Scan");
        menu.start_share();
        menu.end_share(3);
        assert_eq!(menu.line(menu.selected, 3), Some(Line::Share));
    }

    #[test]
    fn sharing_asks_which_folder_then_shows_its_code_and_goes_back() {
        let mut menu = Menu::new("k".into());
        menu.start_share();
        let list = menu.view(&folders());
        assert_eq!(list.items, ["Favorites", "Bach", "To learn"]);
        assert!(list.title.contains("QR code"), "{}", list.title);
        assert_eq!(menu.line(1, 3), Some(Line::ShareFolder(1)));
        assert_eq!(menu.line(3, 3), None);
        menu.move_by(10, 3);
        assert_eq!(menu.selected, 2, "only the folders");
        menu.share = Some(Share::Showing {
            name: "Bach".into(),
            songs: 12,
            left_out: 2,
            qr: Arc::new(QrMatrix::encode("pianomachine://f/1").unwrap()),
        });
        menu.selected = 0;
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
        menu.end_share(3);
        assert!(menu.share.is_none());
        assert_eq!(menu.line(menu.selected, 3), Some(Line::Share));
    }

    #[test]
    fn a_name_being_typed_shows_in_its_line() {
        let mut menu = Menu::new("k".into());
        menu.move_by(10, 3);
        assert_eq!(menu.selected, 6, "the last line");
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
