//! The catalog: every song of every package found, held in memory and searched as the player types.
//!
//! Packages are read in place: only their manifests are held. A package that fails to open is
//! named in [`Catalog::problems`] with its reason, and the others load.
//!
//! A folder of loose MIDI and KAR files is read as a package too ([`Package::open_folder`]), so
//! the songs a person points the app at sit in the catalog beside the curated ones.
//!
//! Whether each song plays is found later, by a [`Checker`] that reads every song's MIDI as
//! [`Package::load`] would, away from the catalog so it can run on a thread while the list is
//! already in use; its findings are recorded with [`Catalog::set_checked`]. The checker also works
//! out what a package did not say: how well a song suits playing along, how long it plays and how
//! many parts it has.

use std::path::{Path, PathBuf};

use crate::{EXTENSION, Package, SongEntry};

/// One song as the catalog lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogSong {
    /// Which of [`Catalog::packages`] holds it.
    pub package: usize,
    /// Its number in that package.
    pub number: u32,
    /// Its title.
    pub title: String,
    /// Who performs it.
    pub artist: Option<String>,
    /// How long it plays, in milliseconds.
    pub duration_ms: u32,
    /// How many parts it has.
    pub parts: usize,
    /// The language its lyrics are in, as [`language_of`] reads its entry's tag: `pt` for
    /// `pt-BR`. `None` when the package does not say.
    pub language: Option<String>,
    /// What names it wherever it is: its MIDI file's content hash, or else its package's id and
    /// its number. The song list's Recent and Favorites keep it.
    pub key: String,
    /// How well it suits playing along, 0 to 10: what its package scored it, or what the
    /// [`Checker`] worked out. `None` until it is known.
    pub play: Option<u8>,
    /// How well its words serve singing along, 0 to 10, the same way. `None` when it has no words,
    /// or until it is known.
    pub sing: Option<u8>,
    /// How good a chord sheet of it would be, 0 to 10 ([`pm_song::chord_score`]): always what the
    /// [`Checker`] worked out, as no package says. `None` when it has no chords, or until it is
    /// known.
    pub chords: Option<u8>,
    /// Title and artist, [`fold`]ed, for searching.
    folded: String,
}

impl CatalogSong {
    /// Song `number` of package `package`, titled `title` by `artist`, with no length or parts,
    /// keyed by its package and number.
    #[must_use]
    pub fn new(package: usize, number: u32, title: &str, artist: Option<&str>) -> Self {
        let mut folded = fold(title);
        if let Some(artist) = artist {
            folded.push(' ');
            folded.push_str(&fold(artist));
        }
        Self {
            package,
            number,
            title: title.to_owned(),
            artist: artist.map(str::to_owned),
            duration_ms: 0,
            parts: 0,
            language: None,
            key: format!("{package}#{number}"),
            play: None,
            sing: None,
            chords: None,
            folded,
        }
    }
}

/// Whether a song plays, as far as it has been checked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Playable {
    /// Not checked yet.
    #[default]
    Unchecked,
    /// It loads.
    Yes,
    /// It does not load, for this reason: the one opening it would give.
    No(String),
}

/// Every song found, sorted by title.
#[derive(Debug, Default)]
pub struct Catalog {
    /// The packages, in the order found.
    pub packages: Vec<Package>,
    /// Their songs, sorted by title, then artist.
    pub songs: Vec<CatalogSong>,
    /// Packages and folders that could not be read, each with its reason.
    pub problems: Vec<String>,
    /// Whether each song plays, by index into `songs`; shorter until checked.
    playable: Vec<Playable>,
}

/// What checking one song found: whether it plays, and what its package did not say.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Checked {
    /// Whether it plays.
    pub playable: Playable,
    /// How well it suits playing along, 0 to 10, when the catalog did not already know.
    pub play: Option<u8>,
    /// How well its words serve singing along, 0 to 10; `None` when it has no words, or when the
    /// catalog already knew.
    pub sing: Option<u8>,
    /// How good a chord sheet of it would be, 0 to 10; `None` when it has no chords.
    pub chords: Option<u8>,
    /// How long it plays, in milliseconds, when its package did not say.
    pub duration_ms: Option<u32>,
    /// How many parts it has, when its package did not say.
    pub parts: Option<usize>,
}

/// Checks songs of a catalog by loading each, holding what it needs so it can be sent to a
/// thread: [`Catalog::checker`] makes one.
#[derive(Debug, Clone)]
pub struct Checker {
    packages: Vec<Package>,
    /// Each song's package, number, and whether it still wants a score, in the catalog's order.
    songs: Vec<(usize, u32, bool)>,
}

impl Checker {
    /// Loads every song, in the catalog's order (by title, so the top of the list is known
    /// first), and calls `found` with its index into [`Catalog::songs`] and what it found.
    pub fn run(&self, mut found: impl FnMut(usize, Checked)) {
        for (index, &(package, number, score)) in self.songs.iter().enumerate() {
            let package = &self.packages[package];
            let mut checked = Checked::default();
            match package.read(number) {
                Ok((midi, entry)) => {
                    let mut words = false;
                    checked.playable = match crate::prepare_as(&midi, &entry, package.grouping()) {
                        Ok(loaded) => {
                            words = !loaded.song.lyrics.is_empty();
                            checked.chords = pm_song::chord_score(&loaded.song);
                            if package.folder {
                                checked.duration_ms = Some(
                                    u32::try_from(loaded.song.duration_us / 1000)
                                        .unwrap_or(u32::MAX),
                                );
                            }
                            Playable::Yes
                        }
                        Err(e) => {
                            tracing::info!(
                                package = %package.path.display(),
                                song = number,
                                "unplayable: {e}"
                            );
                            Playable::No(e.to_string())
                        }
                    };
                    if score && checked.playable == Playable::Yes {
                        self.score(package, &entry, &midi, words, &mut checked);
                    }
                }
                Err(e) => {
                    tracing::info!(
                        package = %package.path.display(),
                        song = number,
                        "unplayable: {e}"
                    );
                    checked.playable = Playable::No(e.to_string());
                }
            }
            found(index, checked);
        }
    }

    /// Scores song `entry` of `package`, read as `midi`, into `checked`: how well it suits playing
    /// along and how well its words serve singing along.
    ///
    /// A loose file has no curated parts, so it is scored with the parts the Package Builder would
    /// suggest for it, as the song list scores a file picked on its own; how many those are is the
    /// song's part count, since that is what it plays with.
    fn score(
        &self,
        package: &Package,
        entry: &SongEntry,
        midi: &[u8],
        words: bool,
        checked: &mut Checked,
    ) {
        let entry = if package.folder {
            let Ok(song) = pm_song::Song::from_bytes(midi) else {
                return;
            };
            let mut suggested = crate::spec::suggested_entry(song, entry.title.clone());
            suggested.number = entry.number;
            checked.parts = Some(suggested.parts.len());
            std::borrow::Cow::Owned(suggested)
        } else {
            std::borrow::Cow::Borrowed(entry)
        };
        match crate::spec::score(&entry, midi) {
            Ok(suitability) => checked.play = Some(suitability.value),
            Err(e) => {
                tracing::debug!(song = entry.number, "not scored: {e}");
                return;
            }
        }
        if !words {
            return;
        }
        match crate::spec::score_lyrics(&entry, midi) {
            Ok(lyrics) => checked.sing = Some(lyrics.value),
            Err(e) => tracing::debug!(song = entry.number, "words not scored: {e}"),
        }
    }
}

impl Catalog {
    /// Reads every `.pmpkg` directly inside each of `dirs`. A package whose id was already found
    /// in an earlier one is skipped and reported.
    #[must_use]
    pub fn scan(dirs: &[PathBuf]) -> Self {
        Self::scan_with(dirs, None)
    }

    /// As [`Catalog::scan`], with the loose MIDI and KAR files of `folder`, if one is open, as a
    /// package of their own ([`Package::open_folder`]). A folder that cannot be read is reported
    /// and the packages still load.
    #[must_use]
    pub fn scan_with(dirs: &[PathBuf], folder: Option<&Path>) -> Self {
        Self::scan_beside(dirs, None, folder)
    }

    /// As [`Catalog::scan_with`], with a song library's copy (`library`) read after `dirs` and
    /// before the folder of loose files: a package of it the device holds already is skipped
    /// without a problem, since the device's own copy is the one the person put there
    /// (`docs/decisions/library.md`). A copy not there yet is nothing to report either.
    #[must_use]
    pub fn scan_beside(dirs: &[PathBuf], library: Option<&Path>, folder: Option<&Path>) -> Self {
        let mut catalog = Self::scan_packages(dirs);
        if let Some(library) = library {
            let own: Vec<String> = (catalog.packages.iter())
                .map(|p| p.manifest.package.id.clone())
                .collect();
            let mut copy = Self::scan_packages(&[library.to_path_buf()]);
            if !library.is_dir() {
                copy.problems.clear();
            }
            let offset = catalog.packages.len();
            let mut kept = Vec::new();
            for (at, package) in copy.packages.into_iter().enumerate() {
                if own.contains(&package.manifest.package.id) {
                    continue;
                }
                let index = offset + kept.len();
                for mut song in copy.songs.iter().filter(|s| s.package == at).cloned() {
                    song.package = index;
                    catalog.songs.push(song);
                }
                kept.push(package);
            }
            catalog.packages.extend(kept);
            catalog.problems.extend(copy.problems);
        }
        if let Some(folder) = folder {
            catalog.add_folder(folder);
        }
        catalog.songs.sort_by(|a, b| {
            fold(&a.title)
                .cmp(&fold(&b.title))
                .then_with(|| a.artist.cmp(&b.artist))
        });
        catalog
    }

    fn scan_packages(dirs: &[PathBuf]) -> Self {
        let mut catalog = Self::default();
        for dir in dirs {
            let entries = match std::fs::read_dir(dir) {
                Ok(entries) => entries,
                Err(e) => {
                    catalog
                        .problems
                        .push(format!("Cannot read {}: {e}", dir.display()));
                    continue;
                }
            };
            let mut paths: Vec<PathBuf> = entries
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| is_package(p))
                .collect();
            paths.sort();
            for path in paths {
                catalog.add(&path);
            }
        }
        catalog
    }

    /// Reads `path` as a folder of loose files and adds its songs; the songs are not sorted here,
    /// which [`Catalog::scan_with`] does once at the end.
    fn add_folder(&mut self, path: &Path) {
        let package = match Package::open_folder(path) {
            Ok(package) => package,
            Err(e) => {
                tracing::warn!(folder = %path.display(), "folder refused: {e}");
                self.problems.push(format!("{}: {e}", file_name(path)));
                return;
            }
        };
        let index = self.packages.len();
        for song in &package.manifest.songs {
            let mut entry = CatalogSong::new(index, song.number, &song.title, None);
            // Where the file is: the same song is the same favorite whichever run found it, and
            // two folders holding a file of one name are two songs.
            entry.key = format!("file:{}", path.join(&song.file).display());
            self.songs.push(entry);
        }
        tracing::info!(
            folder = %path.display(),
            songs = package.manifest.songs.len(),
            "folder loaded"
        );
        self.packages.push(package);
    }

    /// Which of [`Catalog::packages`] is the folder of loose files, when one is open.
    #[must_use]
    pub fn folder(&self) -> Option<usize> {
        self.packages.iter().position(|p| p.folder)
    }

    /// How many of [`Catalog::packages`] are `.pmpkg` files. The folder of loose files, when one
    /// is open, is always the last package, so these are the packages before it.
    #[must_use]
    pub fn curated_packages(&self) -> usize {
        self.packages.iter().filter(|p| !p.folder).count()
    }

    fn add(&mut self, path: &Path) {
        let package = match Package::open(path) {
            Ok(package) => package,
            Err(e) => {
                tracing::warn!(package = %path.display(), "package refused: {e}");
                self.problems.push(format!("{}: {e}", file_name(path)));
                return;
            }
        };
        if let Some(first) = self
            .packages
            .iter()
            .find(|p| p.manifest.package.id == package.manifest.package.id)
        {
            self.problems.push(format!(
                "{}: the same package as {}; skipped",
                file_name(path),
                file_name(&first.path)
            ));
            return;
        }
        let index = self.packages.len();
        for song in &package.manifest.songs {
            let mut entry =
                CatalogSong::new(index, song.number, &song.title, song.artist.as_deref());
            entry.duration_ms = song.duration_ms;
            entry.parts = song.parts.len();
            entry.language = song.language.as_deref().and_then(language_of);
            entry.key = song
                .content_hash
                .clone()
                .unwrap_or_else(|| format!("{}#{}", package.manifest.package.id, song.number));
            entry.play = scored(song.suitability.as_ref());
            entry.sing = scored(song.lyrics_suitability.as_ref());
            self.songs.push(entry);
        }
        tracing::info!(
            package = %path.display(),
            songs = package.manifest.songs.len(),
            "package loaded"
        );
        self.packages.push(package);
    }

    /// A checker for every song, to run on a thread; record what it finds with
    /// [`Catalog::set_checked`].
    pub fn checker(&self) -> Checker {
        Checker {
            packages: self.packages.clone(),
            songs: self
                .songs
                .iter()
                .map(|s| (s.package, s.number, s.play.is_none()))
                .collect(),
        }
    }

    /// Whether song `index` plays, as far as it has been checked.
    pub fn playable(&self, index: usize) -> &Playable {
        const UNCHECKED: &Playable = &Playable::Unchecked;
        self.playable.get(index).unwrap_or(UNCHECKED)
    }

    /// Records what checking song `index` found: whether it plays, and anything its package did
    /// not say, which is only filled in and never overwritten with nothing.
    pub fn set_checked(&mut self, index: usize, checked: Checked) {
        let Some(song) = self.songs.get_mut(index) else {
            return;
        };
        if checked.play.is_some() {
            song.play = checked.play;
            song.sing = checked.sing;
        }
        if checked.chords.is_some() {
            song.chords = checked.chords;
        }
        if let Some(duration_ms) = checked.duration_ms {
            song.duration_ms = duration_ms;
        }
        if let Some(parts) = checked.parts {
            song.parts = parts;
        }
        if self.playable.len() <= index {
            self.playable.resize(index + 1, Playable::Unchecked);
        }
        self.playable[index] = checked.playable;
    }

    /// How many songs were found not to play.
    pub fn unplayable(&self) -> usize {
        self.playable
            .iter()
            .filter(|p| matches!(p, Playable::No(_)))
            .count()
    }

    /// The songs whose title or artist contains every word of `query`, case and accents ignored,
    /// as indices into [`Catalog::songs`], in title order.
    pub fn search(&self, query: &str) -> Vec<usize> {
        let query = fold(query);
        let words: Vec<&str> = query.split_whitespace().collect();
        self.songs
            .iter()
            .enumerate()
            .filter(|(_, song)| words.iter().all(|w| song.folded.contains(w)))
            .map(|(i, _)| i)
            .collect()
    }

    /// The languages the songs are in, each with how many songs, the most songs first (then by
    /// tag). Songs with no language are not counted.
    pub fn languages(&self) -> Vec<(String, usize)> {
        let mut counts: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
        for language in self.songs.iter().filter_map(|s| s.language.as_deref()) {
            *counts.entry(language).or_default() += 1;
        }
        let mut languages: Vec<(String, usize)> = counts
            .into_iter()
            .map(|(tag, count)| (tag.to_owned(), count))
            .collect();
        languages.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        languages
    }
}

/// The language a song's tag names, as the song list filters by it: its primary subtag in lower
/// case (`pt-BR` and `pt_br` read `pt`), or `None` for a tag with no letters to go by.
#[must_use]
pub fn language_of(tag: &str) -> Option<String> {
    let primary = tag.trim().split(['-', '_']).next()?;
    (!primary.is_empty() && primary.chars().all(|c| c.is_ascii_alphabetic()))
        .then(|| primary.to_ascii_lowercase())
}

/// The 0-to-10 score a manifest's suitability holds, or `None` when it has none or does not read.
fn scored(value: Option<&serde_json::Value>) -> Option<u8> {
    value?.get("value")?.as_u64()?.try_into().ok()
}

fn is_package(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// `text` lower-cased, with the accents of Latin letters taken off, for matching what is typed:
/// "Coração" folds to "coracao".
pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => out.push('a'),
            'ç' | 'ć' | 'č' => out.push('c'),
            'ď' | 'đ' => out.push('d'),
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => out.push('e'),
            'ğ' => out.push('g'),
            'ì' | 'í' | 'î' | 'ï' | 'ī' | 'į' | 'ı' => out.push('i'),
            'ł' | 'ľ' => out.push('l'),
            'ñ' | 'ń' | 'ň' => out.push('n'),
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => out.push('o'),
            'ř' => out.push('r'),
            'ś' | 'š' | 'ş' => out.push('s'),
            'ť' | 'ţ' => out.push('t'),
            'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => out.push('u'),
            'ý' | 'ÿ' => out.push('y'),
            'ź' | 'ż' | 'ž' => out.push('z'),
            'ß' => out.push_str("ss"),
            'æ' => out.push_str("ae"),
            'œ' => out.push_str("oe"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog(songs: &[(&str, Option<&str>)]) -> Catalog {
        let mut catalog = Catalog::default();
        for (i, (title, artist)) in songs.iter().enumerate() {
            catalog
                .songs
                .push(CatalogSong::new(0, i as u32 + 1, title, *artist));
        }
        catalog
    }

    #[test]
    fn a_song_language_is_its_primary_subtag_and_counted() {
        assert_eq!(language_of("pt-BR").as_deref(), Some("pt"));
        assert_eq!(language_of(" EN_us ").as_deref(), Some("en"));
        assert_eq!(language_of(""), None);
        assert_eq!(language_of("12"), None);
        let mut c = catalog(&[("A", None), ("B", None), ("C", None), ("D", None)]);
        c.songs[0].language = Some("pt".into());
        c.songs[1].language = Some("en".into());
        c.songs[2].language = Some("pt".into());
        assert_eq!(c.languages(), [("pt".to_owned(), 2), ("en".to_owned(), 1)]);
    }

    #[test]
    fn folding_ignores_case_and_accents() {
        assert_eq!(fold("Coração Ñandú ÆSTRÖM"), "coracao nandu aestrom");
    }

    #[test]
    fn every_word_must_match_title_or_artist() {
        let c = catalog(&[
            ("Exagerado", Some("Cazuza")),
            ("In My Life", Some("The Beatles")),
            ("Let It Be", Some("The Beatles")),
        ]);
        assert_eq!(c.search(""), [0, 1, 2]);
        assert_eq!(c.search("beatles"), [1, 2]);
        assert_eq!(c.search("BEATLES life"), [1]);
        assert_eq!(c.search("cazúza"), [0]);
        assert!(c.search("nothing").is_empty());
    }

    /// A MIDI file of one note.
    fn one_note() -> Vec<u8> {
        use midly::num::{u4, u7, u15, u28};
        use midly::{Format, Header, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
        let event = |on: bool, delta: u32| TrackEvent {
            delta: u28::new(delta),
            kind: TrackEventKind::Midi {
                channel: u4::new(0),
                message: if on {
                    MidiMessage::NoteOn {
                        key: u7::new(60),
                        vel: u7::new(100),
                    }
                } else {
                    MidiMessage::NoteOff {
                        key: u7::new(60),
                        vel: u7::new(0),
                    }
                },
            },
        };
        let smf = Smf {
            header: Header::new(Format::SingleTrack, Timing::Metrical(u15::new(480))),
            tracks: vec![vec![event(true, 0), event(false, 480)]],
        };
        let mut out = Vec::new();
        smf.write_std(&mut out).expect("write");
        out
    }

    /// Writes a package of `songs` one-note songs with the id `id` into `dir`.
    fn write_package(dir: &Path, id: &str, songs: u32) {
        use crate::{PackageBuilder, PackageMeta, SongEntry};
        let mut builder = PackageBuilder::new(PackageMeta {
            id: id.to_owned(),
            name: format!("Package {id}"),
            version: "1".to_owned(),
            publisher: None,
            created: None,
        });
        for number in 1..=songs {
            let entry: SongEntry = serde_json::from_str(&format!(
                r#"{{"number": {number}, "title": "{id} {number}", "file": "", "duration_ms": 0,
                    "parts": [{{"name": "Piano", "selectors": [{{"channel": 0}}]}}]}}"#
            ))
            .unwrap();
            builder.add(entry, one_note()).unwrap();
        }
        std::fs::create_dir_all(dir).unwrap();
        builder.write(&dir.join(format!("{id}.pmpkg"))).unwrap();
    }

    #[test]
    fn a_librarys_copy_is_read_after_the_devices_own_and_never_twice() {
        let root = std::env::temp_dir().join(format!("pm-library-scan-{}", std::process::id()));
        let (own, copy) = (root.join("own"), root.join("copy"));
        write_package(&own, "shared", 1);
        write_package(&copy, "shared", 2);
        write_package(&copy, "theirs", 3);

        let c = Catalog::scan_beside(std::slice::from_ref(&own), Some(&copy), None);
        assert!(
            c.problems.is_empty(),
            "a package on both is no problem: {:?}",
            c.problems
        );
        let ids: Vec<&str> = c
            .packages
            .iter()
            .map(|p| p.manifest.package.id.as_str())
            .collect();
        assert_eq!(ids, ["shared", "theirs"]);
        assert!(
            c.packages[0].path.starts_with(&own),
            "the device's own copy wins"
        );
        assert_eq!(
            c.songs.len(),
            4,
            "one of the device's, three of the library's"
        );
        assert!(c.songs.iter().all(|s| s.package < c.packages.len()));
        assert_eq!(c.songs.iter().filter(|s| s.package == 1).count(), 3);

        let none = Catalog::scan_beside(&[own], Some(&root.join("not-yet")), None);
        assert!(
            none.problems.is_empty(),
            "a copy not made yet: {:?}",
            none.problems
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn checking_finds_a_song_whose_midi_does_not_read() {
        use crate::{
            CONTAINER_FORMAT, MANIFEST_PATH, PackageBuilder, PackageMeta, PartRecord,
            SelectorRecord, SongEntry,
        };
        use sm_pkg::{Container, Method, Writer};

        let dir = std::env::temp_dir().join(format!("pm-check-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let entry = |number: u32, title: &str| SongEntry {
            number,
            title: title.to_owned(),
            artist: None,
            language: None,
            lyrics_encoding: None,
            file: String::new(),
            duration_ms: 0,
            content_hash: None,
            default_transpose: 0,
            fixes: Vec::new(),
            tags: Vec::new(),
            suitability: None,
            lyrics_suitability: None,
            parts: vec![PartRecord {
                name: "Piano".to_owned(),
                program: Some(0),
                selectors: vec![SelectorRecord {
                    channel: 0,
                    track: None,
                    keys: None,
                    time_ms: None,
                }],
            }],
        };
        let mut builder = PackageBuilder::new(PackageMeta {
            id: "check".to_owned(),
            name: "Check".to_owned(),
            version: "1".to_owned(),
            publisher: None,
            created: None,
        });
        builder.add(entry(1, "Broken"), one_note()).unwrap();
        builder.add(entry(2, "Fine"), one_note()).unwrap();
        let built = dir.join("built.pmpkg");
        builder.write(&built).unwrap();
        // The same package with song 1's MIDI replaced by bytes that do not read.
        let mut container =
            Container::open(std::fs::File::open(&built).unwrap(), CONTAINER_FORMAT).unwrap();
        let manifest = container
            .read_verified(MANIFEST_PATH, 1 << 20)
            .unwrap()
            .unwrap();
        let fine = container
            .read_verified("midi/2.mid", 1 << 20)
            .unwrap()
            .unwrap();
        let mut writer = Writer::new(
            std::fs::File::create(dir.join("songs.pmpkg")).unwrap(),
            CONTAINER_FORMAT,
        )
        .unwrap();
        writer
            .write_entry("midi/1.mid", Method::Deflate, b"not MIDI")
            .unwrap();
        writer
            .write_entry("midi/2.mid", Method::Deflate, &fine)
            .unwrap();
        writer
            .write_entry(MANIFEST_PATH, Method::Deflate, &manifest)
            .unwrap();
        writer.finish().unwrap();
        std::fs::remove_file(&built).unwrap();

        let mut c = Catalog::scan(std::slice::from_ref(&dir));
        assert_eq!(c.songs.len(), 2, "{:?}", c.problems);
        assert_eq!(c.playable(0), &Playable::Unchecked);
        let mut found = Vec::new();
        c.checker().run(|i, checked| found.push((i, checked)));
        std::fs::remove_dir_all(&dir).unwrap();
        for (i, checked) in found {
            c.set_checked(i, checked);
        }
        assert!(
            matches!(c.playable(0), Playable::No(why) if why.starts_with("song 1: ")),
            "{:?}",
            c.playable(0)
        );
        assert_eq!(c.playable(1), &Playable::Yes);
        assert_eq!(c.unplayable(), 1);
        c.set_checked(
            7,
            Checked {
                playable: Playable::Yes,
                ..Checked::default()
            },
        );
        assert_eq!(c.playable(7), &Playable::Unchecked, "no such song");
    }

    #[test]
    fn a_folder_of_loose_files_is_a_package_of_its_own() {
        let dir = std::env::temp_dir().join(format!("pm-loose-test-{}", std::process::id()));
        let under = dir.join("bach");
        std::fs::create_dir_all(&under).unwrap();
        std::fs::write(dir.join("Zebra.MID"), one_note()).unwrap();
        std::fs::write(under.join("Aria.kar"), one_note()).unwrap();
        std::fs::write(dir.join("notes.txt"), b"not a song").unwrap();

        let mut c = Catalog::scan_with(&[], Some(&dir));
        assert_eq!(c.curated_packages(), 0);
        assert_eq!(c.folder(), Some(0), "the folder is a package");
        let titles: Vec<&str> = c.songs.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(
            titles,
            ["Aria", "Zebra"],
            "by title, the text file left out"
        );
        assert_eq!(
            c.songs[0].key,
            format!("file:{}", under.join("Aria.kar").display()),
            "keyed by where the file is"
        );
        assert_eq!(c.songs[0].play, None, "not scored until it is checked");

        let mut found = Vec::new();
        c.checker().run(|i, checked| found.push((i, checked)));
        for (i, checked) in found {
            c.set_checked(i, checked);
        }
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(c.playable(0), &Playable::Yes);
        assert!(c.songs[0].play.is_some(), "checking scores a loose file");
        assert_eq!(c.songs[0].sing, None, "it has no words");
        assert!(c.songs[0].parts > 0, "and counts its parts");
    }

    #[test]
    fn a_missing_folder_or_a_bad_package_is_a_problem_not_a_failure() {
        let dir = std::env::temp_dir().join(format!("pm-catalog-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("broken.pmpkg"), b"not a package").unwrap();
        let c = Catalog::scan(&[dir.clone(), dir.join("missing")]);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(c.songs.is_empty());
        assert_eq!(c.problems.len(), 2, "{:?}", c.problems);
        assert!(
            c.problems[0].starts_with("broken.pmpkg: "),
            "{:?}",
            c.problems
        );
        assert!(
            c.problems[1].starts_with("Cannot read "),
            "{:?}",
            c.problems
        );
    }
}
