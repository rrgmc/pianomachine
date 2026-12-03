//! The chord the player is holding on a MIDI instrument, named just above the keys.
//!
//! The keys held are already marked on the keyboard; this says what they spell. It is drawn once,
//! at the left end of the keys and just over the line the notes reach, so it sits where the hands
//! are without moving: a name that moves is a name the player has to look for.
//!
//! In the accent, which is what is played everywhere else in the app, so it reads apart from the
//! song's own chords on the columns, which are blue. On a half-clear plate, so the notes about to
//! land under it still read.
//!
//! The name itself is [`pm_song::name_held`]'s: the keys held, as they are. What spells no chord
//! is left unnamed, and nothing is drawn at all.

use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FRect, WindowCanvas};

use crate::text::Text;
use crate::ui::theme;

/// Room around the name inside its plate, and between the plate and the line, in pixels.
const PAD: f32 = 3.0;

/// The plate under the name: the stage's dark, half-clear, so a note about to land under it
/// still reads.
const PLATE: Color = Color::RGBA(12, 14, 22, 170);

/// Where a name `(w, h)` big goes: a plate at the keys' `left`, its bottom [`PAD`] above `hit_y`,
/// ending before their `right`. `None` when the keys are too narrow for it, or the falling area
/// too short.
pub(crate) fn plate((w, h): (f32, f32), (left, right): (f32, f32), hit_y: f32) -> Option<FRect> {
    let plate = FRect::new(left + PAD, hit_y - PAD - h, w + 2.0 * PAD, h);
    (plate.x + plate.w <= right && plate.y >= 0.0).then_some(plate)
}

/// Draws `name` on its [`plate`], in `text`'s size, over the keys from `left` to `right`.
pub(crate) fn draw(
    canvas: &mut WindowCanvas,
    text: &Text,
    name: &str,
    edges: (f32, f32),
    hit_y: f32,
) -> Result<(), sdl3::Error> {
    let size = (text.width(name), text.line_height());
    let Some(plate) = plate(size, edges, hit_y) else {
        return Ok(());
    };
    canvas.set_blend_mode(BlendMode::Blend);
    canvas.set_draw_color(PLATE);
    canvas.fill_rect(plate)?;
    canvas.set_blend_mode(BlendMode::None);
    let (r, g, b) = theme::ACCENT;
    text.draw_scaled(
        canvas,
        name,
        plate.x + PAD,
        plate.y,
        Color::RGB(r, g, b),
        1.0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_sits_at_the_left_above_the_line_and_goes_where_there_is_no_room() {
        let size = (40.0, 16.0);
        let (left, right, hit_y) = (10.0, 300.0, 400.0);
        let plate = plate(size, (left, right), hit_y).expect("there is room");
        assert!(plate.x >= left, "at the left end of the keys");
        assert!(plate.y + plate.h <= hit_y, "above the line notes reach");
        assert!(plate.x + plate.w <= right, "within the keys' right edge");
        assert!(
            super::plate(size, (left, left + 20.0), hit_y).is_none(),
            "keys too narrow for the name: nothing is drawn"
        );
        assert!(
            super::plate(size, (left, right), 10.0).is_none(),
            "no falling area to put it over"
        );
    }
}
