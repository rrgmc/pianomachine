//! Songs: the browse list, one song, and what a person decides about them.

use rusqlite::types::Value;
use rusqlite::{OptionalExtension, params, params_from_iter};

use super::filter::{Filter, PAGE_SIZE, Page};
use super::sql::{self, ID_CHUNK, browse_columns, song_row};
use super::{Db, DbError};
use crate::model::{FavoriteNode, LyricHit, SongDetail, SongRow};
use crate::words::Said;

impl Db {
    /// A page of the browse list.
    pub fn song_rows(&self, filter: &Filter) -> Result<Page<SongRow>, DbError> {
        let (clause, mut values) = filter.to_sql();
        let total: i64 = self.conn.query_row(
            &format!("SELECT COUNT(*) FROM songs s WHERE {clause}"),
            params_from_iter(values.iter()),
            |row| row.get(0),
        )?;
        let total = usize::try_from(total).unwrap_or(0);
        let offset = if filter.offset >= total {
            total.saturating_sub(1) / PAGE_SIZE * PAGE_SIZE
        } else {
            filter.offset / PAGE_SIZE * PAGE_SIZE
        };
        values.push(Value::Integer(i64::try_from(PAGE_SIZE).unwrap_or(100)));
        values.push(Value::Integer(i64::try_from(offset).unwrap_or(0)));
        let n = values.len();
        let mut statement = self.conn.prepare(&format!(
            "SELECT {} FROM songs s WHERE {clause} ORDER BY {} LIMIT ?{} OFFSET ?{n}",
            browse_columns(),
            filter.order_by(),
            n - 1,
        ))?;
        let rows = statement
            .query_map(params_from_iter(values.iter()), song_row)?
            .collect::<Result<_, _>>()?;
        Ok(Page {
            rows,
            total,
            offset,
        })
    }

    /// The ids of every song the filter matches, in its order.
    pub fn song_ids(&self, filter: &Filter) -> Result<Vec<String>, DbError> {
        let (clause, values) = filter.to_sql();
        let mut statement = self.conn.prepare(&format!(
            "SELECT s.id FROM songs s WHERE {clause} ORDER BY {}",
            filter.order_by()
        ))?;
        let ids = statement
            .query_map(params_from_iter(values.iter()), |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(ids)
    }

    /// One song as a browse row.
    pub fn song_row(&self, id: &str) -> Result<Option<SongRow>, DbError> {
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {} FROM songs s WHERE s.id = ?1", browse_columns()),
                [id],
                song_row,
            )
            .optional()?)
    }

    /// Everything the song page shows.
    pub fn song(&self, id: &str) -> Result<Option<SongDetail>, DbError> {
        let Some(row) = self.song_row(id)? else {
            return Ok(None);
        };
        let mut detail = self.conn.query_row(
            "SELECT det_title, det_artist, stem, coalesce(note_count, 0), coalesce(channel_count, 0),
                    coalesce(line_count, 0), coalesce(parts, det_parts),
                    coalesce(fixes, det_fixes), suitability_arrangement,
                    suitability_channels, suitability_selectors, suitability_range,
                    coalesce(default_transpose, 0), notes, lyrics, first_seen, updated_at,
                    suitability_lyrics, suitability_sync, lyrics_warnings, melody_channel,
                    melody_confidence, melody_abstained, melody_signals, chord_marks,
                    chord_coverage, chord_agreement, chord_confidence
               FROM songs WHERE id = ?1",
            [id],
            |r| {
                let component = |i: usize| -> rusqlite::Result<Option<u8>> {
                    Ok(r.get::<_, Option<i64>>(i)?.and_then(|v| u8::try_from(v).ok()))
                };
                Ok(SongDetail {
                    det_title: r.get(0)?,
                    det_artist: r.get(1)?,
                    stem: r.get(2)?,
                    note_count: r.get(3)?,
                    channel_count: r.get(4)?,
                    line_count: r.get(5)?,
                    parts: r.get(6)?,
                    fixes: r.get(7)?,
                    components: [component(8)?, component(9)?, component(10)?, component(11)?],
                    default_transpose: i8::try_from(r.get::<_, i64>(12)?).unwrap_or(0),
                    notes: r.get(13)?,
                    lyrics: r.get(14)?,
                    first_seen: r.get(15)?,
                    updated_at: r.get(16)?,
                    lyrics_components: [component(17)?, component(18)?],
                    lyrics_warnings: r.get(19)?,
                    melody_channel: component(20)?,
                    melody_confidence: r.get(21)?,
                    melody_abstained: r.get(22)?,
                    melody_signals: r.get(23)?,
                    chord_marks: r
                        .get::<_, Option<i64>>(24)?
                        .and_then(|v| u32::try_from(v).ok()),
                    chord_coverage: component(25)?,
                    chord_agreement: component(26)?,
                    chord_confidence: component(27)?,
                    ..SongDetail::default()
                })
            },
        )?;
        detail.favorites = self.favorites_of(id)?;
        detail.packages = {
            let mut statement = self.conn.prepare(
                "SELECT p.id, p.name, ps.number FROM package_songs ps
                   JOIN packages p ON p.id = ps.package_id WHERE ps.song_id = ?1 ORDER BY p.name",
            )?;
            statement
                .query_map([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect::<Result<_, _>>()?
        };
        detail.versions = {
            let head = row.duplicate_of.clone().unwrap_or_else(|| row.id.clone());
            let mut statement = self.conn.prepare(&format!(
                "SELECT {} FROM songs s WHERE (s.id = ?1 OR s.duplicate_of = ?1) AND s.id <> ?2
                   ORDER BY s.suitability DESC, s.file_count DESC, s.id",
                browse_columns()
            ))?;
            statement
                .query_map(params![head, id], song_row)?
                .collect::<Result<_, _>>()?
        };
        detail.row = row;
        Ok(Some(detail))
    }

    /// The favorites a song is in.
    pub fn favorites_of(&self, id: &str) -> Result<Vec<FavoriteNode>, DbError> {
        let mut statement = self.conn.prepare(
            "SELECT f.id, f.name, f.temporary,
                    (SELECT COUNT(*) FROM song_favorites x WHERE x.favorite_id = f.id),
                    f.imported_from
               FROM song_favorites sf JOIN favorites f ON f.id = sf.favorite_id
              WHERE sf.song_id = ?1 ORDER BY f.temporary, f.name",
        )?;
        let rows = statement
            .query_map([id], super::favorites::favorite_node)?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    /// Sets the title and artist a person chose; empty clears back to what the file said.
    pub fn rename(&self, id: &str, title: &str, artist: &str) -> Result<(), DbError> {
        let none_if_empty = |s: &str| {
            let s = s.trim();
            (!s.is_empty()).then(|| s.to_owned())
        };
        self.conn.execute(
            "UPDATE songs SET title = ?2, artist = ?3 WHERE id = ?1",
            params![id, none_if_empty(title), none_if_empty(artist)],
        )?;
        self.refold()?;
        Ok(())
    }

    /// Sets the curator's rating, 0–10, or clears it, and scores the song again with it: the
    /// rating is the suitability's fifth component.
    pub fn set_user_score(&self, id: &str, score: Option<u8>) -> Result<(), DbError> {
        let score = score.map(|s| s.min(10));
        let row: Option<StoredScore> = self
            .conn
            .query_row(
                "SELECT suitability_arrangement, suitability_channels, suitability_selectors,
                        suitability_range, warnings FROM songs WHERE id = ?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .optional()?;
        let Some((a, c, s, r, warnings)) = row else {
            return Err(DbError::Refused(
                Said::new("refused-no-song").with("id", id),
            ));
        };
        let suitability = match (a, c, s, r) {
            (Some(a), Some(c), Some(s), Some(r)) => Some(rescore([a, c, s, r], score)),
            _ => None,
        };
        let warnings = with_rated_warning(&warnings, score.is_some());
        self.conn.execute(
            "UPDATE songs SET user_score = ?2, suitability = coalesce(?3, suitability),
                              warnings = ?4 WHERE id = ?1",
            params![id, score, suitability, warnings],
        )?;
        Ok(())
    }

    /// Sets a person's notes about a song.
    pub fn set_notes(&self, id: &str, notes: &str) -> Result<(), DbError> {
        let notes = notes.trim();
        self.conn.execute(
            "UPDATE songs SET notes = ?2 WHERE id = ?1",
            params![id, (!notes.is_empty()).then_some(notes)],
        )?;
        Ok(())
    }

    /// Sets the language of every song in `ids`; empty clears it. Answers how many changed.
    pub fn set_language(&self, ids: &[String], language: &str) -> Result<usize, DbError> {
        let language = language.trim();
        let value = if language.is_empty() {
            Value::Null
        } else {
            Value::Text(language.to_owned())
        };
        self.each_chunk(ids, value, |holes| {
            format!("UPDATE songs SET language = ?1 WHERE id IN ({holes})")
        })
    }

    /// Throws away (or brings back) every song in `ids`. Answers how many changed.
    pub fn set_deleted(&self, ids: &[String], deleted: bool) -> Result<usize, DbError> {
        let to = if deleted {
            "strftime('%Y-%m-%dT%H:%M:%SZ', 'now')"
        } else {
            "NULL"
        };
        let only = if deleted {
            "deleted_at IS NULL"
        } else {
            "deleted_at IS NOT NULL"
        };
        self.each_chunk(ids, Value::Null, |holes| {
            format!("UPDATE songs SET deleted_at = {to} WHERE {only} AND id IN ({holes})")
        })
    }

    /// Files every song in `ids` under `tag` (or takes them out). Answers how many changed.
    pub fn tag_songs(&self, ids: &[String], tag: &str, add: bool) -> Result<usize, DbError> {
        let tag = tag.trim();
        if tag.is_empty() {
            return Err(DbError::Refused(Said::new("refused-tag-name")));
        }
        if add {
            self.conn.execute(
                "INSERT OR IGNORE INTO tags(name, sort_key) VALUES (?1, ?2)",
                params![tag, pm_pkg::fold(tag)],
            )?;
        }
        let changed = self.each_chunk(ids, Value::Text(tag.to_owned()), |holes| {
            if add {
                format!(
                    "INSERT OR IGNORE INTO song_tags(song_id, tag)
                     SELECT id, ?1 FROM songs WHERE id IN ({holes})"
                )
            } else {
                format!("DELETE FROM song_tags WHERE tag = ?1 AND song_id IN ({holes})")
            }
        })?;
        self.conn.execute(
            "DELETE FROM tags WHERE name NOT IN (SELECT tag FROM song_tags)
               AND name NOT IN (SELECT value FROM json_each(coalesce(
                   (SELECT value FROM settings WHERE key = 'default_tags'), '[]')))",
            [],
        )?;
        Ok(changed)
    }

    /// Every tag a song carries, in order.
    pub fn known_tags(&self) -> Result<Vec<String>, DbError> {
        let mut statement = self
            .conn
            .prepare("SELECT name FROM tags ORDER BY sort_key")?;
        let tags = statement
            .query_map([], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(tags)
    }

    /// The languages the corpus holds, most songs first.
    pub fn corpus_languages(&self) -> Result<Vec<String>, DbError> {
        let mut statement = self.conn.prepare(
            "SELECT language FROM songs WHERE nullif(language, '') IS NOT NULL
               GROUP BY language ORDER BY COUNT(*) DESC, language",
        )?;
        let languages = statement
            .query_map([], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(languages)
    }

    /// Songs whose words hold `q`, a page at `offset`, with the passage that matched.
    pub fn lyric_hits(&self, q: &str, offset: usize) -> Result<Page<LyricHit>, DbError> {
        let words: Vec<String> = q
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(|w| format!("\"{w}\""))
            .collect();
        if words.is_empty() {
            return Ok(Page::default());
        }
        let query = words.join(" ");
        let total: i64 = self.conn.query_row(
            &format!(
                "SELECT COUNT(*) FROM lyrics_fts JOIN songs s ON s.rowid = lyrics_fts.rowid
                  WHERE lyrics_fts MATCH ?1 AND {}",
                sql::browsable("s.")
            ),
            [&query],
            |r| r.get(0),
        )?;
        let mut statement = self.conn.prepare(&format!(
            "SELECT {}, snippet(lyrics_fts, 0, char(1), char(2), '…', 16)
               FROM lyrics_fts JOIN songs s ON s.rowid = lyrics_fts.rowid
              WHERE lyrics_fts MATCH ?1 AND {}
              ORDER BY rank, s.sort_title LIMIT ?2 OFFSET ?3",
            browse_columns(),
            sql::browsable("s.")
        ))?;
        let rows = statement
            .query_map(
                params![
                    query,
                    i64::try_from(PAGE_SIZE).unwrap_or(100),
                    offset as i64
                ],
                |r| {
                    Ok(LyricHit {
                        song: song_row(r)?,
                        passage: r.get(sql::BROWSE_COLUMNS)?,
                    })
                },
            )?
            .collect::<Result<_, _>>()?;
        Ok(Page {
            rows,
            total: usize::try_from(total).unwrap_or(0),
            offset,
        })
    }

    /// Whether any song has words to search.
    pub fn has_lyrics(&self) -> Result<bool, DbError> {
        Ok(self
            .conn
            .query_row("SELECT EXISTS (SELECT 1 FROM lyrics_fts)", [], |r| r.get(0))?)
    }

    /// Runs the statement `make` builds over `ids` a chunk at a time, in one transaction, and
    /// answers how many rows it changed. `make` gets the holes for a chunk's ids, numbered from
    /// `?2`; `first` is bound at `?1`, which a statement may leave unused.
    pub(crate) fn each_chunk(
        &self,
        ids: &[String],
        first: Value,
        make: impl Fn(&str) -> String,
    ) -> Result<usize, DbError> {
        let tx = self.conn.unchecked_transaction()?;
        let mut changed = 0;
        for chunk in ids.chunks(ID_CHUNK) {
            let mut values = vec![first.clone()];
            values.extend(chunk.iter().map(|id| Value::Text(id.clone())));
            let statement = make(&sql::holes(2, chunk.len()));
            changed += tx.execute(&statement, params_from_iter(values.iter()))?;
        }
        tx.commit()?;
        Ok(changed)
    }
}

/// The four stored components and the warnings, as `set_user_score` reads them.
type StoredScore = (Option<i64>, Option<i64>, Option<i64>, Option<i64>, String);

/// The score from the four stored components and a rating, as [`pm_suitability::assess`] makes it.
pub fn rescore(components: [i64; 4], rating: Option<u8>) -> i64 {
    let curator =
        rating.map(|r| i64::from(((r.min(10) + 2) / 5).min(pm_suitability::COMPONENT_MAX)));
    let total: i64 = components.iter().sum::<i64>() + curator.unwrap_or(0);
    let max = i64::from(pm_suitability::COMPONENT_MAX) * if curator.is_some() { 5 } else { 4 };
    (total * 10 + max / 2) / max
}

/// The warnings JSON with the "not rated" warning present or absent.
pub fn with_rated_warning(warnings: &str, rated: bool) -> String {
    let mut list: Vec<serde_json::Value> = serde_json::from_str(warnings).unwrap_or_default();
    list.retain(|w| w.get("code").and_then(|c| c.as_str()) != Some("not_rated"));
    if !rated {
        list.push(serde_json::json!({"code": "not_rated", "message": "not rated by a curator"}));
    }
    serde_json::to_string(&list).expect("json serializes")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rating_scores_as_the_rubric_does() {
        assert_eq!(rescore([2, 2, 2, 2], None), 10);
        assert_eq!(rescore([2, 2, 2, 2], Some(0)), 8);
        assert_eq!(rescore([1, 1, 1, 1], Some(10)), 6);
        assert!(with_rated_warning("[]", false).contains("not_rated"));
        assert_eq!(
            with_rated_warning(r#"[{"code":"not_rated","message":"x"}]"#, true),
            "[]"
        );
    }
}
