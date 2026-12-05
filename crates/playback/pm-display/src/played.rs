//! The chords the player is holding on a MIDI instrument, named for the left and right hands.
//!
//! The keys held are already shown on the keyboard; this says what they spell, for the keys below
//! the split (left hand) and the keys at and above it (right hand). When the player's own keyboard
//! band is shown across the foot of the screen, the two names sit in slots to the left and right of
//! that keyboard; otherwise they sit above the left and right ends of the columns' keys, just over
//! the line the notes reach, so they stay put without moving.
//!
//! In the accent, which is what is played everywhere else in the app, so it reads apart from the
//! song's own chords on the columns, which are blue. On a half-clear plate, so the notes about to
//! land under it still read.
//!
//! The names themselves are [`pm_song::name_held`]'s: the keys held on each side of the split, as
//! they are. What spells no chord is left unnamed, and nothing is drawn for that side.

use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FRect, WindowCanvas};

use crate::text::Text;
use crate::ui::theme;

/// Room around the name inside its plate, and between the plate and the line, in pixels.
const PAD: f32 = 3.0;

/// Sample wide chord name used to size the side slots flanking the input keyboard, so the keys do
/// not shift as chords come and go.
const SLOT_SAMPLE: &str = "F#m7/C#";

/// Maximum share of the input band's width each side slot may take.
const MAX_SLOT_SHARE: f32 = 0.15;

/// The plate under the name: the stage's dark, half-clear, so a note about to land under it
/// still reads.
const PLATE: Color = Color::RGBA(12, 14, 22, 170);

/// Where a left-hand name `(w, h)` big goes: a plate at the keys' `left`, its bottom [`PAD`] above
/// `hit_y`, ending before their `right`. `None` when the keys are too narrow for it, or the falling
/// area too short.
pub(crate) fn plate((w, h): (f32, f32), (left, right): (f32, f32), hit_y: f32) -> Option<FRect> {
    let plate = FRect::new(left + PAD, hit_y - PAD - h, w + 2.0 * PAD, h);
    (plate.x + plate.w <= right && plate.y >= 0.0).then_some(plate)
}

/// Where a right-hand name `(w, h)` big goes: a plate at the keys' `right`, its bottom [`PAD`]
/// above `hit_y`, starting after `left`. `None` when the keys are too narrow for it, or the falling
/// area too short.
pub(crate) fn plate_right(
    (w, h): (f32, f32),
    (left, right): (f32, f32),
    hit_y: f32,
) -> Option<FRect> {
    let plate_w = w + 2.0 * PAD;
    let plate = FRect::new(right - PAD - plate_w, hit_y - PAD - h, plate_w, h);
    (plate.x >= left && plate.y >= 0.0).then_some(plate)
}

/// Width of each side slot flanking the input keyboard, in pixels: wide enough for a typical chord
/// name with padding, capped to [`MAX_SLOT_SHARE`] of `row_w` so the keys keep most of the width.
pub(crate) fn slot_width(text: &Text, row_w: f32) -> f32 {
    (text.width(SLOT_SAMPLE) + 4.0 * PAD)
        .ceil()
        .min((row_w * MAX_SLOT_SHARE).floor())
        .max(0.0)
}

/// Where a name `(w, h)` big goes inside a side `slot` beside the input keyboard: centered in
/// `slot`, scaled down if needed so it never overflows. Returns the plate rectangle and text scale,
/// or `None` when the slot is too small.
pub(crate) fn slot_plate((w, h): (f32, f32), slot: FRect) -> Option<(FRect, f32)> {
    let avail_w = slot.w - 4.0 * PAD;
    let avail_h = slot.h - 2.0 * PAD;
    if avail_w <= 1.0 || avail_h <= 1.0 || w <= 0.0 || h <= 0.0 {
        return None;
    }
    let scale = (avail_w / w).min(avail_h / h).min(1.0);
    let text_w = w * scale;
    let text_h = h * scale;
    let plate_w = text_w + 2.0 * PAD;
    let plate_h = (text_h + 2.0 * PAD).min(slot.h);
    let plate = FRect::new(
        slot.x + (slot.w - plate_w) / 2.0,
        slot.y + (slot.h - plate_h) / 2.0,
        plate_w,
        plate_h,
    );
    Some((plate, scale))
}

/// Draws `name` on `plate` at `scale`, centered vertically inside `plate`.
fn draw_plate(
    canvas: &mut WindowCanvas,
    text: &Text,
    name: &str,
    plate: FRect,
    scale: f32,
) -> Result<(), sdl3::Error> {
    canvas.set_blend_mode(BlendMode::Blend);
    canvas.set_draw_color(PLATE);
    canvas.fill_rect(plate)?;
    canvas.set_blend_mode(BlendMode::None);
    let (r, g, b) = theme::ACCENT;
    let text_h = text.line_height() * scale;
    text.draw_scaled(
        canvas,
        name,
        plate.x + PAD,
        plate.y + (plate.h - text_h) / 2.0,
        Color::RGB(r, g, b),
        scale,
    )
}

/// Draws `name` on its [`plate`], in `text`'s size, over the left end of the keys from `left` to
/// `right`. Returns the plate drawn, if any.
pub(crate) fn draw(
    canvas: &mut WindowCanvas,
    text: &Text,
    name: &str,
    edges: (f32, f32),
    hit_y: f32,
) -> Result<Option<FRect>, sdl3::Error> {
    let size = (text.width(name), text.line_height());
    let Some(plate) = plate(size, edges, hit_y) else {
        return Ok(None);
    };
    draw_plate(canvas, text, name, plate, 1.0)?;
    Ok(Some(plate))
}

/// Draws `name` on its [`plate_right`], in `text`'s size, over the right end of the keys from
/// `left` to `right`.
pub(crate) fn draw_right(
    canvas: &mut WindowCanvas,
    text: &Text,
    name: &str,
    edges: (f32, f32),
    hit_y: f32,
) -> Result<(), sdl3::Error> {
    let size = (text.width(name), text.line_height());
    let Some(plate) = plate_right(size, edges, hit_y) else {
        return Ok(());
    };
    draw_plate(canvas, text, name, plate, 1.0)
}

/// Draws `name` centered inside a side `slot` beside the input keyboard.
pub(crate) fn draw_in_slot(
    canvas: &mut WindowCanvas,
    text: &Text,
    name: &str,
    slot: FRect,
) -> Result<(), sdl3::Error> {
    let size = (text.width(name), text.line_height());
    let Some((plate, scale)) = slot_plate(size, slot) else {
        return Ok(());
    };
    draw_plate(canvas, text, name, plate, scale)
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

    #[test]
    fn the_right_name_sits_at_the_right_above_the_line() {
        let size = (40.0, 16.0);
        let (left, right, hit_y) = (10.0, 300.0, 400.0);
        let plate = plate_right(size, (left, right), hit_y).expect("there is room");
        assert!(plate.x >= left, "within the keys' left edge");
        assert!(plate.x + plate.w <= right, "at the right end of the keys");
        assert!(plate.y + plate.h <= hit_y, "above the line notes reach");
        assert!(
            plate_right(size, (right - 20.0, right), hit_y).is_none(),
            "too narrow: nothing is drawn"
        );
    }

    #[test]
    fn a_side_slot_centers_the_name_and_scales_a_wide_one_to_fit() {
        let slot = FRect::new(0.0, 500.0, 90.0, 60.0);
        let (plate, scale) = slot_plate((40.0, 16.0), slot).expect("fits");
        assert_eq!(scale, 1.0);
        assert!(plate.x >= slot.x && plate.x + plate.w <= slot.x + slot.w);
        assert!(plate.y >= slot.y && plate.y + plate.h <= slot.y + slot.h);
        let (wide, wide_scale) = slot_plate((160.0, 16.0), slot).expect("scales to fit");
        assert!(wide_scale < 1.0 && wide_scale > 0.0);
        assert!(wide.x >= slot.x && wide.x + wide.w <= slot.x + slot.w + 0.01);
        assert!(
            slot_plate((40.0, 16.0), FRect::new(0.0, 500.0, 4.0, 60.0)).is_none(),
            "too narrow slot draws nothing"
        );
    }
}
