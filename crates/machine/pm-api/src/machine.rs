//! The seam between the API and the app: what a request can ask the app to do.
//!
//! As in `km-api`, the crate knows nothing of the window, the player or the catalog; the app
//! implements [`Controller`] and the `testing` feature supplies one in memory. What the app shows
//! (the song, the transport, the panels) is not asked here but read from [`crate::live::Live`],
//! which the app keeps up to date on its own frame.

use std::path::{Path, PathBuf};

use pm_pkg::SongEntry;

use crate::dto::{
    ControlValue, FolderCommand, FolderDto, LanguageDto, NowPlayingDto, PackageDto, PanelDto,
    SongPageDto, SongSearch, StageCommand, StageDto, TransportCommand, ViewCommand,
};

/// Why the app did not do what it was asked.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ControlError {
    /// What was sent cannot be taken: the file does not read, a value is not one the control
    /// takes. The sentence is the app's, in its language where a person may read it.
    #[error("{0}")]
    Rejected(String),
    /// What the request names is not there: a panel or a control, a song, a folder or a view.
    #[error("{0}")]
    Unknown(String),
    /// No song is open, and the request is about the song open.
    #[error("no song is open")]
    NoSong,
    /// The app cannot do it now: it is shutting down, or its window is gone.
    #[error("{0}")]
    Unavailable(String),
    /// A song library wants its read password, or was given a wrong one: the sentence says
    /// which.
    #[error("{0}")]
    PasswordNeeded(String),
}

/// A file the app gives out: its name, for the browser to save it under, and its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileOut {
    /// The name to save it under.
    pub name: String,
    /// What it holds: JSON, for every file the API gives out so far.
    pub bytes: Vec<u8>,
}

/// What the API can ask of the app.
///
/// Called from the server's threads, never from the app's own, and off the async runtime, so a
/// method may wait a moment for the app's main loop to do it on its frame, as a key or a click
/// would; it must not wait on it for long.
pub trait Controller: Send + Sync + 'static {
    /// What `GET /discover` says, when it is not the app's: a song library's own answer. `None`,
    /// the default, answers as the app, from what it shows. Called on the server's runtime, so it
    /// must answer at once.
    fn discovery(&self) -> Option<crate::dto::DiscoveryDto> {
        None
    }

    /// Takes package `id` away, as a song library does (`DELETE /admin/packages/{id}`); answers
    /// what it did in a sentence. The app takes none away over the network: its default refuses.
    fn remove_package(&self, id: &str) -> Result<String, ControlError> {
        Err(ControlError::Unknown(format!(
            "no package {id} to remove here"
        )))
    }

    /// Keeps `password`, already checked ([`crate::auth::is_password`]), as what the network is
    /// asked for from now on, in place of the code the app made (`POST /admin/password`). The
    /// default refuses: a song library keeps the code it made.
    fn set_password(&self, password: &str) -> Result<(), ControlError> {
        let _ = password;
        Err(ControlError::Unknown(
            "no password to change here".to_owned(),
        ))
    }

    /// The song library this device uses, and how its copy stands. The default: none.
    fn song_library(&self) -> Result<crate::library::SongLibraryDto, ControlError> {
        Ok(crate::library::SongLibraryDto {
            state: "none".to_owned(),
            ..crate::library::SongLibraryDto::default()
        })
    }

    /// Uses the library `asked` names, once it answers as one (and as the id it was found
    /// under), spending a password given for a token; nothing changes for one that refuses.
    /// May wait on the network, a few seconds at most.
    fn choose_song_library(
        &self,
        asked: crate::library::ChooseLibraryRequest,
    ) -> Result<crate::library::SongLibraryDto, ControlError> {
        let _ = asked;
        Err(ControlError::Unavailable(
            "this takes no song library".to_owned(),
        ))
    }

    /// Stops using the song library: its copy is deleted, and its songs leave the list.
    fn leave_song_library(&self) -> Result<crate::library::SongLibraryDto, ControlError> {
        self.song_library()
    }

    /// The song libraries on the home network, after a few seconds' look.
    fn find_song_libraries(&self) -> Result<Vec<crate::library::FoundLibraryDto>, ControlError> {
        Ok(Vec::new())
    }

    /// Opens `midi` as `entry` describes it (its parts, fixes and transpose, as a package stores
    /// them) and plays it from the start, in place of whatever was shown.
    fn play_upload(&self, midi: Vec<u8>, entry: SongEntry) -> Result<NowPlayingDto, ControlError>;

    /// The packages the song list reads.
    fn packages(&self) -> Result<Vec<PackageDto>, ControlError>;

    /// The favorites folders.
    fn folders(&self) -> Result<Vec<FolderDto>, ControlError>;

    /// A folder of the app's own where a file sent is put while it arrives; the route removes
    /// what it put there once [`Controller::add_file`] has answered.
    fn upload_dir(&self) -> PathBuf;

    /// Takes the package, or the MIDI or KAR file, at `path`, which was sent as `name`, as one
    /// opened in the app is: a package is added to the song list, a song file opened. Answers
    /// what came of it, in a sentence.
    fn add_file(&self, path: &Path, name: &str) -> Result<String, ControlError>;

    /// The favorites, as the file the favorites list exports.
    fn favorites(&self) -> Result<FileOut, ControlError>;

    /// Adds the favorites in `text`, a file the favorites list exports sent as `name`, taking
    /// nothing away: every song into folder `into` (by [`FolderDto::index`]), or with `None` the
    /// folders as they are in the file. Answers what it did in a sentence.
    fn add_favorites(
        &self,
        text: &str,
        name: &str,
        into: Option<usize>,
    ) -> Result<String, ControlError>;

    /// The song open's views, as a file; [`ControlError::NoSong`] with none open.
    fn song_views(&self) -> Result<FileOut, ControlError>;

    /// Adds the views in `text` to the song open, as views read off a QR code are: a view of a
    /// name the song has replaces it, the others are added, none is taken away. Answers what it
    /// did in a sentence; [`ControlError::NoSong`] with none open.
    fn add_song_views(&self, text: &str) -> Result<String, ControlError>;

    /// Sets control `control` of panel `panel` to `value` (or, with none, turns a switch over and
    /// presses a button), as a click on the panel would, and answers the panel as it is then.
    fn set_control(
        &self,
        panel: &str,
        control: &str,
        value: Option<ControlValue>,
    ) -> Result<PanelDto, ControlError>;

    /// Plays, pauses, restarts or seeks the song open, as the bottom bar does.
    fn transport(&self, command: TransportCommand) -> Result<(), ControlError>;

    /// A page of the song list: the songs `search` finds, as the song list would show them under
    /// its filter, from its offset on.
    fn songs(&self, search: SongSearch) -> Result<SongPageDto, ControlError>;

    /// The languages the songs are in, the most songs first.
    fn languages(&self) -> Result<Vec<LanguageDto>, ControlError>;

    /// Opens the song keyed `key` on the app's screen, as a tap on it in the song list does;
    /// [`ControlError::Unknown`] for a key the song list does not have.
    fn open_song(&self, key: &str) -> Result<NowPlayingDto, ControlError>;

    /// Shows the song list on the app's screen (`true`), as the title row's ‹ Songs does: the
    /// song paused and kept open; or the song open again (`false`), as the list's *Back to the
    /// song* does, [`ControlError::NoSong`] with none open. Nothing happens where the screen
    /// already shows it.
    fn browse(&self, browsing: bool) -> Result<(), ControlError>;

    /// Opens side panel `panel` on the app's screen (`lanes`, `parts`, `practice`, `view`,
    /// `settings`), as its tab does, or closes the one open (`None`); nothing where the screen
    /// already shows it. [`ControlError::Unknown`] for a panel the app has not.
    fn show_panel(&self, panel: Option<String>) -> Result<(), ControlError>;

    /// Makes, renames or deletes a favorites folder, or puts a song in one or takes it out, as
    /// the folders' lists do; answers what it did in a sentence.
    fn favorites_folder(&self, command: FolderCommand) -> Result<String, ControlError>;

    /// Saves, puts back, renames or deletes a view of the song open, as the Views list does;
    /// answers what it did in a sentence. [`ControlError::NoSong`] with none open.
    fn song_view(&self, command: ViewCommand) -> Result<String, ControlError>;

    /// Changes the Stage, a lane or a part of the song open as `command` says, by what a click
    /// on Arrange, the Lanes panel or the Parts panel runs, and answers the Stage as it is then.
    /// [`ControlError::NoSong`] with none open; [`ControlError::Unknown`] for a lane, a part, a
    /// divider or a setting the song has not; [`ControlError::Rejected`] for a value the setting
    /// does not take, or a change the app refuses (a seventh lane).
    fn stage(&self, command: StageCommand) -> Result<StageDto, ControlError>;
}
