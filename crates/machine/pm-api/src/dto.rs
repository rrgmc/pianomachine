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
    /// The panels described so far: Practice and View.
    pub panels: Vec<PanelDto>,
}

/// The app's name and version.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppDto {
    /// `PianoMachine`.
    pub name: String,
    /// This build's version, `1.2.3`.
    pub version: String,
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
    /// Its saved views' names, in order.
    pub views: Vec<String>,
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
