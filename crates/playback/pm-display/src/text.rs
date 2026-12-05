//! The app's side of [`pm_ui::text`]: the font `PM_FONT` names, the lyrics' syllable divider
//! drawn as a space where the font lacks it, and what the screen says when no font loaded.

use std::path::PathBuf;

use pm_song::SYLLABLE_DIVIDER;

pub use pm_ui::text::{FontProblem, Text};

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

/// SDL's debug font, as [`system`] falls back to it: ASCII only, the divider a space.
#[must_use]
pub fn debug() -> Text {
    Text::debug().stand_in(SYLLABLE_DIVIDER, ' ')
}

/// What the screen says of `problem`, in `words`' language.
#[must_use]
pub fn said(problem: &FontProblem, words: &pm_locale::Catalog) -> String {
    match problem {
        FontProblem::TtfFailed(error) => words
            .msg_with("font-ttf-failed", &[("error", error.as_str().into())])
            .into_owned(),
        FontProblem::NoFont => words.msg("font-none").into_owned(),
    }
}
