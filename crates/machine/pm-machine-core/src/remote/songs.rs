//! The remote's song list: **milestone 4 of `docs/plans/native-remote.md` fills this file**;
//! until then a card says the other app shows its song list, with *Back to the song* while a
//! song is open, and Leave.
//!
//! What goes here: `pm-display`'s song list paged from `GET /songs` (`SongPageDto`, a page of a
//! hundred, `Request::reading(Reply::Json)` and the answer read where it comes back) instead of the
//! catalog, its search typed (`Remote::type_text`), its filters, the languages
//! (`GET /songs/languages`), favorites and their folders from the routes; a tap is
//! `POST /songs/open`; *Back to the song* is `PUT /song/browsing`.
//!
//! The dispatch in `mod.rs` calls the functions below; what this file keeps between frames goes
//! in [`Songs`].

use sdl3::keyboard::{Keycode, Mod};
use sdl3::render::WindowCanvas;
use sm_locale::FluentValue;

use super::frame::{CardHit, card};
use super::{Look, Outcome, Remote};
use crate::words::{say, say_with};

/// What the song list keeps between frames: the search, the filter, the page, the scroll.
#[derive(Debug, Default)]
pub(super) struct Songs {}

impl Remote {
    fn songs_card(&self, look: &Look) -> pm_display::ui::Layer<CardHit> {
        let address = self.target.address();
        let mut lines = vec![say_with(
            "remote-songs-shown",
            &[("address", FluentValue::from(address.as_str()))],
        )];
        lines.extend(self.link_words().into_iter().map(|(w, _)| w));
        let mut buttons = Vec::new();
        if self.copy.song().is_some() {
            buttons.push((say("remote-back-to-song"), CardHit::BackToSong));
        }
        buttons.push((say("remote-leave"), CardHit::Leave));
        card(look, &lines, &buttons)
    }

    /// Draws the other app's song list.
    pub(super) fn draw_songs(
        &self,
        canvas: &mut WindowCanvas,
        look: &Look,
    ) -> Result<(), sdl3::Error> {
        self.songs_card(look).draw(canvas, look.text, look.pointer)
    }

    /// A press at `at` on the song list.
    pub(super) fn press_songs(&mut self, look: &Look, at: (f32, f32)) -> Outcome {
        let hit = self.songs_card(look).hit(at.0, at.1);
        self.card_hit(hit)
    }

    /// A key on the song list: whether it took it. Enter goes back to the song open.
    pub(super) fn songs_key(&mut self, key: Keycode, _keymod: Mod) -> bool {
        if matches!(key, Keycode::Return | Keycode::KpEnter) && self.copy.song().is_some() {
            self.set_browsing(false);
            return true;
        }
        false
    }

    /// The wheel over the song list.
    pub(super) fn wheel_songs(&mut self, _look: &Look, _at: (f32, f32), _steps: isize) {}

    /// Text typed into the song list's search.
    pub(super) fn type_songs(&mut self, _text: &str) {}

    /// Whether the song list's search is being typed into.
    pub(super) fn songs_typing(&self) -> bool {
        false
    }
}
