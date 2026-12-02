//! What the app says: its Fluent catalogs, the language it speaks now, and the system's.
//!
//! **One language for the whole window, held here rather than threaded through every module.**
//! The app has one person in front of it and one locale at a time, and the sentences it says come
//! from all over it (the MIDI choices, the sound device, the practice aids), so a call to
//! [`say`] reads the locale set last. `pm-display` stays stateless: the locale rides on each
//! frame it is handed, as `km-display`'s does.
//!
//! **Which language** is the one chosen in the app (`locale` in `settings.json`), else the
//! system's first preferred one that has a catalog, else English. Choosing takes effect on the
//! next frame; a sentence already said, such as a notice on screen, stays as it was said.

use std::sync::atomic::{AtomicU8, Ordering};

use pm_locale::{Catalog, Catalogs, FluentValue, Locale};

/// The app's own words, compiled in so a build cannot travel without them.
static CATALOGS: Catalogs = Catalogs::new(
    "pianomachine",
    &[
        (Locale::English, include_str!("../i18n/en.ftl")),
        (
            Locale::BrazilianPortuguese,
            include_str!("../i18n/pt-BR.ftl"),
        ),
    ],
);

/// The language spoken now, as its index in [`Locale::ALL`].
static NOW: AtomicU8 = AtomicU8::new(0);

/// The app's messages for one locale, parsed once.
#[must_use]
pub fn messages(locale: Locale) -> &'static Catalog {
    CATALOGS.get(locale)
}

/// Speaks `locale` from now on.
pub fn set_locale(locale: Locale) {
    let index = Locale::ALL.iter().position(|l| *l == locale).unwrap_or(0);
    NOW.store(u8::try_from(index).unwrap_or(0), Ordering::Relaxed);
}

/// The language spoken now.
#[must_use]
pub fn locale() -> Locale {
    Locale::ALL
        .get(usize::from(NOW.load(Ordering::Relaxed)))
        .copied()
        .unwrap_or_default()
}

/// The message `id`, in the language spoken now.
#[must_use]
pub fn say(id: &str) -> String {
    messages(locale()).msg(id).into_owned()
}

/// The message `id` with its values, in the language spoken now. A number passed as one lets a
/// plural choose by it.
#[must_use]
pub fn say_with(id: &str, args: &[(&str, FluentValue<'_>)]) -> String {
    messages(locale()).msg_with(id, args).into_owned()
}

/// The language a `locale` setting asks for: the tag's nearest catalog, else the system's, else
/// English. A tag no catalog answers to (a typo, or one a later version wrote) reads as unset, as
/// a hand-edited file cannot stop the app starting.
#[must_use]
pub fn chosen_or_system(setting: Option<&str>) -> Locale {
    setting
        .and_then(Locale::best_match)
        .unwrap_or_else(system_locale)
}

/// The system's language: the first of its preferred languages that has a catalog, else English.
#[must_use]
pub fn system_locale() -> Locale {
    preferred_locales()
        .iter()
        .find_map(|tag| Locale::best_match(tag))
        .unwrap_or_default()
}

/// The system's preferred languages, most preferred first, as tags (`pt-BR`, `en`).
///
/// SDL asks the system the same way on every platform the app runs on.
#[expect(
    unsafe_code,
    reason = "SDL_GetPreferredLocales has no safe wrapper in sdl3 0.18.4; the array it returns is \
              read once and freed with SDL_free, as its documentation says"
)]
fn preferred_locales() -> Vec<String> {
    use sdl3::sys::locale::SDL_GetPreferredLocales;
    use std::ffi::CStr;

    let mut count = 0;
    // SAFETY: SDL may be called for this before it is initialized. The result is null or an
    // array of `count` pointers to locales, each with a language (non-null) and a country (maybe
    // null), all in one allocation that SDL_free releases.
    unsafe {
        let list = SDL_GetPreferredLocales(&raw mut count);
        if list.is_null() {
            return Vec::new();
        }
        let mut tags = Vec::new();
        for i in 0..usize::try_from(count).unwrap_or(0) {
            let locale = *list.add(i);
            if locale.is_null() || (*locale).language.is_null() {
                continue;
            }
            let language = CStr::from_ptr((*locale).language).to_string_lossy();
            tags.push(if (*locale).country.is_null() {
                language.into_owned()
            } else {
                let country = CStr::from_ptr((*locale).country).to_string_lossy();
                format!("{language}-{country}")
            });
        }
        sdl3::sys::stdinc::SDL_free(list.cast());
        tags
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The prefixes every key of this crate starts with.
    const PREFIXES: &[&str] = &[
        "keys-",
        "songs-",
        "folder-",
        "open-",
        "status-",
        "tag-",
        "parts-",
        "rolls-",
        "notice-",
        "language-",
        "list-",
        "audio-",
        "bank-",
        "fetch-",
        "midi-",
    ];

    /// The keys the source asks for: every quoted piece that starts with one of [`PREFIXES`].
    fn asked() -> Vec<&'static str> {
        let sources = [
            include_str!("lib.rs"),
            include_str!("audio.rs"),
            include_str!("fetch.rs"),
            include_str!("language.rs"),
            include_str!("midi.rs"),
            include_str!("opened.rs"),
            include_str!("practice.rs"),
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
        if let Err(fault) = pm_locale::check_catalogs(messages) {
            panic!("{fault}");
        }
    }

    #[test]
    fn every_key_the_app_asks_for_is_in_the_catalog() {
        let english = messages(Locale::English);
        let asked = asked();
        assert!(asked.len() > 100, "only {} keys found", asked.len());
        for key in asked {
            assert!(english.keys().contains(key), "no message called `{key}`");
        }
    }

    #[test]
    fn no_message_is_left_unused() {
        let asked = asked();
        for key in messages(Locale::English).keys() {
            assert!(
                asked.contains(&key.as_str()),
                "`{key}` is in the catalog and nothing asks for it"
            );
        }
    }

    #[test]
    fn a_setting_wins_and_an_unknown_one_reads_as_unset() {
        assert_eq!(chosen_or_system(Some("pt-BR")), Locale::BrazilianPortuguese);
        assert_eq!(chosen_or_system(Some("pt")), Locale::BrazilianPortuguese);
        assert_eq!(chosen_or_system(Some("en")), Locale::English);
        assert_eq!(chosen_or_system(Some("xx")), system_locale());
        assert_eq!(chosen_or_system(None), system_locale());
    }
}
