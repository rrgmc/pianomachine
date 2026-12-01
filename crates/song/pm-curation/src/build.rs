//! Writing a package from the database.
//!
//! Each song goes in as the scan read it: its file's bytes unchanged, its automatic fixes, and the
//! parts the Builder suggests (until a song's parts are edited by hand, which is the next
//! milestone), scored with the curator's rating. Every reason a song cannot go in is collected and
//! the package is refused with all of them, as `pm-spec-editor` refuses a spec.

use std::path::{Path, PathBuf};

use pm_pkg::{Manifest, PackageBuilder, PackageMeta, PartRecord, SongEntry};
use rusqlite::params;

use crate::db::{Db, DbError};

/// Why a package was not built.
#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    /// The database refused.
    #[error("{0}")]
    Db(#[from] DbError),
    /// Songs that cannot go in, each with why.
    #[error("the package was not built:\n{}", .0.join("\n"))]
    Refused(Vec<String>),
    /// The package writer refused.
    #[error("{0}")]
    Package(#[from] pm_pkg::PackageError),
}

/// What [`build`] wrote.
#[derive(Debug)]
pub struct Built {
    /// Where.
    pub path: PathBuf,
    /// Its manifest.
    pub manifest: Manifest,
}

/// The default file name for a package: its id and version.
pub fn file_name(id: &str, version: &str) -> String {
    format!("{id}-{version}.pmpkg")
}

/// Builds the package `id` into `out`, records where, and answers what was written.
pub fn build(db: &Db, id: &str, out: &Path) -> Result<Built, BuildError> {
    let Some(package) = db.package(id)? else {
        return Err(BuildError::Refused(vec![format!(
            "there is no package {id}"
        )]));
    };
    let members = db.members(id)?;
    if members.is_empty() {
        return Err(BuildError::Refused(vec![
            "the package has no songs".to_owned(),
        ]));
    }
    let mut builder = PackageBuilder::new(PackageMeta {
        id: package.id.clone(),
        name: package.name.clone(),
        version: package.version.clone(),
        publisher: package.publisher.clone(),
        created: Some(crate::timestamp()[..10].to_owned()),
    });
    let mut problems = Vec::new();
    for member in &members {
        let said = |why: &str| format!("{} {}: {why}", member.number, member.title);
        match entry_of(db, &member.song_id, member.number) {
            Ok((entry, midi)) => {
                if entry.parts.is_empty() {
                    problems.push(said("it has no parts"));
                    continue;
                }
                if let Err(e) = builder.add(entry, midi) {
                    problems.push(said(&e.to_string()));
                }
            }
            Err(why) => problems.push(said(&why)),
        }
    }
    if !problems.is_empty() {
        return Err(BuildError::Refused(problems));
    }
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).map_err(DbError::from)?;
    }
    let manifest = builder.write(out)?;
    db.mark_built(id, &out.to_string_lossy())?;
    Ok(Built {
        path: out.to_owned(),
        manifest,
    })
}

/// A song as a package entry, and its file's bytes.
pub fn entry_of(db: &Db, song_id: &str, number: u32) -> Result<(SongEntry, Vec<u8>), String> {
    let row = db
        .conn
        .query_row(
            &format!(
                "SELECT {}, {}, language, coalesce(default_transpose, 0), fixes, parts, user_score,
                        (SELECT group_concat(path, char(10)) FROM files WHERE song_id = s.id),
                        (SELECT group_concat(tag, char(10)) FROM song_tags WHERE song_id = s.id)
                   FROM songs s WHERE s.id = ?1",
                crate::db::sql::eff_title("s."),
                crate::db::sql::eff_artist("s.")
            ),
            params![song_id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, Option<String>>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, Option<i64>>(6)?,
                    r.get::<_, Option<String>>(7)?,
                    r.get::<_, Option<String>>(8)?,
                ))
            },
        )
        .map_err(|e| e.to_string())?;
    let (title, artist, language, transpose, fixes, parts, score, paths, tags) = row;
    let midi = paths
        .unwrap_or_default()
        .lines()
        .filter_map(|p| db.absolute(p))
        .find_map(|p| std::fs::read(p).ok())
        .ok_or("no copy of its file is on the disk any more")?;
    let fixes: Vec<serde_json::Value> = serde_json::from_str(&fixes).unwrap_or_default();
    let fixes = fixes
        .into_iter()
        .map(pm_pkg::fixes::from_json)
        .collect::<Result<Vec<_>, _>>()?;
    let parts: Vec<PartRecord> = serde_json::from_str(&parts).map_err(|e| e.to_string())?;
    let mut tags: Vec<String> = tags
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect();
    tags.sort();
    let mut entry = SongEntry {
        number,
        title,
        artist: artist.filter(|a| !a.is_empty()),
        language: language.filter(|l| !l.is_empty()),
        lyrics_encoding: None,
        file: String::new(),
        duration_ms: 0,
        content_hash: None,
        default_transpose: i8::try_from(transpose).unwrap_or(0),
        fixes,
        tags,
        suitability: score.map(|s| serde_json::json!({ "rating": s })),
        parts,
    };
    let scored = pm_pkg::spec::score(&entry, &midi).map_err(|e| e.to_string())?;
    entry.suitability = Some(serde_json::to_value(&scored).expect("a suitability serializes"));
    Ok((entry, midi))
}
