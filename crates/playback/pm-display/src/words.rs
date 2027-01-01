//! What the screen says: its Fluent catalogs, one per locale.
//!
//! **Beside the code that draws the words**, as `km-display` keeps its own: a rename that orphans a
//! key is caught here rather than found on somebody's screen. Sentences the app resolves for
//! itself (the title, the status, the notices, the keys sheet's lines and a list's lines) arrive
//! already worded, from the app's own catalog; this crate words only what it draws on its own.
//!
//! The locale rides on each frame ([`crate::Overlay::locale`], [`crate::BrowserView::locale`],
//! [`crate::HelpSheet::locale`]), so a language chosen in the app shows on the next frame.

use sm_locale::{Catalog, Catalogs, Locale};

/// The screen's own words, compiled in so a build cannot travel without them.
static CATALOGS: Catalogs = Catalogs::new(
    "pm-display",
    &[
        (Locale::English, include_str!("../i18n/en.ftl")),
        (
            Locale::BrazilianPortuguese,
            include_str!("../i18n/pt-BR.ftl"),
        ),
    ],
);

/// The screen's messages for one locale, parsed once.
#[must_use]
pub fn messages(locale: Locale) -> &'static Catalog {
    CATALOGS.get(locale)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The prefixes every key of this crate starts with.
    const PREFIXES: &[&str] = &[
        "screen-",
        "frame-",
        "panel-",
        "parts-",
        "lanes-",
        "scheme-",
        "drum-",
        "help-",
        "browser-",
        "font-",
        "menu-",
        "licenses-",
        "sheet-",
    ];

    /// The keys the source asks for: every quoted piece that starts with one of [`PREFIXES`].
    fn asked() -> Vec<&'static str> {
        let sources = [
            include_str!("browser.rs"),
            include_str!("color.rs"),
            include_str!("color_guide.rs"),
            include_str!("controls.rs"),
            include_str!("lanes.rs"),
            include_str!("layout.rs"),
            include_str!("licenses.rs"),
            include_str!("frame.rs"),
            include_str!("help.rs"),
            include_str!("menu.rs"),
            include_str!("panels.rs"),
            include_str!("parts.rs"),
            include_str!("screen.rs"),
            include_str!("sheet.rs"),
            include_str!("staff_roll.rs"),
            include_str!("text.rs"),
            include_str!("view.rs"),
        ];
        sources
            .iter()
            .flat_map(|source| source.split('"'))
            .filter(|piece| {
                PREFIXES.iter().any(|p| piece.starts_with(p))
                    && piece.chars().all(|c| c.is_ascii_lowercase() || c == '-')
            })
            .collect()
    }

    #[test]
    fn every_catalog_holds_exactly_the_english_keys() {
        if let Err(fault) = sm_locale::check_catalogs(messages) {
            panic!("{fault}");
        }
    }

    #[test]
    fn every_key_the_screen_asks_for_is_in_the_catalog() {
        let english = messages(Locale::English);
        let asked = asked();
        assert!(asked.len() > 40, "only {} keys found", asked.len());
        for key in asked {
            assert!(english.keys().contains(key), "no message called `{key}`");
        }
    }

    #[test]
    fn no_message_is_left_unused() {
        // A key nothing asks for is a leftover from a rename, waiting to be translated for nothing.
        let asked = asked();
        for key in messages(Locale::English).keys() {
            assert!(
                asked.contains(&key.as_str()),
                "`{key}` is in the catalog and nothing asks for it"
            );
        }
    }
}
