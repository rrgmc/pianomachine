//! The curation database: `pm-package-builder.pmbuild`, SQLite, in the root folder it curates.
//!
//! Split as KaraokeMachine's `km-curation::db` is: the SQL fragments and row readers in [`sql`],
//! the browse filter in [`filter`], and an `impl Db` block per subject (songs, favorites,
//! packages, the scan's writes, duplicate groups). Every block takes the one connection a [`Db`]
//! holds; a scan opens a [`Db`] of its own on the same file, and WAL lets pages read while it
//! writes.

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension, params};

use crate::model::Counts;
use crate::workspace;

mod dupes;
pub mod edits;
pub mod favorites;
pub mod filter;
pub mod import;
pub mod packages;
pub mod scan;
pub mod songs;
pub mod sql;

pub use filter::{Filter, Page};
/// SQLite's own error and its codes, for a caller telling a busy database from a broken one.
pub use rusqlite::{Error as SqlError, ErrorCode};

/// The schema, applied on every open.
const SCHEMA: &str = include_str!("schema.sql");

/// The schema's version, in `PRAGMA user_version`. A database from a newer build is refused rather
/// than opened, so this build never curates a corpus with columns it does not know.
pub const SCHEMA_VERSION: i64 = 7;

/// What brings a database of each older version up to the next: version 1 gains the lyrics
/// suitability, which the next scan fills in, since every row's analysis revision is older;
/// version 2 gains the mark of a favorite imported from KaraokeMachine; version 3 gains the melody
/// channel, which the next scan fills in, as the analysis revision moved with it; version 4 keeps
/// the scan's parts and fixes as `det_parts` and `det_fixes`, beside the curator's; version 5
/// gains the chord stats, which the next scan fills in, as the analysis revision moved with them;
/// version 6 gains how far its chords can be believed, filled in the same way.
const MIGRATIONS: &[&str] = &[
    "ALTER TABLE songs ADD COLUMN lyrics_suitability INTEGER;
     ALTER TABLE songs ADD COLUMN suitability_lyrics INTEGER;
     ALTER TABLE songs ADD COLUMN suitability_sync INTEGER;
     ALTER TABLE songs ADD COLUMN lyrics_warnings TEXT NOT NULL DEFAULT '[]';",
    "ALTER TABLE favorites ADD COLUMN imported_from TEXT;
     ALTER TABLE favorites ADD COLUMN imported_id INTEGER;
     ALTER TABLE favorites ADD COLUMN imported_at TEXT;",
    "ALTER TABLE songs ADD COLUMN melody_channel INTEGER;
     ALTER TABLE songs ADD COLUMN melody_confidence REAL;
     ALTER TABLE songs ADD COLUMN melody_abstained TEXT;
     ALTER TABLE songs ADD COLUMN melody_signals TEXT NOT NULL DEFAULT '[]';",
    "ALTER TABLE songs RENAME COLUMN parts TO det_parts;
     ALTER TABLE songs RENAME COLUMN fixes TO det_fixes;
     ALTER TABLE songs ADD COLUMN parts TEXT;
     ALTER TABLE songs ADD COLUMN fixes TEXT;",
    "ALTER TABLE songs ADD COLUMN chord_marks INTEGER;
     ALTER TABLE songs ADD COLUMN chord_coverage INTEGER;
     ALTER TABLE songs ADD COLUMN chord_agreement INTEGER;",
    "ALTER TABLE songs ADD COLUMN chord_confidence INTEGER;",
];

/// What went wrong with the database.
#[derive(Debug, thiserror::Error)]
pub enum DbError {
    /// SQLite refused.
    #[error("{0}")]
    Sql(#[from] rusqlite::Error),
    /// The folder holds no database, and opening was not asked to create one.
    #[error("{0} has not been curated yet: it holds no .pmbuild")]
    NotIndexed(PathBuf),
    /// The folder is not there.
    #[error("{0} is not a folder")]
    NotAFolder(PathBuf),
    /// A newer build wrote this database.
    #[error("this .pmbuild was written by a newer Package Builder (schema {0}); update this one")]
    Newer(i64),
    /// A request that makes no sense, in words for the person who made it.
    #[error("{0}")]
    Refused(crate::words::Said),
    /// A file could not be read or written.
    #[error("{0}")]
    Io(#[from] std::io::Error),
}

impl DbError {
    /// What went wrong, in `catalog`'s language. SQLite's and the disk's own words stay as they
    /// are: they are read by whoever reports the fault, not acted on.
    #[must_use]
    pub fn said(&self, catalog: &sm_locale::Catalog) -> String {
        use crate::words::Said;
        let said = match self {
            Self::NotIndexed(path) => Said::new("refused-not-indexed").with("path", path.display()),
            Self::NotAFolder(path) => {
                Said::new("refused-not-a-folder").with("path", path.display())
            }
            Self::Newer(schema) => Said::new("refused-newer").with("schema", schema),
            Self::Refused(said) => said.clone(),
            Self::Sql(_) | Self::Io(_) => return self.to_string(),
        };
        said.in_catalog(catalog)
    }
}

/// An open curation database, and the root folder it curates.
pub struct Db {
    pub(crate) conn: Connection,
    root: PathBuf,
}

impl std::fmt::Debug for Db {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Db").field("root", &self.root).finish()
    }
}

impl Db {
    /// Opens the database of the folder at `root`, creating it when `create` is set.
    pub fn open(root: &Path, create: bool) -> Result<Self, DbError> {
        if !root.is_dir() {
            return Err(DbError::NotAFolder(root.to_owned()));
        }
        let path = match workspace::find_db(root) {
            Some(path) => path,
            None if create => root.join(workspace::DB_FILE),
            None => return Err(DbError::NotIndexed(root.to_owned())),
        };
        Self::open_file(&path, root)
    }

    /// Opens the database file at `path`, curating `root`.
    pub fn open_file(path: &Path, root: &Path) -> Result<Self, DbError> {
        let conn = Connection::open(path)?;
        conn.busy_timeout(std::time::Duration::from_secs(10))?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON;",
        )?;
        let version: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if version > SCHEMA_VERSION {
            return Err(DbError::Newer(version));
        }
        // Version 0 is a new file: the schema creates it whole.
        if version >= 1 {
            for migration in &MIGRATIONS[usize::try_from(version - 1).unwrap_or(0)..] {
                conn.execute_batch(migration)?;
            }
        }
        conn.execute_batch(SCHEMA)?;
        conn.execute_batch(&format!("PRAGMA user_version = {SCHEMA_VERSION}"))?;
        let db = Self {
            conn,
            root: root.to_owned(),
        };
        db.refold()?;
        Ok(db)
    }

    /// The folder curated.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The absolute path of a file given relative to the root, refused when it would leave the
    /// root: a `.pmbuild` is a document that can come from anywhere, and a path in it is a claim.
    pub fn absolute(&self, relative: &str) -> Option<PathBuf> {
        let rel = Path::new(relative);
        let safe = rel
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)));
        safe.then(|| self.root.join(rel))
    }

    /// What the header counts.
    pub fn counts(&self) -> Result<Counts, DbError> {
        let one = |sql: &str| -> Result<u32, DbError> {
            Ok(self.conn.query_row(sql, [], |row| row.get::<_, u32>(0))?)
        };
        Ok(Counts {
            songs: one(&format!(
                "SELECT COUNT(*) FROM songs s WHERE {} AND s.duplicate_of IS NULL",
                sql::browsable("s.")
            ))?,
            files: one("SELECT COUNT(*) FROM files")?,
            failed: one("SELECT COUNT(*) FROM files f WHERE f.scan_status <> 'ok'
                   AND f.id NOT IN (SELECT file_id FROM dismissed_failures)")?,
            favorites: one("SELECT COUNT(*) FROM favorites")?,
        })
    }

    /// A setting, or `None` when it was never set.
    pub fn setting(&self, key: &str) -> Result<Option<String>, DbError> {
        Ok(self
            .conn
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
                row.get(0)
            })
            .optional()?)
    }

    /// Sets a setting.
    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), DbError> {
        self.conn.execute(
            "INSERT INTO settings(key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    /// Fills the sort keys of every song whose title or artist changed: [`pm_pkg::fold`], the
    /// alphabet the player's own song list sorts by.
    pub fn refold(&self) -> Result<usize, DbError> {
        let rows: Vec<(String, String, Option<String>)> = {
            let mut statement = self.conn.prepare(&format!(
                "SELECT id, {}, {} FROM songs WHERE sort_title IS NULL",
                sql::eff_title(""),
                sql::eff_artist("")
            ))?;
            let mapped =
                statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
            mapped.collect::<Result<_, _>>()?
        };
        if rows.is_empty() {
            return Ok(0);
        }
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut update =
                tx.prepare("UPDATE songs SET sort_title = ?2, sort_artist = ?3 WHERE id = ?1")?;
            for (id, title, artist) in &rows {
                update.execute(params![
                    id,
                    pm_pkg::fold(title),
                    artist.as_deref().map(pm_pkg::fold)
                ])?;
            }
        }
        tx.commit()?;
        Ok(rows.len())
    }

    /// When the last scan finished, if one has.
    pub fn last_scan(&self) -> Result<Option<String>, DbError> {
        self.setting(crate::settings::LAST_SCAN)
    }
}
