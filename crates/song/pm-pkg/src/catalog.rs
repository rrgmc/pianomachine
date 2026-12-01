//! The catalog: every song of every package found, held in memory and searched as the player types.
//!
//! Packages are read in place: only their manifests are held. A package that fails to open is
//! named in [`Catalog::problems`] with its reason, and the others load.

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
    /// Title and artist, [`fold`]ed, for searching.
    folded: String,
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
            let mut folded = fold(&song.title);
            if let Some(artist) = &song.artist {
                folded.push(' ');
                folded.push_str(&fold(artist));
            }
            self.songs.push(CatalogSong {
                package: index,
                number: song.number,
                title: song.title.clone(),
                artist: song.artist.clone(),
                folded,
            });
        }
        tracing::info!(
            package = %path.display(),
            songs = package.manifest.songs.len(),
            "package loaded"
        );
        self.packages.push(package);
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
            let mut folded = fold(title);
            if let Some(artist) = artist {
                folded.push(' ');
                folded.push_str(&fold(artist));
            }
            catalog.songs.push(CatalogSong {
                package: 0,
                number: i as u32 + 1,
                title: (*title).to_owned(),
                artist: artist.map(str::to_owned),
                folded,
            });
        }
        catalog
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
