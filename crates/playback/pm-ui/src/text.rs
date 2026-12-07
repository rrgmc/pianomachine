//! Text in a real font, so titles with accents and non-Latin letters show as written.
//!
//! The font is a system one, as KaraokeMachine does: [`Text::system`] tries the app's own choice
//! (PianoMachine's `PM_FONT`), then the usual sans-serif of each platform, or on iOS and Android the
//! DejaVu Sans the app carries. With none found, text falls back to SDL's built-in 8×8 debug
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
//!
//! **A character the font lacks can be drawn as another** ([`Text::stand_in`]): PianoMachine's
//! lyrics divide syllables with a character a font may not have, drawn as a space there.
//!
//! **A string drawn once is kept as a texture** ([`Rendered`]), so the next frame copies it rather
//! than rendering and uploading it again: KaraokeMachine's `TextCache`, which measured the upload as
//! the larger cost. On an iPad's A10 the screen stuttered without it.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use sdl3::pixels::Color;
use sdl3::render::{FRect, Texture, WindowCanvas};
use sdl3::ttf::Font;

/// The debug font's glyph size, in pixels at scale 1.
const GLYPH: f32 = 8.0;

/// How much the debug font is scaled when it stands in for the real one.
const DEBUG_SCALE: f32 = 2.0;

/// How much the debug font is scaled when it stands in for the small size.
const SMALL_DEBUG_SCALE: f32 = 1.0;

/// The small size against the main one.
const SMALL: f32 = 0.7;

/// The tiny size against the main one: for a word that has to fit a small button.
const TINY: f32 = 0.55;

/// Fonts tried in order, after `preferred`: the platform's usual sans-serif, or on iOS and Android
/// the one the app carries.
fn candidates(preferred: Option<PathBuf>) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = preferred.into_iter().collect();
    if cfg!(windows) {
        let windows =
            std::env::var_os("WINDIR").map_or_else(|| "C:\\Windows".into(), PathBuf::from);
        for name in ["segoeui.ttf", "arial.ttf", "tahoma.ttf"] {
            paths.push(windows.join("Fonts").join(name));
        }
    } else if cfg!(any(target_os = "ios", target_os = "android")) {
        // The face the app carries, DejaVu Sans, as KaraokeMachine's mobile apps: iOS keeps its
        // own fonts at paths it does not document, and Android's differ from phone to phone. The
        // system's CJK and Thai faces stand behind it as fallbacks.
        if let Some(root) = bundled_root() {
            paths.push(root.join("assets").join("fonts").join("DejaVuSans.ttf"));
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

/// The folder holding the app's own `assets`: on iOS the bundle's root, beside the executable.
#[cfg(not(target_os = "android"))]
fn bundled_root() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .map(Path::to_path_buf)
}

/// The folder holding the app's own `assets`: on Android the app's internal folder
/// (`SDL_GetAndroidInternalStoragePath`), where `pm-machine-core`'s `androidassets` unpacks the
/// APK's assets at the start of a run, since the APK's own are not files and SDL_ttf opens a path.
///
/// Asked of SDL here rather than handed down: it is the answer `pm-machine-core`'s
/// `folders::device_dirs` gets too, and `pm-ui` knows nothing of the app.
#[cfg(target_os = "android")]
#[expect(
    unsafe_code,
    reason = "calling SDL's C function and reading the string it owns; null is checked first"
)]
fn bundled_root() -> Option<PathBuf> {
    // SAFETY: no arguments; SDL owns the returned string for the process, and null means it could
    // not tell.
    let raw = unsafe { sdl3::sys::system::SDL_GetAndroidInternalStoragePath() };
    if raw.is_null() {
        return None;
    }
    // SAFETY: non-null and NUL-terminated, by SDL's contract, and alive for the process.
    let text = unsafe { std::ffi::CStr::from_ptr(raw) };
    text.to_str().ok().map(PathBuf::from)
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
    // Android 10 and up: Noto Sans CJK, all four scripts in face 0 (whose forms are Japanese, as
    // wanted above), then the serif one, for a build that left the sans out; Noto Sans Thai, then
    // its UI cut and the serif. AOSP's names, not yet checked on a phone or the emulator.
    (CJK, "/system/fonts/NotoSansCJK-Regular.ttc"),
    (CJK, "/system/fonts/NotoSerifCJK-Regular.ttc"),
    (TH, "/system/fonts/NotoSansThai-Regular.ttf"),
    (TH, "/system/fonts/NotoSansThaiUI-Regular.ttf"),
    (TH, "/system/fonts/NotoSerifThai-Regular.ttf"),
];

/// The most fallback files put behind a font.
///
/// Each is another face per size, from a file of 8 to 20 MB; four covers Japanese, Korean, one
/// Chinese and Thai on Windows (macOS takes three, Linux and Android two), and [`pick_fallbacks`] spends them on scripts, not on list order.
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
///
/// `Text::fallbacks` keeps the faces opened for as long as `face`, and SDL3_ttf's `TTF_CloseFont`
/// takes a face out of every fallback list it is in, whichever of the two is closed first.
fn attach_fallbacks(
    ttf: &sdl3::ttf::Sdl3TtfContext,
    face: &mut Font<'static>,
    files: &[PathBuf],
    px: f32,
) -> Vec<Font<'static>> {
    let mut opened = Vec::new();
    for path in files {
        let mut fallback = match ttf.load_font(path, px) {
            Ok(fallback) => fallback,
            Err(e) => {
                tracing::warn!(font = %path.display(), "fallback font refused: {e}");
                continue;
            }
        };
        unkerned(&mut fallback);
        match face.add_fallback_font(&fallback) {
            Ok(()) => opened.push(fallback),
            Err(e) => tracing::warn!(font = %path.display(), "fallback font not attached: {e}"),
        }
    }
    opened
}

/// Turns `face`'s kerning off.
///
/// **SDL3_ttf 3.2.2 kerns wrongly without HarfBuzz**, which is off here (see the workspace's
/// `sdl3-ttf-sys` line): it moves the second glyph of a kerned pair by the kerning but leaves the
/// pen where it was, so the glyph after the pair keeps its unkerned place. "Type" drew as "Ty pe",
/// "PMTest1" as "PMTe st1": a gap after every pair DejaVu Sans kerns (2026-12-02). Unkerned, each
/// glyph takes its own advance, as most screen text does.
fn unkerned(face: &mut Font<'static>) {
    face.set_kerning(false);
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
    /// The same font smaller still ([`Text::tiny`]); `None` in the smaller sizes.
    tiny: Option<Box<Text>>,
    /// Characters the font lacks, each with the one drawn in its place ([`Text::stand_in`]).
    stand_ins: Vec<(char, char)>,
    /// The strings this size has drawn, as textures. In a `RefCell` because drawing takes `&self`:
    /// a `Text` is lent to every part of the screen at once.
    rendered: RefCell<Rendered<Texture>>,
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
            .field("rendered", &self.rendered.borrow().len())
            .finish()
    }
}

/// Why no system font loaded, so the screen draws in SDL's debug font. The app words it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontProblem {
    /// `SDL_ttf` would not start, for this reason.
    TtfFailed(String),
    /// No font file was found, or none loaded.
    NoFont,
}

impl Text {
    /// The first font that loads, `px` pixels high, `preferred` tried before the system's; or the
    /// debug font and the reason none loaded.
    pub fn system(px: f32, preferred: Option<PathBuf>) -> (Self, Option<FontProblem>) {
        let ttf = match sdl3::ttf::init() {
            Ok(ttf) => ttf,
            Err(e) => {
                return (Self::debug(), Some(FontProblem::TtfFailed(e.to_string())));
            }
        };
        let tried = candidates(preferred);
        let behind = fallback_fonts();
        for path in &tried {
            if !path.is_file() {
                continue;
            }
            match ttf.load_font(path, px) {
                Ok(mut font) => {
                    unkerned(&mut font);
                    let names: Vec<_> = behind.iter().map(|p| file_name(p)).collect();
                    tracing::info!(font = %path.display(), fallbacks = ?names, "font loaded");
                    let fallbacks = attach_fallbacks(&ttf, &mut font, &behind, px);
                    let small = match ttf.load_font(path, px * SMALL) {
                        Ok(mut small) => {
                            unkerned(&mut small);
                            let fallbacks = attach_fallbacks(&ttf, &mut small, &behind, px * SMALL);
                            Self::sized(Some(small), SMALL_DEBUG_SCALE, None, fallbacks)
                        }
                        Err(e) => {
                            tracing::warn!(font = %path.display(), "small size refused: {e}");
                            Self::sized(None, SMALL_DEBUG_SCALE, None, Vec::new())
                        }
                    };
                    let tiny = match ttf.load_font(path, px * TINY) {
                        Ok(mut tiny) => {
                            unkerned(&mut tiny);
                            let fallbacks = attach_fallbacks(&ttf, &mut tiny, &behind, px * TINY);
                            Self::sized(Some(tiny), SMALL_DEBUG_SCALE, None, fallbacks)
                        }
                        Err(e) => {
                            tracing::warn!(font = %path.display(), "tiny size refused: {e}");
                            Self::sized(None, SMALL_DEBUG_SCALE, None, Vec::new())
                        }
                    };
                    let mut text = Self::sized(Some(font), DEBUG_SCALE, Some(small), fallbacks);
                    text.tiny = Some(Box::new(tiny));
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
        Self {
            font,
            debug_scale,
            small: small.map(Box::new),
            tiny: None,
            stand_ins: Vec::new(),
            rendered: RefCell::new(Rendered::default()),
            fallbacks,
        }
    }

    /// This text with `with` drawn for `missing` wherever the font lacks it, in both sizes, rather
    /// than a missing-glyph box. The debug font lacks every character it is given.
    #[must_use]
    pub fn stand_in(mut self, missing: char, with: char) -> Self {
        let lacks = self
            .font
            .as_ref()
            .is_none_or(|f| f.find_glyph(missing).is_none());
        if lacks {
            self.stand_ins.push((missing, with));
        }
        self.small = self
            .small
            .map(|small| Box::new(small.stand_in(missing, with)));
        self.tiny = self.tiny.map(|tiny| Box::new(tiny.stand_in(missing, with)));
        self
    }

    /// The same font, smaller: for the control strip and the parts list. The small size's own
    /// `small` is itself.
    pub fn small(&self) -> &Self {
        self.small.as_deref().unwrap_or(self)
    }

    /// The same font smaller still, for a word on a small button; the small size where there is
    /// no tiny one, as with the debug font.
    pub fn tiny(&self) -> &Self {
        self.tiny.as_deref().unwrap_or_else(|| self.small())
    }

    /// Height of a line, in pixels.
    pub fn line_height(&self) -> f32 {
        match &self.font {
            Some(font) => font.height() as f32,
            None => GLYPH * self.debug_scale,
        }
    }

    /// `text` as this font can draw it: each character it lacks replaced by its stand-in.
    fn drawable<'a>(&self, text: &'a str) -> Cow<'a, str> {
        let mut text = Cow::Borrowed(text);
        for &(missing, with) in &self.stand_ins {
            if text.contains(missing) {
                text = Cow::Owned(text.replace(missing, with.encode_utf8(&mut [0; 4])));
            }
        }
        text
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
            let mut rendered = self.rendered.borrow_mut();
            match rendered.get(canvas, font, text, color) {
                Ok((texture, w, h)) => {
                    return canvas.copy(texture, None, FRect::new(x, y, w * scale, h * scale));
                }
                Err(e) => tracing::warn!("text {text:?} not rendered: {e}"),
            }
        }
        let s = self.debug_scale * scale;
        canvas.set_draw_color(color);
        crate::widget::draw_debug_text_scaled(canvas, text, x, y, s)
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
        let mut rendered = self.rendered.borrow_mut();
        match rendered.get(canvas, font, text, color) {
            Ok((texture, w, h)) => {
                let (w, h) = (w * scale, h * scale);
                // Turned about its center, the unturned rectangle's center is the box's.
                let (cx, cy) = (x + h / 2.0, y + w / 2.0);
                let unturned = FRect::new(cx - w / 2.0, cy - h / 2.0, w, h);
                canvas.copy_ex(texture, None, unturned, -90.0, None, false, false)
            }
            Err(e) => {
                drop(rendered);
                tracing::warn!("text {text:?} not rendered: {e}");
                self.draw_scaled(canvas, text, x, y, color, scale)
            }
        }
    }
}

/// What one kept string is told apart by within one size: its words and its color.
type Key = (String, (u8, u8, u8, u8));

/// A string kept, with its size in pixels and when it was last wanted.
struct Kept<T> {
    texture: T,
    w: f32,
    h: f32,
    used: u64,
}

/// The pixels a `w` by `h` string holds.
fn area(w: f32, h: f32) -> usize {
    (w.max(0.0) as usize) * (h.max(0.0) as usize)
}

/// The strings one [`Text`] has drawn, so a frame copies a texture rather than rendering and
/// uploading the same words again.
///
/// Copied from KaraokeMachine's `TextCache` (`km-display`'s `text.rs`), cut down. Its profile on
/// the appliance: making the textures was about 38% of the app's processor time, the upload to the
/// graphics chip (`SDL_CreateTextureFromSurface`) two thirds of that and the rendering one third. So
/// the texture is kept, not the rendered surface.
///
/// **One per size, so the font is not in the key**: KaraokeMachine keys on the font's address
/// because one cache serves every face, and it must be cleared when the faces are rebuilt. A `Text`
/// owns its face for its whole life.
///
/// **Bounded by area**, as KaraokeMachine's: an unbounded cache is a leak with a slow fuse, and
/// KaraokeMachine's per-frame textures once ran an Android box out of memory. The least recently
/// wanted strings go first, never the one just made, which the caller is about to draw.
///
/// **No `Drop` frees the textures**: with `unsafe_textures` a `Texture` frees nothing itself, and
/// freeing one needs its renderer alive, which nothing here can promise when the app ends. Eviction
/// frees them, while drawing; what is left at the end goes with the renderer, which frees its own
/// textures. There is one renderer, so every texture here is that renderer's.
///
/// Generic over the texture only so the bookkeeping can be tested without a renderer.
struct Rendered<T> {
    kept: HashMap<Key, Kept<T>>,
    /// Pixels held, against [`Rendered::BUDGET_PX`].
    held_px: usize,
    /// Counts lookups, so `used` orders the strings by when they were last wanted.
    clock: u64,
    /// One key written into for each lookup, so a hit allocates nothing: a lookup is made per
    /// string per frame.
    lookup: Key,
}

impl<T> Default for Rendered<T> {
    fn default() -> Self {
        Self {
            kept: HashMap::new(),
            held_px: 0,
            clock: 0,
            lookup: (String::new(), (0, 0, 0, 0)),
        }
    }
}

impl<T> Rendered<T> {
    /// How many pixels of text to keep: four megapixels, 16 MB at 32 bits. An iPad's whole screen
    /// is three; the text on it is a few hundred thousand.
    const BUDGET_PX: usize = 4 * 1024 * 1024;

    /// How many strings are kept.
    fn len(&self) -> usize {
        self.kept.len()
    }

    /// The texture for `text` in `color`, and its size: the one kept, or one `make` makes. `free`
    /// is handed each texture dropped to stay in the budget.
    fn get_or_make<E>(
        &mut self,
        text: &str,
        color: Color,
        make: impl FnOnce() -> Result<(T, f32, f32), E>,
        mut free: impl FnMut(T),
    ) -> Result<(&T, f32, f32), E> {
        self.clock += 1;
        self.lookup.0.clear();
        self.lookup.0.push_str(text);
        self.lookup.1 = (color.r, color.g, color.b, color.a);
        if !self.kept.contains_key(&self.lookup) {
            let (texture, w, h) = make()?;
            let px = area(w, h);
            // Room is made before the new string goes in, so it cannot be the one dropped.
            while self.held_px + px > Self::BUDGET_PX {
                let Some(oldest) = self
                    .kept
                    .iter()
                    .min_by_key(|(_, kept)| kept.used)
                    .map(|(key, _)| key.clone())
                else {
                    break;
                };
                if let Some(kept) = self.kept.remove(&oldest) {
                    self.held_px -= area(kept.w, kept.h);
                    free(kept.texture);
                }
            }
            self.held_px += px;
            let kept = Kept {
                texture,
                w,
                h,
                used: 0,
            };
            self.kept.insert(self.lookup.clone(), kept);
        }
        let Some(kept) = self.kept.get_mut(&self.lookup) else {
            unreachable!("the string was found or just put in");
        };
        kept.used = self.clock;
        Ok((&kept.texture, kept.w, kept.h))
    }
}

impl Rendered<Texture> {
    /// The texture for `text` in `color` drawn in `font`, and its size, made on `canvas`'s
    /// renderer when not kept.
    #[expect(
        unsafe_code,
        reason = "with `unsafe_textures` a texture is freed by hand; every texture here was made \
                  on the one renderer, which is alive while it draws"
    )]
    fn get(
        &mut self,
        canvas: &WindowCanvas,
        font: &Font<'static>,
        text: &str,
        color: Color,
    ) -> Result<(&Texture, f32, f32), String> {
        let make = || {
            let surface = font
                .render(text)
                .blended(color)
                .map_err(|e| e.to_string())?;
            let (w, h) = (surface.width() as f32, surface.height() as f32);
            canvas
                .texture_creator()
                .create_texture_from_surface(&surface)
                .map(|texture| (texture, w, h))
                .map_err(|e| e.to_string())
        };
        // SAFETY: the texture was made on `canvas`'s renderer, the only one, which is alive: it is
        // drawing this frame.
        let free = |texture: Texture| unsafe { texture.destroy() };
        self.get_or_make(text, color, make, free)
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

    /// A stand-in renderer: makes numbered "textures" `w` by `h`, and records what is freed.
    fn keep(
        rendered: &mut Rendered<u32>,
        text: &str,
        w: f32,
        made: &mut u32,
        freed: &mut Vec<u32>,
    ) -> u32 {
        let next = *made;
        let (texture, _, _) = rendered
            .get_or_make::<()>(
                text,
                Color::RGB(1, 2, 3),
                || Ok((next, w, 1024.0)),
                |t| freed.push(t),
            )
            .unwrap();
        let texture = *texture;
        if texture == next {
            *made += 1;
        }
        texture
    }

    #[test]
    fn a_stand_in_is_drawn_for_a_character_the_font_lacks() {
        let text = Text::debug().stand_in('\u{2006}', ' ');
        assert_eq!(text.drawable("a\u{2006}b"), "a b");
        assert_eq!(text.small().drawable("a\u{2006}b"), "a b");
        assert!(matches!(text.drawable("ab"), Cow::Borrowed(_)));
        assert_eq!(Text::debug().drawable("a\u{2006}b"), "a\u{2006}b");
    }

    #[test]
    fn a_string_drawn_again_is_not_made_again() {
        let mut rendered = Rendered::default();
        let (mut made, mut freed) = (0, Vec::new());
        assert_eq!(keep(&mut rendered, "Play", 10.0, &mut made, &mut freed), 0);
        assert_eq!(keep(&mut rendered, "Play", 10.0, &mut made, &mut freed), 0);
        assert_eq!(keep(&mut rendered, "Stop", 10.0, &mut made, &mut freed), 1);
        assert_eq!(made, 2);
        // The same words in another color are another texture.
        let other = rendered
            .get_or_make::<()>("Play", Color::RGB(9, 9, 9), || Ok((7, 1.0, 1.0)), |_| {})
            .unwrap()
            .0;
        assert_eq!(*other, 7);
        assert_eq!(rendered.len(), 3);
        assert!(freed.is_empty());
    }

    #[test]
    fn the_least_recently_wanted_string_goes_when_the_budget_is_full() {
        let mut rendered = Rendered::default();
        let (mut made, mut freed) = (0, Vec::new());
        // Each string is 1024 by 1024 pixels, a quarter of the budget.
        for text in ["a", "b", "c", "d"] {
            keep(&mut rendered, text, 1024.0, &mut made, &mut freed);
        }
        assert!(freed.is_empty());
        // "a" is wanted again, so "b" is now the oldest.
        keep(&mut rendered, "a", 1024.0, &mut made, &mut freed);
        keep(&mut rendered, "e", 1024.0, &mut made, &mut freed);
        assert_eq!(freed, [1]);
        assert_eq!(rendered.len(), 4);
        assert_eq!(rendered.held_px, Rendered::<u32>::BUDGET_PX);
    }

    #[test]
    fn a_string_larger_than_the_budget_is_still_drawn() {
        let mut rendered = Rendered::default();
        let (mut made, mut freed) = (0, Vec::new());
        keep(&mut rendered, "a", 10.0, &mut made, &mut freed);
        assert_eq!(
            keep(&mut rendered, "huge", 8192.0, &mut made, &mut freed),
            1
        );
        assert_eq!(freed, [0]);
        assert_eq!(rendered.len(), 1);
    }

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
        // Android's own folder has a CJK and a Thai face.
        for scripts in [CJK, TH] {
            assert!(
                FALLBACK_CANDIDATES
                    .iter()
                    .any(|&(s, entry)| s == scripts && entry.starts_with("/system/fonts/")),
                "no Android face listed for {scripts:#b}"
            );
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
