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
    /// The Stage and the song's lanes and parts, as the Lanes and Parts panels show them; none
    /// with no song open.
    #[serde(default)]
    pub stage: Option<StageDto>,
    /// The MIDI ports' tags the song screen's title row shows; none where the app has no MIDI
    /// (built without it, or its MIDI not started).
    #[serde(default)]
    pub midi: Option<MidiDto>,
    /// The parts with a note sounding now, by number, as the app's lights beside their names
    /// show them; empty with no song open.
    #[serde(default)]
    pub sounding: Vec<usize>,
}

/// The MIDI ports as the song screen's title row shows them: a dot, lit while a port is open,
/// and a tag for each (`Out: built-in`, `In: …`, the level, Thru), in the app's language.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MidiDto {
    /// Whether a port is open: the dot is lit.
    pub connected: bool,
    /// The tags, in the row's order: the output first.
    pub tags: Vec<MidiTagDto>,
}

/// One of the title row's MIDI tags.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MidiTagDto {
    /// Its words.
    pub text: String,
    /// The Settings control that chooses its ports (`midi-out` or `midi-in`, a `choice` of the
    /// ports), which a click on it shows, as the app's click lists them; none for a tag that only
    /// tells.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opens: Option<String>,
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
    /// Its id, which it announces itself by on the home network (`discover`), so a remote that
    /// reached it by its address knows it again when it is found at another; empty from an app
    /// older than the field.
    #[serde(default)]
    pub id: String,
    /// The device's name, which it announces itself by (`Google TV Streamer`, a computer's name);
    /// empty from an app older than the field.
    #[serde(default)]
    pub device: String,
}

/// `GET /discover`: what the app is, open to the network without the code, for a remote that
/// walks its network's addresses looking for apps (`discover`'s sweep), as KaraokeMachine's
/// `/discover` is. It says what the mDNS announcement says, and never the code.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveryDto {
    /// The answer's own version (`discover::PROTOCOL_VERSION`).
    pub v: u32,
    /// `pianomachine`, so a probe knows it found this app and not a router's page; `pm-library`
    /// from a song library.
    pub app: String,
    /// The app's id.
    pub id: String,
    /// The device's name.
    pub name: String,
    /// The build's version.
    pub version: String,
    /// A song library's only: whether reading it needs its read password. Absent from an app.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth: Option<bool>,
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
    /// Whether the app's screen shows the song list over it, as its ‹ Songs leaves it: the song
    /// paused and kept open, for the list's *Back to the song* to come back to.
    #[serde(default)]
    pub browsing: bool,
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
    /// Its name: `practice`, `view` or `settings`.
    pub id: String,
    /// Its title.
    pub title: String,
    /// Its groups, in order.
    pub groups: Vec<GroupDto>,
}

/// The controls only the app's own screen may press, never a client of the API: what picks a
/// file or a folder on the app's machine (`views-folder`, the views folder's Change; `choose-bank`,
/// the bank's Choose…) and what changes who can reach the API (`listening`, *Playing from
/// outside*). `POST /panels/{panel}/controls/{control}` refuses each with `local_only`, and no
/// panel is described with one ([`PanelDto::for_clients`]). The app leaves them out of what it
/// describes in the first place; this holds whatever it describes.
pub const LOCAL_ONLY_CONTROLS: [&str; 3] = ["views-folder", "choose-bank", "listening"];

/// The controls that act only on the app's own screen, which a client does not see: **a command
/// never opens a menu, a sheet or a dialog there**. `api-card` (the address card), `color-guide`
/// (the color guide's sheet), `bluetooth` (the system's pairing dialog), `check-updates`
/// (answered only by a notice there), `licenses` (opens a page there), `privacy-policy` (opens the
/// device's browser) and `remove-samples` (takes away what only that screen offers). Refused as [`LOCAL_ONLY_CONTROLS`] are, 403 `local_only`;
/// a panel shows their rows' words, with nothing to press. A list a client may choose from (the
/// language, MIDI out and in) is described as a `choice` of its lines and set directly instead.
pub const SCREEN_ONLY_CONTROLS: [&str; 7] = [
    "api-card",
    "color-guide",
    "bluetooth",
    "check-updates",
    "licenses",
    "privacy-policy",
    "remove-samples",
];

/// Whether control `id` is one a client may never press: [`LOCAL_ONLY_CONTROLS`] or
/// [`SCREEN_ONLY_CONTROLS`].
#[must_use]
pub fn only_on_the_apps_screen(id: &str) -> bool {
    LOCAL_ONLY_CONTROLS.contains(&id) || SCREEN_ONLY_CONTROLS.contains(&id)
}

impl PanelDto {
    /// The panel without a control of [`LOCAL_ONLY_CONTROLS`]: a choice of them is shown as the
    /// option chosen, with nothing to change it; any other row of them goes, and a group left
    /// with none. A row of [`SCREEN_ONLY_CONTROLS`] keeps its words, with nothing to press.
    #[must_use]
    pub fn for_clients(mut self) -> Self {
        for group in &mut self.groups {
            group.rows.retain_mut(|row| {
                if (row.id.as_deref()).is_some_and(|id| SCREEN_ONLY_CONTROLS.contains(&id)) {
                    row.id = None;
                    row.control = ControlDto::Info;
                    return true;
                }
                if !row
                    .id
                    .as_deref()
                    .is_some_and(|id| LOCAL_ONLY_CONTROLS.contains(&id))
                {
                    return true;
                }
                let ControlDto::Choice { options, chosen } = &row.control else {
                    return false;
                };
                let value = (chosen.and_then(|at| options.get(at)))
                    .map(|option| option.label.clone())
                    .unwrap_or_default();
                row.id = None;
                row.control = ControlDto::Value { value };
                true
            });
        }
        self.groups.retain(|group| !group.rows.is_empty());
        self
    }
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
    /// A switch greyed out, off, that nothing turns over while what it needs is missing: wait
    /// mode with no MIDI input connected, its hint saying so.
    Unavailable,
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
    /// Its id, which `DELETE /admin/packages/{id}` names it by on a song library; empty for a
    /// folder of loose files.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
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
    /// Whether it is the song library's copy, not one of the device's own
    /// (`docs/decisions/library.md`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub library: bool,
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
    /// The six digits the app shows, or the password the person chose.
    pub code: String,
}

/// What the network is asked for: `GET /admin/password`. The secret itself is never sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PasswordDto {
    /// Whether it is a password the person chose; false for the code the app made and shows.
    pub chosen: bool,
}

/// A password of the person's own: `POST /admin/password`. Four to sixty-four letters, digits and
/// signs, with no space ([`crate::auth::is_password`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetPasswordDto {
    /// The new password.
    pub password: String,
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
    /// How good a chord sheet of it would be, 0 to 10, once known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chords: Option<u8>,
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

/// The Stage and the song open's lanes and parts: what the Stage's boxes, the Lanes panel and the
/// Parts panel show, with every word in the app's language. `GET /stage`, the state's `stage`,
/// the `stage` event, and the answer of every route that changes it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StageDto {
    /// Whether the app's screen shows All parts rather than the Stage.
    pub every: bool,
    /// Whether the parts band is wanted over the Stage: its button in the app's title row lit.
    /// It shows while the Stage does, so not while `every` is.
    #[serde(default)]
    pub band: bool,
    /// Whether the lanes' boxes can be moved and resized: not on a phone's screen, whose lanes
    /// stand in shapes only.
    pub arrange: bool,
    /// The Stage's width over its height on the app's screen, for a client to draw the boxes in
    /// the same proportions.
    pub aspect: f32,
    /// Where the lanes stand, as text: `A:40|(B/C)` (A on the left in 40%, B over C on the right).
    pub layout: String,
    /// The lanes there are, in letter order.
    pub lanes: Vec<LaneDto>,
    /// The room between two boxes, each a split whose divider drags.
    pub dividers: Vec<DividerDto>,
    /// The shapes the lanes shown can stand in, as Arrange's *Shapes* offers them.
    pub shapes: Vec<ShapeDto>,
    /// The song's parts, by number from 0.
    pub parts: Vec<PartDto>,
    /// What *New lane* makes a lane with: a part alone on it, chords, the lyrics.
    pub new_lane: Vec<NewLaneOptionDto>,
    /// The song's chord part, for a song with a part that names chords.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chord_part: Option<ChordPartDto>,
    /// The letter a new lane takes; none while no more lanes fit (six, or a phone's three).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub free: Option<String>,
    /// Whether the song has a chord chart, for a lane of chords to take its chords from.
    #[serde(default)]
    pub has_chart: bool,
    /// Whether the song has lyrics, for a lane to show them.
    #[serde(default)]
    pub has_lyrics: bool,
    /// The key the song starts in, as it sounds, such as `Bb` or `F#m`; none where it is not
    /// known. A lane's `capo` setting names the key it is played in from it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
}

/// A lane: its words, its switches, its settings and its box on the Stage.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LaneDto {
    /// Its letter, `A` to `F`: what the routes name it by.
    pub letter: String,
    /// The name the player gave it; empty for none.
    pub name: String,
    /// What it is called: its name, else its one part's name or its parts' families, else what it
    /// shows.
    pub called: String,
    /// What it is called while it has no name: its one part's name, or its parts' families;
    /// empty for neither. The Stage's box and the Lanes panel's card show it, dim, unnamed.
    #[serde(default)]
    pub default_name: String,
    /// What it shows, worded as its badge says it: `Notes`, `Chart · Guitar`.
    pub badge: String,
    /// What it shows: `notes`, `chords` or `lyrics`.
    pub shows: String,
    /// Its letter's color, `#rrggbb`.
    pub color: String,
    /// I play: its parts fall and are silent, for the player.
    pub i_play: bool,
    /// Soloed.
    pub solo: bool,
    /// Taken off the Stage, kept.
    pub hidden: bool,
    /// Whether it has I play and Solo, as a lane with parts to sound has; every lane has Hide.
    pub sounds: bool,
    /// Whether wait mode waits on it: one lane of notes always is, while the song has one. Its
    /// `wait` setting, `true`, makes another lane it; wait mode itself is the Practice panel's.
    #[serde(default)]
    pub wait: bool,
    /// Whether it can be the lane wait mode waits on: a lane of notes.
    #[serde(default)]
    pub can_wait: bool,
    /// The parts on it, by number.
    pub parts: Vec<usize>,
    /// Its settings, each with the values it takes.
    pub settings: Vec<LaneSettingDto>,
    /// Its box on the Stage, each side a share of the Stage from 0 to 1; none while hidden.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rect: Option<RectDto>,
}

/// One of a lane's settings: `shows`, `from`, `drawn`, `bass`, `clef`, `capo`, `drums`
/// or `simplify`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaneSettingDto {
    /// Its name.
    pub id: String,
    /// Its words.
    pub label: String,
    /// Its value now, worded.
    pub value: String,
    /// The values it takes, by name: what `PUT /lanes/{lane}/settings/{setting}` sets.
    pub options: Vec<OptionDto>,
    /// The place of the value it has among `options`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen: Option<usize>,
}

/// A box, or a gap between two, in shares of the Stage from 0 to 1.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct RectDto {
    /// Its left edge.
    pub x: f32,
    /// Its top edge.
    pub y: f32,
    /// Its width.
    pub w: f32,
    /// Its height.
    pub h: f32,
}

/// The divider of a split both of whose halves show a lane.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DividerDto {
    /// Which split, what `PUT /stage/dividers/{divider}` names it by, for as long as the layout
    /// keeps its shape.
    pub id: usize,
    /// `across` (side by side: the divider is upright and drags left and right) or `down` (one
    /// over the other).
    pub split: String,
    /// The first half's share of the split, in percent.
    pub percent: u8,
    /// The room between the halves, where the divider is grabbed.
    pub gap: RectDto,
    /// The split's whole box, what a drag measures the pointer across.
    pub span: RectDto,
}

/// A shape the lanes can stand in.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShapeDto {
    /// The shape as layout text, what `PUT /stage/layout` takes.
    pub layout: String,
    /// Its name: *Side by side*, *Rows: 2 · 1*.
    pub name: String,
    /// Whether the lanes stand in it now, whatever its ratios.
    pub current: bool,
}

/// A part of the song.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartDto {
    /// Its name.
    pub name: String,
    /// The lane it is on, by letter; none on no lane.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lane: Option<String>,
    /// Its own Mute.
    pub muted: bool,
    /// Its own Solo.
    pub solo: bool,
    /// Its color, `#rrggbb`: the player's, else its kind's.
    pub color: String,
    /// Whether the player chose its color.
    pub own_color: bool,
    /// Whether it is the song's chord part, chosen or found.
    pub chord_part: bool,
    /// Its kind of instrument, the picture before its name: `keys`, `mallets`, `guitar`, `bass`,
    /// `strings`, `voice`, `brass`, `winds`, `synth`, `drums` or `effects`.
    #[serde(default)]
    pub kind: String,
    /// Whether it plays the sung line: a note follows its name.
    #[serde(default)]
    pub sings: bool,
    /// Whether its notes fall somewhere other than its lane (a drum part beside a melody falls in
    /// the drum strip), so its lane chip is struck.
    #[serde(default)]
    pub off_lane: bool,
    /// Where its lane chip can put it: `none`, a lane's letter, `new`, with their words; set
    /// with `PUT /parts/{part}/settings/lane`.
    pub lanes: Vec<OptionDto>,
    /// The place of the lane it is on among `lanes`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen: Option<usize>,
}

/// What *New lane* offers: a part alone on a new lane, or a lane showing chords or the lyrics.
/// Sent back without `label` and `enabled` to `POST /lanes`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewLaneOptionDto {
    /// The part, by number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<usize>,
    /// `chords` or `lyrics`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shows: Option<String>,
    /// Its words.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// Whether it can be made now: six lanes leave no room, and a part alone on its lane would
    /// only move.
    #[serde(default)]
    pub enabled: bool,
}

/// The song's chord part: Auto, or a part that names chords.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChordPartDto {
    /// `auto`, then each part by its number as text (`"2"`), with its words.
    pub options: Vec<OptionDto>,
    /// The place of the choice made among `options`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen: Option<usize>,
}

/// `POST /stage/lanes/{lane}/move`: where a lane is dropped, as Arrange drops it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveLaneDto {
    /// The lane whose box it is dropped on.
    pub onto: String,
    /// `left`, `right`, `top` or `bottom` to dock on that edge, `middle` to swap the two.
    pub to: String,
}

/// What the Stage's, the lanes' and the parts' routes ask the app, each answered with the Stage
/// as it is then.
#[derive(Debug, Clone, PartialEq)]
pub enum StageCommand {
    /// All parts (`true`) or the Stage.
    Every(bool),
    /// The parts band over the Stage shown (`true`) or hidden.
    Band(bool),
    /// Divider `.0` to `.1` percent.
    Divider(usize, i64),
    /// A lane dropped on another's box: `onto`'s edge, or its middle.
    Move {
        /// The lane dropped.
        lane: String,
        /// The lane dropped on.
        onto: String,
        /// Where on it.
        to: String,
    },
    /// The lanes stood as this layout text says.
    Layout(String),
    /// A new lane, of a part or showing chords or the lyrics.
    NewLane(NewLaneOptionDto),
    /// Lane `.0` removed, its parts on no lane.
    RemoveLane(String),
    /// Every part off its lane, as the app's `0`: the lanes of notes go with them, those of chords
    /// and lyrics stay.
    ClearLanes,
    /// Lane `.0` named `.1`; empty takes its name away.
    RenameLane(String, String),
    /// Lanes `.0` and `.1` swap letters.
    SwapLetters(String, String),
    /// One of a lane's settings or switches.
    LaneSetting {
        /// The lane.
        lane: String,
        /// `i-play`, `solo`, `hide`, or a setting's name.
        setting: String,
        /// The value; none turns a switch over.
        value: Option<ControlValue>,
    },
    /// One of a part's: `lane`, `mute`, `solo` or `color`.
    PartSetting {
        /// The part, by number.
        part: usize,
        /// Which.
        setting: String,
        /// The value; none turns a switch over, and gives a color back to the part's kind.
        value: Option<ControlValue>,
    },
    /// The chord part: a part's number, or none for Auto.
    ChordPart(Option<usize>),
    /// Part `.0`'s notes found on the screen, for two seconds, as pressing its number in the app.
    Spotlight(usize),
    /// Lane `.0`'s parts found on the screen, for two seconds, every other part fading back.
    SpotlightLane(String),
    /// Part `.0` picked out in the Lanes and Parts panels, as a click on its name: nothing more.
    Pick(usize),
    /// Lane `.0`'s parts shown in the Lanes panel (`.1`), or folded away, as a click on its
    /// header.
    OpenLane(String, bool),
    /// Every part back as the song opened.
    Reset,
}
