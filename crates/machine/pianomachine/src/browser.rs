//! What the song browser has: the search typed, the songs it matches, and the one selected.

use pm_display::BrowserRow;
use pm_pkg::{Catalog, Playable};

/// The browser's state; [`pm_display::draw_browser`] draws it.
#[derive(Debug, Default)]
pub struct Browser {
    /// What has been typed.
    pub query: String,
    /// The matching songs, as indices into [`Catalog::songs`].
    pub results: Vec<usize>,
    /// Which of `results` is selected.
    pub selected: usize,
    /// Which of `results` is the first in view.
    pub first: usize,
}

impl Browser {
    /// Every song of `catalog`, the first selected.
    pub fn new(catalog: &Catalog) -> Self {
        Self {
            results: catalog.search(""),
            ..Self::default()
        }
    }

    /// Sets the search and starts again from the first match.
    pub fn set_query(&mut self, catalog: &Catalog, query: String) {
        self.results = catalog.search(&query);
        self.query = query;
        self.selected = 0;
        self.first = 0;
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

    /// Moves the selection by `delta` rows, keeping it among the results and in view of `rows`.
    pub fn move_by(&mut self, delta: isize, rows: usize) {
        let Some(last) = self.results.len().checked_sub(1) else {
            return;
        };
        self.selected = self.selected.saturating_add_signed(delta).min(last);
        self.keep_in_view(rows);
    }

    /// Moves the view by `delta` rows, as a finger drags the list, keeping it among the results;
    /// the selection follows where it would leave the view of `rows`.
    pub fn scroll_by(&mut self, delta: isize, rows: usize) {
        let Some(last) = self.results.len().checked_sub(1) else {
            return;
        };
        let rows = rows.max(1);
        let last_first = self.results.len().saturating_sub(rows);
        self.first = self.first.saturating_add_signed(delta).min(last_first);
        let last_in_view = (self.first + rows - 1).min(last);
        self.selected = self.selected.clamp(self.first, last_in_view);
    }

    /// Selects row `row` of those in view, if there is a song there.
    pub fn select_in_view(&mut self, row: usize) -> bool {
        let index = self.first + row;
        if index < self.results.len() {
            self.selected = index;
            true
        } else {
            false
        }
    }

    fn keep_in_view(&mut self, rows: usize) {
        let rows = rows.max(1);
        if self.selected < self.first {
            self.first = self.selected;
        } else if self.selected >= self.first + rows {
            self.first = self.selected + 1 - rows;
        }
    }

    /// The selected song, as an index into [`Catalog::songs`].
    pub fn selected_song(&self) -> Option<usize> {
        self.results.get(self.selected).copied()
    }

    /// The rows in view, and which of them is selected.
    pub fn rows(&self, catalog: &Catalog, rows: usize) -> (Vec<BrowserRow>, Option<usize>) {
        let shown: Vec<BrowserRow> = self
            .results
            .iter()
            .skip(self.first)
            .take(rows)
            .map(|&i| {
                let song = &catalog.songs[i];
                let package = &catalog.packages[song.package].manifest.package.name;
                BrowserRow {
                    title: song.title.clone(),
                    detail: match &song.artist {
                        Some(artist) => format!("{artist}  ·  {package}"),
                        None => package.clone(),
                    },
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

    fn browser(results: usize) -> Browser {
        Browser {
            results: (0..results).collect(),
            ..Browser::default()
        }
    }

    #[test]
    fn moving_keeps_the_selection_in_the_list_and_in_view() {
        let mut b = browser(20);
        b.move_by(-1, 5);
        assert_eq!((b.selected, b.first), (0, 0));
        b.move_by(6, 5);
        assert_eq!((b.selected, b.first), (6, 2), "scrolled to show it");
        b.move_by(100, 5);
        assert_eq!((b.selected, b.first), (19, 15));
        b.move_by(-17, 5);
        assert_eq!((b.selected, b.first), (2, 2));
        assert!(b.select_in_view(4));
        assert_eq!(b.selected_song(), Some(6));
        assert!(!browser(3).select_in_view(3));
    }

    #[test]
    fn a_drag_moves_the_view_and_the_selection_stays_in_it() {
        let mut b = browser(20);
        b.scroll_by(3, 5);
        assert_eq!(
            (b.first, b.selected),
            (3, 3),
            "the selection follows the top"
        );
        b.selected = 5;
        b.scroll_by(1, 5);
        assert_eq!((b.first, b.selected), (4, 5), "in view, it stays");
        b.scroll_by(100, 5);
        assert_eq!((b.first, b.selected), (15, 15));
        b.scroll_by(-100, 5);
        assert_eq!((b.first, b.selected), (0, 4), "the bottom row of the view");
        let mut short = browser(3);
        short.scroll_by(2, 5);
        assert_eq!(
            (short.first, short.selected),
            (0, 0),
            "a list shorter than the view"
        );
        browser(0).scroll_by(1, 5);
    }

    #[test]
    fn an_empty_list_has_no_selection() {
        let mut b = browser(0);
        b.move_by(3, 5);
        assert_eq!(b.selected_song(), None);
    }
}
