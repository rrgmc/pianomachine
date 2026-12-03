//! The catalog: every song of every package found, held in memory and searched as the player types.
//!
//! Packages are read in place: only their manifests are held. A package that fails to open is
//! named in [`Catalog::problems`] with its reason, and the others load.
//!
//! Whether each song plays is found later, by a [`Checker`] that reads every song's MIDI as
//! [`Package::load`] would, away from the catalog so it can run on a thread while the list is
//! already in use; its findings are recorded with [`Catalog::set_playable`].

use std::path::{Path, PathBuf};

use crate::{EXTENSION, Package};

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

/// Checks songs of a catalog by loading each, holding what it needs so it can be sent to a
/// thread: [`Catalog::checker`] makes one.
#[derive(Debug, Clone)]
pub struct Checker {
    packages: Vec<Package>,
    /// Each song's package and number, in the catalog's order.
    songs: Vec<(usize, u32)>,
}

impl Checker {
    /// Loads every song, in the catalog's order (by title, so the top of the list is known
    /// first), and calls `found` with its index into [`Catalog::songs`] and whether it plays.
    pub fn run(&self, mut found: impl FnMut(usize, Playable)) {
        for (index, &(package, number)) in self.songs.iter().enumerate() {
            let playable = match self.packages[package].load(number) {
                Ok(_) => Playable::Yes,
                Err(e) => {
                    tracing::info!(
                        package = %self.packages[package].path.display(),
                        song = number,
                        "unplayable: {e}"
                    );
                    Playable::No(e.to_string())
                }
            };
            found(index, playable);
        }
    }
}

impl Catalog {
    /// Reads every `.pmpkg` directly inside each of `dirs`. A package whose id was already found
    /// in an earlier one is skipped and reported.
    pub fn scan(dirs: &[PathBuf]) -> Self {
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
        catalog.songs.sort_by(|a, b| {
            fold(&a.title)
                .cmp(&fold(&b.title))
                .then_with(|| a.artist.cmp(&b.artist))
        });
        catalog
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
    /// [`Catalog::set_playable`].
    pub fn checker(&self) -> Checker {
        Checker {
            packages: self.packages.clone(),
            songs: self.songs.iter().map(|s| (s.package, s.number)).collect(),
        }
    }

    /// Whether song `index` plays, as far as it has been checked.
    pub fn playable(&self, index: usize) -> &Playable {
        const UNCHECKED: &Playable = &Playable::Unchecked;
        self.playable.get(index).unwrap_or(UNCHECKED)
    }

    /// Records whether song `index` plays.
    pub fn set_playable(&mut self, index: usize, playable: Playable) {
        if index >= self.songs.len() {
            return;
        }
        if self.playable.len() <= index {
            self.playable.resize(index + 1, Playable::Unchecked);
        }
        self.playable[index] = playable;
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

    #[test]
    fn checking_finds_a_song_whose_midi_does_not_read() {
        use crate::container::{Container, Method, Writer};
        use crate::{
            MANIFEST_PATH, PackageBuilder, PackageMeta, PartRecord, SelectorRecord, SongEntry,
        };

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
        let mut container = Container::open(std::fs::File::open(&built).unwrap()).unwrap();
        let manifest = container.read(MANIFEST_PATH, 1 << 20).unwrap().unwrap();
        let fine = container.read("midi/2.mid", 1 << 20).unwrap().unwrap();
        let mut writer =
            Writer::new(std::fs::File::create(dir.join("songs.pmpkg")).unwrap()).unwrap();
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
        c.checker().run(|i, p| found.push((i, p)));
        std::fs::remove_dir_all(&dir).unwrap();
        for (i, p) in found {
            c.set_playable(i, p);
        }
        assert!(
            matches!(c.playable(0), Playable::No(why) if why.starts_with("song 1: ")),
            "{:?}",
            c.playable(0)
        );
        assert_eq!(c.playable(1), &Playable::Yes);
        assert_eq!(c.unplayable(), 1);
        c.set_playable(7, Playable::Yes);
        assert_eq!(c.playable(7), &Playable::Unchecked, "no such song");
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
