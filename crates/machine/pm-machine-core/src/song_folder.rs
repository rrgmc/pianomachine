//! The list the song list's Folder button opens: a folder of loose MIDI and KAR files to read, and
//! the folders read before, to open one again.
//!
//! The folder open is the first of [`crate::settings::Settings::song_folders`], so the next run
//! opens it again on its own; the rest are what this list offers. Opening a folder again moves it
//! to the front.

use std::path::{Path, PathBuf};

use pm_display::ChoiceList;

use crate::settings::SONG_FOLDERS_MOST;
use crate::words::{say, say_hint, say_with};

/// What a line of the folders list does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    /// Shows the system's folder dialog, to read a folder not in the list.
    Choose,
    /// Reads this folder again.
    Open(PathBuf),
    /// Reads no folder: its songs leave the list.
    Close,
}

/// The folders list, while it is open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SongFolderList {
    /// The folders read, most recent first; the first is the one open, when `open`.
    folders: Vec<PathBuf>,
    /// Whether the first of `folders` is open now, so the list offers to close it.
    open: bool,
    /// The line the arrows are on.
    selected: usize,
}

impl SongFolderList {
    /// The list of `folders`, most recent first, the first of them open when `open`; it opens on
    /// the line that chooses a folder.
    #[must_use]
    pub fn new(folders: &[String], open: bool) -> Self {
        Self {
            folders: folders.iter().map(PathBuf::from).collect(),
            open,
            selected: 0,
        }
    }

    /// Moves the selection by `delta` lines, stopping at the ends.
    pub fn move_by(&mut self, delta: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(self.lines() - 1);
    }

    /// The line the arrows are on.
    #[must_use]
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// How many lines the list has: choosing a folder, each folder read, and closing the one open.
    fn lines(&self) -> usize {
        1 + self.folders.len() + usize::from(self.open)
    }

    /// What line `line` does, or `None` for a line the list does not have.
    #[must_use]
    pub fn choice(&self, line: usize) -> Option<Choice> {
        match line {
            0 => Some(Choice::Choose),
            n if n <= self.folders.len() => Some(Choice::Open(self.folders[n - 1].clone())),
            n if self.open && n == self.folders.len() + 1 => Some(Choice::Close),
            _ => None,
        }
    }

    /// The list as the screen draws it: the way to choose a folder, a rule, then the folders read,
    /// the one open marked, and the way to close it.
    #[must_use]
    pub fn view(&self) -> ChoiceList {
        let mut items = vec![say("song-folder-choose")];
        items.extend(self.folders.iter().map(|folder| short_path(folder)));
        if self.open {
            items.push(say("song-folder-close"));
        }
        ChoiceList {
            qr: None,
            picture: None,
            beside: None,
            title: say("song-folder-title"),
            items,
            selected: self.selected,
            current: self.open.then_some(1),
            marked: Vec::new(),
            hint: say_hint("list-hint", "list-hint-touch"),
            separators: vec![1],
            headings: Vec::new(),
        }
    }
}

/// The folders the list offers: those remembered, with the one open at the front, which it may not
/// be when `--song-folder` named a folder this run only.
#[must_use]
pub fn listed(folders: &[String], open: Option<&Path>) -> Vec<String> {
    match open {
        Some(open) => remembered(folders, open),
        None => folders.to_vec(),
    }
}

/// `folders` with `folder` moved to the front, kept to [`SONG_FOLDERS_MOST`]: the folder open is
/// always the first.
#[must_use]
pub fn remembered(folders: &[String], folder: &Path) -> Vec<String> {
    let folder = folder.to_string_lossy().into_owned();
    let mut kept = vec![folder.clone()];
    kept.extend(folders.iter().filter(|f| **f != folder).cloned());
    kept.truncate(SONG_FOLDERS_MOST);
    kept
}

/// What to say when a folder holds no song the app can play.
#[must_use]
pub fn no_songs(folder: &Path) -> String {
    say_with(
        "song-folder-empty",
        &[("folder", short_path(folder).into())],
    )
}

/// `path` short enough for a line of the list or a notice: as it is up to 48 characters, else its
/// last three folders after an ellipsis.
pub fn short_path(path: &Path) -> String {
    let full = path.to_string_lossy();
    if full.chars().count() <= 48 {
        return full.into_owned();
    }
    let names: Vec<_> = path.iter().map(|n| n.to_string_lossy()).collect();
    let sep = std::path::MAIN_SEPARATOR.to_string();
    let tail = names[names.len().saturating_sub(3)..].join(&sep);
    format!("\u{2026}{sep}{tail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folders() -> Vec<String> {
        vec!["/songs/bach".to_owned(), "/songs/jazz".to_owned()]
    }

    #[test]
    fn the_lines_choose_a_folder_reopen_one_or_close_the_one_open() {
        let list = SongFolderList::new(&folders(), true);
        assert_eq!(list.choice(0), Some(Choice::Choose));
        assert_eq!(list.choice(1), Some(Choice::Open("/songs/bach".into())));
        assert_eq!(list.choice(2), Some(Choice::Open("/songs/jazz".into())));
        assert_eq!(list.choice(3), Some(Choice::Close));
        assert_eq!(list.choice(4), None);
        assert_eq!(list.view().items.len(), 4);
        assert_eq!(list.view().current, Some(1));
    }

    #[test]
    fn with_no_folder_open_there_is_no_way_to_close_one() {
        let list = SongFolderList::new(&folders(), false);
        assert_eq!(list.choice(3), None);
        assert_eq!(list.view().items.len(), 3);
        assert_eq!(list.view().current, None);
        let mut list = list;
        list.move_by(9);
        assert_eq!(list.selected(), 2);
        list.move_by(-9);
        assert_eq!(list.selected(), 0);
    }

    #[test]
    fn the_folder_open_heads_the_list_even_when_it_was_not_remembered() {
        assert_eq!(listed(&folders(), None), folders());
        assert_eq!(
            listed(&folders(), Some(Path::new("/songs/today"))),
            ["/songs/today", "/songs/bach", "/songs/jazz"]
        );
    }

    #[test]
    fn the_folder_opened_goes_to_the_front_and_is_kept_once() {
        let kept = remembered(&folders(), Path::new("/songs/jazz"));
        assert_eq!(kept, ["/songs/jazz", "/songs/bach"]);
        let kept = remembered(&kept, Path::new("/songs/new"));
        assert_eq!(kept, ["/songs/new", "/songs/jazz", "/songs/bach"]);
        let many: Vec<String> = (0..SONG_FOLDERS_MOST + 4)
            .map(|i| format!("/f{i}"))
            .collect();
        assert_eq!(
            remembered(&many, Path::new("/new")).len(),
            SONG_FOLDERS_MOST
        );
    }
}
