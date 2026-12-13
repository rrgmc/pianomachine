//! The wire format, defined in one place so the contract is readable.
//!
//! Every name a client keeps (a panel's, a control's, an option's, an event's kind) is in
//! `docs/architecture/api.md`, which is the contract; this file is its shape.

use serde::{Deserialize, Serialize};

/// The body of every failure: a code a program can match and a sentence a person can read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorDto {
    /// A short, stable code such as `bad_request`.
    pub error: String,
    /// What went wrong, in words.
    pub message: String,
}

impl ErrorDto {
    /// A failure with `code` and `message`.
    #[must_use]
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            error: code.to_owned(),
            message: message.into(),
        }
    }
}

/// The song a play started: the reply of `POST /debug/play-upload`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NowPlayingDto {
    /// Its title.
    pub title: String,
    /// Who performs it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    /// How many parts it has.
    pub parts: usize,
}

/// What `POST /debug/play-upload` answers: the song now playing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayedDto {
    /// The song now playing.
    pub now_playing: Option<NowPlayingDto>,
}

/// The whole of what the app shows a client, at one version: `GET /state`, and the first event
/// of the live channel.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StateDto {
    /// The version of the last change in it: every event carries the next one.
    pub version: u64,
    /// The app's name and version.
    pub app: AppDto,
    /// The song open, if any.
    pub song: Option<SongDto>,
    /// Playing or paused, where, and how fast.
    pub transport: TransportDto,
    /// The song open's lanes and parts, as a view keeps them (views shape 3); none with no song.
    pub setup: Option<serde_json::Value>,
    /// The song list: how many songs and packages, the favorites folders and Recent.
    #[serde(default)]
    pub library: LibraryDto,
    /// The panels described: Practice, View and Settings.
    pub panels: Vec<PanelDto>,
}

/// The app's name and version.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppDto {
    /// `PianoMachine`.
    pub name: String,
    /// This build's version, `1.2.3`.
    pub version: String,
    /// The language it speaks, as a tag (`en`, `pt-BR`): what the panels' words are in, and a
    /// page's own words should be.
    #[serde(default)]
    pub locale: String,
}

/// The song open.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SongDto {
    /// Its title.
    pub title: String,
    /// Who performs it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    /// Its key in the song list (`pm_pkg::CatalogSong::key`); none for a file opened on its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Its parts' names, in order.
    pub parts: Vec<String>,
    /// Its saved views' names, in order; `/song/views/{view}` names one by its place here.
    pub views: Vec<String>,
    /// The view last put back or saved, by its place in `views`, if one is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<usize>,
    /// Whether the parts have changed since `view` was put back, so it can be saved again.
    #[serde(default)]
    pub view_changed: bool,
    /// The favorites folders it is in, by [`FolderDto::index`]: starred when any.
    #[serde(default)]
    pub folders: Vec<usize>,
}

/// Playing or paused, where, and how fast: what the bottom bar shows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransportDto {
    /// Whether the song plays.
    pub playing: bool,
    /// Where it is, in milliseconds of the song.
    pub position_ms: u64,
    /// How long it is, in milliseconds.
    pub duration_ms: u64,
    /// How fast it plays, in percent: a client moves the position on by this much of its own
    /// clock between events.
    pub speed: u16,
    /// The loop's start, in milliseconds, once set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loop_start_ms: Option<u64>,
    /// The loop's end, in milliseconds, once set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loop_end_ms: Option<u64>,
}

/// A panel described: its groups of rows, in the app's language.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelDto {
    /// Its name: `practice` or `view`.
    pub id: String,
    /// Its title.
    pub title: String,
    /// Its groups, in order.
    pub groups: Vec<GroupDto>,
}

/// A group of rows: a section with its heading, or a group with none.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupDto {
    /// The section's heading; none for a group with no heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<SectionDto>,
    /// Its rows, in order.
    pub rows: Vec<RowDto>,
}

/// A section's heading.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectionDto {
    /// Its name: `lyrics`, `notes`, `chords`, `keyboard`, `lanes`…
    pub id: String,
    /// Its title.
    pub title: String,
    /// What it holds.
    pub hint: String,
}

/// A row: its words and its control.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowDto {
    /// The control's name, what `POST /panels/{panel}/controls/{control}` sets it by; none for a
    /// row that only says something.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Its words.
    pub label: String,
    /// The smaller line under them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// What changes it.
    pub control: ControlDto,
}

/// A row's control, by its kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ControlDto {
    /// Nothing: the row says something.
    Info,
    /// A value shown, and nothing to change it with.
    Value {
        /// The value, worded.
        value: String,
    },
    /// A switch: set with `true` or `false`, or turned over with no value.
    Switch {
        /// Whether it is on.
        on: bool,
    },
    /// A value with a button either side: stepped with `"down"` or `"up"`, or set to a number
    /// with `number`.
    Stepper {
        /// The value as the panel shows it.
        value: String,
        /// The value as a number, with its range and step, where it is one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        number: Option<NumberDto>,
    },
    /// A choice of several: set with an option's `id`, or its place.
    Choice {
        /// The options, in order.
        options: Vec<OptionDto>,
        /// The place of the option chosen, if one is.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        chosen: Option<usize>,
    },
    /// A button: pressed with no value.
    Button {
        /// Its words.
        label: String,
    },
    /// Buttons side by side: one pressed with its `id`.
    Buttons {
        /// The buttons, in order.
        buttons: Vec<OptionDto>,
    },
}

/// A stepper's value as a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NumberDto {
    /// Its value.
    pub value: i64,
    /// The least it takes.
    pub min: i64,
    /// The most it takes.
    pub max: i64,
    /// How far a step moves it.
    pub step: i64,
}

/// A choice's option, or one of a row's buttons.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OptionDto {
    /// Its name, which stays the same in every language; none where the option has no name of its
    /// own, and is set by its place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Its words.
    pub label: String,
}

/// What `POST /panels/{panel}/controls/{control}` sets a control to. Left out, a switch turns
/// over and a button is pressed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SetControlDto {
    /// The value: `true` or `false` for a switch; a number for a stepper's value or a choice's
    /// place; an option's or a button's name, or a stepper's `"down"` or `"up"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<ControlValue>,
}

/// A control's value as a client sends it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ControlValue {
    /// A switch's.
    Bool(bool),
    /// A stepper's number, or a choice's place.
    Number(i64),
    /// An option's or a button's name, or `"down"` or `"up"`.
    Name(String),
}

/// `POST /transport/seek`: where to go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeekDto {
    /// Where, in milliseconds of the song.
    pub position_ms: u64,
}

/// What the transport routes ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportCommand {
    /// Play from where it is.
    Play,
    /// Pause where it is.
    Pause,
    /// Back to the start, or the loop's start, as the bottom bar's Restart.
    Restart,
    /// To this position, in milliseconds.
    Seek(u64),
}

/// A package the song list reads: `GET /packages`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageDto {
    /// What the player sees it called.
    pub name: String,
    /// Its curator's version; empty for a folder of loose files.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub version: String,
    /// How many songs it holds.
    pub songs: usize,
    /// Whether it is a folder of loose MIDI and KAR files rather than a package.
    #[serde(default)]
    pub folder: bool,
}

/// A favorites folder: `GET /favorites/folders`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderDto {
    /// Its place in the list, which `POST /favorites` names it by.
    pub index: usize,
    /// Its name as the app shows it, in the app's language for the first folder.
    pub name: String,
    /// How many songs it holds.
    pub songs: usize,
}

/// What a file sent came to, as the app says it, in its language: the reply of every route that
/// takes a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportDto {
    /// One sentence a file, in the order sent, a line each.
    pub report: String,
}

/// The code, given once by a browser: `POST /admin/login`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginRequest {
    /// The six digits the app shows.
    pub code: String,
}

/// The song list as a whole, as the live channel tells it: what a client's own list follows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryDto {
    /// How many songs it holds.
    pub songs: usize,
    /// How many packages, the folder of loose files among them.
    pub packages: usize,
    /// The favorites folders, by `index`.
    pub folders: Vec<FolderDto>,
    /// The songs opened last, most recent first, by key.
    pub recent: Vec<String>,
}

/// Which songs `GET /songs` lists, besides its search: the song list's filters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SongFilterDto {
    /// Every song: `filter=all`, or none.
    #[default]
    All,
    /// The songs opened last, most recent first: `filter=recent`.
    Recent,
    /// The songs of a favorites folder: `filter=favorites&folder=N`.
    Favorites(usize),
    /// The songs of a package: `filter=package&package=N`, N its place in `GET /packages`.
    Package(usize),
    /// The loose MIDI and KAR files of the folder open: `filter=files`.
    Files,
}

/// `GET /songs`'s query string.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SongsParams {
    /// Words the title or the artist holds, every one of them, case and accents ignored.
    pub q: Option<String>,
    /// `all`, `recent`, `favorites`, `package` or `files`.
    pub filter: Option<String>,
    /// The favorites folder of `filter=favorites`.
    pub folder: Option<usize>,
    /// The package of `filter=package`.
    pub package: Option<usize>,
    /// Only songs in this language (`GET /songs/languages`'s `tag`).
    pub language: Option<String>,
    /// How many matching songs to pass over.
    pub offset: Option<usize>,
    /// How many to give, at most [`SongSearch::MOST`].
    pub limit: Option<usize>,
}

/// A search of the song list, as the app is asked it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SongSearch {
    /// The words searched for.
    pub query: String,
    /// Which songs.
    pub filter: SongFilterDto,
    /// Only songs in this language.
    pub language: Option<String>,
    /// How many to pass over.
    pub offset: usize,
    /// How many to give.
    pub limit: usize,
}

impl SongSearch {
    /// How many songs a page gives when not asked.
    pub const PAGE: usize = 100;
    /// The most a page gives.
    pub const MOST: usize = 500;
}

/// A song of the song list: `GET /songs`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SongRowDto {
    /// What names it wherever it is, which `POST /songs/open` and the favorites take.
    pub key: String,
    /// Its title.
    pub title: String,
    /// Who performs it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    /// How long it plays, in milliseconds; 0 when not known.
    pub duration_ms: u32,
    /// How many parts it has.
    pub parts: usize,
    /// The package it is in, by its place in `GET /packages`.
    pub package: usize,
    /// The language of its words, as a tag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The favorites folders it is in, by [`FolderDto::index`]: starred when any.
    pub folders: Vec<usize>,
    /// Why it does not play, once checked, in the app's words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
    /// How well it suits playing along, 0 to 10, once known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub play: Option<u8>,
    /// How well its words serve singing along, 0 to 10, once known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sing: Option<u8>,
}

/// A page of the song list: `GET /songs`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SongPageDto {
    /// How many songs match, on every page.
    pub total: usize,
    /// Where this page starts among them.
    pub offset: usize,
    /// The songs of this page, in the song list's order.
    pub songs: Vec<SongRowDto>,
}

/// A language the songs are in: `GET /songs/languages`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageDto {
    /// Its tag, which `GET /songs?language=` takes.
    pub tag: String,
    /// Its name, in the app's language.
    pub name: String,
    /// How many songs are in it.
    pub songs: usize,
}

/// `POST /songs/open`: the song to open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenSongDto {
    /// Its key, as `GET /songs` gives it.
    pub key: String,
}

/// A name given: a favorites folder's or a view's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NameDto {
    /// The name.
    pub name: String,
}

/// `POST /song/views/save`: the new view's name, or none for the next "View N".
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveViewDto {
    /// Its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// `POST /favorites/folders/{folder}/songs`: a song put in the folder, or taken out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileSongDto {
    /// The song's key.
    pub key: String,
    /// In (`true`) or out.
    pub put: bool,
}

/// What the favorites folders' routes ask the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderCommand {
    /// Make a folder of this name, last (" 2" after it when another has it).
    Make(String),
    /// Rename folder `.0` (its index) to `.1`.
    Rename(usize, String),
    /// Delete folder `.0`; never the last.
    Delete(usize),
    /// Put the song keyed `key` in folder `folder`, or take it out.
    File {
        /// The folder's index.
        folder: usize,
        /// The song's key.
        key: String,
        /// In or out.
        put: bool,
    },
}

/// What the song's views' routes ask the app, each view by its place in [`SongDto::views`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewCommand {
    /// Save the parts as they are as a new view, of this name or the next "View N".
    Save(Option<String>),
    /// Save the parts as they are into this view, keeping its name and place.
    Update(usize),
    /// Put this view back.
    Apply(usize),
    /// Rename this view.
    Rename(usize, String),
    /// Delete this view.
    Delete(usize),
}
