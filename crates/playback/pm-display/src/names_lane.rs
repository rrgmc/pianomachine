//! A lane of chords drawn as names alone ([`LaneInstrument::Names`](crate::LaneInstrument)):
//! each chord's name falls down the middle of the lane, its lower edge, marked by a line across
//! the lane, reaching the keys' line as the chord starts, and a bar rises from it for as long as
//! the chord lasts, up to just under the next chord's name. At the foot, where the keys would
//! be, the chord sounding is named large, and the one coming after it small beside it.
//!
//! The names are in the chords' blue, or with [`Shown::chord_name_colors`](crate::Shown) each in
//! its root's pitch color, the color the root's notes fall in by pitch class, so a player who
//! reads the colors reads the root at a glance.
//!
//! [`place`] decides, with no SDL, where each name and its bar go and which names have room;
//! [`draw_cards`] and [`draw_foot`] turn that into pixels.

use sdl3::pixels::Color;
use sdl3::render::{BlendMode, FRect, WindowCanvas};
use sm_locale::Catalog;

use crate::color::{Rgb, mix};
use crate::fretted::LaneCapo;
use crate::screen::{CAPO_INK, capo_at, capo_sounds};
use crate::text::Text;
use crate::view::{Darken, Frame, rgb};

/// The stage's dark, which a name that has started fades toward when the notes do.
const STAGE: Rgb = (14, 14, 20);
/// The foot's background, where the keys would be.
const FOOT: Rgb = (18, 18, 24);
/// The tallest a falling name is drawn against the main text size: the lane holds nothing else,
/// so the names can be larger than a chord's name over notes.
const NAME_SCALE: f32 = 1.3;
/// The smallest a falling name is shrunk to, on a narrow lane, against the main text size.
const NAME_LEAST: f32 = 0.6;
/// How wide a chord's bar is, in pixels.
const BAR_W: f32 = 4.0;
/// Room between a name and its bar, and between a bar and the next name, in pixels.
const GAP: f32 = 3.0;

/// Where one chord's name goes on the lane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Placed {
    /// The name's lower edge, at the moment the chord starts.
    pub bottom: f32,
    /// Whether the name is drawn: left out where it would overlap the name below it, or rise
    /// above the lane's top; its line and bar are drawn all the same.
    pub named: bool,
    /// The bar's top and bottom, from over the name to just under the next chord's name, or to
    /// the chord's end; `None` where the chord is too short for one.
    pub bar: Option<(f32, f32)>,
}

/// Where each chord of `spans` (by time, as `(start, end)`) goes on a lane from `top` down, as
/// `y_of` places a moment, each name `name_h` tall.
pub(crate) fn place(
    spans: &[(u64, u64)],
    y_of: impl Fn(u64) -> f32,
    top: f32,
    name_h: f32,
) -> Vec<Placed> {
    let mut lowest_free = f32::INFINITY;
    spans
        .iter()
        .enumerate()
        .map(|(i, &(start, end))| {
            let bottom = y_of(start);
            let name_top = bottom - name_h;
            let named = name_top >= top && bottom <= lowest_free;
            if named {
                lowest_free = name_top;
            }
            // The bar starts over the name when it is drawn, at the chord's start when not, and
            // ends at the chord's end, or under the next name when that comes first.
            let from = if named { name_top - GAP } else { bottom };
            let next = spans.get(i + 1).map(|&(s, _)| y_of(s) + GAP);
            let to = next.map_or(y_of(end), |n| y_of(end).max(n));
            let bar = (to < from - 1.0).then_some((to, from));
            Placed { bottom, named, bar }
        })
        .collect()
}

/// The scale the names of a lane `lane_w` wide are drawn at against `text`'s size, so the widest
/// of `names` fits: [`NAME_SCALE`] at most, [`NAME_LEAST`] at least.
pub(crate) fn name_scale<'a>(
    text: &Text,
    names: impl Iterator<Item = &'a str>,
    lane_w: f32,
) -> f32 {
    let widest = names.map(|n| text.width(n)).fold(0.0_f32, f32::max);
    if widest <= 0.0 {
        return NAME_SCALE;
    }
    ((lane_w - 2.0 * GAP) / widest).clamp(NAME_LEAST, NAME_SCALE)
}

/// One chord as the lane draws it: when, its name, and its color.
pub(crate) struct Card<'a> {
    pub start_us: u64,
    pub end_us: u64,
    pub name: &'a str,
    pub color: Rgb,
}

/// Draws `cards` (by time, those in view and the one sounding) falling on `frame`: each a line
/// across the lane at its start, its name centered over the line, and a bar up from the name as
/// long as the chord lasts. A chord that has started fades as `darken` says, as a note does;
/// the chord being played, unless the lane's parts are all `silent`, has its bar edged in white,
/// as a falling note being played is.
pub(crate) fn draw_cards(
    canvas: &mut WindowCanvas,
    text: &Text,
    frame: &Frame,
    cards: &[Card],
    (darken, silent): (Darken, bool),
) -> Result<(), sdl3::Error> {
    let (left, right) = frame.keyboard.edges();
    let scale = name_scale(text, cards.iter().map(|c| c.name), right - left);
    let name_h = text.line_height() * scale;
    let spans: Vec<(u64, u64)> = cards.iter().map(|c| (c.start_us, c.end_us)).collect();
    let placed = place(&spans, |t| frame.y_unclamped(t), frame.top, name_h);
    let middle = (left + right) / 2.0;
    let clip = |(a, b): (f32, f32)| (a.max(frame.top), b.min(frame.hit_y));
    canvas.set_blend_mode(BlendMode::Blend);
    for (card, at) in cards.iter().zip(&placed) {
        let color = if darken.darkens(card.start_us, frame.now_us) {
            mix(STAGE, card.color, 0.45)
        } else {
            let light = crate::view::struck_light(card.start_us, frame.now_us, silent, darken);
            crate::view::with_light(card.color, light)
        };
        if let Some(bar) = at.bar {
            let (a, b) = clip(bar);
            if b > a {
                canvas.set_draw_color(with_alpha(color, 150));
                let rect = FRect::new(middle - BAR_W / 2.0, a, BAR_W, b - a);
                canvas.fill_rect(rect)?;
                let span = (card.start_us, card.end_us);
                if crate::view::is_lit(span, frame.now_us, silent, darken) {
                    let (r, g, b) = crate::view::LIT;
                    canvas.set_draw_color(sdl3::pixels::Color::RGB(r, g, b));
                    canvas.fill_rects(&crate::view::lit_edges(rect))?;
                }
            }
        }
        if (frame.top..=frame.hit_y).contains(&at.bottom) {
            canvas.set_draw_color(with_alpha(color, 110));
            canvas.fill_rect(FRect::new(left, at.bottom - 1.0, right - left, 2.0))?;
        }
    }
    canvas.set_blend_mode(BlendMode::None);
    for (card, at) in cards.iter().zip(&placed) {
        let top = at.bottom - name_h;
        if !at.named || top >= frame.hit_y || at.bottom <= frame.top {
            continue;
        }
        // A name that has reached the keys' line goes on behind the foot, as a note does.
        if at.bottom > frame.hit_y {
            continue;
        }
        let color = if darken.darkens(card.start_us, frame.now_us) {
            mix(STAGE, card.color, 0.45)
        } else {
            card.color
        };
        let w = text.width(card.name) * scale;
        text.draw_scaled(canvas, card.name, middle - w / 2.0, top, rgb(color), scale)?;
    }
    Ok(())
}

/// What the foot of a lane of names shows, where its keys would be.
#[derive(Debug, Clone)]
pub(crate) struct NameFoot {
    /// The chord sounding's name and color; `None` before the first chord and in a gap.
    pub now: Option<(String, Rgb)>,
    /// The next chord's name and color, if one comes.
    pub next: Option<(String, Rgb)>,
    /// The lane's capo, behind which the names are of the shapes held.
    pub capo: LaneCapo,
    /// Behind a capo, the name of what the shape held sounds as.
    pub sounds: Option<String>,
    /// Whether the chord sounds: on a lane whose parts are all silent, its name is dimmed.
    pub sounding: bool,
}

/// Draws `foot` from `y`, `h` tall, between `left` and `right`: the chord sounding named as
/// large as the room allows, centered, and the next one small at the right, after an arrow. Behind
/// a capo, its fret and what the shape sounds as are small at the top left.
pub(crate) fn draw_foot(
    canvas: &mut WindowCanvas,
    (text, words): (&Text, &Catalog),
    (left, right): (f32, f32),
    (y, h): (f32, f32),
    foot: &NameFoot,
) -> Result<(), sdl3::Error> {
    canvas.set_blend_mode(BlendMode::None);
    canvas.set_draw_color(rgb(FOOT));
    canvas.fill_rect(FRect::new(left, y, right - left, h))?;
    let small = text.small();
    // The room the large name has: under the capo's line, where there is one.
    let (mut name_y, mut name_h) = (y, h);
    if foot.capo.is_on() {
        let mut said = capo_at(words, foot.capo);
        if let Some(sounds) = &foot.sounds {
            let whole = format!("{said} · {}", capo_sounds(words, sounds));
            if small.width(&whole) <= right - left - 2.0 * GAP {
                said = whole;
            }
        }
        small.draw(canvas, &said, left + GAP, y + 2.0, CAPO_INK)?;
        name_y += small.line_height();
        name_h -= small.line_height();
    }
    let mut room_right = right - GAP;
    if let Some((name, color)) = &foot.next {
        let label = format!("→ {name}");
        let w = small.width(&label);
        // Only where it leaves the chord sounding most of the lane.
        if w < (right - left) * 0.35 {
            let ink = mix(FOOT, *color, 0.6);
            let ny = y + h - small.line_height() - GAP;
            small.draw(canvas, &label, right - GAP - w, ny, rgb(ink))?;
            room_right = right - GAP - w - GAP;
        }
    }
    if let Some((name, color)) = &foot.now {
        let ink = if foot.sounding {
            *color
        } else {
            mix(FOOT, *color, 0.45)
        };
        let w = text.width(name).max(1.0);
        let by_h = (name_h * 0.7) / text.line_height().max(1.0);
        let by_w = ((room_right - left) - 2.0 * GAP) / w;
        let scale = by_h.min(by_w).clamp(0.5, 3.0);
        let (tw, th) = (w * scale, text.line_height() * scale);
        let x = (left + (room_right - left - tw) / 2.0).max(left + GAP);
        text.draw_scaled(
            canvas,
            name,
            x,
            name_y + (name_h - th) / 2.0,
            rgb(ink),
            scale,
        )?;
    }
    Ok(())
}

/// `color` at `alpha`.
fn with_alpha((r, g, b): Rgb, alpha: u8) -> Color {
    Color::RGBA(r, g, b, alpha)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A lane from 0 to 1000 pixels where a microsecond is a pixel above the line at 1000.
    fn y_of(t: u64) -> f32 {
        1000.0 - t as f32
    }

    #[test]
    fn each_name_sits_on_its_start_and_its_bar_rises_to_the_next() {
        let placed = place(&[(100, 400), (400, 700)], y_of, 0.0, 20.0);
        assert_eq!(placed[0].bottom, 900.0);
        assert!(placed[0].named);
        // From over the name to just under the next name, which sits at 600.
        assert_eq!(placed[0].bar, Some((603.0, 877.0)));
        assert_eq!(placed[1].bottom, 600.0);
        assert_eq!(placed[1].bar, Some((300.0, 577.0)));
    }

    #[test]
    fn a_name_over_the_one_below_is_left_out_its_line_kept() {
        let placed = place(&[(100, 110), (110, 400)], y_of, 0.0, 20.0);
        assert!(placed[0].named);
        assert!(!placed[1].named, "10 px above a 20 px name");
        assert_eq!(placed[1].bottom, 890.0);
    }

    #[test]
    fn a_name_past_the_top_is_left_out() {
        let placed = place(&[(990, 1200)], y_of, 0.0, 20.0);
        assert!(!placed[0].named);
    }

    #[test]
    fn a_chord_too_short_for_a_bar_has_none() {
        let placed = place(&[(100, 115), (115, 400)], y_of, 0.0, 10.0);
        assert_eq!(placed[0].bar, None);
    }
}
