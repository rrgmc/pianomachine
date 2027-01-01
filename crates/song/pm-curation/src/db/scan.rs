//! What the scan writes: files, the songs they are, their failures, and the folder tree.

use std::collections::{BTreeMap, HashMap, HashSet};

use rusqlite::{OptionalExtension, params};

use super::sql::{ancestors, folder_name, parent_folder, parent_of};
use super::{Db, DbError};
use crate::model::{Failure, FolderRow};
use crate::scan::Analysis;

/// Whether the file being recorded names its song better than the one that named it so far,
/// whatever order the copies are read in: a name that says `Artist - Title` beats one that does
/// not, and between two alike the first in the alphabet wins.
const NEW_NAME: &str = "((excluded.det_title IS NOT NULL) > (det_title IS NOT NULL)
    OR ((excluded.det_title IS NOT NULL) = (det_title IS NOT NULL)
        AND coalesce(excluded.stem, '') <= coalesce(stem, '')))";

/// What the database knows of a file from an earlier scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownFile {
    /// Its size then.
    pub size: u64,
    /// Its modification time then, in seconds.
    pub mtime: i64,
    /// `ok`, or why it failed.
    pub status: String,
    /// The analysis revision it was read with.
    pub revision: Option<i64>,
}

impl Db {
    /// Every file an earlier scan found, by path.
    pub fn known_files(&self) -> Result<HashMap<String, KnownFile>, DbError> {
        let mut statement = self
            .conn
            .prepare("SELECT path, size, mtime, scan_status, analysis_revision FROM files")?;
        let rows = statement
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    KnownFile {
                        size: r.get::<_, i64>(1)?.try_into().unwrap_or(0),
                        mtime: r.get(2)?,
                        status: r.get(3)?,
                        revision: r.get(4)?,
                    },
                ))
            })?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    /// Records a file that was read, and the song it is: the song's row is made, or its analysis
    /// brought up to date, keeping what a person decided about it (the parts, fixes and transpose
    /// a curator gave it among them, which it is scored with).
    pub fn record_song(
        &self,
        path: &str,
        size: u64,
        mtime: i64,
        analysis: &Analysis,
    ) -> Result<(), DbError> {
        let now = crate::timestamp();
        let user_score: Option<Option<i64>> = self
            .conn
            .query_row(
                "SELECT user_score FROM songs WHERE id = ?1",
                [&analysis.id],
                |r| r.get(0),
            )
            .optional()?;
        let rating = user_score.flatten().and_then(|s| u8::try_from(s).ok());
        let (suitability, warnings) = analysis.scored_with(rating);
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            &format!("INSERT INTO songs (id, det_title, det_artist, stem, det_fixes, duration_ms, note_count,
                    channel_count, line_count, det_parts, part_count, suitability,
                    suitability_arrangement, suitability_channels, suitability_selectors,
                    suitability_range, warnings, analysis_revision, lyrics, fingerprint,
                    first_seen, last_scanned, lyrics_suitability, suitability_lyrics,
                    suitability_sync, lyrics_warnings, melody_channel, melody_confidence,
                    melody_abstained, melody_signals, chord_marks, chord_coverage,
                    chord_agreement, chord_confidence)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17,
                     ?18, ?19, ?20, ?21, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, ?31,
                     ?32, ?33)
             ON CONFLICT(id) DO UPDATE SET
                det_title = CASE WHEN {NEW_NAME} THEN excluded.det_title ELSE det_title END,
                det_artist = CASE WHEN {NEW_NAME} THEN excluded.det_artist ELSE det_artist END,
                stem = CASE WHEN {NEW_NAME} THEN excluded.stem ELSE stem END,
                det_fixes = excluded.det_fixes, duration_ms = excluded.duration_ms,
                note_count = excluded.note_count, channel_count = excluded.channel_count,
                line_count = excluded.line_count, det_parts = excluded.det_parts,
                part_count = excluded.part_count, suitability = excluded.suitability,
                suitability_arrangement = excluded.suitability_arrangement,
                suitability_channels = excluded.suitability_channels,
                suitability_selectors = excluded.suitability_selectors,
                suitability_range = excluded.suitability_range, warnings = excluded.warnings,
                analysis_revision = excluded.analysis_revision, lyrics = excluded.lyrics,
                fingerprint = excluded.fingerprint, last_scanned = excluded.last_scanned,
                lyrics_suitability = excluded.lyrics_suitability,
                suitability_lyrics = excluded.suitability_lyrics,
                suitability_sync = excluded.suitability_sync,
                lyrics_warnings = excluded.lyrics_warnings,
                melody_channel = excluded.melody_channel,
                melody_confidence = excluded.melody_confidence,
                melody_abstained = excluded.melody_abstained,
                melody_signals = excluded.melody_signals,
                chord_marks = excluded.chord_marks, chord_coverage = excluded.chord_coverage,
                chord_agreement = excluded.chord_agreement,
                chord_confidence = excluded.chord_confidence"),
            params![
                analysis.id,
                analysis.det_title,
                analysis.det_artist,
                analysis.stem,
                analysis.fixes,
                analysis.duration_ms,
                analysis.note_count,
                analysis.channel_count,
                analysis.line_count,
                analysis.parts,
                analysis.part_count,
                suitability,
                analysis.components[0],
                analysis.components[1],
                analysis.components[2],
                analysis.components[3],
                warnings,
                crate::scan::ANALYSIS_REVISION,
                analysis.lyrics,
                analysis.fingerprint,
                now,
                analysis.lyrics_suitability,
                analysis.lyrics_components[0],
                analysis.lyrics_components[1],
                analysis.lyrics_warnings,
                analysis.melody_channel,
                analysis.melody_confidence,
                analysis.melody_abstained,
                analysis.melody_signals,
                analysis.chord_marks,
                analysis.chord_coverage,
                analysis.chord_agreement,
                analysis.chord_confidence,
            ],
        )?;
        tx.execute(
            "INSERT INTO files (path, size, mtime, content_hash, song_id, scan_status, scan_error,
                                scanned_at, analysis_revision)
             VALUES (?1, ?2, ?3, ?4, ?4, 'ok', NULL, ?5, ?6)
             ON CONFLICT(path) DO UPDATE SET size = excluded.size, mtime = excluded.mtime,
                content_hash = excluded.content_hash, song_id = excluded.song_id,
                scan_status = 'ok', scan_error = NULL, scanned_at = excluded.scanned_at,
                analysis_revision = excluded.analysis_revision",
            params![
                path,
                i64::try_from(size).unwrap_or(i64::MAX),
                mtime,
                analysis.id,
                now,
                crate::scan::ANALYSIS_REVISION
            ],
        )?;
        tx.commit()?;
        // The analysis scored the suggestion; a curator's parts, fixes or transpose are scored
        // with, from the file just read.
        if self.has_edits(&analysis.id)? {
            self.rescore_song(&analysis.id)?;
        }
        Ok(())
    }

    /// Records a file that could not be read, and why.
    pub fn record_failure(
        &self,
        path: &str,
        size: u64,
        mtime: i64,
        status: &str,
        error: &str,
    ) -> Result<(), DbError> {
        self.conn.execute(
            "INSERT INTO files (path, size, mtime, content_hash, song_id, scan_status, scan_error,
                                scanned_at, analysis_revision)
             VALUES (?1, ?2, ?3, NULL, NULL, ?4, ?5, ?6, ?7)
             ON CONFLICT(path) DO UPDATE SET size = excluded.size, mtime = excluded.mtime,
                content_hash = NULL, song_id = NULL, scan_status = excluded.scan_status,
                scan_error = excluded.scan_error, scanned_at = excluded.scanned_at,
                analysis_revision = excluded.analysis_revision",
            params![
                path,
                i64::try_from(size).unwrap_or(i64::MAX),
                mtime,
                status,
                error,
                crate::timestamp(),
                crate::scan::ANALYSIS_REVISION
            ],
        )?;
        Ok(())
    }

    /// Forgets the files no longer on disk, and the songs left with no file that nobody filed or
    /// packaged. Answers how many files went.
    pub fn forget_missing(&self, seen: &HashSet<String>) -> Result<usize, DbError> {
        let gone: Vec<String> = self
            .known_files()?
            .into_keys()
            .filter(|path| !seen.contains(path))
            .collect();
        let tx = self.conn.unchecked_transaction()?;
        for path in &gone {
            tx.execute("DELETE FROM files WHERE path = ?1", [path])?;
        }
        tx.execute(
            "DELETE FROM songs WHERE file_count <= 0
               AND id NOT IN (SELECT song_id FROM song_favorites)
               AND id NOT IN (SELECT song_id FROM package_songs)
               AND user_score IS NULL AND title IS NULL AND artist IS NULL",
            [],
        )?;
        tx.commit()?;
        Ok(gone.len())
    }

    /// Rebuilds the folder tree: for every folder, the distinct songs directly in it and beneath
    /// it, and their mean suitability. Only songs a browse would list are counted.
    pub fn rebuild_folders(&self) -> Result<(), DbError> {
        let rows: Vec<(String, String, Option<i64>)> = {
            let mut statement = self.conn.prepare(
                "SELECT f.path, s.id, s.suitability FROM files f JOIN songs s ON s.id = f.song_id
                  WHERE s.merged_into IS NULL AND s.deleted_at IS NULL",
            )?;
            statement
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect::<Result<_, _>>()?
        };
        let mut suitability: HashMap<String, Option<i64>> = HashMap::new();
        let mut direct: BTreeMap<String, HashSet<String>> = BTreeMap::new();
        let mut beneath: BTreeMap<String, HashSet<String>> = BTreeMap::new();
        for (path, song, score) in rows {
            let folder = parent_folder(&path).to_owned();
            for above in ancestors(&folder) {
                beneath.entry(above).or_default().insert(song.clone());
            }
            direct.entry(folder).or_default().insert(song.clone());
            suitability.insert(song, score);
        }
        let mean = |songs: Option<&HashSet<String>>| -> Option<f64> {
            let scores: Vec<i64> = songs?
                .iter()
                .filter_map(|s| suitability.get(s).copied().flatten())
                .collect();
            (!scores.is_empty()).then(|| scores.iter().sum::<i64>() as f64 / scores.len() as f64)
        };
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM folders", [])?;
        {
            let mut insert = tx.prepare(
                "INSERT INTO folders(path, parent, name, direct, beneath, direct_suitability,
                                     beneath_suitability) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )?;
            for (folder, songs) in &beneath {
                let here = direct.get(folder);
                insert.execute(params![
                    folder,
                    parent_of(folder),
                    folder_name(folder),
                    i64::try_from(here.map_or(0, HashSet::len)).unwrap_or(0),
                    i64::try_from(songs.len()).unwrap_or(0),
                    mean(here),
                    mean(Some(songs)),
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// The folders directly under `path` (relative, ending in `/`, empty for the root), with the
    /// files directly in `path` as a row of their own when there are any. `sort` is `name`,
    /// `songs` or `suitability`, `-` first for descending.
    pub fn folders(&self, path: &str, sort: &str) -> Result<Vec<FolderRow>, DbError> {
        let mut statement = self.conn.prepare(
            "SELECT path, name, beneath, beneath_suitability FROM folders WHERE parent = ?1",
        )?;
        let mut rows: Vec<FolderRow> = statement
            .query_map([path], |r| {
                Ok(FolderRow {
                    path: r.get(0)?,
                    name: r.get(1)?,
                    song_count: r.get(2)?,
                    suitability: r.get(3)?,
                    files_here: false,
                })
            })?
            .collect::<Result<_, _>>()?;
        let descending = sort.starts_with('-');
        match sort.trim_start_matches('-') {
            "songs" => rows.sort_by_key(|f| f.song_count),
            "suitability" => rows.sort_by(|a, b| {
                a.suitability
                    .unwrap_or(-1.0)
                    .total_cmp(&b.suitability.unwrap_or(-1.0))
            }),
            _ => rows.sort_by_key(|f| pm_pkg::fold(&f.name)),
        }
        if descending {
            rows.reverse();
        }
        let here: Option<(u32, Option<f64>)> = self
            .conn
            .query_row(
                "SELECT direct, direct_suitability FROM folders WHERE path = ?1",
                [path],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        if let Some((count, mean)) = here.filter(|(count, _)| *count > 0) {
            rows.insert(
                0,
                FolderRow {
                    path: path.to_owned(),
                    name: String::new(),
                    song_count: count,
                    suitability: mean,
                    files_here: true,
                },
            );
        }
        Ok(rows)
    }

    /// The files that could not be read, grouped by why: those not set aside, or those set aside.
    pub fn failures(&self, dismissed: bool) -> Result<Vec<Failure>, DbError> {
        let mut statement = self.conn.prepare(&format!(
            // SQLite reads a bare column from the row `MIN` chose: the example's own error.
            "SELECT scan_status, COUNT(*), MIN(path), scan_error
               FROM files f WHERE scan_status <> 'ok'
                AND id {} IN (SELECT file_id FROM dismissed_failures)
              GROUP BY scan_status ORDER BY COUNT(*) DESC",
            if dismissed { "" } else { "NOT" }
        ))?;
        let rows = statement
            .query_map([], |r| {
                Ok(Failure {
                    status: r.get(0)?,
                    count: r.get(1)?,
                    example: r.get(2)?,
                    error: r.get(3)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    /// Sets aside (or brings back) every failure of one kind.
    pub fn dismiss_failures(&self, status: &str, dismiss: bool) -> Result<(), DbError> {
        if dismiss {
            self.conn.execute(
                "INSERT OR IGNORE INTO dismissed_failures(file_id, scan_status, dismissed_at)
                 SELECT id, scan_status, ?2 FROM files WHERE scan_status = ?1",
                params![status, crate::timestamp()],
            )?;
        } else {
            self.conn.execute(
                "DELETE FROM dismissed_failures WHERE scan_status = ?1",
                [status],
            )?;
        }
        Ok(())
    }
}
