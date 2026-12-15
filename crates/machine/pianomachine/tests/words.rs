//! The catalog against the sources that speak from it: every key asked for is in it, and nothing in
//! it is left unused. Here rather than in `pm-machine-core`, whose catalog it is, because the keys
//! are asked for in both crates' sources and this crate sees both.

use pm_machine_core::words::messages;
use sm_locale::Locale;

/// The prefixes every key of the catalog starts with.
const PREFIXES: &[&str] = &[
    "keys-",
    "songs-",
    "folder-",
    "open-",
    "status-",
    "tag-",
    "parts-",
    "lanes-",
    "notice-",
    "language-",
    "song-language-",
    "song-folder-",
    "library-",
    "song-packages-",
    "list-",
    "audio-",
    "bank-",
    "fetch-",
    "midi-",
    "views-",
    "settings-",
    "favorites-",
    "pick-",
    "share-",
    "scan-",
    "update-",
    "api-",
    "remote-",
];

/// The keys the sources ask for: every quoted piece that starts with one of [`PREFIXES`].
fn asked() -> Vec<&'static str> {
    let sources = [
        // This crate's.
        include_str!("../src/lib.rs"),
        include_str!("../src/bank.rs"),
        include_str!("../src/library_list.rs"),
        include_str!("../src/machine.rs"),
        include_str!("../src/views_menu.rs"),
        // `pm-machine-core`'s.
        include_str!("../../pm-machine-core/src/api_card.rs"),
        include_str!("../../pm-machine-core/src/audio.rs"),
        include_str!("../../pm-machine-core/src/backup.rs"),
        include_str!("../../pm-machine-core/src/bank.rs"),
        include_str!("../../pm-machine-core/src/favorites_menu.rs"),
        include_str!("../../pm-machine-core/src/fetch.rs"),
        include_str!("../../pm-machine-core/src/folders.rs"),
        include_str!("../../pm-machine-core/src/language.rs"),
        include_str!("../../pm-machine-core/src/library.rs"),
        include_str!("../../pm-machine-core/src/library_list.rs"),
        include_str!("../../pm-machine-core/src/midi.rs"),
        include_str!("../../pm-machine-core/src/opened.rs"),
        include_str!("../../pm-machine-core/src/pick.rs"),
        include_str!("../../pm-machine-core/src/practice.rs"),
        include_str!("../../pm-machine-core/src/prepared.rs"),
        include_str!("../../pm-machine-core/src/remote/client.rs"),
        include_str!("../../pm-machine-core/src/remote/connect.rs"),
        include_str!("../../pm-machine-core/src/remote/frame.rs"),
        include_str!("../../pm-machine-core/src/remote/mod.rs"),
        include_str!("../../pm-machine-core/src/remote/panels.rs"),
        include_str!("../../pm-machine-core/src/remote/songs.rs"),
        include_str!("../../pm-machine-core/src/remote/stage.rs"),
        include_str!("../../pm-machine-core/src/scan.rs"),
        include_str!("../../pm-machine-core/src/song_folder.rs"),
        include_str!("../../pm-machine-core/src/song_language.rs"),
        include_str!("../../pm-machine-core/src/song_filter.rs"),
        include_str!("../../pm-machine-core/src/song_list.rs"),
        include_str!("../../pm-machine-core/src/song_lists.rs"),
        include_str!("../../pm-machine-core/src/updates.rs"),
    ];
    sources
        .iter()
        .flat_map(|source| source.split('"'))
        .filter(|piece| {
            PREFIXES.iter().any(|p| piece.starts_with(p))
                && piece.chars().all(|c| c.is_ascii_lowercase() || c == '-')
                // A prefix the code tests for, such as `keys-key-`, names no message.
                && !piece.ends_with('-')
        })
        .collect()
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

/// A plural's `[one]` says its number rather than a written 1: Portuguese and French take 0 as
/// `one` too, where "1 música" would be said for none.
#[test]
fn a_plurals_one_says_its_number() {
    let catalogs = [
        (
            "pm-machine-core en",
            include_str!("../../pm-machine-core/i18n/en.ftl"),
        ),
        (
            "pm-machine-core pt-BR",
            include_str!("../../pm-machine-core/i18n/pt-BR.ftl"),
        ),
        (
            "pm-display en",
            include_str!("../../../playback/pm-display/i18n/en.ftl"),
        ),
        (
            "pm-display pt-BR",
            include_str!("../../../playback/pm-display/i18n/pt-BR.ftl"),
        ),
        (
            "pm-curation en",
            include_str!("../../../song/pm-curation/i18n/en.ftl"),
        ),
        (
            "pm-curation pt-BR",
            include_str!("../../../song/pm-curation/i18n/pt-BR.ftl"),
        ),
    ];
    let written: Vec<String> = catalogs
        .iter()
        .flat_map(|(name, text)| {
            text.lines().enumerate().filter_map(move |(i, line)| {
                let rest = line
                    .trim_start()
                    .trim_start_matches('*')
                    .strip_prefix("[one]")?;
                rest.trim_start()
                    .starts_with("1 ")
                    .then(|| format!("{name}:{}: {}", i + 1, line.trim()))
            })
        })
        .collect();
    assert!(
        written.is_empty(),
        "a written 1 in a plural's one: {written:#?}"
    );
}
