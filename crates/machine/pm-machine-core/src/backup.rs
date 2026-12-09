//! The favorites as one file: every folder and the songs in it, exported and imported from the
//! folders' list.
//!
//! Shaped after KaraokeMachine's favorites backup (`km-remote-pages/src/backup.rs`): a JSON
//! document that names its [`KIND`], since JSON has no root element to tell it from any other
//! file, and its [`FORMAT`], read and never enforced. Each song is kept by its catalog key (the
//! MIDI file's content hash), with its title and artist written for a person reading the file and
//! ignored when it is read back.
//!
//! **Importing only adds** ([`merge`]): a folder of the same name, case aside, gets the songs it
//! lacks, any other folder is made, and nothing here is taken out or renamed. A song whose package
//! is not on this device is kept all the same, and shows once its package is.
//!
//! **The first folder, never renamed, is marked [`FolderDoc::first`]**, and named in the language
//! of the export for a person reading the file (and for a build before the mark, which goes by
//! the name). Imported, it goes into this device's first folder, whatever language either is in.
//! A file of format 1 has no mark: its folders with the first folder's name in any language are
//! taken for it ([`crate::settings::is_first_name`]).

use std::time::{SystemTime, UNIX_EPOCH};

use pm_pkg::Catalog;
use serde::{Deserialize, Serialize};

use crate::settings::FavoriteFolder;

/// What a favorites file says it is.
pub const KIND: &str = "pm-favorites";

/// The document shape this build writes: 2 marks the first folder ([`FolderDoc::first`]).
pub const FORMAT: u32 = 2;

/// A whole set of favorites, as one file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Document {
    /// What the file is, for a person who opens it, since JSON has no comments. Ignored when read.
    #[serde(default)]
    pub note: String,
    /// What kind of document this is: [`KIND`].
    #[serde(default)]
    pub kind: String,
    /// The document shape: [`FORMAT`].
    #[serde(default)]
    pub format: u32,
    /// When it was written, RFC 3339 in UTC.
    #[serde(default)]
    pub written_at: String,
    /// The folders, in their order, each with its songs.
    #[serde(default)]
    pub folders: Vec<FolderDoc>,
}

/// One folder and its songs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderDoc {
    /// What it is called: for the first folder, its name in the language of the export.
    #[serde(default)]
    pub name: String,
    /// Whether it is the first folder, never renamed, said in each device's language: an import
    /// puts its songs in the first folder there, whatever it is called.
    #[serde(default, skip_serializing_if = "is_false")]
    pub first: bool,
    /// The songs in it, in the order added.
    #[serde(default)]
    pub songs: Vec<SongDoc>,
}

/// One song in a folder.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SongDoc {
    /// The song's catalog key (`pm_pkg::CatalogSong::key`): what the song is found again by.
    #[serde(default)]
    pub key: String,
    /// Its title when the file was written; ignored when read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Who performs it; ignored when read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
}

/// Why a file was not imported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadError {
    /// Not JSON, or not this shape.
    Damaged,
    /// JSON, but not a favorites file.
    NotOurs,
}

/// What an import changed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Merged {
    /// Folders made.
    pub folders: usize,
    /// Songs put in a folder, new ones' included.
    pub songs: usize,
}

impl Document {
    /// The document for `folders` now, each song's title and artist from `catalog` when it has it.
    pub fn of(folders: &[FavoriteFolder], catalog: &Catalog) -> Self {
        let folders = folders
            .iter()
            .map(|folder| FolderDoc {
                name: folder.shown_name(),
                first: folder.is_first(),
                songs: folder
                    .songs
                    .iter()
                    .map(|key| {
                        let song = catalog.songs.iter().find(|s| &s.key == key);
                        SongDoc {
                            key: key.clone(),
                            title: song.map(|s| s.title.clone()),
                            artist: song.and_then(|s| s.artist.clone()),
                        }
                    })
                    .collect(),
            })
            .collect();
        Self {
            note: "PianoMachine's favorites folders. Importing this adds its folders and songs to \
                   a device's own, and takes nothing away."
                .to_owned(),
            kind: KIND.to_owned(),
            format: FORMAT,
            written_at: written_at(SystemTime::now()),
            folders,
        }
    }

    /// The file's text, indented for a person to read, with a newline at the end.
    pub fn to_json(&self) -> String {
        let mut text = serde_json::to_string_pretty(self).unwrap_or_default();
        text.push('\n');
        text
    }

    /// How many songs it holds, over every folder.
    pub fn songs(&self) -> usize {
        self.folders.iter().map(|f| f.songs.len()).sum()
    }

    /// `PianoMachine favorites 2026-12-03.json`: dated, as a file taken more than once; with
    /// `folder`, the one folder it holds, `PianoMachine favorites Bach 2026-12-03.json`, its name
    /// rid of what a file's name may not hold.
    pub fn filename(&self, folder: Option<&str>) -> String {
        let day = self.written_at.get(..10).unwrap_or("undated");
        let folder: String = folder
            .unwrap_or_default()
            .chars()
            .map(|c| match c {
                '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => ' ',
                c if c.is_control() => ' ',
                c => c,
            })
            .collect();
        match folder.split_whitespace().collect::<Vec<_>>().join(" ") {
            folder if folder.is_empty() => format!("PianoMachine favorites {day}.json"),
            folder => format!("PianoMachine favorites {folder} {day}.json"),
        }
    }

    /// The document as one folder, `name` (the first folder with `first`), holding every song of
    /// its folders once, in their order: what importing it into one folder adds.
    #[must_use]
    pub fn into_folder(self, name: String, first: bool) -> Self {
        let mut songs: Vec<SongDoc> = Vec::new();
        for song in self.folders.into_iter().flat_map(|f| f.songs) {
            if !songs.iter().any(|s| s.key == song.key) {
                songs.push(song);
            }
        }
        Self {
            folders: vec![FolderDoc { name, first, songs }],
            ..self
        }
    }
}

/// Reads a favorites file's text.
pub fn read(text: &str) -> Result<Document, ReadError> {
    let document: Document = serde_json::from_str(text).map_err(|_| ReadError::Damaged)?;
    if document.kind != KIND {
        return Err(ReadError::NotOurs);
    }
    if document.format > FORMAT {
        tracing::info!(
            format = document.format,
            "a favorites file from a newer build: reading what this one knows"
        );
    }
    Ok(document)
}

/// Adds `document`'s folders and songs to `folders`: the first folder's go into the first folder
/// here; a folder of the same name as one here, as it is shown (case aside), gets the songs it
/// lacks, at its end; any other is made, after the others. A folder with no name, or a song with no
/// key, is passed over. Nothing is taken out.
pub fn merge(folders: &mut Vec<FavoriteFolder>, document: &Document) -> Merged {
    let mut merged = Merged::default();
    // Before the mark, the first folder is known by its name in some language.
    let by_name = document.format < 2 && !document.folders.iter().any(|f| f.first);
    for theirs in &document.folders {
        let name = theirs.name.trim();
        let first = theirs.first || (by_name && crate::settings::is_first_name(name));
        if name.is_empty() && !first {
            continue;
        }
        let here = if first {
            folders.iter().position(FavoriteFolder::is_first)
        } else {
            let name = name.to_lowercase();
            folders
                .iter()
                .position(|f| f.shown_name().to_lowercase() == name)
        };
        let at = match here {
            Some(at) => at,
            None => {
                folders.push(if first {
                    FavoriteFolder::first(Vec::new())
                } else {
                    FavoriteFolder {
                        name: name.to_owned(),
                        songs: Vec::new(),
                    }
                });
                merged.folders += 1;
                folders.len() - 1
            }
        };
        let songs = &mut folders[at].songs;
        for song in &theirs.songs {
            let key = song.key.trim();
            if !key.is_empty() && !songs.iter().any(|k| k == key) {
                songs.push(key.to_owned());
                merged.songs += 1;
            }
        }
    }
    merged
}

/// Whether `value` is false: a mark left out of the file when it is not set.
fn is_false(value: &bool) -> bool {
    !*value
}

/// A moment as RFC 3339 in UTC, to the second; a clock before 1970 says 1970-01-01.
fn written_at(at: SystemTime) -> String {
    let secs = at.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (days, day_secs) = (secs / 86_400, secs % 86_400);
    let (year, month, day) = civil_from_days(days as i64);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        day_secs / 3600,
        day_secs / 60 % 60,
        day_secs % 60
    )
}

/// The year, month and day `days` after 1970-01-01, in the proleptic Gregorian calendar (Howard
/// Hinnant's `civil_from_days`).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pm_pkg::CatalogSong;
    use std::time::Duration;

    fn folder(name: &str, songs: &[&str]) -> FavoriteFolder {
        FavoriteFolder {
            name: name.into(),
            songs: songs.iter().map(|&s| s.to_owned()).collect(),
        }
    }

    #[test]
    fn a_file_written_is_read_back_with_titles_for_a_person() {
        let mut catalog = Catalog::default();
        let mut song = CatalogSong::new(0, 1, "Minuet in G", Some("Petzold"));
        song.key = "sha256:aa".into();
        catalog.songs.push(song);
        let document = Document::of(&[folder("Bach", &["sha256:aa", "sha256:gone"])], &catalog);
        let text = document.to_json();
        assert!(text.contains("\"kind\": \"pm-favorites\""), "{text}");
        assert!(text.contains("Minuet in G"));
        assert_eq!(document.songs(), 2);
        let read = read(&text).unwrap();
        assert_eq!(read, document);
        assert_eq!(read.folders[0].songs[1].title, None, "not on this device");
        assert!(
            document
                .filename(None)
                .starts_with("PianoMachine favorites 20")
        );
        let named = document.filename(Some("Bach: the <fugues>"));
        assert!(
            named.starts_with("PianoMachine favorites Bach the fugues 20"),
            "{named}"
        );
    }

    #[test]
    fn a_file_not_ours_or_damaged_is_refused() {
        assert_eq!(read("not json"), Err(ReadError::Damaged));
        assert_eq!(read(r#"{"folders": []}"#), Err(ReadError::NotOurs));
        assert_eq!(
            read(r#"{"kind": "pm-favorites", "format": 9, "folders": []}"#).map(|d| d.format),
            Ok(9),
            "a newer format is read"
        );
    }

    #[test]
    fn importing_only_adds() {
        let mut mine = vec![folder("Favorites", &["a", "b"]), folder("Bach", &["c"])];
        let theirs = Document {
            kind: KIND.into(),
            folders: vec![
                FolderDoc {
                    name: "favorites".into(),
                    first: false,
                    songs: ["b", "d", ""]
                        .iter()
                        .map(|&key| SongDoc {
                            key: key.into(),
                            ..SongDoc::default()
                        })
                        .collect(),
                },
                FolderDoc {
                    name: " To learn ".into(),
                    first: false,
                    songs: vec![SongDoc {
                        key: "a".into(),
                        ..SongDoc::default()
                    }],
                },
                FolderDoc::default(),
            ],
            ..Document::default()
        };
        let merged = merge(&mut mine, &theirs);
        assert_eq!(
            merged,
            Merged {
                folders: 1,
                songs: 2
            }
        );
        assert_eq!(
            mine,
            [
                folder("Favorites", &["a", "b", "d"]),
                folder("Bach", &["c"]),
                folder("To learn", &["a"]),
            ]
        );
        assert_eq!(
            merge(&mut mine, &theirs),
            Merged::default(),
            "twice adds nothing"
        );
    }

    fn doc(format: u32, folders: &[(&str, bool, &[&str])]) -> Document {
        Document {
            kind: KIND.into(),
            format,
            folders: folders
                .iter()
                .map(|&(name, first, songs)| FolderDoc {
                    name: name.into(),
                    first,
                    songs: songs
                        .iter()
                        .map(|&key| SongDoc {
                            key: key.into(),
                            ..SongDoc::default()
                        })
                        .collect(),
                })
                .collect(),
            ..Document::default()
        }
    }

    #[test]
    fn the_first_folder_is_marked_and_named_for_a_person() {
        let first = FavoriteFolder::first(vec!["a".into()]);
        let document = Document::of(
            &[first.clone(), folder("Bach", &["b"])],
            &Catalog::default(),
        );
        assert_eq!(document.format, FORMAT);
        assert!(document.folders[0].first);
        assert_eq!(
            document.folders[0].name,
            first.shown_name(),
            "in the language"
        );
        assert!(!document.folders[0].name.is_empty());
        assert!(!document.folders[1].first);
        let text = document.to_json();
        assert_eq!(
            text.matches("\"first\"").count(),
            1,
            "only where it is set: {text}"
        );
        assert_eq!(read(&text).unwrap(), document);
    }

    #[test]
    fn the_first_folder_is_imported_into_the_first_folder_in_any_language() {
        // Exported in Portuguese, imported where the first folder is said in English, or in any.
        let theirs = doc(
            FORMAT,
            &[("Favoritas", true, &["b"]), ("Bach", false, &["c"])],
        );
        let mut mine = vec![FavoriteFolder::first(vec!["a".into()]), folder("Bach", &[])];
        let merged = merge(&mut mine, &theirs);
        assert_eq!(
            merged,
            Merged {
                folders: 0,
                songs: 2
            }
        );
        assert_eq!(
            mine,
            [
                FavoriteFolder::first(vec!["a".into(), "b".into()]),
                folder("Bach", &["c"])
            ]
        );
        // Where the person renamed theirs, the first folder is made again, unnamed.
        let mut renamed = vec![folder("Mine", &["a"])];
        merge(&mut renamed, &theirs);
        assert_eq!(
            renamed,
            [
                folder("Mine", &["a"]),
                FavoriteFolder::first(vec!["b".into()]),
                folder("Bach", &["c"])
            ]
        );
    }

    #[test]
    fn a_file_before_the_mark_has_its_first_folder_known_by_its_name() {
        let mut mine = vec![FavoriteFolder::first(Vec::new()), folder("Jazz", &[])];
        // Format 1: "Favoritas" made in Portuguese, "Favorites" in English, each the first folder.
        let theirs = doc(
            1,
            &[
                ("Jazz", false, &["j"]),
                ("Favoritas", false, &["a"]),
                ("Favorites", false, &["b"]),
            ],
        );
        merge(&mut mine, &theirs);
        // Both go into the first folder here.
        assert_eq!(
            mine,
            [
                FavoriteFolder::first(vec!["a".into(), "b".into()]),
                folder("Jazz", &["j"])
            ]
        );
        // With the mark, a name alone is never taken for the first folder.
        let mut mine = vec![folder("Jazz", &[])];
        merge(&mut mine, &doc(FORMAT, &[("Favoritas", false, &["a"])]));
        assert_eq!(mine, [folder("Jazz", &[]), folder("Favoritas", &["a"])]);
    }

    #[test]
    fn the_timestamp_is_the_right_day() {
        let at = |secs: u64| written_at(UNIX_EPOCH + Duration::from_secs(secs));
        assert_eq!(at(0), "1970-01-01T00:00:00Z");
        assert_eq!(at(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(at(1_796_299_199), "2026-12-03T11:59:59Z");
    }

    #[test]
    fn a_file_imported_into_one_folder_puts_every_song_of_it_there_once() {
        let catalog = Catalog::default();
        let document = Document::of(
            &[folder("", &["a", "b"]), folder("Bach", &["b", "c"])],
            &catalog,
        )
        .into_folder("Mix".into(), false);
        assert_eq!(document.folders.len(), 1);
        let keys: Vec<&str> = document.folders[0]
            .songs
            .iter()
            .map(|s| s.key.as_str())
            .collect();
        assert_eq!(keys, ["a", "b", "c"]);
        let mut here = vec![folder("", &[]), folder("Mix", &["c"])];
        let merged = merge(&mut here, &document);
        assert_eq!(
            merged,
            Merged {
                folders: 0,
                songs: 2
            }
        );
        assert_eq!(here[1], folder("Mix", &["c", "a", "b"]));
        assert_eq!(
            here[0],
            folder("", &[]),
            "the first folder's songs went into Mix"
        );
    }
}
