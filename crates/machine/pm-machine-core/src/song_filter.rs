//! The list the song list's Packages chip, or its Favorites chip, opens: what the song list shows
//! when the packages, or the favorites folders, would crowd it as a chip each. Picking a line
//! shows that package's songs, or that folder's, as its own chip would.

use pm_display::{ChoiceList, SongFilter};

use crate::words::{say, say_hint};

/// What the list picks among.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    /// The packages, a [`SongFilter::Package`] each.
    Packages,
    /// The favorites folders, a [`SongFilter::Favorites`] each.
    Favorites,
}

/// The packages' or the favorites folders' list, while it is open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilterList {
    group: Group,
    /// Their names, in the order their chips would have.
    names: Vec<String>,
    /// The line the arrows are on.
    selected: usize,
    /// The line chosen now, if the filter is one of them.
    current: Option<usize>,
}

impl FilterList {
    /// The list of `names` in `group`, on the line `filter` chooses, else the first.
    pub fn new(group: Group, names: Vec<String>, filter: SongFilter) -> Self {
        let current = match (group, filter) {
            (Group::Packages, SongFilter::Package(i))
            | (Group::Favorites, SongFilter::Favorites(i))
                if i < names.len() =>
            {
                Some(i)
            }
            _ => None,
        };
        Self {
            group,
            names,
            selected: current.unwrap_or(0),
            current,
        }
    }

    /// Moves the selection by `delta` lines, stopping at the ends.
    pub fn move_by(&mut self, delta: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(self.names.len().saturating_sub(1));
    }

    /// The line the arrows are on.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// The filter line `line` chooses, if there is such a line.
    pub fn choice(&self, line: usize) -> Option<SongFilter> {
        (line < self.names.len()).then_some(match self.group {
            Group::Packages => SongFilter::Package(line),
            Group::Favorites => SongFilter::Favorites(line),
        })
    }

    /// The list as the screen draws it.
    pub fn view(&self) -> ChoiceList {
        ChoiceList {
            qr: None,
            picture: None,
            beside: None,
            title: say(match self.group {
                Group::Packages => "song-packages-title",
                Group::Favorites => "favorites-title",
            }),
            items: self.names.clone(),
            selected: self.selected,
            current: self.current,
            marked: Vec::new(),
            hint: say_hint("list-hint", "list-hint-touch"),
            separators: Vec::new(),
            headings: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names() -> Vec<String> {
        vec!["Demo".into(), "Bach".into(), "Recital".into()]
    }

    #[test]
    fn the_list_opens_on_the_filter_chosen_and_picks_by_line() {
        let list = FilterList::new(Group::Packages, names(), SongFilter::Package(1));
        assert_eq!(list.selected(), 1);
        assert_eq!(list.view().current, Some(1));
        assert_eq!(list.choice(2), Some(SongFilter::Package(2)));
        assert_eq!(list.choice(3), None);

        let mut list = FilterList::new(Group::Favorites, names(), SongFilter::Package(1));
        assert_eq!(list.selected(), 0, "a package is not a folder");
        assert_eq!(list.view().current, None);
        assert_eq!(list.choice(1), Some(SongFilter::Favorites(1)));
        list.move_by(9);
        assert_eq!(list.selected(), 2);
        list.move_by(-9);
        assert_eq!(list.selected(), 0);
        assert_eq!(list.view().items, names());
    }
}
