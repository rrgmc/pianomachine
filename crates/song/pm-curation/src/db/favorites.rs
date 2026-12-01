//! Favorites: named lists a song is filed in, as KaraokeMachine's. A favorite can be a working list
//! (`temporary`), where a song waits instead of being filed.
//!
//! A favorite imported from KaraokeMachine ([`super::import`]) is read-only: no song is filed in it
//! or taken out, and it is not renamed or made a working list, since the next import would undo
//! any of it. It can be deleted, which leaves its songs, and the next import brings it back.

use rusqlite::types::Value;
use rusqlite::{OptionalExtension, Row, params};

use super::{Db, DbError};
use crate::model::FavoriteNode;
use crate::words::Said;

impl Db {
    /// Every favorite, filings first, then working lists, each by name.
    pub fn favorites(&self) -> Result<Vec<FavoriteNode>, DbError> {
        let mut statement = self.conn.prepare(
            "SELECT f.id, f.name, f.temporary,
                    (SELECT COUNT(*) FROM song_favorites sf WHERE sf.favorite_id = f.id),
                    f.imported_from
               FROM favorites f ORDER BY f.temporary, f.name COLLATE NOCASE",
        )?;
        let rows = statement
            .query_map([], favorite_node)?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    /// Refuses a change to a favorite imported from KaraokeMachine.
    fn refuse_imported(&self, id: i64) -> Result<(), DbError> {
        let imported: Option<(String, Option<String>)> = self
            .conn
            .query_row(
                "SELECT name, imported_from FROM favorites WHERE id = ?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        match imported {
            Some((name, Some(_))) => Err(DbError::Refused(
                Said::new("refused-favorite-imported").with("name", name),
            )),
            _ => Ok(()),
        }
    }

    /// One favorite.
    pub fn favorite(&self, id: i64) -> Result<Option<FavoriteNode>, DbError> {
        Ok(self.favorites()?.into_iter().find(|f| f.id == id))
    }

    /// Makes a favorite, refusing a name already taken; answers its id.
    pub fn create_favorite(&self, name: &str) -> Result<i64, DbError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(DbError::Refused(Said::new("refused-favorite-name")));
        }
        refuse_imported_name(name)?;
        if self.favorite_named(name)?.is_some() {
            return Err(DbError::Refused(
                Said::new("refused-favorite-taken").with("name", name),
            ));
        }
        self.conn
            .execute("INSERT INTO favorites(name) VALUES (?1)", [name])?;
        Ok(self.conn.last_insert_rowid())
    }

    /// The favorite called `name`, if any.
    pub fn favorite_named(&self, name: &str) -> Result<Option<i64>, DbError> {
        Ok(self
            .conn
            .query_row("SELECT id FROM favorites WHERE name = ?1", [name], |r| {
                r.get(0)
            })
            .optional()?)
    }

    /// Renames a favorite, refusing a name another one has.
    pub fn rename_favorite(&self, id: i64, name: &str) -> Result<(), DbError> {
        self.refuse_imported(id)?;
        let name = name.trim();
        if name.is_empty() {
            return Err(DbError::Refused(Said::new("refused-favorite-name")));
        }
        refuse_imported_name(name)?;
        if self.favorite_named(name)?.is_some_and(|other| other != id) {
            return Err(DbError::Refused(
                Said::new("refused-favorite-taken").with("name", name),
            ));
        }
        self.conn.execute(
            "UPDATE favorites SET name = ?2 WHERE id = ?1",
            params![id, name],
        )?;
        Ok(())
    }

    /// Makes a favorite a working list, or a filing.
    pub fn set_favorite_temporary(&self, id: i64, temporary: bool) -> Result<(), DbError> {
        self.refuse_imported(id)?;
        self.conn.execute(
            "UPDATE favorites SET temporary = ?2 WHERE id = ?1",
            params![id, temporary],
        )?;
        Ok(())
    }

    /// Deletes a favorite; its songs stay.
    pub fn delete_favorite(&self, id: i64) -> Result<(), DbError> {
        self.conn
            .execute("DELETE FROM favorites WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Files a song in a favorite, or takes it out when it is there. Answers whether it is in now.
    pub fn toggle_favorite(&self, song_id: &str, favorite_id: i64) -> Result<bool, DbError> {
        self.refuse_imported(favorite_id)?;
        let removed = self.conn.execute(
            "DELETE FROM song_favorites WHERE song_id = ?1 AND favorite_id = ?2",
            params![song_id, favorite_id],
        )?;
        if removed > 0 {
            return Ok(false);
        }
        self.conn.execute(
            "INSERT INTO song_favorites(song_id, favorite_id) VALUES (?1, ?2)",
            params![song_id, favorite_id],
        )?;
        Ok(true)
    }

    /// Files every song in `ids` in a favorite (or takes them out). Answers how many changed.
    pub fn file_songs(
        &self,
        ids: &[String],
        favorite_id: i64,
        add: bool,
    ) -> Result<usize, DbError> {
        self.refuse_imported(favorite_id)?;
        self.each_chunk(ids, Value::Integer(favorite_id), |holes| {
            if add {
                format!(
                    "INSERT OR IGNORE INTO song_favorites(song_id, favorite_id)
                     SELECT id, ?1 FROM songs WHERE id IN ({holes})"
                )
            } else {
                format!(
                    "DELETE FROM song_favorites WHERE favorite_id = ?1 AND song_id IN ({holes})"
                )
            }
        })
    }
}

/// Refuses a name only an imported favorite may have, so one made here never clashes with one.
fn refuse_imported_name(name: &str) -> Result<(), DbError> {
    let prefix = super::import::IMPORTED_PREFIX;
    if name
        .get(..prefix.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
    {
        return Err(DbError::Refused(
            Said::new("refused-favorite-km-prefix").with("prefix", prefix.trim()),
        ));
    }
    Ok(())
}

/// A favorite from a row of `id, name, temporary, song count, imported_from`.
pub(super) fn favorite_node(r: &Row<'_>) -> rusqlite::Result<FavoriteNode> {
    Ok(FavoriteNode {
        id: r.get(0)?,
        name: r.get(1)?,
        temporary: r.get(2)?,
        song_count: r.get(3)?,
        imported_from: r.get(4)?,
    })
}
