//! The color guide: what every color the notes fall in means, over the screen while it is open.
//!
//! Three sections, one per way of coloring the notes ([`Scheme`]), the one in use marked: by
//! pitch, the twelve keys of an octave each in its color with its name on it; by part, each kind
//! of instrument with its shades, a second part of a kind taking the next; and by octave, each
//! octave's run from its dark C to its light B, named by its C. Under them the chords' own blue.
//! Every color is drawn as the notes are, softened while [`ColorGuide::soft`] is on.
//!
//! [`GuideLayout`] places everything with no drawing, so the layout is tested without a window;
//! [`GuideLayout::draw`] draws it.

use sdl3::render::{FRect, WindowCanvas};

use crate::color::{self, Rgb, Scheme};
use crate::text::Text;
use crate::ui::{Shapes, theme};
use crate::view::rgb;

/// The color guide, as the app opens it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ColorGuide {
    /// The scheme the notes are colored in now, its section marked.
    pub scheme: Scheme,
    /// Whether the note colors are softened, so the guide shows them as they fall.
    pub soft: bool,
    /// The language the guide is worded in.
    pub locale: sm_locale::Locale,
}

/// The keys' names, C to B, sharps as the keys are labeled.
const KEY_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];
/// The octaves shown, by their C's number: the keys a song is almost always in.
const OCTAVES: std::ops::RangeInclusive<u8> = 1..=7;
/// The chords' blue, as a lane of chords and the chords over the lyrics draw them.
pub(crate) const CHORD_BLUE: Rgb = (80, 170, 235);

/// Room around the guide's text, and between its sections, in pixels.
const PAD: f32 = 14.0;
/// Room between swatches, in pixels.
const GAP: f32 = 4.0;
/// The widest a key's swatch is drawn.
const SWATCH_MOST: f32 = 56.0;
/// The narrowest a kind's entry is, its shades and its name.
const KIND_W: f32 = 170.0;

/// Where the guide lies, in pixels, and where each of its pieces goes.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct GuideLayout {
    /// The guide's panel.
    pub rect: FRect,
    line_h: f32,
    small_h: f32,
    /// The top of each section's heading: pitch, part, octave, then the chords' line.
    pub sections: [f32; 4],
    /// Each key's swatch, C to B.
    pub keys: [FRect; 12],
    /// Each kind's entry, in [`color::FAMILY_SHADES`]' order.
    pub kinds: Vec<FRect>,
    /// Each octave's strip, in [`OCTAVES`]' order.
    pub octaves: Vec<FRect>,
    /// The footer's top.
    pub footer: f32,
}

impl GuideLayout {
    /// The guide laid out over `area`, centered in it, as wide as its keys' row needs.
    pub fn new(text: &Text, area: FRect) -> Self {
        let line_h = text.line_height();
        let small_h = text.small().line_height();
        let width = area
            .w
            .clamp(1.0, 2.0 * PAD + 12.0 * (SWATCH_MOST + GAP) - GAP);
        let inner = (width - 2.0 * PAD).max(1.0);
        let swatch = ((inner + GAP) / 12.0 - GAP).max(4.0);
        let key_h = swatch.min(line_h * 1.8).max(small_h + 4.0);
        let columns = ((inner + GAP) / (KIND_W + GAP)).floor().max(1.0) as usize;
        let kind_w = (inner + GAP) / columns as f32 - GAP;
        let kind_rows = color::FAMILY_SHADES.len().div_ceil(columns);
        let kind_h = small_h + 6.0;
        let heading_h = line_h + small_h + 6.0;

        let mut y = PAD + line_h + PAD;
        let pitch = y;
        y += heading_h;
        let keys_y = y;
        y += key_h + PAD;
        let part = y;
        y += heading_h;
        let kinds_y = y;
        y += kind_rows as f32 * (kind_h + GAP) + PAD - GAP;
        let octave = y;
        y += heading_h;
        let octaves_y = y;
        let octave_h = key_h * 0.6;
        y += octave_h + small_h + 2.0 + PAD;
        let chords = y;
        y += line_h + PAD;
        let footer = y;
        y += small_h + PAD;

        let height = y.min(area.h.max(1.0));
        let x = area.x + (area.w - width) / 2.0;
        let top = area.y + ((area.h - height) / 2.0).max(0.0);
        let keys = std::array::from_fn(|i| {
            FRect::new(
                x + PAD + i as f32 * (swatch + GAP),
                top + keys_y,
                swatch,
                key_h,
            )
        });
        let kinds = (0..color::FAMILY_SHADES.len())
            .map(|i| {
                let (row, col) = (i / columns, i % columns);
                FRect::new(
                    x + PAD + col as f32 * (kind_w + GAP),
                    top + kinds_y + row as f32 * (kind_h + GAP),
                    kind_w,
                    kind_h,
                )
            })
            .collect();
        let count = OCTAVES.count();
        let octave_w = (inner + GAP) / count as f32 - GAP;
        let octaves = (0..count)
            .map(|i| {
                FRect::new(
                    x + PAD + i as f32 * (octave_w + GAP),
                    top + octaves_y,
                    octave_w,
                    octave_h,
                )
            })
            .collect();
        Self {
            rect: FRect::new(x, top, width, height),
            line_h,
            small_h,
            sections: [pitch, part, octave, chords].map(|s| top + s),
            keys,
            kinds,
            octaves,
            footer: top + footer,
        }
    }

    /// Draws `guide` as laid out.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        guide: &ColorGuide,
    ) -> Result<(), sdl3::Error> {
        let words = crate::words::messages(guide.locale);
        let soft = |c: Rgb| color::soften(c, guide.soft);
        let r = self.rect;
        let small = text.small();
        let mut pen = Shapes::default();
        pen.rounded(r, 12.0, theme::PANEL);
        pen.rounded_outline(r, 12.0, 1.0, theme::LINE);
        // The swatches, drawn with the panel so the text goes over them.
        for (key, rect) in self.keys.iter().enumerate() {
            pen.rounded(*rect, 4.0, soft(color::pitch_class(key as u8)));
        }
        for (&(_, shades), rect) in color::FAMILY_SHADES.iter().zip(&self.kinds) {
            let side = rect.h - 4.0;
            for (n, &shade) in shades.iter().enumerate() {
                let at = FRect::new(rect.x + n as f32 * (side + 2.0), rect.y + 2.0, side, side);
                pen.rounded(at, 3.0, soft(shade));
            }
        }
        for (octave, rect) in OCTAVES.zip(&self.octaves) {
            let cell = rect.w / 12.0;
            for step in 0..12u8 {
                let key = (octave + 1) * 12 + step;
                let at = FRect::new(rect.x + f32::from(step) * cell, rect.y, cell + 0.5, rect.h);
                pen.rect(at, soft(color::octave(key)));
            }
        }
        let chord_at = FRect::new(
            r.x + PAD,
            self.sections[3] + 2.0,
            self.line_h * 1.6,
            self.line_h - 4.0,
        );
        pen.rounded(chord_at, 3.0, CHORD_BLUE);
        pen.draw(canvas)?;

        let previous = canvas.clip_rect();
        canvas.set_clip_rect(sdl3::rect::Rect::new(
            r.x as i32,
            r.y as i32,
            r.w.max(1.0) as u32,
            r.h.max(1.0) as u32,
        ));
        let ink = rgb(theme::INK);
        let dim = rgb(theme::DIM);
        text.draw(
            canvas,
            &words.msg("help-colors-title"),
            r.x + PAD,
            r.y + PAD,
            ink,
        )?;
        let in_use = words.msg("help-colors-in-use");
        for (scheme, (y, hint)) in [Scheme::PitchClass, Scheme::Part, Scheme::Octave]
            .iter()
            .zip([
                (self.sections[0], "help-colors-pitch"),
                (self.sections[1], "help-colors-part"),
                (self.sections[2], "help-colors-octave"),
            ])
        {
            let title = scheme.label(words);
            let current = *scheme == guide.scheme;
            let heading = if current {
                format!("{title}  ({in_use})")
            } else {
                title
            };
            let color = if current { rgb(theme::ACCENT) } else { ink };
            text.draw(canvas, &heading, r.x + PAD, y, color)?;
            small.draw(canvas, &words.msg(hint), r.x + PAD, y + self.line_h, dim)?;
        }
        for (key, rect) in self.keys.iter().enumerate() {
            let name = KEY_NAMES[key];
            let fill = soft(color::pitch_class(key as u8));
            let w = small.width(name);
            if w <= rect.w {
                let x = rect.x + (rect.w - w) / 2.0;
                let y = rect.y + (rect.h - self.small_h) / 2.0;
                small.draw(canvas, name, x, y, rgb(ink_on(fill)))?;
            }
        }
        for (&(kind, shades), rect) in color::FAMILY_SHADES.iter().zip(&self.kinds) {
            let side = rect.h - 4.0;
            let x = rect.x + shades.len() as f32 * (side + 2.0) + 4.0;
            let name = words.msg(kind.label_key());
            let name = crate::ui::fit(small, &name, (rect.x + rect.w - x).max(0.0));
            small.draw(canvas, &name, x, rect.y + 3.0, ink)?;
        }
        for (octave, rect) in OCTAVES.zip(&self.octaves) {
            let name = format!("C{octave}");
            small.draw(canvas, &name, rect.x, rect.y + rect.h + 2.0, dim)?;
        }
        let chords = words.msg("help-colors-chords");
        let x = r.x + PAD + self.line_h * 1.6 + 8.0;
        text.draw(canvas, &chords, x, self.sections[3], ink)?;
        small.draw(
            canvas,
            &words.msg("help-colors-footer"),
            r.x + PAD,
            self.footer,
            dim,
        )?;
        canvas.set_clip_rect(previous);
        Ok(())
    }
}

/// The text color that reads on `fill`: a near-black or a near-white, whichever stands further.
fn ink_on(fill: Rgb) -> Rgb {
    const DARK: Rgb = (18, 18, 24);
    const LIGHT: Rgb = (245, 245, 250);
    if color::contrast(DARK, fill) >= color::contrast(LIGHT, fill) {
        DARK
    } else {
        LIGHT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn overlaps(a: FRect, b: FRect) -> bool {
        a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
    }

    #[test]
    fn the_guide_fits_a_window_and_nothing_overlaps() {
        let text = Text::debug();
        let area = FRect::new(8.0, 8.0, 1264.0, 700.0);
        let lay = GuideLayout::new(&text, area);
        let inside = |r: FRect| {
            r.x >= lay.rect.x
                && r.y >= lay.rect.y
                && r.x + r.w <= lay.rect.x + lay.rect.w + 0.01
                && r.y + r.h <= lay.rect.y + lay.rect.h + 0.01
        };
        assert!(lay.rect.w <= area.w && lay.rect.h <= area.h);
        let all: Vec<FRect> = lay
            .keys
            .iter()
            .chain(&lay.kinds)
            .chain(&lay.octaves)
            .copied()
            .collect();
        for (i, a) in all.iter().enumerate() {
            assert!(inside(*a), "{a:?} outside {:?}", lay.rect);
            for b in &all[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} over {b:?}");
            }
        }
        assert!(lay.sections.windows(2).all(|s| s[0] < s[1]));
        assert!(lay.footer > lay.sections[3]);
    }

    #[test]
    fn a_narrow_window_puts_the_kinds_in_one_column() {
        let lay = GuideLayout::new(&Text::debug(), FRect::new(0.0, 0.0, 200.0, 2000.0));
        assert!(lay.kinds.windows(2).all(|k| k[0].y < k[1].y));
    }

    #[test]
    fn names_read_on_every_key() {
        for key in 0..12u8 {
            let fill = color::pitch_class(key);
            assert!(
                color::contrast(ink_on(fill), fill) >= 3.0,
                "{}",
                KEY_NAMES[key as usize]
            );
        }
    }
}
