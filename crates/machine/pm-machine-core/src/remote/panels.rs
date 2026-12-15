//! The remote's Practice, View, Settings and Views panels: **milestone 2 of
//! `docs/plans/native-remote.md` fills this file**; until then their tabs light and open nothing.
//!
//! What goes here: each panel drawn from the app's description of it (`PanelDto` in the copy,
//! read back into `pm-display`'s `PanelDescription`, drawn with the panels' own rows by the
//! path milestone 2 adds beside `described.rs`), each hit sent as
//! `POST /panels/{panel}/controls/{control}` by its control's and its option's names; and Views,
//! from `song.views`, with `/song/views/…`. A press is shown at once with `Remote::press` and
//! stays shown until the app's state has it.
//!
//! The dispatch in `mod.rs` calls the functions below; what this file keeps between frames goes
//! in [`Panels`].

use pm_display::SongFrame;
use sdl3::render::WindowCanvas;

use super::{Look, Remote};

/// What the panels keep between frames: the scroll, the sections folded, a list open.
#[derive(Debug, Default)]
pub(super) struct Panels {}

impl Remote {
    /// The Practice, View or Settings panel's width, while one is open; `None` draws none.
    pub(super) fn panel_width(&self, _look: &Look) -> Option<f32> {
        None
    }

    /// Draws the Practice, View or Settings panel, while one is open.
    pub(super) fn draw_panel(
        &self,
        _canvas: &mut WindowCanvas,
        _look: &Look,
        _frame: &SongFrame,
    ) -> Result<(), sdl3::Error> {
        Ok(())
    }

    /// A press at `at` on the panel open: whether it took it.
    pub(super) fn press_panel(
        &mut self,
        _look: &Look,
        _frame: &SongFrame,
        _at: (f32, f32),
    ) -> bool {
        false
    }

    /// The wheel over the panel open: whether it took it.
    pub(super) fn wheel_panel(
        &mut self,
        _look: &Look,
        _frame: &SongFrame,
        _at: (f32, f32),
        _steps: isize,
    ) -> bool {
        false
    }
}
