//! Lines of the words that nobody sings: credits, publishers' notices, labels and ornaments.
//!
//! Copied from KaraokeMachine's `km-song` (`karaoke.rs` and the folding of `text.rs`), with its
//! reasoning kept. A great many files carry the sequencer's advertisement in the lyric track — a
//! studio name, a telephone number, a web address, a row of asterisks — or the publisher's notice,
//! and a player draws it over the falling notes as if it were a line of the song.
//!
//! Two questions, of different weight, as in KaraokeMachine:
//!
//! - [`is_only_a_legal_notice`]: whether a line may be thrown away **anywhere** in a song. The
//!   tightest test, since being wrong loses a verse.
//! - [`looks_like_a_banner`]: whether a line at either **end** of the words is a banner rather than
//!   a line of the song. KaraokeMachine asks it of the leading lines only, for a preview; here it
//!   trims both ends of what is drawn (see the `lyrics` module).
//!
//! "The corpus" in the comments is KaraokeMachine's survey of real files, whose counts are kept
//! as the reasons the rules are as they are.

/// Folds text to a comparison key: lower case, no accents, punctuation as a single space.
///
/// KaraokeMachine's `text::fold`, cut to what the rules below need: they compare words, so
/// `(Intro)`, `{Words}` and `[ VOCALS ]` all arrive as the bare word, and `produções` matches
/// `producoes`.
pub(crate) fn fold(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut last_was_space = true;
    for ch in value
        .chars()
        .flat_map(fold_char)
        .filter(|ch| !INDEX_DROPS.contains(ch))
    {
        if ch.is_alphanumeric() {
            out.push(ch);
            last_was_space = false;
        } else if !last_was_space {
            out.push(' ');
            last_was_space = true;
        }
    }
    out.trim_end().to_owned()
}

/// The combining accents folding drops, so a decomposed accent (`A` and U+0301, as macOS writes
/// `Á`) folds as a precomposed one does. KaraokeMachine measured the list against SQLite's
/// `unicode61 remove_diacritics 2`, which its search index uses.
const INDEX_DROPS: [char; 25] = [
    '\u{300}', '\u{301}', '\u{302}', '\u{303}', '\u{304}', '\u{306}', '\u{307}', '\u{308}',
    '\u{309}', '\u{30A}', '\u{30B}', '\u{30C}', '\u{30F}', '\u{311}', '\u{31B}', '\u{323}',
    '\u{324}', '\u{325}', '\u{326}', '\u{327}', '\u{328}', '\u{32D}', '\u{32E}', '\u{330}',
    '\u{331}',
];

/// Folds one character to its unaccented, lower-case form.
///
/// **Both cases are listed rather than lower-casing first**, because `İ`'s lower case is two
/// characters — an `i` and a combining dot — and the dot is not alphanumeric, so [`fold`] would cut
/// `İstanbul` into two words.
///
/// KaraokeMachine generated it from SQLite's `unicode61 remove_diacritics 2` over U+00C0–U+024F.
fn fold_char(ch: char) -> impl Iterator<Item = char> {
    let folded = match ch {
        'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' | 'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'Ā' | 'ā' | 'Ă'
        | 'ă' | 'Ą' | 'ą' | 'Ǎ' | 'ǎ' | 'Ǟ' | 'ǟ' | 'Ǻ' | 'ǻ' | 'Ȁ' | 'ȁ' | 'Ȃ' | 'ȃ' | 'Ȧ'
        | 'ȧ' => 'a',
        'Ç' | 'ç' | 'Ć' | 'ć' | 'Ĉ' | 'ĉ' | 'Ċ' | 'ċ' | 'Č' | 'č' => 'c',
        'Ď' | 'ď' => 'd',
        'È' | 'É' | 'Ê' | 'Ë' | 'è' | 'é' | 'ê' | 'ë' | 'Ē' | 'ē' | 'Ĕ' | 'ĕ' | 'Ė' | 'ė' | 'Ę'
        | 'ę' | 'Ě' | 'ě' | 'Ȅ' | 'ȅ' | 'Ȇ' | 'ȇ' | 'Ȩ' | 'ȩ' => 'e',
        'Ĝ' | 'ĝ' | 'Ğ' | 'ğ' | 'Ġ' | 'ġ' | 'Ģ' | 'ģ' | 'Ǧ' | 'ǧ' | 'Ǵ' | 'ǵ' => 'g',
        'Ĥ' | 'ĥ' | 'Ȟ' | 'ȟ' => 'h',
        'Ì' | 'Í' | 'Î' | 'Ï' | 'ì' | 'í' | 'î' | 'ï' | 'Ĩ' | 'ĩ' | 'Ī' | 'ī' | 'Ĭ' | 'ĭ' | 'Į'
        | 'į' | 'İ' | 'Ǐ' | 'ǐ' | 'Ȉ' | 'ȉ' | 'Ȋ' | 'ȋ' => 'i',
        'Ĵ' | 'ĵ' | 'ǰ' => 'j',
        'Ķ' | 'ķ' | 'Ǩ' | 'ǩ' => 'k',
        'Ĺ' | 'ĺ' | 'Ļ' | 'ļ' | 'Ľ' | 'ľ' => 'l',
        'Ñ' | 'ñ' | 'Ń' | 'ń' | 'Ņ' | 'ņ' | 'Ň' | 'ň' | 'Ǹ' | 'ǹ' => 'n',
        'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'Ō' | 'ō' | 'Ŏ' | 'ŏ' | 'Ő'
        | 'ő' | 'Ơ' | 'ơ' | 'Ǒ' | 'ǒ' | 'Ǫ' | 'ǫ' | 'Ǭ' | 'ǭ' | 'Ȍ' | 'ȍ' | 'Ȏ' | 'ȏ' | 'Ȫ'
        | 'ȫ' | 'Ȭ' | 'ȭ' | 'Ȯ' | 'ȯ' | 'Ȱ' | 'ȱ' => 'o',
        'Ŕ' | 'ŕ' | 'Ŗ' | 'ŗ' | 'Ř' | 'ř' | 'Ȑ' | 'ȑ' | 'Ȓ' | 'ȓ' => 'r',
        'Ś' | 'ś' | 'Ŝ' | 'ŝ' | 'Ş' | 'ş' | 'Š' | 'š' | 'ſ' | 'Ș' | 'ș' => 's',
        'Ţ' | 'ţ' | 'Ť' | 'ť' | 'Ț' | 'ț' => 't',
        'Ù' | 'Ú' | 'Û' | 'Ü' | 'ù' | 'ú' | 'û' | 'ü' | 'Ũ' | 'ũ' | 'Ū' | 'ū' | 'Ŭ' | 'ŭ' | 'Ů'
        | 'ů' | 'Ű' | 'ű' | 'Ų' | 'ų' | 'Ư' | 'ư' | 'Ǔ' | 'ǔ' | 'Ǖ' | 'ǖ' | 'Ǘ' | 'ǘ' | 'Ǚ'
        | 'ǚ' | 'Ǜ' | 'ǜ' | 'Ȕ' | 'ȕ' | 'Ȗ' | 'ȗ' => 'u',
        'Ŵ' | 'ŵ' => 'w',
        'Ý' | 'ý' | 'ÿ' | 'Ŷ' | 'ŷ' | 'Ÿ' | 'Ȳ' | 'ȳ' => 'y',
        'Ź' | 'ź' | 'Ż' | 'ż' | 'Ž' | 'ž' => 'z',
        other => other,
    };
    folded.to_lowercase()
}

/// Whether a line reads as a producer's or arranger's credit.
///
/// KaraokeMachine asks it of a Soft Karaoke `@T` line too, to keep a credit from becoming the title.
fn looks_like_a_credit(value: &str) -> bool {
    const PHRASES: [&str; 16] = [
        "karaoke by",
        "kar by",
        "midi by",
        "sequenced by",
        "sequence by",
        "arranged by",
        "transcribed by",
        "created by",
        "produced by",
        "www.",
        // `by:` with a colon is a credit's punctuation and not a sentence's -- `exclusive by: tomson`
        // opens 88 files in the corpus and matched none of the phrases above, because the verb in
        // front of it is not one anybody could enumerate.
        "by:",
        // The same constructions in the two languages half this corpus is in. Spanish and Portuguese
        // put the credit after `por`, so an English-only list missed them entirely: `Trabajo
        // realizado por` and `Editado por "GLOMAR"` between them open 223 files.
        "realizado por",
        "editado por",
        "produzido por",
        "gravado por",
        "arranjo de",
    ];
    // `karaok` covers karaoke, karaokê and karaoké. A song is very unlikely to be *called* that,
    // while producers put it in their own name constantly -- so on this corpus the word alone is a
    // reliable signal, and it was worth adding: without it a studio name became the title.
    const WORDS: [&str; 2] = ["karaok", "sequenc"];

    let lower = value.to_lowercase();
    PHRASES.iter().any(|phrase| lower.contains(phrase))
        || WORDS.iter().any(|word| lower.contains(word))
}

/// The publisher's notice, as marks a line may contain.
///
/// **`rights reserved` and `rights secured` are deliberately not anchored to `all`**, and
/// `transmission of any kind` is here because it is a *continuation*: several hundred files open
/// with `ALL rights reserved. Not for broadcast or` and wrap the sentence onto the next line, so
/// catching only the first line let the second through as the preview. 97 files in 30,000.
const LEGAL: [&str; 10] = [
    "©",
    "(c)",
    "copyright",
    "rights reserved",
    "rights secured",
    "todos os direitos",
    "not for broadcast",
    "transmission of any kind",
    "do not duplicate",
    "not for rental",
];

/// Whether a line is a publisher's notice and nothing else.
///
/// **The narrower of the two questions.** [`looks_like_a_banner`] asks whether a line at an end of
/// the words is worth showing, where being wrong costs one line; this one asks whether a line may
/// be thrown away entirely, anywhere in a song, which is the wider consequence and so has to be
/// the tighter test.
///
/// So it is not [`LEGAL`] as a `contains`. A mark has to be there, and then **every word of the
/// line has to be a word a notice is made of**: the marks themselves, the words that join them in
/// the notices this corpus carries, and a year. `Copyright 1994 Some Publisher` keeps a publisher,
/// so it stays a banner and is not this; `DO NOT DUPLICATE. NOT FOR RENTAL.` keeps nothing, and
/// nobody sings it.
///
/// **Word by word and never by substring**, because taking `or` out of `world` is how a rule like
/// this quietly eats a verse. The joining words are only ever reached on a line that already holds
/// a mark, so `and` on its own is still a lyric.
///
/// **The mark is looked for in the lower-cased line rather than the folded one.** Folding maps
/// punctuation to spaces, so `©` folds to nothing at all and `(c)` to a bare `c` — and a `contains`
/// against an empty string is true of every line there has ever been.
#[must_use]
pub fn is_only_a_legal_notice(line: &str) -> bool {
    let lower = line.trim().to_lowercase();
    if lower.is_empty() {
        return false;
    }
    if !LEGAL.iter().any(|mark| lower.contains(mark)) {
        return false;
    }

    let folded = fold(line);
    let mut allowed: Vec<&str> = Vec::new();
    let marks: Vec<String> = LEGAL.iter().map(|mark| fold(mark)).collect();
    for mark in &marks {
        allowed.extend(mark.split(' ').filter(|word| !word.is_empty()));
    }
    // What joins the marks in the notices the corpus actually carries, and nothing beyond them.
    // `reservados` is the Portuguese notice's own adjective, which `todos os direitos` stops short
    // of; the rest are the connectives of the English one.
    allowed.extend([
        "all",
        "international",
        "not",
        "for",
        "of",
        "any",
        "kind",
        "or",
        "and",
        "no",
        "reservados",
        "reservadas",
    ]);

    folded
        .split(' ')
        .filter(|word| !word.is_empty())
        .all(|word| allowed.contains(&word) || is_a_year(word))
}

/// Whether a word is a four-digit year, which is part of a notice and not a word of a song.
///
/// Bounded to `19xx` and `20xx` rather than any four digits, so `TUNE 1000 CORP.` still keeps a
/// number the notice cannot account for.
fn is_a_year(word: &str) -> bool {
    word.len() == 4
        && word.chars().all(|c| c.is_ascii_digit())
        && (word.starts_with("19") || word.starts_with("20"))
}

/// Whether a line of *lyrics* is a banner rather than something anybody sings.
///
/// A great many karaoke files open with the sequencer's own advertisement — a studio name, a
/// telephone number, a web address, a row of asterisks — before the words start, and many close
/// with it. The `@`-prefixed Soft Karaoke header never reaches the words, but the same text
/// arrives unfiltered in lyric events, and on a named text track it is simply typed into the words.
///
/// **Not `pm-suitability`'s credit rule, as in KaraokeMachine**: that one decides how much lyric a
/// file has, a stored number; this one decides whether a line is worth *showing*, where being
/// wrong costs one line.
///
/// The rules, in the order they are cheapest to check. Each is narrow on purpose: a false positive
/// here skips a real lyric.
///
/// * A producer credit — [`looks_like_a_credit`]'s phrase list, shared rather than restated, plus
///   the two shapes it misses because they carry no "by": `SAROBA PRODUCOES`, `Sincronizado por`.
/// * Contact details: an email address, or a web address.
/// * A copyright or licensing line, including the second half of the wrapped one the commercial
///   discs in this corpus carry.
/// * A label that leaked out of a track name: `Vocals`, `Midi`, `Words`. Exact match only.
/// * An ornament: nothing but punctuation, `****` or `-----`.
/// * A telephone number: seven or more digits, and digits at least half of what is there.
///
/// Note what is **not** here. Nothing judges the language, the capitalisation or the length: a line
/// of a song can be one word, can be shouted in capitals, and can be in any language. Everything
/// below keys on a shape that words do not have.
#[must_use]
pub fn looks_like_a_banner(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return true;
    }
    let lower = trimmed.to_lowercase();

    if looks_like_a_credit(trimmed) {
        return true;
    }

    // A web address. `www.` is already in the phrase list above; the two schemes are not, because a
    // `@T` line carrying one is rarer than a lyric track carrying one.
    if lower.contains("http://") || lower.contains("https://") {
        return true;
    }

    // An email address: an `@` whose next whitespace-delimited token is a dotted host.
    //
    // **The token, not the rest of the line** — that distinction is worth 24 files in 30,000 on its
    // own. `someone@example.com (0**19) 5550123` is the *shape* of one line in the corpus, with the
    // address redacted because it is a stranger's; an earlier version of this rule required the
    // whole remainder to be space-free, so an address with a telephone number after it was not an
    // address.
    if let Some((_, rest)) = lower.split_once('@')
        && let Some(host) = rest.split_whitespace().next()
        && host.contains('.')
        && host.len() > 3
    {
        return true;
    }

    // A copyright or licensing line. `(c)` and `©` are the marks; the phrases are the boilerplate the
    // commercial discs in this corpus actually carry, in the two languages it is actually in.
    //
    // The marks are [`LEGAL`], shared with [`is_only_a_legal_notice`] so the two cannot come to
    // disagree about what a notice is made of.
    if LEGAL.iter().any(|mark| lower.contains(mark)) {
        return true;
    }

    // A label rather than a line: a track name or a section marker that reached the lyric stream.
    // **Exact match, folded**, because the risk of a substring rule here is obvious — a song can
    // certainly contain the word "words". Nobody sings a line that is only the word "Vocals".
    //
    // Folding does the unwrapping for free: it maps punctuation to spaces and trims, so `(Intro)`,
    // `{Words}` and `[ VOCALS ]` all arrive here as the bare word.
    const LABELS: [&str; 22] = [
        "midi",
        "vocals",
        "vocal",
        "vocal line",
        "voice",
        "melody",
        "words",
        "lyrics",
        "lyric",
        "text",
        "track",
        "untitled",
        "intro",
        "outro",
        "chorus",
        "refrao",
        "instrumental",
        // A template somebody never filled in, verbatim. It is **two lines**, which is why both are
        // here: catching `song title` alone simply promoted `artist` to being the preview of the
        // same 110 files. That is the shape of most of what this list has caught — a banner is
        // usually a block, and removing its first line reveals its second.
        "song title",
        "title",
        "artist",
        "song artist",
        "performer",
    ];
    let folded = fold(trimmed);
    if LABELS.contains(&folded.as_str()) {
        return true;
    }

    // A stray single character. `a`, `w` and `{M}` open 89 files in 30,000 of the corpus and are an
    // event that escaped rather than a word. A line somebody sings is at least two characters, and
    // the budget above means a file that really is all single letters still gets a preview.
    if folded.chars().count() == 1 {
        return true;
    }

    // A line that is nothing but digits: a disc number, a track index, an identifier. Distinct from
    // the telephone rule below, which needs seven; `7444` and `4266` are four. Deliberately checked
    // before folding turns `1, 2, 3, 4` into digits and spaces — a count-in *is* a line of a song,
    // and it has separators in it where an identifier does not.
    if trimmed.chars().all(|ch| ch.is_ascii_digit()) {
        return true;
    }

    // Producer names in the shapes the phrase list above misses because they carry no "by": a
    // Brazilian studio credit is a noun, `SAROBA PRODUCOES`, and a synchronization credit is
    // `Sincronizado por KIRA`. Folded, so the accents in `produções` do not need a second entry.
    const CREDIT_WORDS: [&str; 2] = ["producoes", "sincroniz"];
    if CREDIT_WORDS.iter().any(|word| folded.contains(word)) {
        return true;
    }

    // An ornament: a separator row somebody typed to frame the credit above or below it. Judged on
    // there being no letter or digit in it at all, so a line of lyrics consisting of "..." or "!!!"
    // is the only false positive available and is not a line anybody sings.
    if !trimmed.chars().any(char::is_alphanumeric) {
        return true;
    }

    // A telephone number. Both halves are needed: the digit count alone catches a lyric about a
    // year, and the ratio alone catches "1999" on a line of its own.
    let digits = trimmed.chars().filter(char::is_ascii_digit).count();
    let solid = trimmed.chars().filter(|ch| !ch.is_whitespace()).count();
    digits >= 7 && digits * 2 >= solid
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_word_karaoke_alone_marks_a_credit() {
        for credit in [
            "Karaoke do Brasil",
            "KARAOKE VERSION 3",
            "Sequenciado por Alguem",
            "produced by Someone",
        ] {
            assert!(
                looks_like_a_credit(credit),
                "{credit:?} should read as a credit"
            );
        }
        // Ordinary titles and performer names must not be caught.
        for name in ["Trilhos Urbanos", "Caetano Veloso", "The Beatles", "Wave"] {
            assert!(!looks_like_a_credit(name), "{name:?} is not a credit");
        }
    }

    /// `is_only_a_legal_notice` answers true only for a line that is the notice and nothing else.
    ///
    /// A false positive throws a verse away, so every song line here carries a word the notice list
    /// touches.
    #[test]
    fn only_a_notice_and_nothing_else_is_only_a_notice() {
        let cases: [(&str, &[&str], bool); 3] = [
            (
                "a line that is only a publisher's notice is one",
                &[
                    "ALL rights reserved. Not for broadcast or",
                    "transmission of any kind.",
                    "DO NOT DUPLICATE. NOT FOR RENTAL.",
                    "International rights secured. All rights reserved.",
                    "Copyright 1994",
                    "(c) 1998",
                    "Todos os direitos reservados",
                ],
                true,
            ),
            (
                "a line of a song is never only a notice",
                &[
                    "100% PURE LOVE",
                    "and I have no reserved seat for you",
                    "All the rights and wrongs of loving you",
                    "Do not duplicate my heart tonight and leave",
                    "copyright my soul, she said, and laughed",
                    "or",
                    "and",
                    "no",
                ],
                false,
            ),
            // `looks_like_a_banner` answers true for an empty line because a preview may skip one.
            // Dropping every blank line from a timeline would close up the gaps a song has.
            ("nothing at all is not a notice", &["", "   ", "\t"], false),
        ];
        for (name, lines, want) in cases {
            for line in lines {
                assert_eq!(is_only_a_legal_notice(line), want, "{name}: {line:?}");
            }
        }
    }

    #[test]
    fn a_notice_that_names_somebody_is_a_banner_and_not_only_a_notice() {
        // The distinction the whole rule turns on: a publisher is something, so the line is not
        // *only* the notice and is not thrown away. `looks_like_a_banner` still keeps it out of a
        // preview, which is the lighter consequence.
        for line in [
            "Copyright 1994 Some Publisher",
            "All rights reserved, TUNE 1000 CORP.",
            "Copyright Clubhouse Productions, All Rights Reserved",
        ] {
            assert!(!is_only_a_legal_notice(line), "{line:?} names somebody");
            assert!(looks_like_a_banner(line), "{line:?} is still a banner");
        }
    }

    #[test]
    fn a_sequencers_advertisement_is_not_a_line_of_the_song() {
        for banner in [
            // Producer credits, through the shared phrase list.
            "Karaoke do Brasil - Familia Ribeiro - 2000",
            "Sequenced by Terry.J",
            "MIDI by Paul Malcolm",
            // Contact details. Both shapes are all over the corpus's own fixtures.
            "http://www.example.com/someone/karaoke.html",
            "someone@example.com.br",
            "Visit us at https://example.test/kar",
            // Copyright, in both the languages this corpus is actually in.
            "Copyright 1998 Paul Malcolm",
            "© 2000 Editora Zardo Ltda.",
            "(c) 1999 Someone",
            "Todos os direitos reservados",
            // The wrapped commercial-disc notice, both halves. Only the first matched until the
            // corpus showed 97 files whose *preview* was the second.
            "ALL rights reserved. Not for broadcast or",
            "transmission of any kind.",
            "DO NOT DUPLICATE. NOT FOR RENTAL.",
            "International Rights Secured.",
            // An address with a telephone number after it — the case that showed the host had to be
            // the next token rather than the rest of the line.
            "someone@example.com (0**19) 5550123",
            // Credits with no "by" in them.
            "SAROBA PRODUCOES 34 3212 9158",
            "Adriano Produções",
            "Sincronizado por KIRA",
            // A track name or a section marker that reached the lyric stream. The brackets need no
            // rule of their own: folding maps them to spaces and trims.
            "Vocals",
            "Midi",
            "{Words}",
            "(Intro)",
            "[ VOCALS ]",
            // A stray event, and an identifier. Both are common enough in the corpus to be worth a
            // rule: 89 and 41 files in 30,000.
            "a",
            "{M}",
            "7444",
            // The whole-corpus run's own findings: a credit in the other two languages, a credit
            // whose verb nobody could enumerate, an unfilled placeholder, and a track label with the
            // trailing padding a fixed-width text event leaves behind.
            "Trabajo realizado por",
            "Editado por \"GLOMAR\"",
            "exclusive by: tomson",
            // Both lines of the unfilled template, which is the point: catching only the first
            // promoted the second to being the preview of the same 110 files.
            "song title",
            "artist",
            "Vocal-Line                    ",
            // Ornaments framing the credit above or below them.
            "****************",
            "- - - - - - - -",
            "================",
            // A telephone number, which is what "0**17 3463-1150" in the corpus actually is.
            "0**17 3463-1150",
            "(011) 5555-1234",
            // Blank lines, so a caller skipping banners does not have to check twice.
            "",
            "   ",
        ] {
            assert!(
                looks_like_a_banner(banner),
                "{banner:?} should read as a banner"
            );
        }

        // Real lyric lines, including the ones each rule could plausibly over-reach on.
        for line in [
            "Tempo perdido",
            "E que tudo mais vá pro inferno",
            "Hello darkness my old friend",
            // The digit rules, at the edges. A year is four digits; a date is six but is more than
            // half letters; "1234567" is seven and nothing else, and would be caught -- which is
            // why no test asserts a lyric of bare digits survives, because there is not one.
            "1999 was the year",
            "In the summer of 69",
            "Vinte e um de abril de 1792",
            // Capitals are not a signal: plenty of files shout.
            "NÃO CHORE MAIS",
            // A single word, and a line ending in punctuation.
            "Wave",
            "Oh!",
            // The label rule is exact-match for exactly this reason.
            "Words of love",
            "Track of my tears",
            "Say the words and I'll be there",
            // A count-in is a line of a song, and is what the digit rule checks *before* folding:
            // an identifier has no separators in it and this does.
            "1, 2, 3, 4",
            // Two characters is a line; one is a stray event.
            "Oh",
            // `por` and `by` in the middle of a sentence are ordinary words. Only the credit
            // constructions above are caught, and `by:` needs its colon.
            "Passei por aqui ontem",
            "Stand by me",
            "The title of this song is love",
            "The artist formerly known as",
            // An `@` that is not an email, which is why the host is checked rather than the sign.
            "meet me @ the corner",
        ] {
            assert!(!looks_like_a_banner(line), "{line:?} is a line of a song");
        }
    }
}
