//! The list Ctrl+L opens on either screen, to choose the language the app speaks: the system's,
//! then each language with a catalog, by its own name.

use pm_display::ChoiceList;
use sm_locale::Locale;

use crate::words::{say, say_hint, say_with, system_locale};

/// The language list, while it is open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageList {
    /// The line the arrows are on.
    selected: usize,
    /// The line chosen now.
    current: usize,
}

impl LanguageList {
    /// The list, on the line the setting `chosen` matches: the system's when it is unset.
    pub fn new(chosen: Option<&str>) -> Self {
        let current = chosen
            .and_then(Locale::best_match)
            .and_then(|locale| Locale::ALL.iter().position(|l| *l == locale))
            .map_or(0, |i| i + 1);
        Self {
            selected: current,
            current,
        }
    }

    /// How many lines the list has.
    fn lines() -> usize {
        Locale::ALL.len() + 1
    }

    /// Moves the selection by `delta` lines, stopping at the ends.
    pub fn move_by(&mut self, delta: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(Self::lines() - 1);
    }

    /// The line the arrows are on.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// What line `line` chooses: `Some(None)` for the system's language, `Some(Some(locale))` for
    /// one of them.
    pub fn choice(line: usize) -> Option<Option<Locale>> {
        match line {
            0 => Some(None),
            n => Locale::ALL.get(n - 1).copied().map(Some),
        }
    }

    /// The list as the screen draws it. Each language is named in itself, so the person who would
    /// choose it can read it whatever the app speaks now.
    pub fn view(&self) -> ChoiceList {
        let system = say_with(
            "language-system",
            &[("language", system_locale().endonym().into())],
        );
        ChoiceList {
            qr: None,
            picture: None,
            beside: None,
            headings: Vec::new(),
            marked: Vec::new(),
            title: say("language-title"),
            items: std::iter::once(system)
                .chain(Locale::ALL.iter().map(|l| l.endonym().to_owned()))
                .collect(),
            selected: self.selected,
            current: Some(self.current),
            hint: say_hint("list-hint", "list-hint-touch"),
            separators: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_opens_on_the_setting_and_chooses_by_line() {
        assert_eq!(LanguageList::new(None).selected(), 0, "the system's");
        assert_eq!(LanguageList::new(Some("pt-BR")).selected(), 2);
        assert_eq!(
            LanguageList::new(Some("xx")).selected(),
            0,
            "unknown reads as unset"
        );
        assert_eq!(LanguageList::choice(0), Some(None));
        assert_eq!(LanguageList::choice(1), Some(Some(Locale::English)));
        assert_eq!(
            LanguageList::choice(2),
            Some(Some(Locale::BrazilianPortuguese))
        );
        assert_eq!(LanguageList::choice(3), None);
        let mut list = LanguageList::new(None);
        list.move_by(-1);
        assert_eq!(list.selected(), 0);
        list.move_by(9);
        assert_eq!(list.selected(), 2);
        assert_eq!(list.view().items.len(), 3);
        assert_eq!(list.view().items[2], "Português (Brasil)");
    }
}
