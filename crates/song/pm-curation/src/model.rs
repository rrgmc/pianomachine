//! The rows the database answers with: what the pages show.

use serde::Deserialize;

/// A song as a row of the browse list.
#[derive(Debug, Clone, Default)]
pub struct SongRow {
    /// The content hash of its bytes.
    pub id: String,
    /// What a person typed, else what the file said, else its file name.
    pub title: String,
    /// What a person typed, else what the file name said; `None` when nothing did.
    pub artist: Option<String>,
    /// Whether a person changed the title or the artist.
    pub edited: bool,
    /// How long it plays.
    pub duration_ms: u32,
    /// 0–10, as it was scored with the parts it plays with (and the rating, when given).
    pub suitability: Option<u8>,
    /// The curator's rating, 0–10.
    pub user_score: Option<u8>,
    /// How well its words serve singing along, 0–10; apart from the suitability.
    pub lyrics_suitability: Option<u8>,
    /// How many favorites it is in.
    pub favorite_count: u32,
    /// How many of those are not working lists.
    pub permanent_count: u32,
    /// How many parts it has.
    pub part_count: u32,
    /// Whether a curator edited its parts or its fixes.
    pub parts_edited: bool,
    /// How many files on disk are this song.
    pub file_count: u32,
    /// One of its files, relative to the root.
    pub path: String,
    /// Every one of its files, newline-separated.
    pub paths: String,
    /// Whether the title shown is only the file's name.
    pub from_filename: bool,
    /// Its language, as a BCP 47 tag.
    pub language: Option<String>,
    /// How many near-identical versions are grouped with it, itself included.
    pub version_count: u32,
    /// The version shown in its place, when this one is set aside.
    pub duplicate_of: Option<String>,
    /// Whether it has words.
    pub has_words: bool,
    /// What the analysis found wrong: a JSON array of `{code, message}`.
    pub warnings: String,
    /// Whether somebody threw it away.
    pub deleted: bool,
    /// The first line of its words.
    pub first_words: Option<String>,
    /// Its tags, in order.
    pub tags: Vec<String>,
}

/// A warning as stored with a song.
#[derive(Debug, Clone, Deserialize)]
pub struct StoredWarning {
    /// What it is about, such as `out_of_range`.
    pub code: String,
    /// What is wrong.
    pub message: String,
}

impl SongRow {
    /// The warnings, read from their JSON.
    pub fn parsed_warnings(&self) -> Vec<StoredWarning> {
        serde_json::from_str(&self.warnings).unwrap_or_default()
    }

    /// The file name of [`SongRow::path`].
    pub fn file_name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }

    /// `m:ss`.
    pub fn duration(&self) -> String {
        duration(self.duration_ms)
    }
}

/// `m:ss` for a length in milliseconds.
pub fn duration(ms: u32) -> String {
    let secs = ms / 1000;
    format!("{}:{:02}", secs / 60, secs % 60)
}

/// Everything the song page shows.
#[derive(Debug, Clone, Default)]
pub struct SongDetail {
    /// What the browse row shows.
    pub row: SongRow,
    /// What the file said, before anybody edited it.
    pub det_title: Option<String>,
    /// What the file name said of the artist.
    pub det_artist: Option<String>,
    /// The file's name without its extension.
    pub stem: Option<String>,
    /// How many notes it plays.
    pub note_count: u32,
    /// How many channels play notes.
    pub channel_count: u32,
    /// How many lines of words.
    pub line_count: u32,
    /// The parts it plays with (a curator's, else the suggested ones), as the manifest writes them.
    pub parts: String,
    /// The fixes it plays with (a curator's, else the automatic ones), as the manifest writes them.
    pub fixes: String,
    /// The components, 0–2 each: arrangement, channels, selectors, range.
    pub components: [Option<u8>; 4],
    /// The lyrics suitability's components, 0–3 each: lyrics, sync.
    pub lyrics_components: [Option<u8>; 2],
    /// What is wrong with its words: a JSON array of `{code, message}`.
    pub lyrics_warnings: String,
    /// The channel that plays the sung line, 0-based; `None` where detection abstained or the
    /// song was scanned before it looked.
    pub melody_channel: Option<u8>,
    /// How sure detection is of it, 0.0 to 1.0.
    pub melody_confidence: Option<f64>,
    /// Why detection abstained: `ambiguous`, `no_supporting_evidence`, and so on.
    pub melody_abstained: Option<String>,
    /// The signals that found it: a JSON array of `track_name`, `lyric_alignment`, and so on.
    pub melody_signals: String,
    /// How many chord marks its file carries; `None` when scanned before the scan counted them.
    pub chord_marks: Option<u32>,
    /// How much of it, in percent, the suggested part naming chords longest names them.
    pub chord_coverage: Option<u8>,
    /// How far that part's chords agree with the file's chart, in percent; `None` without one.
    pub chord_agreement: Option<u8>,
    /// How far the chords detected over all its parts can be believed, in percent; `None` when
    /// none are, or when scanned before the scan said so.
    pub chord_confidence: Option<u8>,
    /// The default transpose.
    pub default_transpose: i8,
    /// A person's notes about it.
    pub notes: Option<String>,
    /// Its words.
    pub lyrics: Option<String>,
    /// When a scan first found it.
    pub first_seen: String,
    /// When a person last changed it.
    pub updated_at: Option<String>,
    /// The favorites it is in.
    pub favorites: Vec<FavoriteNode>,
    /// The packages it is in, with its number there.
    pub packages: Vec<(String, String, u32)>,
    /// The other versions grouped with it.
    pub versions: Vec<SongRow>,
}

impl SongDetail {
    /// The lyrics warnings, read from their JSON.
    pub fn parsed_lyrics_warnings(&self) -> Vec<StoredWarning> {
        serde_json::from_str(&self.lyrics_warnings).unwrap_or_default()
    }

    /// The signals that found the melody channel, read from their JSON.
    pub fn parsed_melody_signals(&self) -> Vec<String> {
        serde_json::from_str(&self.melody_signals).unwrap_or_default()
    }
}

/// A favorite list, with how many songs are in it.
#[derive(Debug, Clone, Default)]
pub struct FavoriteNode {
    /// Its id.
    pub id: i64,
    /// Its name, unique.
    pub name: String,
    /// A working list rather than a filing: where a song waits instead of being filed.
    pub temporary: bool,
    /// How many songs are in it.
    pub song_count: u32,
    /// The KaraokeMachine `.kmbuild` it was imported from, which makes it read-only here.
    pub imported_from: Option<String>,
}

impl FavoriteNode {
    /// Whether it came from KaraokeMachine, and so cannot be changed here.
    #[must_use]
    pub fn imported(&self) -> bool {
        self.imported_from.is_some()
    }
}

/// A package, with how many songs are in it.
#[derive(Debug, Clone, Default)]
pub struct PackageRow {
    /// Its id, which a package keeps across versions.
    pub id: String,
    /// What the player sees.
    pub name: String,
    /// Who made it.
    pub publisher: Option<String>,
    /// The curator's version.
    pub version: String,
    /// The number the first song added gets.
    pub start_number: u32,
    /// Where it was last built.
    pub out_path: Option<String>,
    /// When it was last built.
    pub built_at: Option<String>,
    /// How many songs are in it.
    pub song_count: u32,
}

/// A song in a package.
#[derive(Debug, Clone, Default)]
pub struct PackageMember {
    /// Its number in the package.
    pub number: u32,
    /// The song.
    pub song_id: String,
    /// Its title.
    pub title: String,
    /// Its artist.
    pub artist: Option<String>,
    /// How long it plays.
    pub duration_ms: u32,
    /// Its suitability.
    pub suitability: Option<u8>,
    /// The curator's rating.
    pub user_score: Option<u8>,
    /// How many parts it has.
    pub part_count: u32,
    /// One of its files, `None` when every copy has gone from the disk.
    pub path: Option<String>,
}

impl PackageMember {
    /// `m:ss`.
    pub fn duration(&self) -> String {
        duration(self.duration_ms)
    }
}

/// A folder of the corpus, with the songs at or under it.
#[derive(Debug, Clone, Default)]
pub struct FolderRow {
    /// Relative to the root, ending in `/`; empty for the root. The files directly in the folder
    /// being browsed are a row of their own, with this the folder's own path and `files_here` set.
    pub path: String,
    /// Its last segment.
    pub name: String,
    /// How many distinct songs.
    pub song_count: u32,
    /// Their mean suitability.
    pub suitability: Option<f64>,
    /// Whether this row is the files directly in the folder being browsed.
    pub files_here: bool,
}

/// Files that could not be read, grouped by why.
#[derive(Debug, Clone, Default)]
pub struct Failure {
    /// Why, as `files.scan_status`.
    pub status: String,
    /// How many files.
    pub count: u32,
    /// One of them.
    pub example: String,
    /// The reason one of them gave.
    pub error: Option<String>,
}

/// The counts the header shows.
#[derive(Debug, Clone, Copy, Default)]
pub struct Counts {
    /// Distinct songs that are browsable.
    pub songs: u32,
    /// Files found.
    pub files: u32,
    /// Files that could not be read and were not set aside.
    pub failed: u32,
    /// Favorite lists.
    pub favorites: u32,
}

/// A hit of the lyric search: the song, and the passage that matched.
#[derive(Debug, Clone, Default)]
pub struct LyricHit {
    /// The song.
    pub song: SongRow,
    /// The words around the match, with matches between `\u{1}` and `\u{2}`.
    pub passage: String,
}
