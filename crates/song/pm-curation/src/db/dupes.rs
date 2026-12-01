//! Duplicate groups: songs whose fingerprints match are one group, shown as its best version.

use rusqlite::params;

use super::{Db, DbError};
use crate::dupes::GroupCounts;

impl Db {
    /// Groups the songs again from nothing: every browsable song sharing a fingerprint with
    /// another is set aside as a version of the group's best (highest suitability, then most
    /// copies on disk, then id), which carries how many versions there are.
    pub fn cluster(&self) -> Result<GroupCounts, DbError> {
        let rows: Vec<(String, String)> = {
            let mut statement = self.conn.prepare(
                "SELECT fingerprint, id FROM songs
                  WHERE fingerprint IS NOT NULL AND merged_into IS NULL AND deleted_at IS NULL
                    AND fingerprint IN (SELECT fingerprint FROM songs
                                         WHERE merged_into IS NULL AND deleted_at IS NULL
                                         GROUP BY fingerprint HAVING COUNT(*) > 1)
                  ORDER BY fingerprint, suitability IS NULL, suitability DESC,
                           file_count DESC, id",
            )?;
            statement
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<Result<_, _>>()?
        };
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE songs SET duplicate_of = NULL, version_count = 1
              WHERE duplicate_of IS NOT NULL OR version_count <> 1",
            [],
        )?;
        let mut counts = GroupCounts::default();
        let mut i = 0;
        while i < rows.len() {
            let fingerprint = &rows[i].0;
            let end = rows[i..]
                .iter()
                .position(|(f, _)| f != fingerprint)
                .map_or(rows.len(), |n| i + n);
            let best = &rows[i].1;
            tx.execute(
                "UPDATE songs SET version_count = ?2 WHERE id = ?1",
                params![best, i64::try_from(end - i).unwrap_or(i64::MAX)],
            )?;
            for (_, other) in &rows[i + 1..end] {
                tx.execute(
                    "UPDATE songs SET duplicate_of = ?2 WHERE id = ?1",
                    params![other, best],
                )?;
            }
            counts.groups += 1;
            counts.hidden += end - i - 1;
            i = end;
        }
        tx.commit()?;
        Ok(counts)
    }

    /// How the songs are grouped now.
    pub fn group_counts(&self) -> Result<GroupCounts, DbError> {
        let (groups, hidden): (i64, i64) = self.conn.query_row(
            "SELECT (SELECT COUNT(*) FROM songs WHERE version_count > 1 AND duplicate_of IS NULL),
                    (SELECT COUNT(*) FROM songs WHERE duplicate_of IS NOT NULL)",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let identical: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM songs WHERE file_count > 1 AND deleted_at IS NULL",
            [],
            |r| r.get(0),
        )?;
        let count = |n: i64| usize::try_from(n).unwrap_or(0);
        Ok(GroupCounts {
            groups: count(groups),
            hidden: count(hidden),
            identical: count(identical),
        })
    }
}
