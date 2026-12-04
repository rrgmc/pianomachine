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
//!
//! **The General MIDI instrument names are said in the app's language, or kept in their original
//! English** (`display.translate_instruments` in `settings.json`, switched with Ctrl+Shift+L):
//! many players know the instruments by their English names whatever language they read.
//! [`instrument_name`] says a part's name so, when the name is one `pm-song` gave.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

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

/// The General MIDI instrument names, as `pm-song` gives them and translated.
static INSTRUMENTS: Catalogs = Catalogs::new(
    "pianomachine instruments",
    &[
        (Locale::English, include_str!("../i18n/instruments/en.ftl")),
        (
            Locale::BrazilianPortuguese,
            include_str!("../i18n/instruments/pt-BR.ftl"),
        ),
    ],
);

/// The language spoken now, as its index in [`Locale::ALL`].
static NOW: AtomicU8 = AtomicU8::new(0);

/// Whether the instrument names are said in the app's language rather than in English.
static TRANSLATE_INSTRUMENTS: AtomicBool = AtomicBool::new(true);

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

/// Says the instrument names in the app's language from now on (`true`), or in their original
/// English.
pub fn set_translate_instruments(translate: bool) {
    TRANSLATE_INSTRUMENTS.store(translate, Ordering::Relaxed);
}

/// The language the instrument names are said in now.
#[must_use]
pub fn instrument_locale() -> Locale {
    if TRANSLATE_INSTRUMENTS.load(Ordering::Relaxed) {
        locale()
    } else {
        Locale::English
    }
}

/// The instrument names of one locale, parsed once.
#[must_use]
pub fn instruments(locale: Locale) -> &'static Catalog {
    INSTRUMENTS.get(locale)
}

/// A part's name as the screen shows it: a General MIDI name `pm-song` gave (`Electric Bass
/// (pick)`, `Drums`, with the ` 2` that tells a second one apart) in the instrument names'
/// language; any other name, such as one a curator wrote, as it is.
#[must_use]
pub fn instrument_name(name: &str) -> String {
    instrument_name_in(name, instruments(instrument_locale()))
}

/// [`instrument_name`], in `catalog`.
fn instrument_name_in(name: &str, catalog: &Catalog) -> String {
    let id_of = |base: &str| -> Option<String> {
        if base == "Drums" {
            return Some("gm-drums".to_owned());
        }
        pm_song::GM_PROGRAMS
            .iter()
            .position(|n| *n == base)
            .map(|program| format!("gm-{program}"))
    };
    if let Some(id) = id_of(name) {
        return catalog.msg(&id).into_owned();
    }
    // A repeated name, numbered from its second: the number is not part of the instrument.
    if let Some((base, number)) = name.rsplit_once(' ')
        && number.parse::<u8>().is_ok_and(|n| n >= 2)
        && let Some(id) = id_of(base)
    {
        return format!("{} {number}", catalog.msg(&id));
    }
    name.to_owned()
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

/// Whether the app's hints name the keys that do things. A phone or a tablet has no keys to name,
/// so there the hints say what a finger does instead: see [`say_hint`].
const KEYS_TO_NAME: bool = !cfg!(any(target_os = "android", target_os = "ios"));

/// A hint, as the screen in front of the person wants it: `keys`, which names the keys that do
/// things, or `touch` where there are no keys to name. Both messages are written out at each
/// call, so the catalog tests see them whichever one this build says.
#[must_use]
pub fn say_hint(keys: &str, touch: &str) -> String {
    say(if KEYS_TO_NAME { keys } else { touch })
}

/// [`say_hint`] with the message's values.
#[must_use]
pub fn say_hint_with(keys: &str, touch: &str, args: &[(&str, FluentValue<'_>)]) -> String {
    say_with(if KEYS_TO_NAME { keys } else { touch }, args)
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
        "columns-",
        "notice-",
        "language-",
        "song-language-",
        "song-folder-",
        "list-",
        "audio-",
        "bank-",
        "fetch-",
        "midi-",
        "views-",
        "settings-",
        "favorites-",
        "pick-",
    ];

    /// The keys the source asks for: every quoted piece that starts with one of [`PREFIXES`].
    fn asked() -> Vec<&'static str> {
        let sources = [
            include_str!("lib.rs"),
            include_str!("audio.rs"),
            include_str!("bank.rs"),
            include_str!("fetch.rs"),
            include_str!("language.rs"),
            include_str!("midi.rs"),
            include_str!("opened.rs"),
            include_str!("practice.rs"),
            include_str!("song_folder.rs"),
            include_str!("song_language.rs"),
            include_str!("views_menu.rs"),
            include_str!("favorites_menu.rs"),
            include_str!("backup.rs"),
            include_str!("pick.rs"),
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
        if let Err(fault) = pm_locale::check_catalogs(instruments) {
            panic!("{fault}");
        }
    }

    #[test]
    fn the_english_instrument_names_are_pm_songs() {
        let english = instruments(Locale::English);
        assert_eq!(english.keys().len(), 129, "128 programs and the drums");
        for (program, name) in pm_song::GM_PROGRAMS.iter().enumerate() {
            assert_eq!(english.msg(&format!("gm-{program}")), *name);
        }
        assert_eq!(english.msg("gm-drums"), "Drums");
    }

    #[test]
    fn only_a_general_midi_name_is_translated_and_its_number_kept() {
        let pt = instruments(Locale::BrazilianPortuguese);
        assert_eq!(
            instrument_name_in("Electric Bass (pick)", pt),
            "Baixo elétrico (palheta)"
        );
        assert_eq!(
            instrument_name_in("Electric Bass (pick) 2", pt),
            "Baixo elétrico (palheta) 2"
        );
        assert_eq!(instrument_name_in("Drums", pt), "Bateria");
        assert_eq!(instrument_name_in("Drums 3", pt), "Bateria 3");
        assert_eq!(
            instrument_name_in("Electric Piano 1", pt),
            "Piano elétrico 1"
        );
        assert_eq!(
            instrument_name_in("Melody", pt),
            "Melody",
            "a curator's name"
        );
        assert_eq!(
            instrument_name_in("Trumpet 1", pt),
            "Trumpet 1",
            "no first number"
        );
        assert_eq!(instrument_name_in("", pt), "");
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
