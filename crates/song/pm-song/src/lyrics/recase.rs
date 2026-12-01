//! Words written all in capitals, drawn in sentence case.
//!
//! Copied from KaraokeMachine's `km-song` (`timeline.rs`, `recase_shouted`), with its reasoning.
//! A screen of capitals is harder to read at singing speed, and a file whose letters are nearly all
//! capitals says nothing with them. KaraokeMachine's decision, "Words written all in capitals are
//! drawn in sentence case", is taken whole.

use super::LyricLine;
use super::spacing::SYLLABLE_DIVIDER;

/// The fewest capital letters the words hold before [`recase_shouted`] judges them.
///
/// A song in a script with no case can carry one Latin interjection, and that is not a file written
/// in capitals.
const SHOUTED_MIN_LETTERS: usize = 20;

/// The shortest run of letters [`recase_shouted`] takes for a word.
///
/// A chord chart written as lyrics holds note names and `MAJ` or `MIN`, so its longest run is four
/// letters, and a chart keeps its capitals.
const SHOUTED_MIN_WORD: usize = 5;

/// The share of the words' cased letters, in percent, that lowercase must stay under for
/// [`recase_shouted`] to judge them written in capitals.
///
/// A file sung in capitals can open with a credit card in both cases, and the card is under 7% of
/// its letters in 6,000 files KaraokeMachine sampled from the same corpus. A duet that gives one
/// singer the capitals starts at 9.6% there.
const SHOUTED_MAX_LOWERCASE_PERCENT: usize = 8;

/// Rewrites words written in capitals into sentence case.
///
/// Each line written in capitals becomes lowercase and its first letter a capital. A line is
/// written in capitals when its capitals outnumber its lowercase letters, so a credit in both
/// cases is left alone, and a line of capitals with one stray lowercase letter (`CORAÇãO`) is
/// recased with the rest. Words at or over [`SHOUTED_MAX_LOWERCASE_PERCENT`] chose their capitals
/// and are left alone, a line of capitals among them included.
///
/// **No name and no pronoun gets its capital back**: `I`, a name and an acronym inside a line draw
/// in lowercase, because telling one from a word takes a dictionary of the song's language. A
/// lowercase name in a readable line costs less than a screen of capitals.
///
/// Per syllable, as the contact details are masked, because the screen draws the syllables one at
/// a time; times are untouched.
pub(super) fn recase_shouted(lines: &mut [LyricLine]) {
    let mut capitals = 0usize;
    let mut lowercase = 0usize;
    let mut longest_run = 0usize;
    for line in lines.iter() {
        let mut run = 0usize;
        for ch in line.syllables.iter().flat_map(|s| s.text.chars()) {
            lowercase += usize::from(ch.is_lowercase());
            capitals += usize::from(ch.is_uppercase());
            // A divider sits inside a word, so it does not end a run.
            if ch.is_alphabetic() {
                run += 1;
                longest_run = longest_run.max(run);
            } else if ch != SYLLABLE_DIVIDER {
                run = 0;
            }
        }
    }
    if capitals < SHOUTED_MIN_LETTERS || longest_run < SHOUTED_MIN_WORD {
        return;
    }
    if lowercase * 100 >= (capitals + lowercase) * SHOUTED_MAX_LOWERCASE_PERCENT {
        return;
    }

    for line in lines {
        let (mut line_capitals, mut line_lowercase) = (0usize, 0usize);
        for ch in line.syllables.iter().flat_map(|s| s.text.chars()) {
            line_capitals += usize::from(ch.is_uppercase());
            line_lowercase += usize::from(ch.is_lowercase());
        }
        if line_capitals <= line_lowercase {
            continue;
        }
        let mut has_its_capital = false;
        for syllable in &mut line.syllables {
            let lowered = syllable.text.to_lowercase();
            if has_its_capital {
                syllable.text = lowered;
                continue;
            }
            // The capital goes on the first letter, past whatever opens the line, and past a
            // syllable that holds no letter at all.
            let mut rebuilt = String::with_capacity(lowered.len());
            for ch in lowered.chars() {
                if !has_its_capital && ch.is_lowercase() {
                    rebuilt.extend(ch.to_uppercase());
                    has_its_capital = true;
                } else {
                    rebuilt.push(ch);
                }
            }
            syllable.text = rebuilt;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Syllable;
    use super::*;

    /// A line of `syllables`, each starting a second after the one before.
    fn line(syllables: &[&str]) -> LyricLine {
        let syllables: Vec<Syllable> = (0u64..)
            .zip(syllables)
            .map(|(i, text)| Syllable {
                text: (*text).to_owned(),
                start_us: i * 1_000_000,
                end_us: (i + 1) * 1_000_000,
            })
            .collect();
        LyricLine {
            start_us: syllables.first().map_or(0, |s| s.start_us),
            end_us: syllables.last().map_or(0, |s| s.end_us),
            syllables,
            contact_redacted: false,
        }
    }

    fn recased(lines: &[&str]) -> Vec<String> {
        let mut lines: Vec<LyricLine> = lines.iter().map(|text| line(&[text])).collect();
        recase_shouted(&mut lines);
        lines.iter().map(LyricLine::text).collect()
    }

    #[test]
    fn words_written_in_capitals_are_drawn_in_sentence_case() {
        let mut lines = vec![
            line(&["TWIN", "KLE ", "TWIN", "KLE"]),
            line(&["(LIT", "TLE) ", "STAR"]),
            line(&["\"", "ÉS ", "TU\""]),
        ];
        recase_shouted(&mut lines);
        assert_eq!(lines[0].text(), "Twinkle twinkle");
        // The capital goes on the first letter, past whatever opens the line.
        assert_eq!(lines[1].text(), "(Little) star");
        // And past a syllable that holds no letter at all.
        assert_eq!(lines[2].text(), "\"És tu\"");
        assert_eq!(lines[0].syllables[1].text, "kle ");
        assert_eq!(lines[0].syllables[1].start_us, 1_000_000);
    }

    #[test]
    fn words_that_write_both_cases_keep_their_capitals() {
        let lines = recased(&["TWINKLE TWINKLE LITTLE STAR", "how I wonder"]);
        assert_eq!(lines, ["TWINKLE TWINKLE LITTLE STAR", "how I wonder"]);
    }

    #[test]
    fn a_credit_in_both_cases_does_not_keep_the_words_in_capitals() {
        let lines = recased(&[
            "By Ann",
            "TWINKLE TWINKLE LITTLE STAR",
            "HOW I WONDER WHAT YOU ARE",
            "UP ABOVE THE WORLD SO HIGH",
            "LIKE A DIAMOND IN THE SKY",
            "CORAÇãO DE PAPEL",
        ]);
        // The credit holds more lowercase letters than capitals, so it is not a shouted line.
        assert_eq!(lines[0], "By Ann");
        assert_eq!(lines[1], "Twinkle twinkle little star");
        // A pronoun does not get its capital back.
        assert_eq!(lines[2], "How i wonder what you are");
        // A stray lowercase letter does not make a line of capitals a credit.
        assert_eq!(lines[5], "Coração de papel");
    }

    #[test]
    fn a_few_capitals_are_not_words_written_in_capitals() {
        assert_eq!(recased(&["HELLO", "WORLD"]), ["HELLO", "WORLD"]);
    }

    #[test]
    fn a_chord_chart_in_capitals_keeps_them() {
        let chart = [
            "C  G  AMIN  F",
            "C  G  F  CMAJ 7",
            "D  A  BMIN  G",
            "E  B  C#MIN  A",
        ];
        assert_eq!(recased(&chart), chart);
    }

    #[test]
    fn a_word_divided_into_syllables_is_one_run() {
        let d = SYLLABLE_DIVIDER;
        let syllables: Vec<String> = ["CAN", "TA", "RE", "MOS", "JUN", "TOS"]
            .iter()
            .map(|s| format!("{s}{d}"))
            .collect();
        let syllables: Vec<&str> = syllables.iter().map(String::as_str).collect();
        // Three-letter syllables, but the divider joins them into runs past five letters.
        let mut lines = vec![line(&syllables), line(&syllables), line(&syllables)];
        recase_shouted(&mut lines);
        assert_eq!(
            lines[0].text(),
            format!("Can{d}ta{d}re{d}mos{d}jun{d}tos{d}")
        );
    }
}
