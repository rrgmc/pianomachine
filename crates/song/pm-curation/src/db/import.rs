//! Importing what a person decided in KaraokeMachine: the song names typed into a `.kmbuild`, and
//! its favorites.
//!
//! **Songs are matched by their bytes.** KaraokeMachine's song id is the SHA-256 of the file's bytes
//! cut to its first 16 bytes (32 hex digits); this database keeps the whole hash, so a
//! KaraokeMachine id is the start of the id of the same file here. A song KaraokeMachine knows and
//! this folder does not is counted, never created.
//!
//! **The `.kmbuild` is only read**: it is opened read-only, and nothing here writes to it.
//!
//! **Names fill blanks unless asked to overwrite**, field by field, as KaraokeMachine's restore
//! does: a title typed here survives an import that only fills, while the empty artist beside it is
//! filled. A field KaraokeMachine never set is never touched.
//!
//! **Favorites arrive read-only** ([`super::favorites`]), marked with the file they came from. An
//! import replaces the songs of a favorite it imported before, so a list follows KaraokeMachine's;
//! a favorite made here under the same name is left alone and reported, and a list none of whose
//! songs this folder holds (KaraokeMachine's videos) is not made.

use std::collections::HashSet;
use std::path::Path;

use rusqlite::{Connection, OpenFlags, OptionalExtension, params};

use super::{Db, DbError};
use crate::words::Said;

/// What to import.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KmImport {
    /// The titles and artists typed in KaraokeMachine.
    pub names: bool,
    /// Replace a title or artist already typed here, rather than only filling blanks.
    pub overwrite_names: bool,
    /// The favorites, with their songs.
    pub favorites: bool,
}

impl Default for KmImport {
    fn default() -> Self {
        Self {
            names: true,
            overwrite_names: false,
            favorites: true,
        }
    }
}

/// What an import did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KmImported {
    /// Songs here whose title or artist changed.
    pub renamed: usize,
    /// Songs KaraokeMachine named that this folder does not hold.
    pub names_missing: usize,
    /// Favorites imported for the first time.
    pub favorites_made: usize,
    /// Favorites imported before, whose songs were replaced.
    pub favorites_updated: usize,
    /// Songs filed in the imported favorites, counting each filing.
    pub filed: usize,
    /// Songs in KaraokeMachine's favorites that this folder does not hold.
    pub favorites_missing: usize,
    /// KaraokeMachine favorites not imported, because this folder holds none of their songs.
    pub favorites_empty: usize,
    /// KaraokeMachine favorites not imported, because a favorite made here has the name.
    pub taken: Vec<String>,
    /// Favorites imported from this file before that it no longer has; they are kept.
    pub gone: Vec<String>,
}

/// A song name KaraokeMachine holds: its id, title and artist.
type KmName = (String, Option<String>, Option<String>);

/// A favorite KaraokeMachine holds: its name, whether it is a working list, and its songs.
type KmFavorite = (String, bool, Vec<String>);

/// Opens a `.kmbuild` read-only, refusing a file that is not one.
fn open_kmbuild(path: &Path) -> Result<Connection, DbError> {
    let not_one =
        || DbError::Refused(Said::new("refused-not-kmbuild").with("path", path.display()));
    if !path.is_file() {
        return Err(not_one());
    }
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|_| not_one())?;
    conn.busy_timeout(std::time::Duration::from_secs(10))?;
    // KaraokeMachine's songs carry a melody channel, which this database's never do: that tells a
    // `.kmbuild` from a `.pmbuild` or any other SQLite file.
    let columns = |table: &str| -> Vec<String> {
        conn.prepare(&format!("SELECT name FROM pragma_table_info('{table}')"))
            .and_then(|mut s| {
                s.query_map([], |r| r.get(0))?
                    .collect::<Result<Vec<String>, _>>()
            })
            .unwrap_or_default()
    };
    let songs = columns("songs");
    let favorites = columns("favorites");
    let has = |cols: &[String], name: &str| cols.iter().any(|c| c == name);
    if !(has(&songs, "melody_channel")
        && has(&songs, "title")
        && has(&songs, "artist")
        && has(&favorites, "temporary")
        && !columns("song_favorites").is_empty())
    {
        return Err(not_one());
    }
    Ok(conn)
}

/// The names typed in KaraokeMachine.
fn read_names(km: &Connection) -> Result<Vec<KmName>, DbError> {
    let mut statement = km.prepare(
        "SELECT id, title, artist FROM songs WHERE title IS NOT NULL OR artist IS NOT NULL",
    )?;
    let rows = statement
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<Result<_, _>>()?;
    Ok(rows)
}

/// KaraokeMachine's favorites, with their songs.
fn read_favorites(km: &Connection) -> Result<Vec<KmFavorite>, DbError> {
    let lists: Vec<(i64, String, bool)> = {
        let mut statement = km.prepare("SELECT id, name, temporary FROM favorites ORDER BY id")?;
        statement
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<Result<_, _>>()?
    };
    let mut members = km.prepare("SELECT song_id FROM song_favorites WHERE favorite_id = ?1")?;
    lists
        .into_iter()
        .map(|(id, name, temporary)| {
            let songs = members
                .query_map([id], |r| r.get(0))?
                .collect::<Result<Vec<String>, _>>()?;
            Ok((name, temporary, songs))
        })
        .collect()
}

/// The upper end of the ids a KaraokeMachine id starts: every id here is lowercase hex, and `g`
/// sorts after every hex digit.
fn prefix_end(km_id: &str) -> String {
    format!("{km_id}g")
}

impl Db {
    /// Imports from the KaraokeMachine `.kmbuild` at `path` what `what` asks for, in one
    /// transaction: nothing is written if any of it fails.
    pub fn import_kmbuild(&self, path: &Path, what: KmImport) -> Result<KmImported, DbError> {
        let km = open_kmbuild(path)?;
        let names = if what.names {
            read_names(&km)?
        } else {
            Vec::new()
        };
        let favorites = if what.favorites {
            read_favorites(&km)?
        } else {
            Vec::new()
        };
        drop(km);

        let source = path.display().to_string();
        let mut done = KmImported::default();
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut ids_of = tx.prepare("SELECT id FROM songs WHERE id >= ?1 AND id < ?2")?;
            let mut ids = |km_id: &str| -> Result<Vec<String>, DbError> {
                Ok(ids_of
                    .query_map(params![km_id, prefix_end(km_id)], |r| r.get(0))?
                    .collect::<Result<_, _>>()?)
            };

            let mut rename = tx.prepare(if what.overwrite_names {
                "UPDATE songs SET title = coalesce(?2, title), artist = coalesce(?3, artist)
                  WHERE id = ?1
                    AND (title IS NOT coalesce(?2, title) OR artist IS NOT coalesce(?3, artist))"
            } else {
                "UPDATE songs SET title = coalesce(title, ?2), artist = coalesce(artist, ?3)
                  WHERE id = ?1
                    AND ((title IS NULL AND ?2 IS NOT NULL) OR (artist IS NULL AND ?3 IS NOT NULL))"
            })?;
            for (km_id, title, artist) in &names {
                let here = ids(km_id)?;
                if here.is_empty() {
                    done.names_missing += 1;
                }
                for id in here {
                    done.renamed += rename.execute(params![id, title, artist])?;
                }
            }

            let mut missing = HashSet::new();
            let now = crate::timestamp();
            let mut file = tx.prepare(
                "INSERT OR IGNORE INTO song_favorites(song_id, favorite_id) VALUES (?1, ?2)",
            )?;
            for (name, temporary, songs) in &favorites {
                let mut here = Vec::new();
                for km_id in songs {
                    let found = ids(km_id)?;
                    if found.is_empty() {
                        missing.insert(km_id.as_str());
                    }
                    here.extend(found);
                }
                let existing: Option<(i64, Option<String>)> = tx
                    .query_row(
                        "SELECT id, imported_from FROM favorites WHERE name = ?1",
                        [name],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .optional()?;
                let favorite = match existing {
                    Some((_, None)) => {
                        done.taken.push(name.clone());
                        continue;
                    }
                    Some((id, Some(_))) => {
                        tx.execute(
                            "UPDATE favorites SET temporary = ?2, imported_from = ?3,
                                    imported_at = ?4 WHERE id = ?1",
                            params![id, temporary, source, now],
                        )?;
                        tx.execute("DELETE FROM song_favorites WHERE favorite_id = ?1", [id])?;
                        done.favorites_updated += 1;
                        id
                    }
                    // A list none of whose songs are here (KaraokeMachine's videos) is noise.
                    None if here.is_empty() => {
                        done.favorites_empty += 1;
                        continue;
                    }
                    None => {
                        tx.execute(
                            "INSERT INTO favorites(name, temporary, imported_from, imported_at)
                             VALUES (?1, ?2, ?3, ?4)",
                            params![name, temporary, source, now],
                        )?;
                        done.favorites_made += 1;
                        tx.last_insert_rowid()
                    }
                };
                for id in here {
                    done.filed += file.execute(params![id, favorite])?;
                }
            }
            done.favorites_missing = missing.len();

            if what.favorites {
                let kept: HashSet<&str> = favorites.iter().map(|(n, _, _)| n.as_str()).collect();
                let mut before = tx.prepare(
                    "SELECT name FROM favorites WHERE imported_from = ?1 ORDER BY name COLLATE NOCASE",
                )?;
                done.gone = before
                    .query_map([&source], |r| r.get::<_, String>(0))?
                    .collect::<Result<Vec<_>, _>>()?
                    .into_iter()
                    .filter(|n| !kept.contains(n.as_str()))
                    .collect();
            }
        }
        tx.commit()?;
        self.refold()?;
        Ok(done)
    }
}

/// The `.kmbuild` in `root`, if KaraokeMachine curates the same folder: what an import is offered
/// first.
pub fn kmbuild_in(root: &Path) -> Option<std::path::PathBuf> {
    let named = root.join(KMBUILD_FILE);
    if named.is_file() {
        return Some(named);
    }
    let mut found: Vec<_> = std::fs::read_dir(root)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case(KMBUILD_EXTENSION))
        })
        .collect();
    found.sort();
    found.into_iter().next()
}

/// KaraokeMachine's database's name in a folder it curates.
pub const KMBUILD_FILE: &str = "km-package-builder.kmbuild";

/// KaraokeMachine's database's extension.
pub const KMBUILD_EXTENSION: &str = "kmbuild";
