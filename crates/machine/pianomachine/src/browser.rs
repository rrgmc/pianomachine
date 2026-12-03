//! What the song list has: the search typed, the filter, the language, the songs they match, the
//! one selected, and the songs opened last and starred.

use std::collections::HashSet;

use pm_display::{BrowserRow, SongFilter};
use pm_pkg::{Catalog, Playable};

use crate::settings::RECENT_MOST;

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
    /// The songs opened last, most recent first, by [`pm_pkg::CatalogSong::key`].
    pub recent: Vec<String>,
    /// The songs starred, by [`pm_pkg::CatalogSong::key`].
    pub favorites: Vec<String>,
}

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

impl Browser {
    /// Every song of `catalog`, the first selected, with the songs opened last and starred.
    pub fn new(catalog: &Catalog, recent: Vec<String>, favorites: Vec<String>) -> Self {
        let mut browser = Self {
            recent,
            favorites,
            ..Self::default()
        };
        browser.refresh(catalog);
        browser
    }

    /// Works out the matching songs again, from the first.
    fn refresh(&mut self, catalog: &Catalog) {
        let found = catalog.search(&self.query);
        self.results = match self.filter {
            SongFilter::All => found,
            SongFilter::Recent => {
                let found: HashSet<usize> = found.into_iter().collect();
                self.recent
                    .iter()
                    .filter_map(|key| catalog.songs.iter().position(|s| &s.key == key))
                    .filter(|i| found.contains(i))
                    .collect()
            }
            SongFilter::Favorites => found
                .into_iter()
                .filter(|&i| self.favorites.contains(&catalog.songs[i].key))
                .collect(),
            SongFilter::Package(package) => found
                .into_iter()
                .filter(|&i| catalog.songs[i].package == package)
                .collect(),
        };
        if let Some(language) = &self.language {
            self.results
                .retain(|&i| catalog.songs[i].language.as_ref() == Some(language));
        }
        self.selected = 0;
        self.first = 0;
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

    /// Steps to the next filter, or the one before when `back`: All, Recent, Favorites, then each
    /// package, round again.
    pub fn step_filter(&mut self, catalog: &Catalog, back: bool) {
        let packages = catalog.packages.len();
        let count = 3 + packages;
        let now = match self.filter {
            SongFilter::All => 0,
            SongFilter::Recent => 1,
            SongFilter::Favorites => 2,
            SongFilter::Package(p) => 3 + p.min(packages.saturating_sub(1)),
        };
        let next = if back {
            (now + count - 1) % count
        } else {
            (now + 1) % count
        };
        let filter = match next {
            0 => SongFilter::All,
            1 => SongFilter::Recent,
            2 => SongFilter::Favorites,
            p => SongFilter::Package(p - 3),
        };
        self.set_filter(catalog, filter);
    }

    /// Adds typed text to the search.
    pub fn type_text(&mut self, catalog: &Catalog, text: &str) {
        let query = format!("{}{text}", self.query);
        self.set_query(catalog, query);
    }

    /// Takes the last character off the search.
    pub fn backspace(&mut self, catalog: &Catalog) {
        let mut query = self.query.clone();
        query.pop();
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

    /// Moves the view by `lines` lines, as a finger drags the list, keeping it among the results;
    /// the selection follows where it would leave the view of `grid`.
    pub fn scroll_by(&mut self, lines: isize, grid: Grid) {
        let Some(last) = self.results.len().checked_sub(1) else {
            return;
        };
        let cols = grid.cols();
        let last_line = last / cols;
        let last_first = last_line.saturating_sub(grid.rows.max(1) - 1) * cols;
        let first = (self.first / cols).saturating_add_signed(lines) * cols;
        self.first = first.min(last_first);
        let last_in_view = (self.first + grid.in_view() - 1).min(last);
        self.selected = self.selected.clamp(self.first, last_in_view);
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
        let first_line = self.first / cols;
        let rows = grid.rows.max(1);
        if line < first_line {
            self.first = line * cols;
        } else if line >= first_line + rows {
            self.first = (line + 1 - rows) * cols;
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

    /// Stars song `song` of `catalog`, or takes its star away. Under Favorites, a song unstarred
    /// stays in view until the filter or the search changes, so a slip is undone where it was.
    pub fn toggle_favorite(&mut self, catalog: &Catalog, song: usize) {
        let Some(key) = catalog.songs.get(song).map(|s| s.key.clone()) else {
            return;
        };
        if let Some(at) = self.favorites.iter().position(|k| k == &key) {
            self.favorites.remove(at);
        } else {
            self.favorites.push(key);
        }
    }

    /// The songs in view of `grid`, and which of them is selected.
    pub fn rows(&self, catalog: &Catalog, grid: Grid) -> (Vec<BrowserRow>, Option<usize>) {
        let shown: Vec<BrowserRow> = self
            .results
            .iter()
            .skip(self.first)
            .take(grid.in_view())
            .map(|&i| {
                let song = &catalog.songs[i];
                BrowserRow {
                    title: song.title.clone(),
                    artist: song.artist.clone(),
                    duration_ms: song.duration_ms,
                    parts: song.parts,
                    favorite: self.favorites.contains(&song.key),
                    problem: match catalog.playable(i) {
                        Playable::No(why) => Some(why.clone()),
                        Playable::Yes | Playable::Unchecked => None,
                    },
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
        b.scroll_by(-1, grid);
        assert_eq!((b.first, b.selected), (12, 17));
        b.scroll_by(100, grid);
        assert_eq!(b.first, 15);
        b.scroll_by(-100, grid);
        assert_eq!((b.first, b.selected), (0, 5));
    }

    #[test]
    fn a_drag_moves_the_view_and_the_selection_stays_in_it() {
        let mut b = browser(20);
        b.scroll_by(3, LIST);
        assert_eq!(
            (b.first, b.selected),
            (3, 3),
            "the selection follows the top"
        );
        b.selected = 5;
        b.scroll_by(1, LIST);
        assert_eq!((b.first, b.selected), (4, 5), "in view, it stays");
        b.scroll_by(100, LIST);
        assert_eq!((b.first, b.selected), (15, 15));
        b.scroll_by(-100, LIST);
        assert_eq!((b.first, b.selected), (0, 4), "the bottom row of the view");
        let mut short = browser(3);
        short.scroll_by(2, LIST);
        assert_eq!(
            (short.first, short.selected),
            (0, 0),
            "a list shorter than the view"
        );
        browser(0).scroll_by(1, LIST);
    }

    #[test]
    fn an_empty_list_has_no_selection() {
        let mut b = browser(0);
        b.move_by(3, LIST);
        assert_eq!(b.selected_song(), None);
    }

    #[test]
    fn the_filters_pick_recent_favorites_and_a_package() {
        let catalog = catalog();
        let mut b = Browser::new(&catalog, Vec::new(), Vec::new());
        assert_eq!(b.results, [0, 1, 2, 3]);
        assert!(b.opened(&catalog, 2));
        assert!(b.opened(&catalog, 0));
        assert!(!b.opened(&catalog, 0), "already the most recent");
        b.set_filter(&catalog, SongFilter::Recent);
        assert_eq!(b.results, [0, 2], "most recent first");
        b.toggle_favorite(&catalog, 3);
        b.toggle_favorite(&catalog, 1);
        b.set_filter(&catalog, SongFilter::Favorites);
        assert_eq!(b.results, [1, 3], "in the list's order");
        b.toggle_favorite(&catalog, 3);
        assert_eq!(b.results, [1, 3], "it stays until the list changes");
        assert_eq!(b.favorites, [catalog.songs[1].key.clone()]);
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
    fn the_filters_step_round() {
        let mut catalog = catalog();
        catalog.packages.clear();
        let mut b = Browser::new(&catalog, Vec::new(), Vec::new());
        b.step_filter(&catalog, false);
        assert_eq!(b.filter, SongFilter::Recent);
        b.step_filter(&catalog, false);
        b.step_filter(&catalog, false);
        assert_eq!(b.filter, SongFilter::All, "no package, so round to All");
        b.step_filter(&catalog, true);
        assert_eq!(b.filter, SongFilter::Favorites);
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
