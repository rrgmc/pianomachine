//! What the song list has: the search typed, the filter, the language, the songs they match, the
//! one selected, and the songs opened last and starred.

use std::collections::HashSet;

use pm_display::{BrowserRow, SongFilter};
use pm_pkg::{Catalog, Playable};

use crate::settings::{FavoriteFolder, RECENT_MOST};

/// The song list's state; [`pm_display::draw_browser`] draws it.
#[derive(Debug, Default)]
pub struct Browser {
    /// What has been typed.
    pub query: String,
    /// Which songs show.
    pub filter: SongFilter,
    /// The only language whose songs show, as [`pm_pkg::language_of`] reads it, under any
    /// filter; `None` shows every song, with a language or not.
    pub language: Option<String>,
    /// The matching songs, as indices into [`Catalog::songs`].
    pub results: Vec<usize>,
    /// Which of `results` is selected.
    pub selected: usize,
    /// Which of `results` is the first in view: always the first of a line.
    pub first: usize,
    /// How much of `first`'s line is scrolled out of view at the top, as a share of a line
    /// (`0.0..1.0`): a finger, a trackpad or the scroll bar moves the list by pixels, as
    /// KaraokeMachine's does, rather than a line at a time.
    pub part: f32,
    /// The songs opened last, most recent first, by [`pm_pkg::CatalogSong::key`].
    pub recent: Vec<String>,
    /// The favorites folders, in the order made; never none.
    pub folders: Vec<FavoriteFolder>,
}

/// A share of a line too thin to show: what is left of a scroll after adding shares of a line.
const SLIVER: f32 = 1e-3;

/// The songs in view: how many lines of how many songs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grid {
    /// Songs on a line.
    pub cols: usize,
    /// Lines in view.
    pub rows: usize,
}

impl Grid {
    fn cols(self) -> usize {
        self.cols.max(1)
    }

    fn in_view(self) -> usize {
        self.cols() * self.rows.max(1)
    }
}

/// The songs of `catalog` that `query` finds under `filter`, in `language` when one is given, as
/// indices into [`Catalog::songs`]: what the song list shows, with `recent` and `folders` for
/// the filters that read them. The API's song list asks the same, with a search of its own.
#[must_use]
pub fn matching(
    catalog: &Catalog,
    query: &str,
    filter: SongFilter,
    language: Option<&str>,
    recent: &[String],
    folders: &[FavoriteFolder],
) -> Vec<usize> {
    let found = catalog.search(query);
    let mut results = match filter {
        SongFilter::All => found,
        SongFilter::Recent => {
            let found: HashSet<usize> = found.into_iter().collect();
            recent
                .iter()
                .filter_map(|key| catalog.songs.iter().position(|s| &s.key == key))
                .filter(|i| found.contains(i))
                .collect()
        }
        SongFilter::Favorites(folder) => match folders.get(folder) {
            Some(folder) => found
                .into_iter()
                .filter(|&i| folder.songs.contains(&catalog.songs[i].key))
                .collect(),
            None => Vec::new(),
        },
        SongFilter::Package(package) => found
            .into_iter()
            .filter(|&i| catalog.songs[i].package == package)
            .collect(),
        SongFilter::Folder => match catalog.folder() {
            Some(package) => found
                .into_iter()
                .filter(|&i| catalog.songs[i].package == package)
                .collect(),
            None => Vec::new(),
        },
    };
    if let Some(language) = language {
        results.retain(|&i| catalog.songs[i].language.as_deref() == Some(language));
    }
    results
}

impl Browser {
    /// Every song of `catalog`, the first selected, with the songs opened last and the favorites
    /// folders.
    pub fn new(catalog: &Catalog, recent: Vec<String>, folders: Vec<FavoriteFolder>) -> Self {
        let mut browser = Self {
            recent,
            folders,
            ..Self::default()
        };
        browser.refresh(catalog);
        browser
    }

    /// Works out the matching songs again, from the first.
    fn refresh(&mut self, catalog: &Catalog) {
        self.results = matching(
            catalog,
            &self.query,
            self.filter,
            self.language.as_deref(),
            &self.recent,
            &self.folders,
        );
        self.selected = 0;
        self.first = 0;
        self.part = 0.0;
    }

    /// Sets the search and starts again from the first match.
    pub fn set_query(&mut self, catalog: &Catalog, query: String) {
        self.query = query;
        self.refresh(catalog);
    }

    /// Shows the songs `filter` picks, from the first.
    pub fn set_filter(&mut self, catalog: &Catalog, filter: SongFilter) {
        self.filter = filter;
        self.refresh(catalog);
    }

    /// Shows only the songs in `language`, or every song with `None`, from the first. A language
    /// no song of `catalog` is in reads as `None`, so a language remembered from packages since
    /// taken away cannot leave the list empty.
    pub fn set_language(&mut self, catalog: &Catalog, language: Option<String>) {
        self.language =
            language.filter(|l| catalog.songs.iter().any(|s| s.language.as_ref() == Some(l)));
        self.refresh(catalog);
    }

    /// Steps to the next language, or the one before when `back`: every language, then each of
    /// [`Catalog::languages`], most songs first, round again.
    pub fn step_language(&mut self, catalog: &Catalog, back: bool) {
        let languages = catalog.languages();
        let count = languages.len() + 1;
        let now = self
            .language
            .as_ref()
            .and_then(|l| languages.iter().position(|(tag, _)| tag == l))
            .map_or(0, |i| i + 1);
        let next = if back {
            (now + count - 1) % count
        } else {
            (now + 1) % count
        };
        let language = next.checked_sub(1).map(|i| languages[i].0.clone());
        self.set_language(catalog, language);
    }

    /// Steps to the next filter, or the one before when `back`: All, Recent, each package, the
    /// folder of loose files when one is open, then each favorites folder, round again, as the
    /// chips lie.
    pub fn step_filter(&mut self, catalog: &Catalog, back: bool) {
        let folders = self.folders.len();
        let packages = catalog.curated_packages();
        let loose = usize::from(catalog.folder().is_some());
        let count = 2 + packages + loose + folders;
        let now = match self.filter {
            SongFilter::All => 0,
            SongFilter::Recent => 1,
            SongFilter::Package(p) => 2 + p.min(packages.saturating_sub(1)),
            SongFilter::Folder => 2 + packages,
            SongFilter::Favorites(f) => 2 + packages + loose + f.min(folders.saturating_sub(1)),
        };
        let next = if back {
            (now + count - 1) % count
        } else {
            (now + 1) % count
        };
        let filter = match next {
            0 => SongFilter::All,
            1 => SongFilter::Recent,
            p if p < 2 + packages => SongFilter::Package(p - 2),
            p if p < 2 + packages + loose => SongFilter::Folder,
            f => SongFilter::Favorites(f - 2 - packages - loose),
        };
        self.set_filter(catalog, filter);
    }

    /// Adds typed text to the search.
    pub fn type_text(&mut self, catalog: &Catalog, text: &str) {
        let query = format!("{}{text}", self.query);
        self.set_query(catalog, query);
    }

    /// Takes the last character off the search, or with `all` the whole search
    /// ([`crate::typing`]).
    pub fn backspace(&mut self, catalog: &Catalog, all: bool) {
        let mut query = self.query.clone();
        crate::typing::backspace(&mut query, all);
        self.set_query(catalog, query);
    }

    /// Moves the selection by `delta` songs, keeping it among the results and in view of `grid`.
    pub fn move_by(&mut self, delta: isize, grid: Grid) {
        let Some(last) = self.results.len().checked_sub(1) else {
            return;
        };
        self.selected = self.selected.saturating_add_signed(delta).min(last);
        self.keep_in_view(grid);
    }

    /// How far down the view is, in lines: the first line in view and the share of it scrolled
    /// out at the top.
    #[must_use]
    pub fn offset(&self, grid: Grid) -> f32 {
        (self.first / grid.cols()) as f32 + self.part
    }

    /// Moves the view by `lines` lines, a share of one or several, as a finger drags the list,
    /// keeping it among the results; the selection follows where it would leave the view of
    /// `grid`.
    pub fn scroll_by(&mut self, lines: f32, grid: Grid) {
        let to = self.offset(grid) + lines;
        self.scroll_to(to, grid);
    }

    /// Moves the view to `offset` lines down ([`Browser::offset`]), keeping it among the results;
    /// the selection follows where it would leave the view of `grid`.
    pub fn scroll_to(&mut self, offset: f32, grid: Grid) {
        let Some(last) = self.results.len().checked_sub(1) else {
            return;
        };
        let cols = grid.cols();
        let rows = grid.rows.max(1);
        let last_line = last / cols;
        let last_top = last_line.saturating_sub(rows - 1) as f32;
        let offset = if offset.is_finite() {
            offset.clamp(0.0, last_top)
        } else {
            0.0
        };
        // A sliver of a pixel left over from adding shares of a line is none.
        let mut line = offset.floor();
        let mut part = offset - line;
        if part > 1.0 - SLIVER {
            line += 1.0;
            part = 0.0;
        } else if part < SLIVER {
            part = 0.0;
        }
        self.first = line as usize * cols;
        self.part = part;
        // Only a line wholly in view keeps the selection.
        let top = line as usize + usize::from(part > 0.0);
        let bottom = (line as usize + rows - 1).max(top);
        let lowest = ((bottom + 1) * cols - 1).min(last);
        self.selected = self.selected.clamp((top * cols).min(lowest), lowest);
    }

    /// Selects song `cell` of those in view, if there is a song there.
    pub fn select_in_view(&mut self, cell: usize) -> bool {
        let index = self.first + cell;
        if index < self.results.len() {
            self.selected = index;
            true
        } else {
            false
        }
    }

    fn keep_in_view(&mut self, grid: Grid) {
        let cols = grid.cols();
        let line = self.selected / cols;
        let offset = self.offset(grid);
        let rows = grid.rows.max(1);
        if (line as f32) < offset {
            self.first = line * cols;
            self.part = 0.0;
        } else if (line + 1) as f32 > offset + rows as f32 {
            self.first = (line + 1 - rows) * cols;
            self.part = 0.0;
        }
    }

    /// The selected song, as an index into [`Catalog::songs`].
    pub fn selected_song(&self) -> Option<usize> {
        self.results.get(self.selected).copied()
    }

    /// Song `song` of `catalog` was opened: it goes to the front of Recent. Returns whether Recent
    /// changed. The list shown stays as it is until the filter or the search changes.
    pub fn opened(&mut self, catalog: &Catalog, song: usize) -> bool {
        let Some(key) = catalog.songs.get(song).map(|s| s.key.clone()) else {
            return false;
        };
        if self.recent.first() == Some(&key) {
            return false;
        }
        self.recent.retain(|k| k != &key);
        self.recent.insert(0, key);
        self.recent.truncate(RECENT_MOST);
        true
    }

    /// Puts song `song` of `catalog` in favorites folder `folder`, or takes it out. Returns
    /// whether it is in it now, or `None` when there is no such song or folder. Under the folder's
    /// filter, a song taken out stays in view until the filter or the search changes, so a slip
    /// is undone where it was.
    pub fn toggle_favorite(
        &mut self,
        catalog: &Catalog,
        song: usize,
        folder: usize,
    ) -> Option<bool> {
        let key = catalog.songs.get(song).map(|s| s.key.clone())?;
        let songs = &mut self.folders.get_mut(folder)?.songs;
        if let Some(at) = songs.iter().position(|k| k == &key) {
            songs.remove(at);
            Some(false)
        } else {
            songs.push(key);
            Some(true)
        }
    }

    /// Whether the song keyed `key` is in any favorites folder: it has a star.
    pub fn is_favorite(&self, key: &str) -> bool {
        self.folders
            .iter()
            .any(|f| f.songs.iter().any(|k| k == key))
    }

    /// The favorites folder the list is filtered to, if it is.
    pub fn folder_shown(&self) -> Option<usize> {
        match self.filter {
            SongFilter::Favorites(folder) if folder < self.folders.len() => Some(folder),
            _ => None,
        }
    }

    /// Makes a favorites folder called `name` (" 2" after it when another has it), last; returns
    /// its index.
    pub fn add_folder(&mut self, name: &str) -> usize {
        let name = self.unused_folder_name(name, None);
        self.folders.push(FavoriteFolder {
            name,
            songs: Vec::new(),
        });
        self.folders.len() - 1
    }

    /// Renames favorites folder `folder` to `name` (" 2" after it when another has it). Returns
    /// whether the name changed: the first folder given the name it is shown by keeps being said
    /// in the language.
    pub fn rename_folder(&mut self, folder: usize, name: &str) -> bool {
        let name = self.unused_folder_name(name, Some(folder));
        match self.folders.get_mut(folder) {
            Some(f) if f.shown_name() != name => {
                f.name = name;
                true
            }
            _ => false,
        }
    }

    /// Deletes favorites folder `folder`, its songs leaving it; never the last. A filter on it
    /// goes back to All, and one on a later folder follows it. Returns the folder deleted.
    pub fn delete_folder(&mut self, catalog: &Catalog, folder: usize) -> Option<FavoriteFolder> {
        if self.folders.len() < 2 || folder >= self.folders.len() {
            return None;
        }
        let gone = self.folders.remove(folder);
        match self.filter {
            SongFilter::Favorites(f) if f == folder => self.set_filter(catalog, SongFilter::All),
            SongFilter::Favorites(f) if f > folder => self.filter = SongFilter::Favorites(f - 1),
            _ => {}
        }
        Some(gone)
    }

    /// `name`, or `name 2`, `name 3`…: the first no folder but `except` has.
    fn unused_folder_name(&self, name: &str, except: Option<usize>) -> String {
        crate::song_lists::unused_name(&self.folders, name, except)
    }

    /// Takes Recent and the favorites folders as the shared file has them now, which may be
    /// another app's changes. A filter on a list that changed is worked out again: on a folder,
    /// the folder of the same name, or All when it is gone. A list that did not change leaves the
    /// songs shown as they are, so a song just taken out of a folder stays in view.
    pub fn set_lists(&mut self, catalog: &Catalog, recent: &[String], folders: &[FavoriteFolder]) {
        let recent_changed = self.recent != recent;
        let folders_changed = self.folders != folders;
        let shown = self.folder_shown().map(|i| self.folders[i].name.clone());
        if recent_changed {
            self.recent = recent.to_vec();
        }
        if folders_changed {
            self.folders = folders.to_vec();
        }
        match self.filter {
            SongFilter::Recent if recent_changed => self.refresh(catalog),
            SongFilter::Favorites(_) if folders_changed => {
                let filter = shown
                    .and_then(|name| self.folders.iter().position(|f| f.name == name))
                    .map_or(SongFilter::All, SongFilter::Favorites);
                self.set_filter(catalog, filter);
            }
            _ => {}
        }
    }

    /// How many songs show, wholly or in part, from `first`: a line more than `grid` holds while
    /// one is partly scrolled out.
    #[must_use]
    pub fn shown(&self, grid: Grid) -> usize {
        grid.in_view() + if self.part > 0.0 { grid.cols() } else { 0 }
    }

    /// The songs in view of `grid`, wholly or in part, and which of them is selected.
    pub fn rows(&self, catalog: &Catalog, grid: Grid) -> (Vec<BrowserRow>, Option<usize>) {
        let shown: Vec<BrowserRow> = self
            .results
            .iter()
            .skip(self.first)
            .take(self.shown(grid))
            .map(|&i| {
                let song = &catalog.songs[i];
                BrowserRow {
                    title: song.title.clone(),
                    artist: song.artist.clone(),
                    duration_ms: song.duration_ms,
                    parts: song.parts,
                    favorite: self.is_favorite(&song.key),
                    problem: match catalog.playable(i) {
                        Playable::No(why) => Some(why.clone()),
                        Playable::Yes | Playable::Unchecked => None,
                    },
                    play: song.play,
                    sing: song.sing,
                    chords: song.chords,
                }
            })
            .collect();
        let selected = self
            .selected
            .checked_sub(self.first)
            .filter(|s| *s < shown.len());
        (shown, selected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pm_pkg::CatalogSong;

    fn browser(results: usize) -> Browser {
        Browser {
            results: (0..results).collect(),
            ..Browser::default()
        }
    }

    const LIST: Grid = Grid { cols: 1, rows: 5 };

    fn catalog() -> Catalog {
        let mut catalog = Catalog::default();
        for (i, (title, package, language)) in [
            ("Alpha", 0, Some("pt")),
            ("Bravo", 1, Some("en")),
            ("Charlie", 0, None),
            ("Delta", 1, Some("pt")),
        ]
        .into_iter()
        .enumerate()
        {
            let mut song = CatalogSong::new(package, i as u32 + 1, title, None);
            song.language = language.map(str::to_owned);
            catalog.songs.push(song);
        }
        catalog
    }

    #[test]
    fn moving_keeps_the_selection_in_the_list_and_in_view() {
        let mut b = browser(20);
        b.move_by(-1, LIST);
        assert_eq!((b.selected, b.first), (0, 0));
        b.move_by(6, LIST);
        assert_eq!((b.selected, b.first), (6, 2), "scrolled to show it");
        b.move_by(100, LIST);
        assert_eq!((b.selected, b.first), (19, 15));
        b.move_by(-17, LIST);
        assert_eq!((b.selected, b.first), (2, 2));
        assert!(b.select_in_view(4));
        assert_eq!(b.selected_song(), Some(6));
        assert!(!browser(3).select_in_view(3));
    }

    #[test]
    fn in_a_grid_the_view_starts_a_line_and_moves_by_lines() {
        let grid = Grid { cols: 3, rows: 2 };
        let mut b = browser(20);
        b.move_by(7, grid);
        assert_eq!((b.selected, b.first), (7, 3), "line 2 of 0..=2 in view");
        b.move_by(-1, grid);
        assert_eq!((b.selected, b.first), (6, 3));
        b.move_by(100, grid);
        assert_eq!(
            (b.selected, b.first),
            (19, 15),
            "lines 5 and 6 hold 15..=19"
        );
        b.scroll_by(-1.0, grid);
        assert_eq!((b.first, b.selected), (12, 17));
        b.scroll_by(100.0, grid);
        assert_eq!(b.first, 15);
        b.scroll_by(-100.0, grid);
        assert_eq!((b.first, b.selected), (0, 5));
    }

    #[test]
    fn a_drag_moves_the_view_and_the_selection_stays_in_it() {
        let mut b = browser(20);
        b.scroll_by(3.0, LIST);
        assert_eq!(
            (b.first, b.selected),
            (3, 3),
            "the selection follows the top"
        );
        b.selected = 5;
        b.scroll_by(1.0, LIST);
        assert_eq!((b.first, b.selected), (4, 5), "in view, it stays");
        b.scroll_by(100.0, LIST);
        assert_eq!((b.first, b.selected), (15, 15));
        b.scroll_by(-100.0, LIST);
        assert_eq!((b.first, b.selected), (0, 4), "the bottom row of the view");
        let mut short = browser(3);
        short.scroll_by(2.0, LIST);
        assert_eq!(
            (short.first, short.selected),
            (0, 0),
            "a list shorter than the view"
        );
        browser(0).scroll_by(1.0, LIST);
    }

    #[test]
    fn a_drag_moves_the_view_by_a_share_of_a_line() {
        let mut b = browser(20);
        b.scroll_by(2.25, LIST);
        assert_eq!(
            (b.first, b.part),
            (2, 0.25),
            "line 2, a quarter of it out of view"
        );
        assert_eq!(b.selected, 3, "the half-hidden line keeps no selection");
        assert_eq!(b.shown(LIST), 6, "a line more shows, cut at the bottom");
        b.selected = 7;
        b.scroll_by(0.5, LIST);
        assert_eq!(
            (b.first, b.part, b.selected),
            (2, 0.75, 6),
            "line 7 is cut now"
        );
        b.scroll_by(0.25, LIST);
        assert_eq!((b.first, b.part), (3, 0.0), "a whole line, no sliver left");
        assert_eq!(b.shown(LIST), 5);
        b.scroll_by(100.0, LIST);
        assert_eq!((b.first, b.part), (15, 0.0), "never past the last line");
        b.scroll_to(f32::NAN, LIST);
        assert_eq!((b.first, b.part), (0, 0.0));
    }

    #[test]
    fn moving_the_selection_brings_its_whole_line_in_view() {
        let mut b = browser(20);
        b.scroll_by(2.5, LIST);
        b.selected = 3;
        b.move_by(-1, LIST);
        assert_eq!(
            (b.first, b.part),
            (2, 0.0),
            "the half-hidden top line, whole"
        );
        b.scroll_by(0.5, LIST);
        b.move_by(4, LIST);
        assert_eq!(
            (b.selected, b.first, b.part),
            (7, 3, 0.0),
            "the bottom line, whole"
        );
    }

    #[test]
    fn an_empty_list_has_no_selection() {
        let mut b = browser(0);
        b.move_by(3, LIST);
        assert_eq!(b.selected_song(), None);
    }

    fn folders(names: &[&str]) -> Vec<FavoriteFolder> {
        names
            .iter()
            .map(|&name| FavoriteFolder {
                name: name.into(),
                songs: Vec::new(),
            })
            .collect()
    }

    #[test]
    fn the_other_apps_lists_keep_the_folder_shown_by_name() {
        let catalog = catalog();
        let key = |i: usize| catalog.songs[i].key.clone();
        let mut b = Browser::new(&catalog, Vec::new(), folders(&["Favorites", "Bach"]));
        b.set_filter(&catalog, SongFilter::Favorites(1));
        let mut theirs = folders(&["Jazz", "Favorites", "Bach"]);
        theirs[2].songs.push(key(2));
        b.set_lists(&catalog, &[key(3)], &theirs);
        assert_eq!(b.filter, SongFilter::Favorites(2), "Bach, where it is now");
        assert_eq!(b.results, [2]);
        assert_eq!(b.recent, [key(3)]);
        b.set_lists(&catalog, &[key(3)], &folders(&["Favorites"]));
        assert_eq!(b.filter, SongFilter::All, "Bach is gone");
        b.set_filter(&catalog, SongFilter::Recent);
        b.set_lists(&catalog, &[key(1), key(3)], &folders(&["Favorites"]));
        assert_eq!(b.results, [1, 3]);
    }

    #[test]
    fn the_filters_pick_recent_a_favorites_folder_and_a_package() {
        let catalog = catalog();
        let mut b = Browser::new(&catalog, Vec::new(), folders(&["Favorites", "Bach"]));
        assert_eq!(b.results, [0, 1, 2, 3]);
        assert!(b.opened(&catalog, 2));
        assert!(b.opened(&catalog, 0));
        assert!(!b.opened(&catalog, 0), "already the most recent");
        b.set_filter(&catalog, SongFilter::Recent);
        assert_eq!(b.results, [0, 2], "most recent first");
        assert_eq!(b.toggle_favorite(&catalog, 3, 0), Some(true));
        b.toggle_favorite(&catalog, 1, 0);
        b.toggle_favorite(&catalog, 2, 1);
        assert_eq!(b.toggle_favorite(&catalog, 2, 2), None, "no such folder");
        b.set_filter(&catalog, SongFilter::Favorites(0));
        assert_eq!(b.results, [1, 3], "in the list's order");
        assert_eq!(b.folder_shown(), Some(0));
        assert_eq!(b.toggle_favorite(&catalog, 3, 0), Some(false));
        assert_eq!(b.results, [1, 3], "it stays until the list changes");
        assert_eq!(b.folders[0].songs, [catalog.songs[1].key.clone()]);
        assert!(b.is_favorite(&catalog.songs[2].key), "in the second folder");
        assert!(!b.is_favorite(&catalog.songs[3].key));
        b.set_filter(&catalog, SongFilter::Favorites(1));
        assert_eq!(b.results, [2]);
        b.set_filter(&catalog, SongFilter::Favorites(0));
        b.set_query(&catalog, "bra".to_owned());
        assert_eq!(b.results, [1]);
        b.set_query(&catalog, String::new());
        b.set_filter(&catalog, SongFilter::Package(1));
        assert_eq!(b.results, [1, 3]);
    }

    #[test]
    fn a_language_narrows_every_filter_and_steps_round() {
        let catalog = catalog();
        let mut b = Browser::new(&catalog, Vec::new(), Vec::new());
        b.set_language(&catalog, Some("pt".into()));
        assert_eq!(b.results, [0, 3]);
        b.set_filter(&catalog, SongFilter::Package(1));
        assert_eq!(b.results, [3], "the package's songs in that language");
        b.set_filter(&catalog, SongFilter::All);
        b.set_language(&catalog, Some("fr".into()));
        assert_eq!(b.language, None, "no song is in French");
        assert_eq!(b.results, [0, 1, 2, 3]);
        b.step_language(&catalog, false);
        assert_eq!(b.language.as_deref(), Some("pt"), "most songs first");
        b.step_language(&catalog, false);
        assert_eq!(b.language.as_deref(), Some("en"));
        assert_eq!(b.results, [1]);
        b.step_language(&catalog, false);
        assert_eq!(b.language, None, "round to every language");
        b.step_language(&catalog, true);
        assert_eq!(b.language.as_deref(), Some("en"));
    }

    #[test]
    fn the_folder_of_loose_files_is_a_filter_after_the_packages() {
        let mut catalog = catalog();
        let manifest = |id: &str| {
            serde_json::from_str(&format!(
                r#"{{"format": 1, "package": {{"id": "{id}", "name": "{id}", "version": "1"}}, "songs": []}}"#
            ))
            .unwrap()
        };
        catalog.packages = vec![
            pm_pkg::Package {
                path: "p.pmpkg".into(),
                manifest: manifest("p"),
                folder: false,
            },
            pm_pkg::Package {
                path: "/songs".into(),
                manifest: manifest("folder:/songs"),
                folder: true,
            },
        ];
        let mut b = Browser::new(&catalog, Vec::new(), folders(&["Favorites"]));
        for expected in [
            SongFilter::Recent,
            SongFilter::Package(0),
            SongFilter::Folder,
            SongFilter::Favorites(0),
            SongFilter::All,
        ] {
            b.step_filter(&catalog, false);
            assert_eq!(b.filter, expected);
        }
        b.step_filter(&catalog, true);
        assert_eq!(b.filter, SongFilter::Favorites(0), "and back again");
    }

    #[test]
    fn the_filters_step_round_the_packages_then_the_folders() {
        let mut catalog = catalog();
        let manifest = serde_json::from_str(
            r#"{"format": 1, "package": {"id": "p", "name": "P", "version": "1"}, "songs": []}"#,
        )
        .unwrap();
        catalog.packages = vec![pm_pkg::Package {
            path: "p.pmpkg".into(),
            manifest,
            folder: false,
        }];
        let mut b = Browser::new(&catalog, Vec::new(), folders(&["Favorites", "Bach"]));
        b.step_filter(&catalog, false);
        assert_eq!(b.filter, SongFilter::Recent);
        b.step_filter(&catalog, false);
        assert_eq!(b.filter, SongFilter::Package(0));
        b.step_filter(&catalog, false);
        assert_eq!(b.filter, SongFilter::Favorites(0));
        b.step_filter(&catalog, false);
        assert_eq!(b.filter, SongFilter::Favorites(1));
        b.step_filter(&catalog, false);
        assert_eq!(b.filter, SongFilter::All, "round to All");
        b.step_filter(&catalog, true);
        assert_eq!(b.filter, SongFilter::Favorites(1));
    }

    #[test]
    fn folders_are_made_renamed_and_deleted_never_the_last() {
        let catalog = catalog();
        let mut b = Browser::new(&catalog, Vec::new(), folders(&["Favorites"]));
        assert_eq!(b.add_folder("Bach"), 1);
        assert_eq!(b.add_folder("Bach"), 2);
        assert_eq!(b.folders[2].name, "Bach 2", "a name taken gets a number");
        assert!(!b.rename_folder(2, "Bach 2"), "the same name");
        assert!(b.rename_folder(2, "Chopin"));
        b.set_filter(&catalog, SongFilter::Favorites(2));
        let gone = b.delete_folder(&catalog, 1).map(|f| f.name);
        assert_eq!(gone.as_deref(), Some("Bach"));
        assert_eq!(
            b.filter,
            SongFilter::Favorites(1),
            "the filter follows its folder"
        );
        assert!(b.delete_folder(&catalog, 1).is_some());
        assert_eq!(b.filter, SongFilter::All, "its folder gone");
        assert!(b.delete_folder(&catalog, 0).is_none(), "never the last");
        assert_eq!(b.folders.len(), 1);
    }

    #[test]
    fn the_first_folder_keeps_being_said_in_the_language_until_renamed() {
        let catalog = catalog();
        let mut b = Browser::new(
            &catalog,
            Vec::new(),
            vec![FavoriteFolder::first(Vec::new())],
        );
        let said = b.folders[0].shown_name();
        // Its name typed back unchanged, as F2 then Enter does, is no new name.
        assert!(!b.rename_folder(0, &said));
        assert!(b.folders[0].is_first());
        // A new folder never shows the same name.
        let new = b.add_folder(&said);
        assert_eq!(b.folders[new].name, format!("{said} 2"));
        // Renamed, it is the person's.
        assert!(b.rename_folder(0, "Mine"));
        assert_eq!(b.folders[0].name, "Mine");
        assert!(!b.folders[0].is_first());
    }

    #[test]
    fn recent_keeps_the_newest_few() {
        let mut catalog = Catalog::default();
        for i in 0..RECENT_MOST + 5 {
            catalog
                .songs
                .push(CatalogSong::new(0, i as u32 + 1, "Song", None));
        }
        let mut b = Browser::new(&catalog, Vec::new(), Vec::new());
        for i in 0..catalog.songs.len() {
            b.opened(&catalog, i);
        }
        assert_eq!(b.recent.len(), RECENT_MOST);
        assert_eq!(b.recent[0], catalog.songs.last().unwrap().key);
    }
}
