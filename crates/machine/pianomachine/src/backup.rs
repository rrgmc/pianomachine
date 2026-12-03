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

use std::time::{SystemTime, UNIX_EPOCH};

use pm_pkg::Catalog;
use serde::{Deserialize, Serialize};

use crate::settings::FavoriteFolder;

/// What a favorites file says it is.
pub const KIND: &str = "pm-favorites";

/// The document shape this build writes.
pub const FORMAT: u32 = 1;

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
    /// What it is called.
    #[serde(default)]
    pub name: String,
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
                name: folder.name.clone(),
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

    /// `PianoMachine favorites 2026-12-03.json`: dated, as a file taken more than once.
    pub fn filename(&self) -> String {
        let day = self.written_at.get(..10).unwrap_or("undated");
        format!("PianoMachine favorites {day}.json")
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

/// Adds `document`'s folders and songs to `folders`: a folder of the same name (case aside) gets
/// the songs it lacks, at its end; any other is made, after the others. A folder with no name, or
/// a song with no key, is passed over. Nothing is taken out.
pub fn merge(folders: &mut Vec<FavoriteFolder>, document: &Document) -> Merged {
    let mut merged = Merged::default();
    for theirs in &document.folders {
        let name = theirs.name.trim();
        if name.is_empty() {
            continue;
        }
        let at = match folders
            .iter()
            .position(|f| f.name.to_lowercase() == name.to_lowercase())
        {
            Some(at) => at,
            None => {
                folders.push(FavoriteFolder {
                    name: name.to_owned(),
                    songs: Vec::new(),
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
        assert!(document.filename().starts_with("PianoMachine favorites 20"));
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

    #[test]
    fn the_timestamp_is_the_right_day() {
        let at = |secs: u64| written_at(UNIX_EPOCH + Duration::from_secs(secs));
        assert_eq!(at(0), "1970-01-01T00:00:00Z");
        assert_eq!(at(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(at(1_796_299_199), "2026-12-03T11:59:59Z");
    }
}
