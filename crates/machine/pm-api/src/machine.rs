//! The seam between the API and the app: what a request can ask the app to do.
//!
//! As in `km-api`, the crate knows nothing of the window, the player or the catalog; the app
//! implements [`Controller`] and the `testing` feature supplies one in memory.

use pm_pkg::SongEntry;

use crate::dto::NowPlayingDto;

/// Why the app did not do what it was asked.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ControlError {
    /// What was sent cannot be played: the file does not read, or the entry is wrong.
    #[error("{0}")]
    Rejected(String),
    /// The app cannot do it now: it is shutting down, or its window is gone.
    #[error("{0}")]
    Unavailable(String),
}

/// What the API can ask of the app.
///
/// Called from the server's threads, never from the app's own: an implementation hands the work
/// to its main loop and must not block on it for long.
pub trait Controller: Send + Sync + 'static {
    /// What to call the app on a list.
    fn name(&self) -> String;

    /// How many songs its catalog holds, when it can say.
    fn song_count(&self) -> Option<usize>;

    /// Opens `midi` as `entry` describes it (its parts, fixes and transpose, as a package stores
    /// them) and plays it from the start, in place of whatever was shown.
    ///
    /// Called off the async runtime, so it may parse the file before it answers.
    fn play_upload(&self, midi: Vec<u8>, entry: SongEntry) -> Result<NowPlayingDto, ControlError>;
}
