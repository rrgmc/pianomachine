//! Text in a real font, so titles with accents and non-Latin letters show as written.
//!
//! The font is a system one, as KaraokeMachine does: [`Text::system`] tries `PM_FONT`, then the
//! usual sans-serif of each platform. With none found, text falls back to SDL's built-in 8×8 debug
//! font (ASCII only), and the caller is told why.
//!
//! Each [`Text`] carries a smaller size of the same font, [`Text::small`], for the control strip
//! and the parts list.
//!
//! **Behind the font stand system fonts for the scripts it lacks**, as KaraokeMachine does it
//! (`km-display`'s `text.rs`, copied with Hangul moved up and Thai added): a Japanese, a Korean, a
//! Chinese and a Thai face where the system has one ([`FALLBACK_CANDIDATES`]), attached with
//! SDL3_ttf's `TTF_AddFallbackFont`, which draws each character in the first face that has it. So a
//! line mixing Hangul, kanji and Latin letters is one string, measured and drawn at once. Where no
//! face has a character it is drawn as the font's missing-glyph box.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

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

/// Fonts tried in order, after `PM_FONT`: the platform's usual sans-serif, or on iOS the one in
/// the app's bundle.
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
    } else if cfg!(target_os = "ios") {
        // The face the iOS bundle carries, beside the executable at the bundle's root: iOS keeps
        // its own fonts at paths it does not document. DejaVu Sans, as KaraokeMachine's iOS app.
        if let Ok(exe) = std::env::current_exe()
            && let Some(dir) = exe.parent()
        {
            paths.push(dir.join("assets").join("fonts").join("DejaVuSans.ttf"));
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
            // Fedora's `dejavu-sans-fonts`, which the tarball's README names for Fedora.
            "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        ] {
            paths.push(path.into());
        }
    }
    paths
}

/// Which scripts a fallback file draws, as a bitmask.
///
/// Simplified and Traditional Chinese are two bits, as in KaraokeMachine, because a font routinely
/// has the one and not the other.
type Scripts = u8;

/// Kana and the kanji that go with them.
const JA: Scripts = 1 << 0;
/// Hangul.
const KO: Scripts = 1 << 1;
/// Simplified Chinese.
const SC: Scripts = 1 << 2;
/// Traditional Chinese.
const TC: Scripts = 1 << 3;
/// Thai.
const TH: Scripts = 1 << 4;
/// The four the CJK fonts below are for.
const CJK: Scripts = JA | KO | SC | TC;
/// Every script a fallback is looked for; the search ends once they are all drawn.
const ALL: Scripts = CJK | TH;

/// Fonts to stand behind the main one, each with the scripts it draws, in the order they are
/// consulted. A name without a folder is in the Windows fonts folder.
///
/// **A chain, because coverage is per font and not per script** (KaraokeMachine's reasoning): MS
/// Gothic has no Hangul, so a Korean song behind it alone is a row of boxes however good the
/// Japanese looks. Each mask is the conservative reading: claiming too little costs one more file
/// looked at, claiming too much leaves a script with no face and nothing saying so.
///
/// **Japanese first**, so the kanji of a Japanese song are drawn in Japanese forms: Malgun Gothic
/// and Microsoft YaHei have Han characters too, and SDL3_ttf takes the first face with a glyph. A
/// Chinese song is then drawn in Japanese forms for the characters the two share, which reads; a
/// Korean song seldom has Han characters at all. **Korean second, where KaraokeMachine has it
/// last**: its corpus scan found no Korean, and PianoMachine's finds Korean files by the hundred.
///
/// The Windows names were checked on a stock Windows 11; the macOS and Linux CJK paths are
/// KaraokeMachine's, which it read off those systems. **Thai is looked for everywhere**, since
/// Segoe UI, Helvetica and DejaVu Sans all lack it: the Debian and Arch Noto Sans Thai paths and
/// Debian's TLWG Loma were read off their packages' file lists (2026-12-01); the macOS faces
/// (Thonburi, Ayuthaya) and Fedora's Noto paths are where those systems are known to keep them, not
/// checked on one. A file that is not there is skipped, so a wrong path costs nothing but the face.
const FALLBACK_CANDIDATES: &[(Scripts, &str)] = &[
    // Windows: `.ttc` collections, of which SDL3_ttf opens face 0, the regular weight.
    (JA, "msgothic.ttc"),
    (JA, "YuGothM.ttc"),
    (KO, "malgun.ttf"),
    (SC, "msyh.ttc"),
    // Thai before Traditional Chinese: with four slots one of the five goes, and Microsoft YaHei
    // draws most traditional characters and Leelawadee UI is the only Thai face there is.
    (TH, "LeelawUI.ttf"),
    (TC, "msjh.ttc"),
    // macOS. The first literal is NFC and the file on disk NFD; APFS resolves either.
    (JA, "/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc"),
    (CJK, "/System/Library/Fonts/Supplemental/Arial Unicode.ttf"),
    (JA | SC | TC, "/System/Library/Fonts/Hiragino Sans GB.ttc"),
    (JA | KO, "/System/Library/Fonts/AppleSDGothicNeo.ttc"),
    (TH, "/System/Library/Fonts/Thonburi.ttc"),
    (TH, "/System/Library/Fonts/Supplemental/Ayuthaya.ttf"),
    // Linux: Debian, Arch, Fedora. The same file in three folders, all four scripts in face 0.
    (
        CJK,
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    ),
    (CJK, "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc"),
    (
        CJK,
        "/usr/share/fonts/google-noto-sans-cjk-fonts/NotoSansCJK-Regular.ttc",
    ),
    // Thai: Noto Sans Thai on Debian (`fonts-noto-core`), Arch (`noto-fonts`) and Fedora
    // (`google-noto-sans-thai-fonts`, in either of its folders), then Debian's TLWG Loma.
    (
        TH,
        "/usr/share/fonts/truetype/noto/NotoSansThai-Regular.ttf",
    ),
    (TH, "/usr/share/fonts/noto/NotoSansThai-Regular.ttf"),
    (
        TH,
        "/usr/share/fonts/google-noto-sans-thai-fonts/NotoSansThai-Regular.ttf",
    ),
    (TH, "/usr/share/fonts/google-noto/NotoSansThai-Regular.ttf"),
    (TH, "/usr/share/fonts/truetype/tlwg/Loma.ttf"),
];

/// The most fallback files put behind a font.
///
/// Each is another face per size, from a file of 8 to 20 MB; four covers Japanese, Korean, one
/// Chinese and Thai on Windows (macOS takes three, Linux two), and [`pick_fallbacks`] spends them on scripts, not on list order.
const MAX_FALLBACKS: usize = 4;

/// The fallback files on this system, from [`FALLBACK_CANDIDATES`].
fn fallback_fonts() -> Vec<PathBuf> {
    let windows = std::env::var_os("WINDIR").map_or_else(|| "C:\\Windows".into(), PathBuf::from);
    let resolve = |entry: &str| {
        if entry.starts_with('/') {
            PathBuf::from(entry)
        } else {
            windows.join("Fonts").join(entry)
        }
    };
    let candidates: Vec<(Scripts, &str)> = FALLBACK_CANDIDATES
        .iter()
        .filter(|(_, entry)| cfg!(windows) != entry.starts_with('/'))
        .copied()
        .collect();
    pick_fallbacks(&candidates, |entry| resolve(entry).is_file())
        .into_iter()
        .map(resolve)
        .collect()
}

/// Up to [`MAX_FALLBACKS`] entries of `candidates` that are `present`, each drawing a script no
/// entry taken before it does.
///
/// KaraokeMachine's rule: **a file has to earn its slot**, so a Windows box with MS Gothic and Yu
/// Gothic both installed spends the next slot on Korean and not on Japanese again.
fn pick_fallbacks<'a>(
    candidates: &[(Scripts, &'a str)],
    present: impl Fn(&str) -> bool,
) -> Vec<&'a str> {
    let mut chosen = Vec::new();
    let mut covered: Scripts = 0;
    for &(scripts, path) in candidates {
        if chosen.len() == MAX_FALLBACKS || covered == ALL {
            break;
        }
        if scripts & !covered == 0 || !present(path) {
            continue;
        }
        covered |= scripts;
        chosen.push(path);
    }
    chosen
}

/// Opens each of `files` at `px` and puts it behind `face`, returning the faces opened, which must
/// be kept beside `face`.
///
/// **Before `face` draws anything**: SDL3_ttf caches each face's glyphs, so a face that has already
/// drawn the missing-glyph box for a character keeps drawing it after a fallback is added
/// (KaraokeMachine's finding).
#[expect(
    unsafe_code,
    reason = "TTF_AddFallbackFont has no safe wrapper in sdl3 0.18.4; `Text::fallbacks` owns the \
              faces it points at, and SDL3_ttf unlinks the two when either is closed"
)]
fn attach_fallbacks(
    ttf: &sdl3::ttf::Sdl3TtfContext,
    face: &Font<'static>,
    files: &[PathBuf],
    px: f32,
) -> Vec<Font<'static>> {
    let mut opened = Vec::new();
    for path in files {
        let fallback = match ttf.load_font(path, px) {
            Ok(fallback) => fallback,
            Err(e) => {
                tracing::warn!(font = %path.display(), "fallback font refused: {e}");
                continue;
            }
        };
        // SAFETY: both pointers are live faces. `fallback` is moved into `opened`, which the
        // caller keeps in the same `Text` as `face`; and SDL3_ttf's `TTF_CloseFont` takes a face
        // out of every fallback list it is in, whichever of the two is closed first.
        let ok = unsafe { sdl3_ttf_sys::ttf::TTF_AddFallbackFont(face.raw(), fallback.raw()) };
        if ok {
            opened.push(fallback);
        } else {
            let error = sdl3::get_error();
            tracing::warn!(font = %path.display(), "fallback font not attached: {error}");
        }
    }
    opened
}

/// The file name of `path`, for the log.
fn file_name(path: &Path) -> Cow<'_, str> {
    path.file_name()
        .map_or_else(|| path.to_string_lossy(), |name| name.to_string_lossy())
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
    /// The faces standing behind `font` for other scripts. Nothing reads it: it owns them for as
    /// long as `font` points at them, and is last so it is dropped last.
    fallbacks: Vec<Font<'static>>,
}

impl std::fmt::Debug for Text {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Text")
            .field("font", &self.font.is_some())
            .field("debug_scale", &self.debug_scale)
            .field("small", &self.small)
            .field("fallbacks", &self.fallbacks.len())
            .finish()
    }
}

/// Why no system font loaded, so the screen draws in SDL's debug font.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontProblem {
    /// `SDL_ttf` would not start, for this reason.
    TtfFailed(String),
    /// No font file was found, or none loaded.
    NoFont,
}

impl FontProblem {
    /// What the screen says of it, in `words`' language.
    #[must_use]
    pub fn said(&self, words: &pm_locale::Catalog) -> String {
        match self {
            Self::TtfFailed(error) => words
                .msg_with("font-ttf-failed", &[("error", error.as_str().into())])
                .into_owned(),
            Self::NoFont => words.msg("font-none").into_owned(),
        }
    }
}

impl Text {
    /// The first system font that loads, `px` pixels high; or the debug font and the reason none
    /// loaded.
    pub fn system(px: f32) -> (Self, Option<FontProblem>) {
        let ttf = match sdl3::ttf::init() {
            Ok(ttf) => ttf,
            Err(e) => {
                return (Self::debug(), Some(FontProblem::TtfFailed(e.to_string())));
            }
        };
        let tried = candidates();
        let behind = fallback_fonts();
        for path in &tried {
            if !path.is_file() {
                continue;
            }
            match ttf.load_font(path, px) {
                Ok(font) => {
                    let names: Vec<_> = behind.iter().map(|p| file_name(p)).collect();
                    tracing::info!(font = %path.display(), fallbacks = ?names, "font loaded");
                    let fallbacks = attach_fallbacks(&ttf, &font, &behind, px);
                    let small = match ttf.load_font(path, px * SMALL) {
                        Ok(small) => {
                            let fallbacks = attach_fallbacks(&ttf, &small, &behind, px * SMALL);
                            Self::sized(Some(small), SMALL_DEBUG_SCALE, None, fallbacks)
                        }
                        Err(e) => {
                            tracing::warn!(font = %path.display(), "small size refused: {e}");
                            Self::sized(None, SMALL_DEBUG_SCALE, None, Vec::new())
                        }
                    };
                    let text = Self::sized(Some(font), DEBUG_SCALE, Some(small), fallbacks);
                    return (text, None);
                }
                Err(e) => tracing::warn!(font = %path.display(), "font refused: {e}"),
            }
        }
        (Self::debug(), Some(FontProblem::NoFont))
    }

    /// SDL's debug font, scaled: ASCII only.
    pub fn debug() -> Self {
        Self::sized(
            None,
            DEBUG_SCALE,
            Some(Self::sized(None, SMALL_DEBUG_SCALE, None, Vec::new())),
            Vec::new(),
        )
    }

    fn sized(
        font: Option<Font<'static>>,
        debug_scale: f32,
        small: Option<Self>,
        fallbacks: Vec<Font<'static>>,
    ) -> Self {
        let has_divider = font
            .as_ref()
            .is_some_and(|f| f.find_glyph(SYLLABLE_DIVIDER).is_some());
        Self {
            font,
            debug_scale,
            small: small.map(Box::new),
            has_divider,
            fallbacks,
        }
    }

    /// The same font, smaller: for the control strip and the parts list. The small size's own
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

    /// Whether [`Text::draw_sideways`] can turn text: only a real font can, not the debug one.
    pub fn turns(&self) -> bool {
        self.font.is_some()
    }

    /// Draws `text` turned a quarter left, reading from the bottom up, `scale` times its size,
    /// with the top left of the turned box at `(x, y)`: the box is [`Text::line_height`] wide and
    /// [`Text::width`] high, both times `scale`. Without a real font it draws as
    /// [`Text::draw_scaled`] does, unturned.
    pub fn draw_sideways(
        &self,
        canvas: &mut WindowCanvas,
        text: &str,
        x: f32,
        y: f32,
        color: Color,
        scale: f32,
    ) -> Result<(), sdl3::Error> {
        let Some(font) = self.font.as_ref().filter(|_| !text.is_empty()) else {
            return self.draw_scaled(canvas, text, x, y, color, scale);
        };
        let text = &*self.drawable(text);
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
                let (w, h) = (w * scale, h * scale);
                // Turned about its center, the unturned rectangle's center is the box's.
                let (cx, cy) = (x + h / 2.0, y + w / 2.0);
                let unturned = FRect::new(cx - w / 2.0, cy - h / 2.0, w, h);
                canvas.copy_ex(&texture, None, unturned, -90.0, None, false, false)
            }
            Err(e) => {
                tracing::warn!("text {text:?} not rendered: {e}");
                self.draw_scaled(canvas, text, x, y, color, scale)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STOCK_WINDOWS: &[(Scripts, &str)] = &[
        (JA, "msgothic"),
        (JA, "yugoth"),
        (KO, "malgun"),
        (SC, "msyh"),
        (TH, "leelawui"),
        (TC, "msjh"),
    ];

    #[test]
    fn each_fallback_earns_its_slot_with_a_script_not_yet_drawn() {
        let all = pick_fallbacks(STOCK_WINDOWS, |_| true);
        assert_eq!(all, ["msgothic", "malgun", "msyh", "leelawui"]);
        // Without MS Gothic, Yu Gothic takes the Japanese slot.
        let no_gothic = pick_fallbacks(STOCK_WINDOWS, |p| p != "msgothic");
        assert_eq!(no_gothic, ["yugoth", "malgun", "msyh", "leelawui"]);
        assert!(pick_fallbacks(STOCK_WINDOWS, |_| false).is_empty());
    }

    #[test]
    fn a_face_for_every_script_ends_the_search() {
        let linux = [(CJK, "noto-cjk"), (JA, "other"), (ALL, "everything")];
        assert_eq!(pick_fallbacks(&linux, |_| true), ["noto-cjk", "everything"]);
        let one = [(ALL, "everything"), (JA, "other")];
        assert_eq!(pick_fallbacks(&one, |_| true), ["everything"]);
    }

    #[test]
    fn thai_is_looked_for_on_every_system() {
        for unix in [true, false] {
            let thai = FALLBACK_CANDIDATES
                .iter()
                .filter(|(scripts, entry)| scripts & TH != 0 && entry.starts_with('/') == unix)
                .count();
            assert!(thai > 0, "no Thai face listed (unix: {unix})");
        }
        // Behind Noto Sans CJK, the first Thai face present takes the second slot.
        let linux = [
            (CJK, "noto-cjk"),
            (TH, "missing"),
            (TH, "noto-thai"),
            (TH, "loma"),
        ];
        let present = |p: &str| p != "missing";
        assert_eq!(pick_fallbacks(&linux, present), ["noto-cjk", "noto-thai"]);
    }
}
