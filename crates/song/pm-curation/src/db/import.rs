//! Importing what a person decided in KaraokeMachine: the song names, languages and notes typed
//! into a `.kmbuild`, and its favorites.
//!
//! **Songs are matched by their bytes.** KaraokeMachine's song id is the SHA-256 of the file's bytes
//! cut to its first 16 bytes (32 hex digits); this database keeps the whole hash, so a
//! KaraokeMachine id is the start of the id of the same file here. A song KaraokeMachine knows and
//! this folder does not is counted, never created.
//!
//! **The `.kmbuild` is only read**: it is opened read-only, and nothing here writes to it.
//!
//! **A song's fields fill blanks unless asked to overwrite**, field by field, as KaraokeMachine's
//! restore does: a title typed here survives an import that only fills, while the empty artist
//! beside it is filled. A field KaraokeMachine never set is never touched, and a language that is
//! not a language code is passed over and counted.
//!
//! **Favorites arrive read-only** ([`super::favorites`]), marked with the file they came from and
//! KaraokeMachine's own id for the list, so importing again finds the same list even after it was
//! renamed there, and renames it here too. The curator picks which lists to import ([`Db::kmbuild_lists`]
//! describes them); an import replaces the songs of a list it imported before, so a list follows
//! KaraokeMachine's. Its name here is KaraokeMachine's after [`IMPORTED_PREFIX`], which a favorite
//! made here cannot start with, so the two never clash; a list none of whose songs this folder
//! holds (KaraokeMachine's videos) is not made.

use std::collections::HashSet;
use std::path::Path;

use rusqlite::{Connection, OpenFlags, OptionalExtension, params};

use super::{Db, DbError};
use crate::words::Said;

/// What an imported favorite's name starts with, before KaraokeMachine's name for it.
pub const IMPORTED_PREFIX: &str = "KM: ";

/// The name here of the KaraokeMachine favorite called `name`.
#[must_use]
pub fn imported_name(name: &str) -> String {
    format!("{IMPORTED_PREFIX}{name}")
}

/// What to import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KmImport {
    /// The titles and artists typed in KaraokeMachine.
    pub names: bool,
    /// The languages set there.
    pub language: bool,
    /// The notes written there.
    pub notes: bool,
    /// Replace a field already set here, rather than only filling blanks.
    pub overwrite: bool,
    /// The favorites, with their songs.
    pub favorites: bool,
    /// Which of KaraokeMachine's favorites, by its id; `None` for all of them.
    pub lists: Option<Vec<i64>>,
}

impl Default for KmImport {
    fn default() -> Self {
        Self {
            names: true,
            language: true,
            notes: true,
            overwrite: false,
            favorites: true,
            lists: None,
        }
    }
}

impl KmImport {
    /// Whether any of a song's own fields is asked for.
    #[must_use]
    pub fn fields(&self) -> bool {
        self.names || self.language || self.notes
    }
}

/// What an import did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KmImported {
    /// Songs here whose title or artist changed.
    pub renamed: usize,
    /// Songs here whose language changed.
    pub languages: usize,
    /// Songs here whose notes changed.
    pub notes: usize,
    /// Languages passed over because they are not a language code.
    pub languages_refused: usize,
    /// Songs KaraokeMachine has fields for that this folder does not hold.
    pub songs_missing: usize,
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

/// A song's fields KaraokeMachine holds, those not asked for left out.
#[derive(Debug)]
struct KmFields {
    id: String,
    title: Option<String>,
    artist: Option<String>,
    language: Option<String>,
    notes: Option<String>,
}

/// A favorite KaraokeMachine holds.
#[derive(Debug)]
struct KmFavorite {
    /// KaraokeMachine's id for it.
    id: i64,
    name: String,
    temporary: bool,
    /// KaraokeMachine's ids of its songs.
    songs: Vec<String>,
}

/// One of KaraokeMachine's favorites, as Settings offers it for an import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KmList {
    /// KaraokeMachine's id for it.
    pub km_id: i64,
    /// Its name there.
    pub name: String,
    /// A working list there.
    pub temporary: bool,
    /// How many songs it has there.
    pub songs: usize,
    /// How many of them this folder holds.
    pub here: usize,
    /// The favorite it was imported as, if it was.
    pub imported: Option<i64>,
    /// A favorite made here has its name, so it cannot be imported.
    pub taken: bool,
}

/// What a KaraokeMachine favorite is here.
enum Here {
    /// The favorite imported from it before.
    Imported(i64),
    /// A favorite made here has its name.
    Taken,
    /// Nothing yet.
    New,
}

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
    // KaraokeMachine's songs carry a melody channel and no suggested parts, and its favorites can
    // be temporary: that tells a `.kmbuild` from a `.pmbuild` or any other SQLite file.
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
        && !has(&songs, "part_count")
        && has(&songs, "title")
        && has(&songs, "artist")
        && has(&favorites, "temporary")
        && !columns("song_favorites").is_empty())
    {
        return Err(not_one());
    }
    Ok(conn)
}

/// The song fields set in KaraokeMachine that `what` asks for.
fn read_fields(km: &Connection, what: &KmImport) -> Result<Vec<KmFields>, DbError> {
    let mut any = Vec::new();
    if what.names {
        any.push("title IS NOT NULL OR artist IS NOT NULL");
    }
    if what.language {
        any.push("nullif(trim(language), '') IS NOT NULL");
    }
    if what.notes {
        any.push("nullif(trim(notes), '') IS NOT NULL");
    }
    if any.is_empty() {
        return Ok(Vec::new());
    }
    let mut statement = km.prepare(&format!(
        "SELECT id, title, artist, nullif(trim(language), ''), nullif(trim(notes), '')
           FROM songs WHERE {}",
        any.join(" OR ")
    ))?;
    let rows = statement
        .query_map([], |r| {
            let names = |i| -> rusqlite::Result<Option<String>> {
                Ok(if what.names { r.get(i)? } else { None })
            };
            Ok(KmFields {
                id: r.get(0)?,
                title: names(1)?,
                artist: names(2)?,
                language: if what.language { r.get(3)? } else { None },
                notes: if what.notes { r.get(4)? } else { None },
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(rows)
}

/// Whether `tag` reads as a language code: `pt`, `yue`, `pt-BR`.
fn is_language_code(tag: &str) -> bool {
    let mut parts = tag.split('-');
    let primary = parts.next().unwrap_or_default();
    (2..=3).contains(&primary.len())
        && primary.bytes().all(|b| b.is_ascii_lowercase())
        && parts.all(|p| (1..=8).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphanumeric()))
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
            Ok(KmFavorite {
                id,
                name,
                temporary,
                songs,
            })
        })
        .collect()
}

/// How an import names the file it read: its absolute path, so the same file typed two ways is
/// one source.
fn source_of(path: &Path) -> String {
    std::path::absolute(path)
        .unwrap_or_else(|_| path.to_owned())
        .display()
        .to_string()
}

/// What `list` is here: the favorite imported from it (by KaraokeMachine's id and the file, else
/// an imported favorite of its name, so a moved file still finds its lists), a favorite made here
/// under its name, or nothing.
fn here_of(conn: &Connection, source: &str, list: &KmFavorite) -> Result<Here, DbError> {
    let by_id: Option<i64> = conn
        .query_row(
            "SELECT id FROM favorites WHERE imported_from = ?1 AND imported_id = ?2",
            params![source, list.id],
            |r| r.get(0),
        )
        .optional()?;
    if let Some(id) = by_id {
        return Ok(Here::Imported(id));
    }
    let by_name: Option<(i64, Option<String>)> = conn
        .query_row(
            "SELECT id, imported_from FROM favorites WHERE name = ?1",
            [imported_name(&list.name)],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    Ok(match by_name {
        Some((id, Some(_))) => Here::Imported(id),
        Some((_, None)) => Here::Taken,
        None => Here::New,
    })
}

/// The upper end of the ids a KaraokeMachine id starts: every id here is lowercase hex, and `g`
/// sorts after every hex digit.
fn prefix_end(km_id: &str) -> String {
    format!("{km_id}g")
}

impl Db {
    /// KaraokeMachine's favorites in the `.kmbuild` at `path`, each with what it is here.
    pub fn kmbuild_lists(&self, path: &Path) -> Result<Vec<KmList>, DbError> {
        let km = open_kmbuild(path)?;
        let favorites = read_favorites(&km)?;
        drop(km);
        let source = source_of(path);
        let mut ids_of = self
            .conn
            .prepare("SELECT 1 FROM songs WHERE id >= ?1 AND id < ?2 LIMIT 1")?;
        favorites
            .into_iter()
            .map(|list| {
                let mut here = 0;
                for km_id in &list.songs {
                    if ids_of.exists(params![km_id, prefix_end(km_id)])? {
                        here += 1;
                    }
                }
                let found = here_of(&self.conn, &source, &list)?;
                Ok(KmList {
                    km_id: list.id,
                    songs: list.songs.len(),
                    here,
                    imported: match found {
                        Here::Imported(id) => Some(id),
                        _ => None,
                    },
                    taken: matches!(found, Here::Taken),
                    name: list.name,
                    temporary: list.temporary,
                })
            })
            .collect()
    }

    /// Imports from the KaraokeMachine `.kmbuild` at `path` what `what` asks for, in one
    /// transaction: nothing is written if any of it fails.
    pub fn import_kmbuild(&self, path: &Path, what: &KmImport) -> Result<KmImported, DbError> {
        let km = open_kmbuild(path)?;
        let fields = read_fields(&km, what)?;
        let favorites = if what.favorites {
            read_favorites(&km)?
        } else {
            Vec::new()
        };
        drop(km);

        let source = source_of(path);
        let mut done = KmImported::default();
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut ids_of = tx.prepare("SELECT id FROM songs WHERE id >= ?1 AND id < ?2")?;
            let mut ids = |km_id: &str| -> Result<Vec<String>, DbError> {
                Ok(ids_of
                    .query_map(params![km_id, prefix_end(km_id)], |r| r.get(0))?
                    .collect::<Result<_, _>>()?)
            };

            let mut rename = tx.prepare(if what.overwrite {
                "UPDATE songs SET title = coalesce(?2, title), artist = coalesce(?3, artist)
                  WHERE id = ?1
                    AND (title IS NOT coalesce(?2, title) OR artist IS NOT coalesce(?3, artist))"
            } else {
                "UPDATE songs SET title = coalesce(title, ?2), artist = coalesce(artist, ?3)
                  WHERE id = ?1
                    AND ((title IS NULL AND ?2 IS NOT NULL) OR (artist IS NULL AND ?3 IS NOT NULL))"
            })?;
            // One statement per field, filling or overwriting; a NULL from KaraokeMachine is
            // never written.
            let field = |column: &str| {
                if what.overwrite {
                    format!(
                        "UPDATE songs SET {column} = ?2
                          WHERE id = ?1 AND ?2 IS NOT NULL AND {column} IS NOT ?2"
                    )
                } else {
                    format!(
                        "UPDATE songs SET {column} = ?2
                          WHERE id = ?1 AND ?2 IS NOT NULL AND {column} IS NULL"
                    )
                }
            };
            let mut set_language = tx.prepare(&field("language"))?;
            let mut set_notes = tx.prepare(&field("notes"))?;
            for song in &fields {
                let here = ids(&song.id)?;
                if here.is_empty() {
                    done.songs_missing += 1;
                    continue;
                }
                let language = song.language.as_deref().filter(|l| is_language_code(l));
                if song.language.is_some() && language.is_none() {
                    done.languages_refused += 1;
                }
                for id in here {
                    if song.title.is_some() || song.artist.is_some() {
                        done.renamed += rename.execute(params![id, song.title, song.artist])?;
                    }
                    done.languages += set_language.execute(params![id, language])?;
                    done.notes += set_notes.execute(params![id, song.notes])?;
                }
            }

            let mut missing = HashSet::new();
            let now = crate::timestamp();
            let mut file = tx.prepare(
                "INSERT OR IGNORE INTO song_favorites(song_id, favorite_id) VALUES (?1, ?2)",
            )?;
            let chosen =
                |list: &KmFavorite| what.lists.as_ref().is_none_or(|ids| ids.contains(&list.id));
            for list in favorites.iter().filter(|l| chosen(l)) {
                let mut here = Vec::new();
                for km_id in &list.songs {
                    let found = ids(km_id)?;
                    if found.is_empty() {
                        missing.insert(km_id.as_str());
                    }
                    here.extend(found);
                }
                let name = imported_name(&list.name);
                let favorite = match here_of(&tx, &source, list)? {
                    Here::Taken => {
                        done.taken.push(name);
                        continue;
                    }
                    Here::Imported(id) => {
                        // Renamed in KaraokeMachine: renamed here, unless another favorite here
                        // has that name.
                        let clash: bool = tx.query_row(
                            "SELECT EXISTS(SELECT 1 FROM favorites WHERE name = ?1 AND id <> ?2)",
                            params![name, id],
                            |r| r.get(0),
                        )?;
                        if clash {
                            done.taken.push(name);
                        } else {
                            tx.execute(
                                "UPDATE favorites SET name = ?2 WHERE id = ?1",
                                params![id, name],
                            )?;
                        }
                        tx.execute(
                            "UPDATE favorites SET temporary = ?2, imported_from = ?3,
                                    imported_id = ?4, imported_at = ?5 WHERE id = ?1",
                            params![id, list.temporary, source, list.id, now],
                        )?;
                        tx.execute("DELETE FROM song_favorites WHERE favorite_id = ?1", [id])?;
                        done.favorites_updated += 1;
                        id
                    }
                    // A list none of whose songs are here (KaraokeMachine's videos) is noise.
                    Here::New if here.is_empty() => {
                        done.favorites_empty += 1;
                        continue;
                    }
                    Here::New => {
                        tx.execute(
                            "INSERT INTO favorites(name, temporary, imported_from, imported_id,
                                                   imported_at)
                             VALUES (?1, ?2, ?3, ?4, ?5)",
                            params![name, list.temporary, source, list.id, now],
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
                let kept: HashSet<i64> = favorites.iter().map(|l| l.id).collect();
                let mut before = tx.prepare(
                    "SELECT name, imported_id FROM favorites WHERE imported_from = ?1
                      ORDER BY name COLLATE NOCASE",
                )?;
                done.gone = before
                    .query_map([&source], |r| {
                        Ok((r.get::<_, String>(0)?, r.get::<_, Option<i64>>(1)?))
                    })?
                    .collect::<Result<Vec<_>, _>>()?
                    .into_iter()
                    .filter(|(_, id)| id.is_none_or(|id| !kept.contains(&id)))
                    .map(|(name, _)| name)
                    .collect();
            }
        }
        tx.execute(
            "INSERT INTO settings(key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![crate::settings::KMBUILD, source],
        )?;
        tx.commit()?;
        self.refold()?;
        Ok(done)
    }
}

/// The `.kmbuild` an import is offered: the one imported from last, else the one in the folder, if
/// KaraokeMachine curates the same folder.
pub fn kmbuild_offered(db: &Db) -> Result<Option<std::path::PathBuf>, DbError> {
    Ok(db
        .setting(crate::settings::KMBUILD)?
        .map(std::path::PathBuf::from)
        .or_else(|| kmbuild_in(db.root())))
}

/// The `.kmbuild` in `root`, if KaraokeMachine curates the same folder.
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
