//! The underscore a karaoke writer uses to say something about a space.
//!
//! Copied from KaraokeMachine's `km-song` (`spacing.rs`), with the whole-file judgement of word
//! ends from its `timeline.rs` below it.
//!
//! A great many files carry underscores inside their lyric events, and every one of them is markup
//! about spacing rather than a character anybody sings. Unread, it is drawn over the notes and
//! wiped in time with the music — so `Se apronta` reaches a singer as `Se_apronta`.
//!
//! **It carries two opposite meanings, and which one is meant is decided by position.** Both are in
//! the corpus, and a rule keyed on the character alone corrupts one of them:
//!
//! - **An elided space**, where the word carries on either side of the mark. Portuguese sings two
//!   words across one note and the writer joins them so the syllable stays one timing point:
//!   `Se_a` + `pron` + `ta ` is `Se apronta`. This is nearly all of it.
//! - **A cancelled space**, where nothing but whitespace follows the mark. A writer who ends every
//!   syllable with a space needs a way to say *not this one*: `MEL_ ` + `O_ ` + `DY ` is `MELODY`,
//!   and reading the mark as a space instead would give `MEL O DY`.
//!
//! A third shape is a mark that landed on neither, almost always on the syllable after the one it
//! belonged to — `do ` + `_a ` + `ve` + `jo ` for `do a vejo`, where the space it asks for is
//! already there. The mark goes and the spacing around it stays as written, which is the reading
//! that costs nothing whichever was meant.
//!
//! **A run of marks is one mark**, and everything here walks characters rather than bytes, so a
//! syllable is never cut through the middle of one.

/// What one space mark says about a space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SpaceMark {
    /// A space the writer elided: alphanumeric text on both sides of the mark.
    Elided,
    /// A space the writer cancelled: nothing but whitespace after the mark.
    Cancelled,
    /// A mark that asks for neither, and whose spacing is already as it should be.
    Stray,
}

/// Every space mark in one syllable's text, in the order they were written.
#[cfg(test)]
fn marks(text: &str) -> Vec<SpaceMark> {
    if !text.contains(MARK) {
        return Vec::new();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    walk(&chars, |mark, _, _| out.push(mark));
    out
}

/// Resolves the space marks in one syllable's text into the spacing they ask for.
///
/// Applied where a syllable is first read rather than where a line is joined, because the screen
/// draws the syllables one at a time for the wipe. **Timing is untouched** — a syllable whose text
/// loses a character keeps its time.
///
/// The text comes back unchanged when it holds no mark, which is nearly always.
pub(super) fn resolve(text: &str) -> String {
    if !text.contains(MARK) {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut copied = 0usize;
    walk(&chars, |mark, start, end| {
        out.extend(chars.get(copied..start).unwrap_or_default());
        if mark == SpaceMark::Elided {
            out.push(' ');
        }
        // The whitespace after a cancelled space is the space it cancels, so it goes with the mark.
        // Nothing but whitespace can follow one, which is what made it that shape.
        copied = if mark == SpaceMark::Cancelled {
            chars.len()
        } else {
            end
        };
    });
    out.extend(chars.get(copied..).unwrap_or_default());
    out
}

/// The character the convention is written with.
const MARK: char = '_';

/// Calls `found` for each run of marks, with the run's character range.
fn walk(chars: &[char], mut found: impl FnMut(SpaceMark, usize, usize)) {
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != MARK {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && chars[i] == MARK {
            i += 1;
        }
        let before = start.checked_sub(1).map(|p| chars[p]);
        let after = chars.get(i).copied();
        let mark = match (before, after) {
            (Some(b), Some(a)) if b.is_alphanumeric() && a.is_alphanumeric() => SpaceMark::Elided,
            _ if chars[i..].iter().all(|c| c.is_whitespace()) => SpaceMark::Cancelled,
            _ => SpaceMark::Stray,
        };
        found(mark, start, i);
    }
}

/// What separates two syllables of one word in a file that marks no word ends.
///
/// Narrower than a space, because such a file claims every syllable is a word and the screen would
/// otherwise read as more words than the line has. Not removed, because the words would then run
/// together, and not narrower still, because a hair space closes the gap where this one keeps it.
///
/// Six-per-em is a sixth of an em by definition, so it is the one narrow space whose width does not
/// move between faces. It is whitespace to Rust (`char::is_whitespace`), so trimming a line takes
/// it off the ends as it does a space; the screen draws a plain space where its font lacks it.
pub const SYLLABLE_DIVIDER: char = '\u{2006}';

/// How many syllables a file needs before [`spaces_every_syllable`] will judge it.
///
/// Roughly a verse, so a lyric track holding somebody's telephone number cannot reach the question.
const MIN_JUDGED_SYLLABLES: usize = 32;

/// What share of syllables must end in a space, in percent, for the spaces to be saying nothing.
///
/// Files that mark word ends sit at 65 to 76%, because a word is two or three syllables. This is far
/// above anything that carries information, and loose enough that a file whose last syllable lacks
/// its space still counts.
const WORD_END_SHARE_PERCENT: usize = 95;

/// Mean fragment length, in hundredths of a character, below which the fragments are syllables.
///
/// **This is what separates a file that lost its word ends from one that never had syllables.** A
/// file with one event per whole word, each carrying a space, meets every other condition here
/// while its words are exactly where it says they are — narrowing those would run correct words
/// together.
///
/// Below this mean KaraokeMachine's corpus holds syllable files only. Above it, up to
/// [`MAX_JUDGED_MEAN_WITH_FEW_LONG_HUNDREDTHS`], the two kinds overlap: English is mostly words of
/// one syllable, so a file that spaces its syllables averages what a file of short whole words does.
const MAX_JUDGED_MEAN_HUNDREDTHS: usize = 300;

/// Mean fragment length, in hundredths of a character, below which a file with few long fragments
/// is still judged.
///
/// Between [`MAX_JUDGED_MEAN_HUNDREDTHS`] and this, the mean alone cannot tell the two kinds apart,
/// and the share of long fragments decides (see [`MAX_LONG_FRAGMENT_SHARE_PERCENT`]). Above it, the
/// files are whole words almost without exception.
const MAX_JUDGED_MEAN_WITH_FEW_LONG_HUNDREDTHS: usize = 365;

/// How many characters make a fragment long.
///
/// A syllable seldom reaches this in a language written with spaces; a whole word often does.
const LONG_FRAGMENT_CHARS: usize = 7;

/// What share of fragments may be long, in percent, for a file between the two means to be judged.
///
/// Measured over the corpus files whose mean falls between the two: those that space their
/// syllables hold 0 to 3.4% long fragments, and those of whole words mostly 4.3% and above. A file
/// of whole words that falls under this draws its words a divider apart, which still reads as words.
const MAX_LONG_FRAGMENT_SHARE_PERCENT: usize = 4;

/// Whether a file's spaces say nothing about where its words end.
///
/// Such a file puts a space after **every** syllable, so it claims each one is a whole word. Nothing
/// recovers the real boundaries: the fragments themselves straddle words, and the gaps between
/// timing points are the same size within a word as between two.
///
/// A single leading space disqualifies the file. In the other convention a leading space is *how* a
/// word start is marked, so one of them is the file telling us something, and this must not overrule
/// it.
///
/// **A break marker does not disqualify it.** A marker says where a line ends, and a file can mark
/// every line and still space every syllable. Only fragments with text are counted, so a marker
/// that stands alone does not dilute the share.
pub(super) fn spaces_every_syllable(texts: &[&str]) -> bool {
    let mut judged = 0usize;
    let mut word_ends = 0usize;
    let mut body_chars = 0usize;
    let mut long = 0usize;
    for text in texts.iter().filter(|t| !t.is_empty()) {
        if text.starts_with(' ') {
            return false;
        }
        judged += 1;
        if text.ends_with(' ') {
            word_ends += 1;
        }
        let chars = text.trim_end().chars().count();
        body_chars += chars;
        if chars >= LONG_FRAGMENT_CHARS {
            long += 1;
        }
    }
    if judged < MIN_JUDGED_SYLLABLES || word_ends * 100 < judged * WORD_END_SHARE_PERCENT {
        return false;
    }
    body_chars * 100 < judged * MAX_JUDGED_MEAN_HUNDREDTHS
        || (body_chars * 100 < judged * MAX_JUDGED_MEAN_WITH_FEW_LONG_HUNDREDTHS
            && long * 100 < judged * MAX_LONG_FRAGMENT_SHARE_PERCENT)
}

/// What share of syllables may carry a space, in percent, for the file still to be marking nothing.
///
/// Not zero, and the reason is that a space can arrive from somewhere other than a convention: an
/// elided-space underscore resolves to one, and a file of one fragment per note holds a handful of
/// them among hundreds. Files that mark word boundaries at all mark most of them, so anything this
/// low is noise rather than a file speaking.
const MAX_SPACED_SHARE_PERCENT: usize = 5;

/// Whether a file says nothing about where its words begin and end.
///
/// Such a file carries no space to speak of, so every fragment joins the next and a verse reaches the
/// screen as one run of letters. It makes the claim [`spaces_every_syllable`] answers, turned
/// around: one file says each of its fragments is a whole word, the other that the verse is one
/// word, and neither boundary is recoverable from what is written.
///
/// **Any whitespace counts, leading, trailing or inside a fragment**, and a file that carries more
/// than [`MAX_SPACED_SHARE_PERCENT`] of it is saying where its words are and is trusted completely.
/// No mean fragment length is measured: there is no space to spare here, and joining is wrong
/// whether the fragments are words or syllables.
///
/// Asked only of a file with no line marks, as in KaraokeMachine.
pub(super) fn spaces_no_syllable(texts: &[&str]) -> bool {
    if texts.len() < MIN_JUDGED_SYLLABLES {
        return false;
    }
    let mut spaced = 0usize;
    for text in texts {
        if text.chars().any(writes_without_spaces) {
            return false;
        }
        if text.contains(char::is_whitespace) {
            spaced += 1;
        }
    }
    spaced * 100 <= texts.len() * MAX_SPACED_SHARE_PERCENT
}

/// Whether `c` belongs to a script that writes its words without spaces between them.
///
/// A divider between the fragments of such a script is the same error the other way round: its words
/// run together because that is how the script is written, so joining them is right and one
/// character of it says which kind of file this is.
fn writes_without_spaces(c: char) -> bool {
    matches!(c,
        '\u{0E00}'..='\u{0EFF}'   // Thai, Lao
        | '\u{1000}'..='\u{109F}' // Myanmar
        | '\u{1100}'..='\u{11FF}' // Hangul Jamo
        | '\u{1780}'..='\u{17FF}' // Khmer
        | '\u{3040}'..='\u{30FF}' // Hiragana, Katakana
        | '\u{3130}'..='\u{318F}' // Hangul Compatibility Jamo
        | '\u{3400}'..='\u{9FFF}' // Han, with Extension A
        | '\u{AC00}'..='\u{D7AF}' // Hangul syllables
        | '\u{F900}'..='\u{FAFF}' // CJK Compatibility Ideographs
        | '\u{FF61}'..='\u{FF9F}' // halfwidth kana
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_underscore_between_letters_is_the_space_it_stands_for() {
        assert_eq!(resolve("Se_a"), "Se a");
        assert_eq!(resolve("de_a"), "de a");
        assert_eq!(marks("Se_a"), vec![SpaceMark::Elided]);
    }

    #[test]
    fn a_trailing_underscore_takes_the_space_after_it() {
        // The three syllables of MELODY, from a file that ends every syllable with a space.
        let joined: String = ["MEL_ ", "O_ ", "DY "].iter().map(|s| resolve(s)).collect();
        assert_eq!(joined, "MELODY ");
        assert_eq!(marks("MEL_ "), vec![SpaceMark::Cancelled]);
    }

    #[test]
    fn an_underscore_at_the_very_end_is_a_cancelled_space_too() {
        assert_eq!(resolve("TO_"), "TO");
    }

    #[test]
    fn a_leading_underscore_goes_and_leaves_the_spacing_alone() {
        let joined: String = ["do ", "_a ", "ve", "jo "]
            .iter()
            .map(|s| resolve(s))
            .collect();
        assert_eq!(joined, "do a vejo ");
        assert_eq!(marks("_a "), vec![SpaceMark::Stray]);
    }

    #[test]
    fn a_mark_before_a_space_that_is_not_the_end_only_goes_itself() {
        assert_eq!(resolve("a_ b"), "a b");
    }

    #[test]
    fn a_run_of_marks_is_one_mark() {
        assert_eq!(resolve("a__b"), "a b");
        assert_eq!(marks("a__b"), vec![SpaceMark::Elided]);
    }

    #[test]
    fn a_syllable_that_is_only_marks_comes_back_empty() {
        assert_eq!(resolve("_"), "");
        assert_eq!(resolve("___"), "");
    }

    #[test]
    fn resolving_does_not_cut_a_multibyte_character() {
        assert_eq!(resolve("não_é"), "não é");
        assert_eq!(resolve("coração_ "), "coração");
    }

    #[test]
    fn text_with_no_mark_comes_back_as_it_was() {
        assert_eq!(resolve("pra recomecar "), "pra recomecar ");
        assert!(marks("pra recomecar ").is_empty());
    }

    #[test]
    fn several_marks_in_one_syllable_are_each_read_on_their_own() {
        assert_eq!(
            marks("a_b_ "),
            vec![SpaceMark::Elided, SpaceMark::Cancelled]
        );
        assert_eq!(resolve("a_b_ "), "a b");
    }

    #[test]
    fn a_file_that_spaces_every_syllable_says_nothing_about_words() {
        let spaced = vec!["la "; 40];
        assert!(spaces_every_syllable(&spaced));
        // Too short to have a habit.
        assert!(!spaces_every_syllable(&spaced[..MIN_JUDGED_SYLLABLES - 1]));
        // A leading space is a word start, so the file is speaking.
        let mut led = spaced.clone();
        led[3] = " la";
        assert!(!spaces_every_syllable(&led));
        // Words with a space each are whole words, not syllables.
        assert!(!spaces_every_syllable(&vec!["wonderful "; 40]));
        // A file that marks its word ends, at about two syllables in three.
        let marked: Vec<&str> = (0..40)
            .map(|i| if i % 3 == 0 { "la" } else { "la " })
            .collect();
        assert!(!spaces_every_syllable(&marked));
    }

    #[test]
    fn a_file_that_spaces_nothing_runs_its_words_together() {
        let bare = vec!["la"; 40];
        assert!(spaces_no_syllable(&bare));
        let some: Vec<&str> = (0..40)
            .map(|i| if i % 4 == 0 { "la " } else { "la" })
            .collect();
        assert!(!spaces_no_syllable(&some), "a quarter spaced is speaking");
        // Japanese is written without spaces, and joining it is right.
        assert!(!spaces_no_syllable(&vec!["\u{3053}"; 40]));
    }
}
