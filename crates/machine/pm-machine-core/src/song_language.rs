//! The list the song list's language chip opens, to show only the songs in one language: every
//! language first, then each language the songs are in, most songs first. Ctrl+Up and Ctrl+Down step
//! through the same languages without opening it.

use pm_display::ChoiceList;

use crate::words::{say, say_hint, say_with};

/// The song languages' list, while it is open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SongLanguageList {
    /// The languages the songs are in, with how many songs, as [`pm_pkg::Catalog::languages`].
    languages: Vec<(String, usize)>,
    /// The line the arrows are on.
    selected: usize,
    /// The line chosen now.
    current: usize,
}

impl SongLanguageList {
    /// The list of `languages`, on the line of `chosen`: the first, every language, when it is
    /// `None` or not among them.
    pub fn new(languages: Vec<(String, usize)>, chosen: Option<&str>) -> Self {
        let current = chosen
            .and_then(|c| languages.iter().position(|(tag, _)| tag == c))
            .map_or(0, |i| i + 1);
        Self {
            languages,
            selected: current,
            current,
        }
    }

    /// Moves the selection by `delta` lines, stopping at the ends.
    pub fn move_by(&mut self, delta: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(self.languages.len());
    }

    /// The line the arrows are on.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// What line `line` chooses: `Some(None)` for every language, `Some(Some(tag))` for one.
    pub fn choice(&self, line: usize) -> Option<Option<String>> {
        match line {
            0 => Some(None),
            n => self.languages.get(n - 1).map(|(tag, _)| Some(tag.clone())),
        }
    }

    /// The list as the screen draws it: each language named in the app's language, with how many
    /// songs are in it.
    pub fn view(&self) -> ChoiceList {
        let any = say("song-language-any");
        ChoiceList {
            qr: None,
            picture: None,
            beside: None,
            headings: Vec::new(),
            marked: Vec::new(),
            title: say("song-language-title"),
            items: std::iter::once(any)
                .chain(self.languages.iter().map(|(tag, count)| {
                    say_with(
                        "song-language-count",
                        &[
                            ("language", language_name(tag).into()),
                            ("count", (*count).into()),
                        ],
                    )
                }))
                .collect(),
            selected: self.selected,
            current: Some(self.current),
            hint: say_hint("list-hint", "list-hint-touch"),
            separators: Vec::new(),
        }
    }
}

/// The languages the catalogs name, by their keys: a song in any other is shown by its tag.
const NAMED: &[&str] = &[
    "song-language-en",
    "song-language-pt",
    "song-language-es",
    "song-language-fr",
    "song-language-de",
    "song-language-it",
    "song-language-nl",
    "song-language-sv",
    "song-language-no",
    "song-language-da",
    "song-language-fi",
    "song-language-pl",
    "song-language-cs",
    "song-language-hu",
    "song-language-ro",
    "song-language-ru",
    "song-language-uk",
    "song-language-el",
    "song-language-tr",
    "song-language-he",
    "song-language-ar",
    "song-language-hi",
    "song-language-ja",
    "song-language-ko",
    "song-language-zh",
    "song-language-id",
    "song-language-la",
];

/// A song language's name, in the app's language: `Portuguese` for `pt` in English. A language
/// the catalogs do not name is shown by its tag, in capitals.
pub fn language_name(tag: &str) -> String {
    let key = format!("song-language-{tag}");
    match NAMED.iter().find(|k| **k == key) {
        Some(key) => say(key),
        None => tag.to_uppercase(),
    }
}

/// What the language chip says: the language chosen, or that every one shows.
pub fn chip_label(chosen: Option<&str>) -> String {
    match chosen {
        Some(tag) => say_with(
            "song-language-chip",
            &[("language", language_name(tag).into())],
        ),
        None => say("song-language-chip-any"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn languages() -> Vec<(String, usize)> {
        vec![("pt".into(), 3), ("en".into(), 1)]
    }

    #[test]
    fn the_list_opens_on_the_choice_and_chooses_by_line() {
        let list = SongLanguageList::new(languages(), None);
        assert_eq!(list.selected(), 0);
        assert_eq!(SongLanguageList::new(languages(), Some("en")).selected(), 2);
        assert_eq!(SongLanguageList::new(languages(), Some("fr")).selected(), 0);
        assert_eq!(list.choice(0), Some(None));
        assert_eq!(list.choice(1), Some(Some("pt".into())));
        assert_eq!(list.choice(3), None);
        let mut list = list;
        list.move_by(9);
        assert_eq!(list.selected(), 2);
        list.move_by(-9);
        assert_eq!(list.selected(), 0);
        assert_eq!(list.view().items.len(), 3);
    }

    #[test]
    fn a_language_is_named_or_shown_by_its_tag() {
        assert_eq!(
            crate::words::messages(sm_locale::Locale::English).msg("song-language-pt"),
            "Portuguese"
        );
        assert_eq!(language_name("xq"), "XQ");
    }
}
