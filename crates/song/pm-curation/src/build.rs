//! Writing a package from the database.
//!
//! Each song goes in with its file's bytes unchanged and the parts, fixes and transpose a curator
//! gave it on its page, or the suggested parts, the automatic fixes and no transpose where nobody
//! did, scored with the curator's rating. Every reason a song cannot go in is collected and the
//! package is refused with all of them.

use std::path::{Path, PathBuf};

use pm_pkg::{Manifest, PackageBuilder, PackageMeta, SongEntry};
use pm_song::Song;
use rusqlite::params;

use crate::db::{Db, DbError};
use crate::words::Said;

/// A song that cannot go in a package, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The song's number and title, or `None` for the package as a whole.
    pub song: Option<String>,
    /// Why.
    pub why: Said,
}

impl Problem {
    /// The problem in `catalog`'s language.
    #[must_use]
    pub fn said(&self, catalog: &pm_locale::Catalog) -> String {
        let why = self.why.in_catalog(catalog);
        match &self.song {
            Some(song) => format!("{song}: {why}"),
            None => why,
        }
    }
}

/// Why a package was not built.
#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    /// The database refused.
    #[error("{0}")]
    Db(#[from] DbError),
    /// Songs that cannot go in, each with why.
    #[error("the package was not built: {}", .0.iter().map(|p| p.why.to_string()).collect::<Vec<_>>().join("; "))]
    Refused(Vec<Problem>),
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
    let whole = |why: Said| BuildError::Refused(vec![Problem { song: None, why }]);
    let Some(package) = db.package(id)? else {
        return Err(whole(Said::new("refused-no-package").with("id", id)));
    };
    let members = db.members(id)?;
    if members.is_empty() {
        return Err(whole(Said::new("build-no-songs")));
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
        let problem = |why: Said| Problem {
            song: Some(format!("{} {}", member.number, member.title)),
            why,
        };
        match entry_of(db, &member.song_id, member.number) {
            Ok((entry, midi)) => {
                if entry.parts.is_empty() {
                    problems.push(problem(Said::new("build-no-parts")));
                    continue;
                }
                let found = Song::from_bytes(&midi)
                    .map(|raw| {
                        let song = crate::inspect::fixed(&raw, &entry.fixes);
                        crate::parts::problems(&song, &entry.parts)
                    })
                    .unwrap_or_default();
                if !found.is_empty() {
                    problems.extend(found.into_iter().map(problem));
                    continue;
                }
                if let Err(e) = builder.add(entry, midi) {
                    problems.push(problem(Said::new("build-other").with("reason", e)));
                }
            }
            Err(why) => problems.push(problem(why)),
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

/// A song as a package entry, and its file's bytes: what a package holds of it, and what plays
/// when it is tried, here or on the app.
pub fn entry_of(db: &Db, song_id: &str, number: u32) -> Result<(SongEntry, Vec<u8>), Said> {
    let other = |e: &dyn std::fmt::Display| Said::new("build-other").with("reason", e);
    let row = db
        .conn
        .query_row(
            &format!(
                "SELECT {}, {}, language,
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
                    r.get::<_, Option<String>>(3)?,
                ))
            },
        )
        .map_err(|e| other(&e))?;
    let (title, artist, language, tags) = row;
    let edits = db
        .edits(song_id)
        .map_err(|e| other(&e))?
        .ok_or_else(|| Said::new("refused-no-song").with("id", song_id))?;
    let midi = db
        .midi_of(song_id)
        .map_err(|e| other(&e))?
        .ok_or_else(|| Said::new("build-no-file"))?;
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
        default_transpose: edits.transpose,
        fixes: edits.fixes,
        tags,
        suitability: edits.rating.map(|s| serde_json::json!({ "rating": s })),
        lyrics_suitability: None,
        parts: edits.parts,
    };
    let scored = pm_pkg::spec::score(&entry, &midi).map_err(|e| other(&e))?;
    entry.suitability = Some(serde_json::to_value(&scored).expect("a suitability serializes"));
    let sung = pm_pkg::spec::score_lyrics(&entry, &midi).map_err(|e| other(&e))?;
    entry.lyrics_suitability = Some(serde_json::to_value(&sung).expect("a suitability serializes"));
    Ok((entry, midi))
}
