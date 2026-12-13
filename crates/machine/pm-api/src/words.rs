//! What the admin page says: its Fluent catalogs, one per locale, beside the code that says the
//! words, as the app's and the Package Builder's are. The page speaks the app's language
//! ([`crate::dto::AppDto::locale`]): it belongs to whoever sits at the app, as the app's does.
//!
//! **Every word is a key here, and the script says none of its own**: `static/admin.js` asks for
//! each with `t("key")`, and the tests below find every key it and the page's document ask for,
//! and fail on one the catalog lacks or one nothing asks for.

use sm_locale::{Catalog, Catalogs, Locale};

/// The page's words, compiled in so a build cannot travel without them.
static CATALOGS: Catalogs = Catalogs::new(
    "pm-api",
    &[
        (Locale::English, include_str!("../i18n/en.ftl")),
        (
            Locale::BrazilianPortuguese,
            include_str!("../i18n/pt-BR.ftl"),
        ),
    ],
);

/// The page's messages for one locale, parsed once.
#[must_use]
pub fn messages(locale: Locale) -> &'static Catalog {
    CATALOGS.get(locale)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::error::ApiError;

    /// Every key the page asks for: each `t("key")` in its script, each `data-t="key"` in its
    /// document, and one for each refusal's code, which the script says by its code
    /// (`"error-" + code`).
    fn asked() -> BTreeSet<String> {
        let mut keys = BTreeSet::new();
        for (source, opening) in [
            (include_str!("../static/admin.js"), "t(\""),
            (include_str!("../static/admin.html"), "data-t=\""),
        ] {
            for (at, _) in source.match_indices(opening) {
                // `t(` alone, not the end of another name (`act(`, `split(`).
                let before = source[..at].chars().next_back();
                if before.is_some_and(|c| c.is_alphanumeric() || "_$.".contains(c)) {
                    continue;
                }
                let rest = &source[at + opening.len()..];
                if let Some(end) = rest.find('"') {
                    keys.insert(rest[..end].to_owned());
                }
            }
        }
        for code in ApiError::CODES {
            keys.insert(format!("error-{}", code.replace('_', "-")));
        }
        keys
    }

    #[test]
    fn every_catalog_holds_exactly_the_english_keys() {
        if let Err(fault) = sm_locale::check_catalogs(messages) {
            panic!("{fault}");
        }
    }

    #[test]
    fn every_key_the_page_says_is_in_the_catalog() {
        let english = messages(Locale::English);
        let asked = asked();
        assert!(
            asked.len() > 40,
            "only {} keys found: {asked:?}",
            asked.len()
        );
        let missing: Vec<&String> = asked
            .iter()
            .filter(|key| !english.keys().contains(*key))
            .collect();
        assert!(
            missing.is_empty(),
            "keys said but not in en.ftl: {missing:?}"
        );
    }

    #[test]
    fn no_message_is_left_unused() {
        let asked = asked();
        for key in messages(Locale::English).keys() {
            assert!(
                asked.contains(key),
                "`{key}` is in the catalog and nothing asks for it"
            );
        }
    }
}
