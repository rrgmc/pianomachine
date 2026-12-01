//! A song's parts, fixes and default transpose as a curator edits them, beside what the scan
//! suggested, and the score worked out again after every edit.
//!
//! The scan keeps its parts and fixes in `det_parts` and `det_fixes`; a curator's are in `parts`
//! and `fixes`, NULL meaning the suggestion. Nothing a scan does touches the curator's, and every
//! change of them scores the song again with what it now plays, so the lists see the edited parts.

use pm_pkg::PartRecord;
use pm_song::{Fix, Part, Song};
use rusqlite::{OptionalExtension, params};

use super::songs::{rescore, with_rated_warning};
use super::{Db, DbError};
use crate::words::Said;

/// A song's parts, fixes and transpose as a package will take them, and whether a curator set them.
#[derive(Debug, Clone, Default)]
pub struct SongEdits {
    /// The curator's parts, else the suggested ones.
    pub parts: Vec<PartRecord>,
    /// Whether they are the curator's.
    pub parts_edited: bool,
    /// The curator's fixes, else the automatic ones.
    pub fixes: Vec<Fix>,
    /// Whether they are the curator's.
    pub fixes_edited: bool,
    /// The default transpose, in semitones.
    pub transpose: i8,
    /// The curator's rating, 0–10.
    pub rating: Option<u8>,
}

impl SongEdits {
    /// Whether a curator changed the parts or the fixes.
    #[must_use]
    pub fn edited(&self) -> bool {
        self.parts_edited || self.fixes_edited
    }
}

/// Fixes from their JSON, as the manifest writes them.
pub fn fixes_from_json(json: &str) -> Result<Vec<Fix>, String> {
    let values: Vec<serde_json::Value> = serde_json::from_str(json).map_err(|e| e.to_string())?;
    values.into_iter().map(pm_pkg::fixes::from_json).collect()
}

/// Fixes as their JSON.
#[must_use]
pub fn fixes_to_json(fixes: &[Fix]) -> String {
    let values: Vec<serde_json::Value> = fixes.iter().map(pm_pkg::fixes::to_json).collect();
    serde_json::to_string(&values).expect("json serializes")
}

impl Db {
    /// The parts, fixes and transpose song `id` plays with; `None` when there is no such song.
    pub fn edits(&self, id: &str) -> Result<Option<SongEdits>, DbError> {
        let row = self
            .conn
            .query_row(
                "SELECT coalesce(parts, det_parts), parts IS NOT NULL,
                        coalesce(fixes, det_fixes), fixes IS NOT NULL,
                        coalesce(default_transpose, 0), user_score
                   FROM songs WHERE id = ?1",
                [id],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, bool>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, bool>(3)?,
                        r.get::<_, i64>(4)?,
                        r.get::<_, Option<i64>>(5)?,
                    ))
                },
            )
            .optional()?;
        let Some((parts, parts_edited, fixes, fixes_edited, transpose, rating)) = row else {
            return Ok(None);
        };
        let refused = |e: String| DbError::Refused(Said::new("build-other").with("reason", e));
        Ok(Some(SongEdits {
            parts: serde_json::from_str(&parts).map_err(|e| refused(e.to_string()))?,
            parts_edited,
            fixes: fixes_from_json(&fixes).map_err(refused)?,
            fixes_edited,
            transpose: i8::try_from(transpose).unwrap_or(0),
            rating: rating.and_then(|r| u8::try_from(r).ok()),
        }))
    }

    /// The bytes of one of song `id`'s files that still reads, or `None` when none does.
    pub fn midi_of(&self, id: &str) -> Result<Option<Vec<u8>>, DbError> {
        let mut statement = self
            .conn
            .prepare("SELECT path FROM files WHERE song_id = ?1 ORDER BY path")?;
        let paths: Vec<String> = statement
            .query_map([id], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(paths
            .iter()
            .filter_map(|p| self.absolute(p))
            .find_map(|p| std::fs::read(p).ok()))
    }

    /// Song `id` as its file has it, before any fix; `None` when none of its files reads.
    pub fn raw_song(&self, id: &str) -> Result<Option<Song>, DbError> {
        Ok(self
            .midi_of(id)?
            .and_then(|bytes| Song::from_bytes(&bytes).ok()))
    }

    /// Sets the curator's parts of song `id`, or with `None` puts the suggested ones back, and
    /// scores it again.
    pub fn set_parts(&self, id: &str, parts: Option<&[PartRecord]>) -> Result<(), DbError> {
        let json = parts.map(|p| serde_json::to_string(p).expect("json serializes"));
        self.conn.execute(
            "UPDATE songs SET parts = ?2 WHERE id = ?1",
            params![id, json],
        )?;
        self.rescore_song(id)
    }

    /// Sets the curator's fixes of song `id`, or with `None` puts the automatic ones back, and
    /// scores it again.
    pub fn set_fixes(&self, id: &str, fixes: Option<&[Fix]>) -> Result<(), DbError> {
        let json = fixes.map(fixes_to_json);
        self.conn.execute(
            "UPDATE songs SET fixes = ?2 WHERE id = ?1",
            params![id, json],
        )?;
        self.rescore_song(id)
    }

    /// Sets song `id`'s default transpose, `None` or 0 for none, and scores it again: the range
    /// is checked on the keys as they will play.
    pub fn set_transpose(&self, id: &str, semitones: Option<i8>) -> Result<(), DbError> {
        let semitones = semitones.filter(|&s| s != 0).map(|s| s.clamp(-24, 24));
        self.conn.execute(
            "UPDATE songs SET default_transpose = ?2 WHERE id = ?1",
            params![id, semitones],
        )?;
        self.rescore_song(id)
    }

    /// Puts song `id`'s suggested parts and automatic fixes back, and scores it again.
    pub fn back_to_suggestion(&self, id: &str) -> Result<(), DbError> {
        self.conn.execute(
            "UPDATE songs SET parts = NULL, fixes = NULL WHERE id = ?1",
            [id],
        )?;
        self.rescore_song(id)
    }

    /// Gives song `to` the parts and fixes song `from` plays with, refused with every reason when a
    /// selector names a channel or track `to`'s file plays nothing on.
    pub fn copy_parts(&self, from: &str, to: &str) -> Result<(), DbError> {
        let missing = || DbError::Refused(Said::new("refused-no-song").with("id", from));
        let source = self.edits(from)?.ok_or_else(missing)?;
        let raw = self
            .raw_song(to)?
            .ok_or_else(|| DbError::Refused(Said::new("build-no-file")))?;
        let song = crate::inspect::fixed(&raw, &source.fixes);
        let foreign = crate::parts::foreign_selectors(&song, &source.parts);
        if let Some(first) = foreign.first() {
            return Err(DbError::Refused(
                Said::new("refused-copy-parts")
                    .with("reason", first.to_string())
                    .with("more", foreign.len() - 1),
            ));
        }
        let fixes = fixes_to_json(&source.fixes);
        let parts = serde_json::to_string(&source.parts).expect("json serializes");
        self.conn.execute(
            "UPDATE songs SET parts = ?2, fixes = ?3 WHERE id = ?1",
            params![to, parts, fixes],
        )?;
        self.rescore_song(to)
    }

    /// Scores song `id` again with the parts, fixes and transpose it now plays with and its
    /// rating, and stores the score, its components, its warnings and how many parts it has. A
    /// song none of whose files reads keeps the score it had.
    pub fn rescore_song(&self, id: &str) -> Result<(), DbError> {
        let Some(edits) = self.edits(id)? else {
            return Ok(());
        };
        let Some(raw) = self.raw_song(id)? else {
            return Ok(());
        };
        let song = crate::inspect::fixed(&raw, &edits.fixes);
        let parts: Vec<Part> = edits.parts.iter().map(Part::from).collect();
        let scored = pm_suitability::assess(&song, &parts, edits.transpose, None);
        let b = scored.breakdown;
        let components = [b.arrangement, b.channels, b.selectors, b.range].map(i64::from);
        let warnings: Vec<_> = scored
            .warnings
            .iter()
            .filter(|w| w.code != pm_suitability::WarningCode::NotRated)
            .collect();
        let warnings = serde_json::to_string(&warnings).expect("json serializes");
        self.conn.execute(
            "UPDATE songs SET suitability = ?2, suitability_arrangement = ?3,
                    suitability_channels = ?4, suitability_selectors = ?5, suitability_range = ?6,
                    warnings = ?7, part_count = ?8
              WHERE id = ?1",
            params![
                id,
                rescore(components, edits.rating),
                components[0],
                components[1],
                components[2],
                components[3],
                with_rated_warning(&warnings, edits.rating.is_some()),
                i64::try_from(edits.parts.len()).unwrap_or(0),
            ],
        )?;
        Ok(())
    }

    /// Whether a curator set song `id`'s parts, fixes or transpose, which a scan's score ignores.
    pub(crate) fn has_edits(&self, id: &str) -> Result<bool, DbError> {
        Ok(self
            .conn
            .query_row(
                "SELECT parts IS NOT NULL OR fixes IS NOT NULL OR default_transpose IS NOT NULL
                   FROM songs WHERE id = ?1",
                [id],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or(false))
    }
}
