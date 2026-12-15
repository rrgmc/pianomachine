//! The remote's Stage, and its Lanes and Parts panels: **milestone 3 of `docs/plans/native-remote.md`
//! fills this file**; until then the stage is left empty and the two tabs open nothing.
//!
//! What goes here: the Stage's boxes stood in the app's own `Layout` (`Layout::parse` of
//! `StageDto.layout`), each drawn with its header as the Stage draws it and its inside empty in
//! the lane's colors; Arrange's drags (`Layout::drop_at`, `POST /stage/lanes/{lane}/move`) and
//! dividers (`PUT /stage/dividers/{divider}`, one request at a time, the last winning); and the
//! Lanes and Parts panels, their views filled from `StageDto` (lanes, parts, colors, the lights
//! from `sounding`), each `LanesHit` and `PartsHit` sent as its `/lanes/…` or `/parts/…` route.
//! A press is shown at once with `Remote::press` and stays shown until the app's state has it.
//!
//! The dispatch in `mod.rs` calls the functions below; what this file keeps between frames goes
//! in [`Stage`].

use pm_display::SongFrame;
use sdl3::render::WindowCanvas;

use super::{Look, Remote};

/// What the Stage and its panels keep between frames: a drag under way, a list open, the scroll.
#[derive(Debug, Default)]
pub(super) struct Stage {}

impl Remote {
    /// Draws the stage, the room `frame` leaves between the bars: empty for now.
    pub(super) fn draw_stage(
        &self,
        _canvas: &mut WindowCanvas,
        _look: &Look,
        _frame: &SongFrame,
    ) -> Result<(), sdl3::Error> {
        Ok(())
    }

    /// A press at `at` on the stage, off the frame and the panels.
    pub(super) fn press_stage(&mut self, _look: &Look, _frame: &SongFrame, _at: (f32, f32)) {}

    /// The pointer held moved to `at`: a box or a divider dragged.
    pub(super) fn drag_stage(&mut self, _look: &Look, _frame: &SongFrame, _at: (f32, f32)) {}

    /// The pointer let go: a drag ends.
    pub(super) fn release_stage(&mut self, _look: &Look) {}

    /// The Lanes or Parts panel's width, while one is open; `None` draws none.
    pub(super) fn stage_panel_width(&self, _look: &Look) -> Option<f32> {
        None
    }

    /// Draws the Lanes or Parts panel, while one is open.
    pub(super) fn draw_stage_panel(
        &self,
        _canvas: &mut WindowCanvas,
        _look: &Look,
        _frame: &SongFrame,
    ) -> Result<(), sdl3::Error> {
        Ok(())
    }

    /// A press at `at` on the Lanes or Parts panel: whether it took it.
    pub(super) fn press_stage_panel(
        &mut self,
        _look: &Look,
        _frame: &SongFrame,
        _at: (f32, f32),
    ) -> bool {
        false
    }

    /// The wheel over the Lanes or Parts panel: whether it took it.
    pub(super) fn wheel_stage_panel(
        &mut self,
        _look: &Look,
        _frame: &SongFrame,
        _at: (f32, f32),
        _steps: isize,
    ) -> bool {
        false
    }
}
