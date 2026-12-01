//! Packages: which songs go in one, by number, and the favorites it is sourced from.
//!
//! KaraokeMachine's packages without its volumes and held numbers: a PianoMachine package is one
//! `.pmpkg`. A song's number is the curator's; adding numbers it after the highest.

use rusqlite::{OptionalExtension, params};

use super::sql::{eff_artist, eff_title};
use super::{Db, DbError};
use crate::model::{FavoriteNode, PackageMember, PackageRow};
use crate::words::Said;

const PACKAGE_COLUMNS: &str = "p.id, p.name, p.publisher, p.version, p.start_number, p.out_path,
    p.built_at, (SELECT COUNT(*) FROM package_songs ps WHERE ps.package_id = p.id)";

fn package_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<PackageRow> {
    Ok(PackageRow {
        id: r.get(0)?,
        name: r.get(1)?,
        publisher: r.get(2)?,
        version: r.get(3)?,
        start_number: r.get(4)?,
        out_path: r.get(5)?,
        built_at: r.get(6)?,
        song_count: r.get(7)?,
    })
}

/// A package id from its name: lower case, words joined by `-`.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in pm_pkg::fold(name).chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-').to_owned();
    if out.is_empty() {
        "package".to_owned()
    } else {
        out
    }
}

impl Db {
    /// Every package, by name.
    pub fn packages(&self) -> Result<Vec<PackageRow>, DbError> {
        let mut statement = self.conn.prepare(&format!(
            "SELECT {PACKAGE_COLUMNS} FROM packages p ORDER BY p.name COLLATE NOCASE"
        ))?;
        let rows = statement
            .query_map([], package_row)?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    /// One package.
    pub fn package(&self, id: &str) -> Result<Option<PackageRow>, DbError> {
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {PACKAGE_COLUMNS} FROM packages p WHERE p.id = ?1"),
                [id],
                package_row,
            )
            .optional()?)
    }

    /// Makes a package; answers its id, made from its name and unique.
    pub fn create_package(
        &self,
        name: &str,
        publisher: Option<&str>,
        version: &str,
        start_number: u32,
    ) -> Result<String, DbError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(DbError::Refused(Said::new("refused-package-name")));
        }
        let base = slug(name);
        let mut id = base.clone();
        let mut n = 2;
        while self.package(&id)?.is_some() {
            id = format!("{base}-{n}");
            n += 1;
        }
        let version = if version.trim().is_empty() {
            "1"
        } else {
            version.trim()
        };
        self.conn.execute(
            "INSERT INTO packages(id, name, publisher, version, start_number, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                id,
                name,
                publisher.map(str::trim).filter(|p| !p.is_empty()),
                version,
                start_number.max(1),
                crate::timestamp()
            ],
        )?;
        Ok(id)
    }

    /// Changes a package's name, publisher, version and first number.
    pub fn update_package(
        &self,
        id: &str,
        name: &str,
        publisher: Option<&str>,
        version: &str,
        start_number: u32,
    ) -> Result<(), DbError> {
        if name.trim().is_empty() {
            return Err(DbError::Refused(Said::new("refused-package-name")));
        }
        self.conn.execute(
            "UPDATE packages SET name = ?2, publisher = ?3, version = ?4, start_number = ?5
              WHERE id = ?1",
            params![
                id,
                name.trim(),
                publisher.map(str::trim).filter(|p| !p.is_empty()),
                if version.trim().is_empty() {
                    "1"
                } else {
                    version.trim()
                },
                start_number.max(1)
            ],
        )?;
        Ok(())
    }

    /// Deletes a package; its songs stay.
    pub fn delete_package(&self, id: &str) -> Result<(), DbError> {
        self.conn
            .execute("DELETE FROM packages WHERE id = ?1", [id])?;
        Ok(())
    }

    /// The songs in a package, by number.
    pub fn members(&self, id: &str) -> Result<Vec<PackageMember>, DbError> {
        let mut statement = self.conn.prepare(&format!(
            "SELECT ps.number, s.id, {}, {}, s.duration_ms, s.suitability, s.user_score,
                    s.part_count,
                    (SELECT f.path FROM files f WHERE f.song_id = s.id ORDER BY f.path LIMIT 1)
               FROM package_songs ps JOIN songs s ON s.id = ps.song_id
              WHERE ps.package_id = ?1 ORDER BY ps.number",
            eff_title("s."),
            eff_artist("s.")
        ))?;
        let rows = statement
            .query_map([id], |r| {
                Ok(PackageMember {
                    number: r.get(0)?,
                    song_id: r.get(1)?,
                    title: r.get(2)?,
                    artist: r.get(3)?,
                    duration_ms: r.get(4)?,
                    suitability: r
                        .get::<_, Option<i64>>(5)?
                        .and_then(|v| u8::try_from(v).ok()),
                    user_score: r
                        .get::<_, Option<i64>>(6)?
                        .and_then(|v| u8::try_from(v).ok()),
                    part_count: r.get(7)?,
                    path: r.get(8)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    /// Adds every song in `ids` not already there, numbered after the highest (or from the
    /// package's first number). Answers how many were added.
    pub fn add_to_package(&self, id: &str, ids: &[String]) -> Result<usize, DbError> {
        let Some(package) = self.package(id)? else {
            return Err(DbError::Refused(
                Said::new("refused-no-package").with("id", id),
            ));
        };
        let tx = self.conn.unchecked_transaction()?;
        let mut next: u32 = tx.query_row(
            "SELECT coalesce(MAX(number) + 1, ?2) FROM package_songs WHERE package_id = ?1",
            params![id, package.start_number],
            |r| r.get(0),
        )?;
        let now = crate::timestamp();
        let mut added = 0;
        {
            let mut insert = tx.prepare(
                "INSERT OR IGNORE INTO package_songs(package_id, number, song_id, added_at)
                 SELECT ?1, ?2, id, ?4 FROM songs WHERE id = ?3",
            )?;
            for song in ids {
                let n = insert.execute(params![id, next, song, now])?;
                if n > 0 {
                    next += 1;
                    added += 1;
                }
            }
        }
        tx.commit()?;
        Ok(added)
    }

    /// Takes a song out of a package; the others keep their numbers.
    pub fn remove_from_package(&self, id: &str, song_id: &str) -> Result<(), DbError> {
        self.conn.execute(
            "DELETE FROM package_songs WHERE package_id = ?1 AND song_id = ?2",
            params![id, song_id],
        )?;
        Ok(())
    }

    /// Gives a song another number in its package, refusing one another song has.
    pub fn set_number(&self, id: &str, song_id: &str, number: u32) -> Result<(), DbError> {
        if number == 0 {
            return Err(DbError::Refused(Said::new("refused-number-from-one")));
        }
        let taken: Option<String> = self
            .conn
            .query_row(
                "SELECT song_id FROM package_songs WHERE package_id = ?1 AND number = ?2",
                params![id, number],
                |r| r.get(0),
            )
            .optional()?;
        if taken.as_deref().is_some_and(|other| other != song_id) {
            return Err(DbError::Refused(
                Said::new("refused-number-taken").with("number", number),
            ));
        }
        self.conn.execute(
            "UPDATE package_songs SET number = ?3 WHERE package_id = ?1 AND song_id = ?2",
            params![id, song_id, number],
        )?;
        Ok(())
    }

    /// Numbers a package's songs one after another from its first number, in their order.
    pub fn renumber(&self, id: &str) -> Result<(), DbError> {
        let Some(package) = self.package(id)? else {
            return Err(DbError::Refused(
                Said::new("refused-no-package").with("id", id),
            ));
        };
        let members = self.members(id)?;
        let tx = self.conn.unchecked_transaction()?;
        // Out of the way first, so no number is ever held twice.
        tx.execute(
            "UPDATE package_songs SET number = -number WHERE package_id = ?1",
            [id],
        )?;
        for (i, member) in members.iter().enumerate() {
            tx.execute(
                "UPDATE package_songs SET number = ?3 WHERE package_id = ?1 AND song_id = ?2",
                params![
                    id,
                    member.song_id,
                    package.start_number + u32::try_from(i).unwrap_or(0)
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// The favorites a package is sourced from.
    pub fn package_sources(&self, id: &str) -> Result<Vec<FavoriteNode>, DbError> {
        let sources: Vec<i64> = {
            let mut statement = self
                .conn
                .prepare("SELECT favorite_id FROM package_favorites WHERE package_id = ?1")?;
            statement
                .query_map([id], |r| r.get(0))?
                .collect::<Result<_, _>>()?
        };
        Ok(self
            .favorites()?
            .into_iter()
            .filter(|f| sources.contains(&f.id))
            .collect())
    }

    /// Sources a package from a favorite (or stops).
    pub fn set_package_source(&self, id: &str, favorite: i64, on: bool) -> Result<(), DbError> {
        if on {
            self.conn.execute(
                "INSERT OR IGNORE INTO package_favorites(package_id, favorite_id) VALUES (?1, ?2)",
                params![id, favorite],
            )?;
        } else {
            self.conn.execute(
                "DELETE FROM package_favorites WHERE package_id = ?1 AND favorite_id = ?2",
                params![id, favorite],
            )?;
        }
        Ok(())
    }

    /// Adds to a package every song of its source favorites that is not in it yet (and not thrown
    /// away), in title order. Answers how many were added.
    pub fn sync_package(&self, id: &str) -> Result<usize, DbError> {
        let ids: Vec<String> = {
            let mut statement = self.conn.prepare(
                "SELECT DISTINCT s.id, s.sort_title FROM songs s
                   JOIN song_favorites sf ON sf.song_id = s.id
                   JOIN package_favorites pf ON pf.favorite_id = sf.favorite_id
                  WHERE pf.package_id = ?1 AND s.deleted_at IS NULL AND s.merged_into IS NULL
                    AND s.id NOT IN (SELECT song_id FROM package_songs WHERE package_id = ?1)
                  ORDER BY s.sort_title, s.id",
            )?;
            statement
                .query_map([id], |r| r.get(0))?
                .collect::<Result<_, _>>()?
        };
        self.add_to_package(id, &ids)
    }

    /// Records where and when a package was built.
    pub fn mark_built(&self, id: &str, out_path: &str) -> Result<(), DbError> {
        self.conn.execute(
            "UPDATE packages SET out_path = ?2, built_at = ?3 WHERE id = ?1",
            params![id, out_path, crate::timestamp()],
        )?;
        Ok(())
    }

    /// Whether a song is in any package, for the curation tabs.
    pub fn package_count_of(&self, song_id: &str) -> Result<u32, DbError> {
        Ok(self.conn.query_row(
            "SELECT COUNT(*) FROM package_songs WHERE song_id = ?1",
            [song_id],
            |r| r.get(0),
        )?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_package_id_is_its_name_folded() {
        assert_eq!(slug("Músicas do Brasil, vol. 2"), "musicas-do-brasil-vol-2");
        assert_eq!(slug("!!"), "package");
    }
}
