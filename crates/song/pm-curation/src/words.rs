//! The Package Builder's words: its Fluent catalogs, and a sentence not yet put into a language.
//!
//! **Here rather than in the tool**, as KaraokeMachine keeps them in `km-curation`: the database,
//! the scan and the package writer say things of their own (a refusal, a step, why a file could not
//! be read), and a message lives in the crate whose code says it.

use std::fmt;

use sm_locale::{Catalog, Catalogs, Locale};

static CATALOGS: Catalogs = Catalogs::new(
    "pm-package-builder",
    &[
        (Locale::English, include_str!("../i18n/en.ftl")),
        (
            Locale::BrazilianPortuguese,
            include_str!("../i18n/pt-BR.ftl"),
        ),
    ],
);

/// The catalog of `locale`.
#[must_use]
pub fn messages(locale: Locale) -> &'static Catalog {
    CATALOGS.get(locale)
}

/// A sentence by its key and its values, said in whichever language the page asking speaks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    /// The message's key.
    pub key: &'static str,
    /// Its values, by name.
    pub args: Vec<(&'static str, String)>,
}

impl Said {
    /// The message `key`, with no values.
    #[must_use]
    pub fn new(key: &'static str) -> Self {
        Self {
            key,
            args: Vec::new(),
        }
    }

    /// With the value `name`.
    #[must_use]
    pub fn with(mut self, name: &'static str, value: impl ToString) -> Self {
        self.args.push((name, value.to_string()));
        self
    }

    /// Said in `catalog`'s language. A value that reads as a number is passed as one, so a plural
    /// can choose by it.
    #[must_use]
    pub fn in_catalog(&self, catalog: &Catalog) -> String {
        let args: Vec<(&str, sm_locale::FluentValue<'_>)> = self
            .args
            .iter()
            .map(|(name, value)| {
                let value = value
                    .parse::<i64>()
                    .map_or_else(|_| value.as_str().into(), sm_locale::FluentValue::from);
                (*name, value)
            })
            .collect();
        catalog.msg_with(self.key, &args).into_owned()
    }
}

impl fmt::Display for Said {
    /// In English, for a log and a test.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.in_catalog(messages(Locale::English)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sentence_is_said_in_either_language_and_chooses_its_plural() {
        let one = Said::new("said-tagged").with("count", 1);
        let many = Said::new("said-tagged").with("count", 3);
        assert_eq!(one.to_string(), "Tagged 1 song.");
        assert_eq!(many.to_string(), "Tagged 3 songs.");
        let pt = many.in_catalog(messages(Locale::BrazilianPortuguese));
        assert!(!pt.contains('⟦') && pt.contains('3'), "{pt}");
    }

    #[test]
    fn every_catalog_holds_exactly_the_english_keys() {
        if let Err(fault) = sm_locale::check_catalogs(messages) {
            panic!("{fault}");
        }
    }
}
