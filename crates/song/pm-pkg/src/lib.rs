//! `.pmpkg` packages: curated songs, each a MIDI file shipped unchanged plus its parts.
//!
//! A package is an `sm-pkg` container holding `manifest.json` ([`Manifest`])
//! and one `midi/<number>.mid` per song. [`Package::open`] reads only the manifest; a song's MIDI
//! is read when it is played, with [`Package::load`]. [`PackageBuilder`] writes one, and a
//! [`spec::Spec`] is what a curator edits to build one.

mod catalog;
pub mod fixes;
mod manifest;
pub mod spec;

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use pm_song::{LyricsHints, NO_PART, Part, Parts, Selector, Song, SongError};
use sha2::{Digest, Sha256};

pub use catalog::{Catalog, CatalogSong, Checked, Checker, Playable, fold, language_of};
pub use manifest::{
    FORMAT_VERSION, FORMAT_VERSIONS_READ, Manifest, PackageMeta, PartRecord, SelectorRecord,
    SongEntry, is_safe_name, name_slug,
};
/// A fix, as [`SongEntry::fixes`] holds it.
pub use pm_song::Fix;
pub use sm_pkg::ContainerError;
use sm_pkg::{Container, Format, Method, Writer};

/// Container magic bytes for `.pmpkg` files (version 1 bundled only, no linked entries).
const CONTAINER_FORMAT: Format = Format {
    magic: [b'P', b'M', b'P', b'K', b'G', 0x1a, 0x00, 0x00],
    footer_magic: *b"PMPKGEND",
    linked_flag: None,
};

/// The file extension of a package.
pub const EXTENSION: &str = "pmpkg";

/// Where the manifest is in the container.
const MANIFEST_PATH: &str = "manifest.json";

/// The largest manifest this build reads.
const MAX_MANIFEST_BYTES: u64 = 16 * 1024 * 1024;

/// The largest MIDI file this build reads from a package.
const MAX_SONG_BYTES: u64 = 32 * 1024 * 1024;

/// Why a package could not be read or written.
#[derive(Debug, thiserror::Error)]
pub enum PackageError {
    /// The file could not be opened or written.
    #[error("{path}: {source}")]
    Io {
        /// The package.
        path: PathBuf,
        /// What failed.
        source: std::io::Error,
    },
    /// The container is not a package, or is damaged.
    #[error(transparent)]
    Container(#[from] ContainerError),
    /// It has no manifest.
    #[error("it has no manifest")]
    NoManifest,
    /// The manifest is not valid JSON for this schema.
    #[error("its manifest does not read: {0}")]
    Manifest(#[from] serde_json::Error),
    /// The manifest reads but is refused, with every reason.
    #[error("{}", .0.join("; "))]
    Refused(Vec<String>),
    /// No song of that number.
    #[error("it has no song {0}")]
    NoSong(u32),
    /// The song's MIDI file is missing from the package.
    #[error("{0} is missing from the package")]
    MissingFile(String),
    /// The song's MIDI file does not parse.
    #[error("song {number}: {source}")]
    Song {
        /// The song.
        number: u32,
        /// Why it does not parse.
        source: SongError,
    },
}

/// An opened package: where it is, and its manifest.
///
/// A package is normally a `.pmpkg` file ([`Package::open`]). A folder of loose MIDI and KAR files
/// is read as one too ([`Package::open_folder`]), with a manifest made up on the spot: `path` is
/// then the folder, each song's `file` is its path under it, and the songs have no curated parts,
/// so they play by channel.
#[derive(Debug, Clone)]
pub struct Package {
    /// The package file, or the folder when `folder`.
    pub path: PathBuf,
    /// What it holds.
    pub manifest: Manifest,
    /// Whether `path` is a folder of loose files rather than a `.pmpkg`.
    pub folder: bool,
}

/// A song read from a package, ready to play.
#[derive(Debug)]
pub struct LoadedSong {
    /// The song.
    pub song: Song,
    /// Its parts: as the package curates them, or one per channel (see [`Grouping`]).
    pub parts: Parts,
}

/// How a packaged song's notes are grouped into parts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Grouping {
    /// The parts its entry curates.
    #[default]
    Curated,
    /// One part per channel, as a loose file gets ([`Parts::automatic`]), so every line in the
    /// file can be picked. The fixes and the default transpose apply as to the curated parts.
    ByChannel,
}

impl Package {
    /// Opens a package and reads its manifest, refusing it whole if anything is wrong.
    pub fn open(path: &Path) -> Result<Self, PackageError> {
        let mut container = open_container(path)?;
        let bytes = container
            .read_verified(MANIFEST_PATH, MAX_MANIFEST_BYTES)
            .ok_or(PackageError::NoManifest)??;
        let manifest: Manifest = serde_json::from_slice(&bytes)?;
        let problems = manifest.problems();
        if !problems.is_empty() {
            return Err(PackageError::Refused(problems));
        }
        Ok(Self {
            path: path.to_owned(),
            manifest,
            folder: false,
        })
    }

    /// Reads the folder at `path` as a package: every MIDI or KAR file in it and in the folders
    /// under it, by name, each a song titled by its file name without the extension.
    ///
    /// Only the names are read here, never the files themselves, so a folder of thousands opens at
    /// once; how long each song plays, how many parts it has and how well it suits playing along
    /// are worked out later, by [`Checker`]. At most [`FOLDER_SONGS_MOST`] files are taken, and
    /// folders are followed [`FOLDER_DEPTH_MOST`] deep.
    pub fn open_folder(path: &Path) -> Result<Self, PackageError> {
        let mut files = Vec::new();
        collect_songs(path, path, 0, &mut files).map_err(|source| PackageError::Io {
            path: path.to_owned(),
            source,
        })?;
        files.sort();
        files.truncate(FOLDER_SONGS_MOST);
        let songs = files
            .into_iter()
            .enumerate()
            .map(|(i, file)| loose_entry(i as u32 + 1, &file))
            .collect();
        Ok(Self {
            path: path.to_owned(),
            manifest: Manifest {
                format: FORMAT_VERSION,
                package: PackageMeta {
                    id: folder_id(path),
                    name: folder_name(path),
                    version: String::new(),
                    publisher: None,
                    created: None,
                },
                songs,
            },
            folder: true,
        })
    }

    /// How this package's songs are grouped into parts: a folder's loose files by channel, since
    /// nobody has curated their parts, a package's as its curator left them.
    #[must_use]
    pub fn grouping(&self) -> Grouping {
        if self.folder {
            Grouping::ByChannel
        } else {
            Grouping::Curated
        }
    }

    /// Reads song `number`, applies its fixes, works out its parts as [`Package::grouping`] says
    /// and transposes it by its `default_transpose`. A package whose parts overlap is refused, as
    /// the Builder refuses to write one.
    pub fn load(&self, number: u32) -> Result<LoadedSong, PackageError> {
        let (midi, entry) = self.read(number)?;
        prepare_as(&midi, &entry, self.grouping())
    }

    /// Song `number`'s MIDI bytes and its entry, unprepared: to [`prepare_as`] it, perhaps again
    /// with the other [`Grouping`].
    pub fn read(&self, number: u32) -> Result<(Vec<u8>, SongEntry), PackageError> {
        let entry = self
            .manifest
            .songs
            .iter()
            .find(|s| s.number == number)
            .ok_or(PackageError::NoSong(number))?;
        if self.folder {
            let file = self.path.join(&entry.file);
            let bytes =
                std::fs::read(&file).map_err(|source| PackageError::Io { path: file, source })?;
            return Ok((bytes, entry.clone()));
        }
        let mut container = open_container(&self.path)?;
        let bytes = container
            .read_verified(&entry.file, MAX_SONG_BYTES)
            .ok_or_else(|| PackageError::MissingFile(entry.file.clone()))??;
        Ok((bytes, entry.clone()))
    }
}

/// The extensions a folder of loose files is read for, lower case.
pub const SONG_EXTENSIONS: [&str; 3] = ["mid", "midi", "kar"];

/// The most songs one folder is read for: enough for any collection a person plays from, and a
/// bound on what one slip (a whole disk picked) costs.
pub const FOLDER_SONGS_MOST: usize = 10_000;

/// How many folders deep a folder of loose files is read.
pub const FOLDER_DEPTH_MOST: usize = 8;

/// Whether `path` names a MIDI or KAR file by its extension.
#[must_use]
pub fn is_song_file(path: &Path) -> bool {
    path.extension().is_some_and(|e| {
        SONG_EXTENSIONS
            .iter()
            .any(|known| e.eq_ignore_ascii_case(known))
    })
}

/// Adds every song file in `dir` and under it to `found`, as paths relative to `root`. A folder
/// that cannot be read is skipped with a warning, so one unreadable corner does not lose the rest.
fn collect_songs(
    root: &Path,
    dir: &Path,
    depth: usize,
    found: &mut Vec<PathBuf>,
) -> std::io::Result<()> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        // The folder picked must be readable; one under it need not be.
        Err(e) if depth > 0 => {
            tracing::warn!(folder = %dir.display(), "skipped: {e}");
            return Ok(());
        }
        Err(e) => return Err(e),
    };
    let mut dirs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            dirs.push(path);
        } else if is_song_file(&path)
            && let Ok(relative) = path.strip_prefix(root)
        {
            found.push(relative.to_path_buf());
        }
        if found.len() >= FOLDER_SONGS_MOST {
            return Ok(());
        }
    }
    if depth + 1 >= FOLDER_DEPTH_MOST {
        return Ok(());
    }
    dirs.sort();
    for dir in dirs {
        collect_songs(root, &dir, depth + 1, found)?;
        if found.len() >= FOLDER_SONGS_MOST {
            break;
        }
    }
    Ok(())
}

/// Song `number` of a folder: the file at `file` under it, titled by its name without the
/// extension, with no parts, so it plays by channel.
fn loose_entry(number: u32, file: &Path) -> SongEntry {
    let title = file
        .file_stem()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    SongEntry {
        number,
        title,
        artist: None,
        language: None,
        lyrics_encoding: None,
        file: file.to_string_lossy().into_owned(),
        duration_ms: 0,
        content_hash: None,
        default_transpose: 0,
        fixes: Vec::new(),
        tags: Vec::new(),
        suitability: None,
        lyrics_suitability: None,
        parts: Vec::new(),
    }
}

/// What a folder read as a package is called: its own name, or its whole path when it has none.
fn folder_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// The id of a folder read as a package: `folder:` and where it is, so no two folders are one
/// package and the same folder is the same package every run.
fn folder_id(path: &Path) -> String {
    format!("folder:{}", path.display())
}

/// Makes a song ready to play as a package plays it, from its MIDI bytes and its entry: parses it
/// (its lyrics in the entry's `lyrics_encoding` if it declares one, else detected with its
/// `language` as the hint),
/// applies its fixes, works out its parts on the file's own keys, then transposes it by its
/// `default_transpose`. [`Package::load`] reads songs with it, and the Package Builder test-plays
/// with it, so what a curator hears is what the package will play.
///
/// A selector naming a channel or track on which the file plays no note is dropped, with a warning
/// in the log. Parts that overlap are refused, with the notes named.
pub fn prepare(midi: &[u8], entry: &SongEntry) -> Result<LoadedSong, PackageError> {
    prepare_as(midi, entry, Grouping::Curated)
}

/// As [`prepare`], its notes grouped as `grouping` says. By channel, the entry's parts are not
/// read, so neither checked nor refused; the fixes and the default transpose apply all the same.
pub fn prepare_as(
    midi: &[u8],
    entry: &SongEntry,
    grouping: Grouping,
) -> Result<LoadedSong, PackageError> {
    let number = entry.number;
    let hints = LyricsHints {
        encoding: entry.lyrics_encoding.as_deref(),
        language: entry.language.as_deref(),
    };
    let mut song = Song::from_bytes_with_lyrics(midi, hints)
        .map_err(|source| PackageError::Song { number, source })?;
    for fix in &entry.fixes {
        match fix {
            Fix::Unknown(_) => tracing::warn!(song = number, "{fix}"),
            _ => tracing::debug!(song = number, "{fix}"),
        }
    }
    song.apply_fixes(&entry.fixes);
    if grouping == Grouping::ByChannel {
        // Worked out before transposing, as the curated parts are below.
        let parts = Parts::automatic(&song);
        song.transpose(entry.default_transpose);
        return Ok(LoadedSong { song, parts });
    }
    let mut parts: Vec<Part> = entry.parts.iter().map(Part::from).collect();
    // A selector naming a channel or track the file lacks is ignored here, and logged; the
    // Builder refuses to write one.
    let sources = Sources::of(&song);
    for part in &mut parts {
        part.selectors.retain(|s| match sources.missing(s) {
            Some(why) => {
                tracing::warn!(song = number, part = %part.name, "selector ignored: {why}");
                false
            }
            None => true,
        });
    }
    let overlaps = overlaps(&song, &parts);
    if !overlaps.is_empty() {
        return Err(PackageError::Refused(overlaps));
    }
    // Selectors name the file's own keys, so parts are worked out before transposing.
    let parts = Parts::new(&song, parts);
    song.transpose(entry.default_transpose);
    Ok(LoadedSong { song, parts })
}

fn open_container(path: &Path) -> Result<Container<BufReader<File>>, PackageError> {
    let file = File::open(path).map_err(|source| PackageError::Io {
        path: path.to_owned(),
        source,
    })?;
    Ok(Container::open(BufReader::new(file), CONTAINER_FORMAT)?)
}

/// Notes two parts select, described for the curator; empty when the parts do not overlap. At most
/// a few are named.
pub fn overlaps(song: &Song, parts: &[Part]) -> Vec<String> {
    const NAMED: usize = 5;
    let mut found = Vec::new();
    let mut count = 0usize;
    for note in &song.notes {
        let mut matching = parts.iter().filter(|p| {
            p.selectors
                .iter()
                .any(|s| s.matches(note.track, note.channel, note.key, note.start_us))
        });
        if let (Some(a), Some(b)) = (matching.next(), matching.next()) {
            count += 1;
            if found.len() < NAMED {
                found.push(format!(
                    "parts \"{}\" and \"{}\" both select key {} on channel {} at {:.1} s",
                    a.name,
                    b.name,
                    note.key,
                    note.channel,
                    note.start_us as f64 / 1e6
                ));
            }
        }
    }
    if count > NAMED {
        found.push(format!("and {} more overlapping notes", count - NAMED));
    }
    found
}

/// Selectors naming a channel or a track on which `song` plays no note, described for the
/// curator; empty when every selector names something the file has.
pub fn missing_sources(song: &Song, parts: &[Part]) -> Vec<String> {
    let sources = Sources::of(song);
    parts
        .iter()
        .flat_map(|part| {
            part.selectors
                .iter()
                .filter_map(|s| sources.missing(s))
                .map(move |why| format!("part \"{}\": {why}", part.name))
        })
        .collect()
}

/// The channels and tracks a song plays notes on.
struct Sources {
    channels: [bool; 16],
    tracks: std::collections::BTreeSet<u16>,
}

impl Sources {
    fn of(song: &Song) -> Self {
        let mut channels = [false; 16];
        let mut tracks = std::collections::BTreeSet::new();
        for n in &song.notes {
            channels[usize::from(n.channel & 0x0F)] = true;
            tracks.insert(n.track);
        }
        Self { channels, tracks }
    }

    /// Why `selector` names something the song lacks, if it does.
    fn missing(&self, selector: &Selector) -> Option<String> {
        if !self
            .channels
            .get(usize::from(selector.channel))
            .copied()
            .unwrap_or(false)
        {
            return Some(format!(
                "the file has no notes on channel {}",
                selector.channel
            ));
        }
        match selector.track {
            Some(track) if !self.tracks.contains(&track) => {
                Some(format!("the file has no notes on track {track}"))
            }
            _ => None,
        }
    }
}

/// Parts that select no note of `song`, by name.
pub fn empty_parts(song: &Song, parts: &[Part]) -> Vec<String> {
    let assigned = Parts::new(song, parts.to_vec());
    let mut used = vec![false; parts.len()];
    for &part in &assigned.note_part {
        if part != NO_PART {
            used[part as usize] = true;
        }
    }
    parts
        .iter()
        .zip(used)
        .filter(|(_, used)| !used)
        .map(|(part, _)| part.name.clone())
        .collect()
}

/// Builds a package, song by song.
#[derive(Debug)]
pub struct PackageBuilder {
    meta: PackageMeta,
    songs: Vec<(SongEntry, Vec<u8>)>,
}

impl PackageBuilder {
    /// A package with no songs yet.
    pub fn new(meta: PackageMeta) -> Self {
        Self {
            meta,
            songs: Vec::new(),
        }
    }

    /// Adds a song from its MIDI bytes, filling in its file, duration and content hash. Its parts
    /// are checked against the song with its fixes applied, as it will play.
    ///
    /// Refused, with every reason, if the MIDI does not parse, a selector names a channel or track
    /// the file plays no note on, a part selects no note, or two parts select the same note.
    pub fn add(&mut self, mut entry: SongEntry, midi: Vec<u8>) -> Result<(), PackageError> {
        let number = entry.number;
        let mut song =
            Song::from_bytes(&midi).map_err(|source| PackageError::Song { number, source })?;
        song.apply_fixes(&entry.fixes);
        let parts: Vec<Part> = entry.parts.iter().map(Part::from).collect();
        let mut problems = missing_sources(&song, &parts);
        problems.extend(overlaps(&song, &parts));
        problems.extend(
            empty_parts(&song, &parts)
                .into_iter()
                .map(|name| format!("part \"{name}\" selects no notes")),
        );
        if !problems.is_empty() {
            let title = &entry.title;
            return Err(PackageError::Refused(
                problems
                    .into_iter()
                    .map(|p| format!("song {number} ({title}): {p}"))
                    .collect(),
            ));
        }
        entry.file = format!("midi/{number}.mid");
        entry.duration_ms = u32::try_from(song.duration_us / 1000).unwrap_or(u32::MAX);
        let hex: String = Sha256::digest(&midi)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        entry.content_hash = Some(format!("sha256:{hex}"));
        self.songs.push((entry, midi));
        Ok(())
    }

    /// Writes the package to `path`, returning its manifest. Refused if the manifest has problems,
    /// such as two songs with one number.
    pub fn write(self, path: &Path) -> Result<Manifest, PackageError> {
        let manifest = Manifest {
            format: FORMAT_VERSION,
            package: self.meta,
            songs: self.songs.iter().map(|(entry, _)| entry.clone()).collect(),
        };
        let problems = manifest.problems();
        if !problems.is_empty() {
            return Err(PackageError::Refused(problems));
        }
        let io = |source| PackageError::Io {
            path: path.to_owned(),
            source,
        };
        let file = std::io::BufWriter::new(File::create(path).map_err(io)?);
        let mut writer = Writer::new(file, CONTAINER_FORMAT)?;
        for (entry, midi) in &self.songs {
            writer.write_entry(&entry.file, Method::Deflate, midi)?;
        }
        // Last, before the directory, as in `.kmpkg`.
        let json = serde_json::to_vec_pretty(&manifest)?;
        writer.write_entry(MANIFEST_PATH, Method::Deflate, &json)?;
        writer.finish()?;
        Ok(manifest)
    }
}
