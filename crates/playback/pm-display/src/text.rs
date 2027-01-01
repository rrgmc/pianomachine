//! The app's side of [`sm_text`]: the font `PM_FONT` names, the lyrics' syllable divider
//! drawn as a space where the font lacks it, and what the screen says when no font loaded.

use std::path::PathBuf;

use pm_song::SYLLABLE_DIVIDER;

pub use sm_text::{FontProblem, Text};

/// The first font that loads, `px` pixels high: `PM_FONT` when it names one, else the system's;
/// or the debug font and the reason none loaded. A font without [`SYLLABLE_DIVIDER`] draws it as
/// a space, rather than a missing-glyph box.
#[must_use]
pub fn system(px: f32) -> (Text, Option<FontProblem>) {
    let preferred = std::env::var_os("PM_FONT")
        .filter(|f| !f.is_empty())
        .map(PathBuf::from);
    let (text, problem) = Text::system(px, preferred);
    (text.stand_in(SYLLABLE_DIVIDER, ' '), problem)
}

/// Fonts whose letters are all as wide, in the order tried. A path without a leading `/` is in
/// `%WINDIR%\Fonts`. One file is on one system alone, so the list needs no telling them apart.
const EVEN_FONTS: [&str; 12] = [
    // Windows.
    "consola.ttf",
    "cour.ttf",
    // macOS, and iOS, which keeps them in folders of its own.
    "/System/Library/Fonts/Menlo.ttc",
    "/System/Library/Fonts/Supplemental/Courier New.ttf",
    "/System/Library/Fonts/Core/Menlo.ttc",
    "/System/Library/Fonts/CoreUI/Menlo.ttc",
    // Linux: Debian, Arch, Fedora.
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    "/usr/share/fonts/dejavu-sans-mono-fonts/DejaVuSansMono.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
    // Android.
    "/system/fonts/DroidSansMono.ttf",
    "/system/fonts/CutiveMono.ttf",
];

/// A font whose letters are all as wide, `px` pixels high, for a page set as a typed one; where
/// the system has none, or `PM_FONT` names a font, what [`system`] loads.
#[must_use]
pub fn even(px: f32) -> Text {
    let chosen = std::env::var_os("PM_FONT").is_some_and(|f| !f.is_empty());
    let windows = std::env::var_os("WINDIR").map_or_else(|| "C:/Windows".into(), PathBuf::from);
    let even = EVEN_FONTS
        .iter()
        // Joined to an absolute path, the folder gives way to it.
        .map(|path| windows.join("Fonts").join(path))
        .find(|path| path.is_file());
    match even {
        Some(path) if !chosen => Text::system(px, Some(path))
            .0
            .stand_in(SYLLABLE_DIVIDER, ' '),
        _ => system(px).0,
    }
}

/// SDL's debug font, as [`system`] falls back to it: ASCII only, the divider a space.
#[must_use]
pub fn debug() -> Text {
    Text::debug().stand_in(SYLLABLE_DIVIDER, ' ')
}

/// What the screen says of `problem`, in `words`' language.
#[must_use]
pub fn said(problem: &FontProblem, words: &sm_locale::Catalog) -> String {
    match problem {
        FontProblem::TtfFailed(error) => words
            .msg_with("font-ttf-failed", &[("error", error.as_str().into())])
            .into_owned(),
        FontProblem::NoFont => words.msg("font-none").into_owned(),
    }
}
