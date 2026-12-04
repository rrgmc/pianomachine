//! A package spec: what a curator edits before a package is built.
//!
//! A spec is a manifest whose songs name a `midi` path, relative to the spec, instead of a `file`;
//! `file`, `duration_ms`, `content_hash` and `suitability` are filled in from the MIDI when it is
//! built. `pm-pack` and the Package Builder read and write them.

use std::path::{Path, PathBuf};

use pm_song::{LyricsHints, Part, Song, SongError, automatic_fixes, suggest_parts};
use pm_suitability::{LyricsSuitability, Suitability};
use serde::{Deserialize, Serialize};

use crate::{Manifest, PackageBuilder, PackageError, PackageMeta, PartRecord, SongEntry};

/// Why a spec could not be read, written or built.
#[derive(Debug, thiserror::Error)]
pub enum SpecError {
    /// A file could not be read or written.
    #[error("{}: {source}", path.display())]
    Io {
        /// The file.
        path: PathBuf,
        /// What failed.
        source: std::io::Error,
    },
    /// The spec is not valid JSON for a spec.
    #[error("{}: {source}", path.display())]
    Json {
        /// The spec.
        path: PathBuf,
        /// What is wrong.
        source: serde_json::Error,
    },
    /// A song's MIDI file does not read.
    #[error("{}: {source}", path.display())]
    Song {
        /// The MIDI file.
        path: PathBuf,
        /// Why.
        source: SongError,
    },
    /// The package is refused or cannot be written.
    #[error(transparent)]
    Package(#[from] PackageError),
}

/// A package to build: its metadata, and each song with the path of its MIDI file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Spec {
    /// The package itself.
    pub package: PackageMeta,
    /// Its songs.
    pub songs: Vec<SpecSong>,
}

/// A song of a spec.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpecSong {
    /// The MIDI or KAR file, relative to the spec unless absolute.
    pub midi: PathBuf,
    /// Everything else, as the manifest will hold it.
    #[serde(flatten)]
    pub entry: SongEntry,
}

impl SpecSong {
    /// Where its MIDI file is, for a spec at `spec_path`.
    pub fn midi_path(&self, spec_path: &Path) -> PathBuf {
        spec_path.parent().unwrap_or(Path::new("")).join(&self.midi)
    }

    /// Reads its MIDI file, for a spec at `spec_path`.
    pub fn read_midi(&self, spec_path: &Path) -> Result<Vec<u8>, SpecError> {
        let path = self.midi_path(spec_path);
        std::fs::read(&path).map_err(|source| SpecError::Io { path, source })
    }
}

impl Spec {
    /// Reads a spec.
    pub fn load(path: &Path) -> Result<Self, SpecError> {
        let text = std::fs::read_to_string(path).map_err(|source| SpecError::Io {
            path: path.to_owned(),
            source,
        })?;
        serde_json::from_str(&text).map_err(|source| SpecError::Json {
            path: path.to_owned(),
            source,
        })
    }

    /// Writes the spec, pretty-printed.
    pub fn save(&self, path: &Path) -> Result<(), SpecError> {
        let json = serde_json::to_string_pretty(self).map_err(|source| SpecError::Json {
            path: path.to_owned(),
            source,
        })? + "\n";
        std::fs::write(path, json).map_err(|source| SpecError::Io {
            path: path.to_owned(),
            source,
        })
    }

    /// A spec, to be saved at `spec_path`, for `files`: songs numbered in order, titled by file
    /// name, with the fixes that apply themselves ([`automatic_fixes`]) and the suggested parts
    /// ([`suggest_parts`]). Paths below the spec's folder are written relative to it, so a spec can
    /// move with its songs. The package is named after the spec.
    pub fn for_files(spec_path: &Path, files: &[PathBuf]) -> Result<Self, SpecError> {
        let base = std::path::absolute(spec_path.parent().unwrap_or(Path::new(""))).ok();
        let mut songs = Vec::new();
        for (i, path) in files.iter().enumerate() {
            let song = Song::load(path).map_err(|source| SpecError::Song {
                path: path.clone(),
                source,
            })?;
            let entry = SongEntry {
                number: u32::try_from(i + 1).unwrap_or(u32::MAX),
                ..suggested_entry(song, stem(path))
            };
            let absolute = std::path::absolute(path).unwrap_or_else(|_| path.clone());
            let midi = base
                .as_ref()
                .and_then(|b| absolute.strip_prefix(b).ok().map(Path::to_owned))
                .unwrap_or(absolute);
            songs.push(SpecSong { midi, entry });
        }
        let name = match stem(spec_path) {
            name if name.is_empty() => "Songs".to_owned(),
            name => name,
        };
        Ok(Self {
            package: PackageMeta {
                id: name.to_lowercase().replace(char::is_whitespace, "-"),
                name,
                version: "1".to_owned(),
                publisher: None,
                created: None,
            },
            songs,
        })
    }

    /// Scores every song, in order, as [`score`] does, for a spec at `spec_path`.
    pub fn score(&self, spec_path: &Path) -> Result<Vec<Suitability>, SpecError> {
        self.songs
            .iter()
            .map(|song| {
                let midi = song.read_midi(spec_path)?;
                score(&song.entry, &midi).map_err(|source| SpecError::Song {
                    path: song.midi_path(spec_path),
                    source,
                })
            })
            .collect()
    }

    /// Builds the package at `out` from the spec at `spec_path`, scoring each song into its
    /// `suitability` and `lyrics_suitability`, and returns its manifest.
    pub fn build(&self, spec_path: &Path, out: &Path) -> Result<Manifest, SpecError> {
        let mut builder = PackageBuilder::new(self.package.clone());
        for song in &self.songs {
            let midi = song.read_midi(spec_path)?;
            let mut entry = song.entry.clone();
            let suitability = score(&entry, &midi).map_err(|source| SpecError::Song {
                path: song.midi_path(spec_path),
                source,
            })?;
            entry.suitability =
                Some(serde_json::to_value(&suitability).expect("a suitability always serializes"));
            let lyrics = score_lyrics(&entry, &midi).map_err(|source| SpecError::Song {
                path: song.midi_path(spec_path),
                source,
            })?;
            entry.lyrics_suitability =
                Some(serde_json::to_value(&lyrics).expect("a suitability always serializes"));
            builder.add(entry, midi)?;
        }
        Ok(builder.write(out)?)
    }
}

/// An entry for `song`, as read from its file, titled `title`, curated as the Package Builder
/// suggests before anyone edits it: the fixes that apply themselves ([`automatic_fixes`]) and the
/// suggested parts ([`suggest_parts`]), worked out with those fixes applied. Numbered 1, with no
/// file, transpose or scores.
pub fn suggested_entry(mut song: Song, title: String) -> SongEntry {
    let fixes = automatic_fixes(&song);
    song.apply_fixes(&fixes);
    let parts = suggested_parts(&song);
    SongEntry {
        number: 1,
        title,
        artist: None,
        language: None,
        lyrics_encoding: None,
        file: String::new(),
        duration_ms: 0,
        content_hash: None,
        default_transpose: 0,
        fixes,
        tags: Vec::new(),
        suitability: None,
        lyrics_suitability: None,
        parts,
    }
}

/// Scores a song from its MIDI bytes as it will play: its fixes applied, its parts, its default
/// transpose, and the curator's rating kept in its current `suitability`, if any.
pub fn score(entry: &SongEntry, midi: &[u8]) -> Result<Suitability, SongError> {
    let mut song = Song::from_bytes(midi)?;
    song.apply_fixes(&entry.fixes);
    let parts: Vec<Part> = entry.parts.iter().map(Part::from).collect();
    Ok(pm_suitability::assess(
        &song,
        &parts,
        entry.default_transpose,
        rating(entry),
    ))
}

/// Scores a song's words from its MIDI bytes as they will be read and played: its lyric encoding
/// and language, and its fixes applied.
pub fn score_lyrics(entry: &SongEntry, midi: &[u8]) -> Result<LyricsSuitability, SongError> {
    let hints = LyricsHints {
        encoding: entry.lyrics_encoding.as_deref(),
        language: entry.language.as_deref(),
    };
    let mut song = Song::from_bytes_with_lyrics(midi, hints)?;
    song.apply_fixes(&entry.fixes);
    Ok(pm_suitability::assess_lyrics(&song))
}

/// The parts [`suggest_parts`] suggests for `song` (with its fixes applied), as a spec records them:
/// a time range "to the end of time" is written as just past the song's end.
pub fn suggested_parts(song: &Song) -> Vec<PartRecord> {
    let end_ms = song.duration_us / 1000 + 1;
    suggest_parts(song)
        .iter()
        .map(|part| {
            let mut record = PartRecord::from(part);
            for s in &mut record.selectors {
                if let Some([_, to]) = &mut s.time_ms
                    && *to > end_ms
                {
                    *to = end_ms;
                }
            }
            record
        })
        .collect()
}

/// The curator's rating in a song's suitability, 0 to 10.
pub fn rating(entry: &SongEntry) -> Option<u8> {
    let rating = entry.suitability.as_ref()?.get("rating")?.as_u64()?;
    Some(rating.min(10) as u8)
}

/// A file's name without its extension.
fn stem(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}
