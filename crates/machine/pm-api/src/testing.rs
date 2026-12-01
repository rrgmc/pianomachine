//! An in-memory app, so the HTTP surface can be driven with no window, no audio and no catalog.

use std::sync::Mutex;

use pm_pkg::SongEntry;

use crate::dto::NowPlayingDto;
use crate::machine::{ControlError, Controller};

/// An app that records what it was asked to play, and refuses a file it is told to.
#[derive(Debug, Default)]
pub struct TestMachine {
    /// Every song played, in order: its bytes and its entry.
    pub played: Mutex<Vec<(Vec<u8>, SongEntry)>>,
    /// When set, every play is refused with this.
    pub refuse: Option<ControlError>,
}

impl Controller for TestMachine {
    fn name(&self) -> String {
        "Test machine".to_owned()
    }

    fn song_count(&self) -> Option<usize> {
        Some(3)
    }

    fn play_upload(&self, midi: Vec<u8>, entry: SongEntry) -> Result<NowPlayingDto, ControlError> {
        if let Some(refusal) = &self.refuse {
            return Err(refusal.clone());
        }
        let now = NowPlayingDto {
            title: entry.title.clone(),
            artist: entry.artist.clone(),
            parts: entry.parts.len(),
        };
        self.played
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push((midi, entry));
        Ok(now)
    }
}
