//! A song made ready to play: read from its package or its file, its notes grouped into parts.
//!
//! **Both apps open a song the same way.** A song of a package is prepared with its curated parts
//! ([`Prepared::curated`]); a loose file, picked on its own or listed from a folder of loose
//! files, with the parts the Package Builder would suggest ([`Prepared::suggested`]), or one per
//! channel when those cannot be made. What a song was prepared from is kept ([`Curation`]), so
//! the full app can prepare it again grouped the other way. Each app then keeps its own state
//! around it: the full app's parts' switches and lanes, Pocket's one lane.

use std::path::Path;
use std::sync::Arc;

use pm_pkg::{Catalog, Grouping, PackageError, SongEntry};
use pm_song::{Parts, Song};
use sha2::{Digest, Sha256};

use crate::words::say_with;

/// What a song with curated parts was prepared from, to prepare it again grouped the other way.
/// A loose file has none: its parts are already by channel.
#[derive(Debug, Clone)]
pub struct Curation {
    /// The song's MIDI file, as the package holds it.
    pub midi: Arc<[u8]>,
    /// Its entry: the curated parts, the fixes and the default transpose.
    pub entry: Arc<SongEntry>,
    /// How its notes are grouped now.
    pub grouping: Grouping,
}

/// A song ready to play: its notes and its parts, and what it was prepared from.
#[derive(Debug, Clone)]
pub struct Prepared {
    /// Its notes.
    pub song: Song,
    /// Its parts.
    pub parts: Parts,
    /// What it was prepared from, when it has curated parts to switch from and back to.
    pub curation: Option<Curation>,
    /// The song's id, the hash of its file's bytes ([`song_hash`]); `None` when the bytes are not
    /// known.
    pub hash: Option<Arc<str>>,
}

impl Prepared {
    /// A loose file, with one automatic part per channel.
    #[must_use]
    pub fn loose(song: Song) -> Self {
        let parts = Parts::automatic(&song);
        Self {
            song,
            parts,
            curation: None,
            hash: None,
        }
    }

    /// A loose file read from `bytes`, curated as the Package Builder suggests
    /// ([`pm_pkg::spec::suggested_entry`]), so it can be switched to parts by channel as a packaged
    /// song can; by channel at once if those parts cannot be prepared.
    #[must_use]
    pub fn suggested(song: Song, bytes: Vec<u8>, title: String) -> Self {
        let midi: Arc<[u8]> = bytes.into();
        let entry = Arc::new(pm_pkg::spec::suggested_entry(song.clone(), title));
        match Self::curated(Arc::clone(&midi), entry, Grouping::Curated) {
            Ok(prepared) => prepared,
            Err(e) => {
                tracing::warn!("no suggested parts, by channel: {e}");
                let mut prepared = Self::loose(song);
                prepared.hash = Some(song_hash(&midi).into());
                prepared
            }
        }
    }

    /// A song with curated parts, prepared from `midi` and `entry` with its notes grouped as
    /// `grouping` says; it can be prepared again grouped the other way.
    pub fn curated(
        midi: Arc<[u8]>,
        entry: Arc<SongEntry>,
        grouping: Grouping,
    ) -> Result<Self, PackageError> {
        let prepared = pm_pkg::prepare_as(&midi, &entry, grouping)?;
        Ok(Self::from_package(prepared, midi, entry, grouping))
    }

    /// As [`Prepared::curated`], for a song already prepared from `midi` and `entry`. Its parts
    /// are listed by GM family whatever order the package saved them in ([`Parts::by_family`]).
    #[must_use]
    pub fn from_package(
        prepared: pm_pkg::LoadedSong,
        midi: Arc<[u8]>,
        entry: Arc<SongEntry>,
        grouping: Grouping,
    ) -> Self {
        Self {
            song: prepared.song,
            parts: prepared.parts.by_family(),
            hash: Some(song_hash(&midi).into()),
            curation: Some(Curation {
                midi,
                entry,
                grouping,
            }),
        }
    }

    /// The first song of the package at `path`, its notes grouped as `grouping` says, with its
    /// title and artist: what a screenshot of a package draws.
    pub fn first_of_package(
        path: &Path,
        grouping: Grouping,
    ) -> anyhow::Result<(Self, String, Option<String>)> {
        use anyhow::Context;
        let package = pm_pkg::Package::open(path)?;
        let number = package
            .manifest
            .songs
            .first()
            .map(|s| s.number)
            .context("the package has no songs")?;
        let (midi, entry) = package.read(number)?;
        let (title, artist) = (entry.title.clone(), entry.artist.clone());
        let prepared = Self::curated(midi.into(), Arc::new(entry), grouping)?;
        Ok((prepared, title, artist))
    }

    /// The loose MIDI or KAR file at `path`, with its title, its name without the extension; or
    /// why it cannot be played, in the person's words.
    pub fn read_file(path: &Path) -> Result<(Self, String), String> {
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into(),
        );
        // A loose file has no title but its name, shown without its extension.
        let title = path
            .file_stem()
            .map_or_else(|| name.clone(), |n| n.to_string_lossy().into_owned());
        let read = std::fs::read(path)
            .map_err(pm_song::SongError::from)
            .and_then(|bytes| Song::from_bytes(&bytes).map(|song| (song, bytes)));
        match read {
            Ok((song, bytes)) => Ok((Self::suggested(song, bytes, title.clone()), title)),
            Err(e) => {
                tracing::warn!(file = %path.display(), "cannot play: {e}");
                Err(say_with(
                    "songs-cannot-play",
                    &[("name", name.into()), ("error", e.to_string().into())],
                ))
            }
        }
    }

    /// The song `index` of `catalog`: with its curated parts, or, for a loose file from a folder,
    /// the parts the Package Builder would suggest, as a file picked on its own; or why it cannot
    /// be played, in the person's words.
    pub fn read_listed(catalog: &Catalog, index: usize) -> Result<Self, String> {
        let song = &catalog.songs[index];
        let package = &catalog.packages[song.package];
        let folder = package.folder;
        let read = package.read(song.number).and_then(|(midi, entry)| {
            if folder {
                let read = Song::from_bytes(&midi).map_err(|source| PackageError::Song {
                    number: entry.number,
                    source,
                })?;
                return Ok(Self::suggested(read, midi, entry.title.clone()));
            }
            Self::curated(midi.into(), Arc::new(entry), Grouping::Curated)
        });
        read.map_err(|e| {
            tracing::warn!(package = %package.path.display(), song = song.number, "cannot play: {e}");
            say_with(
                "songs-cannot-play",
                &[
                    ("name", song.title.as_str().into()),
                    ("error", e.to_string().into()),
                ],
            )
        })
    }
}

/// The song id of a MIDI file's bytes: the hex SHA-256, as the Package Builder's.
#[must_use]
pub fn song_hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The part of `parts` with the most melodic notes in `song`, or the first: a tie goes to the part
/// listed first.
#[must_use]
pub fn busiest_part(song: &Song, parts: &Parts) -> usize {
    let mut notes = vec![0usize; parts.parts.len()];
    for (note, &part) in song.notes.iter().zip(&parts.note_part) {
        if let Some(n) = notes.get_mut(usize::from(part)).filter(|_| !note.drums) {
            *n += 1;
        }
    }
    notes
        .iter()
        .enumerate()
        .rev()
        .max_by_key(|(_, n)| **n)
        .map_or(0, |(part, _)| part)
}

/// Which of `parts` play the sung line, by part number: those with notes on the channel
/// KaraokeMachine's melody detection names. None when it names no channel, as it declines to
/// where the signals disagree or the tune was left to the singer. A channel split between parts
/// marks each part that takes some of it.
#[must_use]
pub fn singing_parts(song: &Song, parts: &Parts) -> Vec<bool> {
    let mut sings = vec![false; parts.parts.len()];
    let Some(channel) = pm_suitability::detect_melody(song)
        .channel()
        .map(|m| m.channel)
    else {
        return sings;
    };
    for (note, &part) in song.notes.iter().zip(&parts.note_part) {
        if note.channel == channel
            && !note.drums
            && let Some(slot) = sings.get_mut(usize::from(part))
        {
            *slot = true;
        }
    }
    sings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_song_hash_is_the_hex_sha256_of_its_bytes() {
        assert_eq!(
            song_hash(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn a_file_that_does_not_read_says_why_in_words() {
        let why = Prepared::read_file(Path::new("no-such-song.mid")).unwrap_err();
        assert!(why.contains("no-such-song.mid"), "{why}");
    }
}
