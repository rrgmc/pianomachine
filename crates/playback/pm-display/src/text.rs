//! Text in a real font, so titles with accents and non-Latin letters show as written.
//!
//! The font is a system one, as KaraokeMachine does: [`Text::system`] tries `PM_FONT`, then the
//! usual sans-serif of each platform. With none found, text falls back to SDL's built-in 8×8 debug
//! font (ASCII only), and the caller is told why.
//!
//! Each [`Text`] carries a smaller size of the same font, [`Text::small`], for the help lines and
//! the parts list.

use std::borrow::Cow;
use std::path::PathBuf;

use sdl3::pixels::Color;
use sdl3::render::{FPoint, FRect, WindowCanvas};
use sdl3::ttf::Font;

use pm_song::SYLLABLE_DIVIDER;

/// The debug font's glyph size, in pixels at scale 1.
const GLYPH: f32 = 8.0;

/// How much the debug font is scaled when it stands in for the real one.
const DEBUG_SCALE: f32 = 2.0;

/// How much the debug font is scaled when it stands in for the small size.
const SMALL_DEBUG_SCALE: f32 = 1.0;

/// The small size against the main one.
const SMALL: f32 = 0.7;

/// Fonts tried in order, after `PM_FONT`: the platform's usual sans-serif.
fn candidates() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(font) = std::env::var_os("PM_FONT").filter(|f| !f.is_empty()) {
        paths.push(PathBuf::from(font));
    }
    if cfg!(windows) {
        let windows =
            std::env::var_os("WINDIR").map_or_else(|| "C:\\Windows".into(), PathBuf::from);
        for name in ["segoeui.ttf", "arial.ttf", "tahoma.ttf"] {
            paths.push(windows.join("Fonts").join(name));
        }
    } else if cfg!(target_os = "macos") {
        for path in [
            "/System/Library/Fonts/Helvetica.ttc",
            "/System/Library/Fonts/Supplemental/Arial.ttf",
            "/Library/Fonts/Arial Unicode.ttf",
        ] {
            paths.push(path.into());
        }
    } else {
        for path in [
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
            "/usr/share/fonts/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        ] {
            paths.push(path.into());
        }
    }
    paths
}

/// Draws text in one size, with a real font when one was found.
pub struct Text {
    font: Option<Font<'static>>,
    /// How much the debug font is scaled, where it stands in for `font`.
    debug_scale: f32,
    /// The same font smaller; `None` in the small one itself.
    small: Option<Box<Text>>,
    /// Whether the font draws [`SYLLABLE_DIVIDER`]; a space stands in for it where not.
    has_divider: bool,
}

impl std::fmt::Debug for Text {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Text")
            .field("font", &self.font.is_some())
            .field("debug_scale", &self.debug_scale)
            .field("small", &self.small)
            .finish()
    }
}

impl Text {
    /// The first system font that loads, `px` pixels high; or the debug font and the reason none
    /// loaded.
    pub fn system(px: f32) -> (Self, Option<String>) {
        let ttf = match sdl3::ttf::init() {
            Ok(ttf) => ttf,
            Err(e) => {
                return (
                    Self::debug(),
                    Some(format!("No fonts: SDL_ttf failed: {e}")),
                );
            }
        };
        let tried = candidates();
        for path in &tried {
            if !path.is_file() {
                continue;
            }
            match ttf.load_font(path, px) {
                Ok(font) => {
                    tracing::info!(font = %path.display(), "font loaded");
                    let small = match ttf.load_font(path, px * SMALL) {
                        Ok(small) => Self::sized(Some(small), SMALL_DEBUG_SCALE, None),
                        Err(e) => {
                            tracing::warn!(font = %path.display(), "small size refused: {e}");
                            Self::sized(None, SMALL_DEBUG_SCALE, None)
                        }
                    };
                    return (Self::sized(Some(font), DEBUG_SCALE, Some(small)), None);
                }
                Err(e) => tracing::warn!(font = %path.display(), "font refused: {e}"),
            }
        }
        (
            Self::debug(),
            Some("No system font found; set PM_FONT to a .ttf file".to_owned()),
        )
    }

    /// SDL's debug font, scaled: ASCII only.
    pub fn debug() -> Self {
        Self::sized(
            None,
            DEBUG_SCALE,
            Some(Self::sized(None, SMALL_DEBUG_SCALE, None)),
        )
    }

    fn sized(font: Option<Font<'static>>, debug_scale: f32, small: Option<Self>) -> Self {
        let has_divider = font
            .as_ref()
            .is_some_and(|f| f.find_glyph(SYLLABLE_DIVIDER).is_some());
        Self {
            font,
            debug_scale,
            small: small.map(Box::new),
            has_divider,
        }
    }

    /// The same font, smaller: for the help lines and the parts list. The small size's own
    /// `small` is itself.
    pub fn small(&self) -> &Self {
        self.small.as_deref().unwrap_or(self)
    }

    /// Height of a line, in pixels.
    pub fn line_height(&self) -> f32 {
        match &self.font {
            Some(font) => font.height() as f32,
            None => GLYPH * self.debug_scale,
        }
    }

    /// `text` as this font can draw it: a lyric's [`SYLLABLE_DIVIDER`] becomes a space in a font
    /// without one, rather than a missing-glyph box.
    fn drawable<'a>(&self, text: &'a str) -> Cow<'a, str> {
        if self.has_divider || !text.contains(SYLLABLE_DIVIDER) {
            Cow::Borrowed(text)
        } else {
            Cow::Owned(text.replace(SYLLABLE_DIVIDER, " "))
        }
    }

    /// Width of `text`, in pixels.
    pub fn width(&self, text: &str) -> f32 {
        let text = &*self.drawable(text);
        match &self.font {
            Some(font) if !text.is_empty() => font.size_of(text).map_or(0.0, |(w, _)| w as f32),
            Some(_) => 0.0,
            None => text.chars().count() as f32 * GLYPH * self.debug_scale,
        }
    }

    /// Draws `text` with its top left at `(x, y)`. A line the font cannot render is drawn in the
    /// debug font instead, so nothing silently disappears.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &str,
        x: f32,
        y: f32,
        color: Color,
    ) -> Result<(), sdl3::Error> {
        self.draw_scaled(canvas, text, x, y, color, 1.0)
    }

    /// Draws `text` as [`Text::draw`] does, `scale` times its size: below 1 to fit a line into
    /// less room than it takes.
    pub fn draw_scaled(
        &self,
        canvas: &mut WindowCanvas,
        text: &str,
        x: f32,
        y: f32,
        color: Color,
        scale: f32,
    ) -> Result<(), sdl3::Error> {
        if text.is_empty() {
            return Ok(());
        }
        let text = &*self.drawable(text);
        if let Some(font) = &self.font {
            let creator = canvas.texture_creator();
            let rendered = font
                .render(text)
                .blended(color)
                .map_err(|e| e.to_string())
                .and_then(|surface| {
                    let (w, h) = (surface.width() as f32, surface.height() as f32);
                    creator
                        .create_texture_from_surface(&surface)
                        .map(|texture| (texture, w, h))
                        .map_err(|e| e.to_string())
                });
            match rendered {
                Ok((texture, w, h)) => {
                    return canvas.copy(&texture, None, FRect::new(x, y, w * scale, h * scale));
                }
                Err(e) => tracing::warn!("text {text:?} not rendered: {e}"),
            }
        }
        let s = self.debug_scale * scale;
        canvas.set_draw_color(color);
        canvas.set_scale(s, s)?;
        let drawn = canvas.draw_debug_text(text, FPoint::new(x / s, y / s));
        canvas.set_scale(1.0, 1.0)?;
        drawn
    }
}
