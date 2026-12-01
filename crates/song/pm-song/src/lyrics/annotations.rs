//! Notation in the lyric stream that is not words: key signatures, chord marks, harmonica tabs.
//!
//! Copied from KaraokeMachine's `km-song` (`karaoke.rs`), with its reasoning kept. Each is the
//! habit of one kind of writer, so a file is read once for its [`Dialect`] before any event is
//! dropped, and a key annotation is taken only before the first word.
//!
//! "The corpus" in the comments is KaraokeMachine's survey of real files.

use std::collections::BTreeMap;

use super::{Kind, split_marks};

/// What an annotation begins with, in a file that writes them this way.
pub(super) const ANNOTATION_MARK: char = '%';

/// What a line begins with, in a file that marks its lines this way.
pub(super) const LINE_MARK: char = '<';

/// Whether a payload opens with `mark`.
///
/// **Control characters are skipped rather than trimmed**, so this reaches the same verdict on the
/// raw payload and on the cleaned body -- which is what lets the whole-file measurement and the
/// per-event test share one rule instead of agreeing by luck: a fixed-length field pads its
/// payload with them.
pub(super) fn opens_with(text: &str, mark: char) -> bool {
    text.chars()
        .find(|ch| !ch.is_control())
        .is_some_and(|ch| ch == mark)
}

/// How many events a file must have before its habits are read as habits.
///
/// Below this a share says nothing: three events that all begin with `<` is as likely to be a song
/// quoting an arrow as a file marking its lines.
const MIN_JUDGED_EVENTS: usize = 16;

/// What share of a file's events must be marked before the mark is read as one.
///
/// A file writing this way spends most of its events on annotations -- 92 of 138 in one sample and
/// 145 of 187 in another, two thirds and three quarters. A file that merely contains a percent sign
/// is nowhere near: one `%` among two hundred words is half of one percent. Anywhere in that gap
/// does the same work, and a quarter is the round number in it.
const ANNOTATION_SHARE_PERCENT: usize = 25;

/// What share of the unmarked events must begin with `<` before `<` is read as a line mark.
///
/// High, because a file either marks its lines or it does not: one that marks nine tenths of them
/// and leaves the rest bare is likelier to be a file whose words start with a bracket.
const ANGLE_SHARE_PERCENT: usize = 90;

/// What share of a file's events must stack a harmonica tab and a word before every tab in the file
/// is read as one.
///
/// Low, because the evidence is specific and the files that carry it are uneven. A play-along often
/// tabs only the choruses, and spends its solos on bare tabs, which count for nothing here: a bare
/// number is also a count-in or a telephone number split into groups. Sampled harp files stack a
/// tab over anywhere from 9% to nearly all of their events, and no event in 21,064 files sampled
/// across the rest of the corpus stacks one at all.
const TAB_SHARE_PERCENT: usize = 5;

/// Whether one row of an event is a harmonica tab: a hole number, drawn with `-`, bent with `b` or
/// `'`, overblown with `o`.
///
/// `6`, `-6`, `+4`, `6b`, `-3''` and a doubled `--7` are tabs. `10a`, `Do` and `100%` are not.
fn is_harmonica_tab(row: &str) -> bool {
    let row = row.trim_matches(|ch: char| ch.is_control() || ch.is_whitespace());
    let rest = row.trim_start_matches(['-', '+']);
    if row.len() - rest.len() > 2 {
        return false;
    }
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    let suffix = &rest[digits..];
    (1..=2).contains(&digits)
        && suffix.len() <= 3
        && suffix.chars().all(|ch| matches!(ch, 'b' | '\'' | 'o'))
}

/// Whether an event stacks a harmonica tab on one row and a word on another.
///
/// The word is what makes it evidence. `26\r` is a group of a telephone number with a line break
/// after it, and `1\n` is a count-in, and both are a tab-shaped row beside an empty one.
fn stacks_a_tab(text: &str) -> bool {
    let rows = || text.split(['\n', '\r']);
    rows().any(is_harmonica_tab)
        && rows().any(|row| !is_harmonica_tab(row) && row.chars().any(char::is_alphabetic))
}

/// What share of a track's lyric events must be tabs before the track is read as a tab track.
///
/// High, because the rule drops the whole track. A sampled play-along keeps its words on one track
/// and a tab for each note on two others, and those two hold nothing else at all.
const TAB_TRACK_SHARE_PERCENT: usize = 90;

/// The tracks whose lyric events are harmonica tabs, in a file whose words are on another track.
///
/// **Only beside a track of words.** A file whose only lyrics are tabs is an instrumental written
/// for the harmonica, and taking its one track away leaves nothing to decide about; a track of bare
/// numbers next to the words is a second line of notation, and nobody sings it. A telephone number
/// split into groups sits on the same track as the credit it belongs to, so it never makes a track
/// of its own.
pub(super) fn harmonica_tab_tracks(decoded: &[(usize, u64, Kind, String)]) -> Vec<usize> {
    // Per track: events with anything in them, and how many of those are tabs and nothing else.
    let mut tracks: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
    for (track, _, kind, text) in decoded {
        if *kind != Kind::Lyric || text.chars().all(|ch| ch.is_control() || ch.is_whitespace()) {
            continue;
        }
        let counts = tracks.entry(*track).or_default();
        counts.0 += 1;
        let blank = |row: &str| row.chars().all(|ch| ch.is_control() || ch.is_whitespace());
        if text
            .split(['\n', '\r'])
            .all(|row| blank(row) || is_harmonica_tab(row))
        {
            counts.1 += 1;
        }
    }
    let is_tab_track = |&(events, tabs): &(usize, usize)| {
        events >= MIN_JUDGED_EVENTS && tabs * 100 / events >= TAB_TRACK_SHARE_PERCENT
    };
    if !tracks.values().any(|counts| !is_tab_track(counts)) {
        return Vec::new();
    }
    tracks
        .iter()
        .filter(|(_, counts)| is_tab_track(counts))
        .map(|(track, _)| *track)
        .collect()
}

/// The rows of an event that are not harmonica tabs, run together.
///
/// **In a file written this way a newline divides rows, and never ends a line.** The rows are a tab,
/// the syllable under it, and sometimes a second tab under that; an event of two empty rows sits in
/// the middle of a word as readily as between two phrases. So the lines are left to be inferred, as
/// in any file that marks none.
pub(super) fn without_tabs(text: &str) -> String {
    text.split(['\n', '\r'])
        .filter(|row| !is_harmonica_tab(row))
        .collect()
}

/// The major keys and how many accidentals each one's signature carries, sharps then flats.
///
/// `C` is in neither list because it carries none: `C=` is written with nothing after the sign.
const SHARP_KEYS: [&str; 7] = ["G", "D", "A", "E", "B", "F#", "C#"];
const FLAT_KEYS: [&str; 7] = ["F", "Bb", "Eb", "Ab", "Db", "Gb", "Cb"];

/// Whether one token is a key signature written as `<key>=<accidentals>`: `G=#`, `B=#####`,
/// `Eb=$$$`, `C=`.
///
/// One sequencer's files open their lyrics this way, and a flat is a `$` there; a `b` is taken too.
/// **The count has to be the key's**, which is what keeps the rule off anything else: five sharps
/// only after `B`, three flats only after `Eb`. Nothing sung is spelled like that by accident.
fn is_key_signature(token: &str) -> bool {
    let Some((key, accidentals)) = token.split_once('=') else {
        return false;
    };
    let count = accidentals.chars().count();
    if key == "C" {
        return count == 0;
    }
    let position = |keys: &[&str]| keys.iter().position(|k| *k == key).map(|at| at + 1);
    if let Some(sharps) = position(&SHARP_KEYS) {
        return count == sharps && accidentals.chars().all(|ch| ch == '#');
    }
    if let Some(flats) = position(&FLAT_KEYS) {
        return count == flats && accidentals.chars().all(|ch| matches!(ch, '$' | 'b'));
    }
    false
}

/// A run of accidentals on its own, `####` or `$$$$`: the tail of a key annotation that its writer
/// carried over into the next event.
pub(super) fn is_accidental_run(token: &str) -> bool {
    !token.is_empty() && token.chars().all(|ch| matches!(ch, '#' | '$'))
}

/// Whether a character separates the tokens of an annotation: whitespace, padding, or the space
/// mark.
///
/// Judged before [`super::spacing::resolve`] runs, because a mark beside a `#` is read as a stray
/// one and dropped, which glues `B=#####__C=` into one token that is no key.
fn separates_tokens(ch: char) -> bool {
    ch == '_' || ch.is_whitespace() || ch.is_control()
}

/// The tokens of an event, split on [`separates_tokens`], each with its byte offset.
pub(super) fn annotation_tokens(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.split(separates_tokens)
        .filter(|token| !token.is_empty())
        .map(move |token| (token.as_ptr() as usize - text.as_ptr() as usize, token))
}

/// Where a key annotation at the start of an event ends, if the event starts with one.
///
/// The annotation names at least one key whose signature is right, as in `B=#####__C=`. Beside the
/// keys it may hold runs of accidentals, and `Acid.` -- the abbreviation that writer heads a list of
/// accidentals with -- followed by the notes it lists: `G=#__Acid.__C#__Bb`. A note counts only
/// after `Acid.`, so the `A` that begins a line is never mistaken for one.
///
/// **The end is where the first other token starts**, because the field that holds the annotation
/// can run straight into the first word: `E=####__Db=$$$$$__O` and then `pen `.
pub(super) fn key_annotation_end(text: &str) -> Option<usize> {
    let is_note = |token: &str| {
        let mut chars = token.chars();
        matches!(chars.next(), Some('A'..='G'))
            && matches!(chars.next(), None | Some('#' | 'b' | '$'))
            && chars.next().is_none()
    };
    let mut names_a_key = false;
    let mut listing_notes = false;
    for (at, token) in annotation_tokens(text) {
        if is_key_signature(token) {
            names_a_key = true;
        } else if token.eq_ignore_ascii_case("acid.") {
            listing_notes = true;
        } else if !(is_accidental_run(token) || (listing_notes && is_note(token))) {
            return names_a_key.then_some(at);
        }
    }
    names_a_key.then_some(text.len())
}

/// What a file's lyric events say about how that file writes lyrics.
///
/// **Measured once over the events one flavor accepts, rather than per event.** Both rules turn
/// punctuation into markup, and markup is a property of the writer that made the file -- so the
/// question is what this file habitually does, not what this event happens to look like. The same
/// argument `spacing::spaces_every_syllable` is built on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Dialect {
    /// `<` at the start of an event opens a line.
    pub(super) angle_starts_lines: bool,
    /// `%` at the start of an event marks an annotation, and no part of the words.
    pub(super) annotations_are_marked: bool,
    /// Harmonica tabs are written among the words, stacked over a syllable or on a track of their
    /// own, and no tab is any part of the words.
    pub(super) harmonica_tabs: bool,
}

impl Dialect {
    /// Reads the habits of a file from the text of the events one flavor accepts.
    ///
    /// **The mark is what is recognised, not what is written after it.** Both sampled files spend
    /// their marked events on chord symbols, and they spell them differently -- `%SOL` `%LA-`
    /// `%FA7+` in Latin note names, `%Bm7` `%F#m7` `%A7+/D` in English ones, with slash chords and
    /// accidentals. A test for the notation would have read one file and not the other, where the
    /// structure is identical in both: an event either opens a line or is marked, and nothing else
    /// appears at all.
    #[must_use]
    pub(super) fn of<'a>(texts: impl IntoIterator<Item = &'a str>) -> Self {
        let mut judged = 0usize;
        let mut marked = 0usize;
        let mut opened = 0usize;
        let mut tabbed = 0usize;
        for text in texts {
            // **Measured past the ordinary marks, because a writer may hang one on either end.** A
            // file that closes its lines on the annotation sends `/%LA-`, and a measurement reading
            // the raw payload would count that as neither and talk itself out of a habit the file
            // plainly has. The marks are read here with the dialect *off*, which is what leaves `<`
            // in place to be counted -- it is the thing being decided.
            let (_, body, _) = split_marks(text, Self::default());
            if body.chars().all(|ch| ch.is_control() || ch.is_whitespace()) {
                continue;
            }
            judged += 1;
            // The raw payload, because the rows are divided by the same newlines the break reading
            // takes off either end: `7\n` is a tab over an empty row, not a bare `7`.
            if stacks_a_tab(text) {
                tabbed += 1;
            }
            if opens_with(body, ANNOTATION_MARK) {
                marked += 1;
            } else if opens_with(body, LINE_MARK) {
                opened += 1;
            }
        }
        if judged < MIN_JUDGED_EVENTS {
            return Self::default();
        }
        // The unmarked events are the ones that could be opening a line, so they are what that share
        // is measured against -- otherwise a file three quarters full of annotations could never
        // reach a high enough proportion to be believed about its lines.
        let words = judged - marked;
        let angle_starts_lines = words > 0 && opened * 100 / words >= ANGLE_SHARE_PERCENT;
        Self {
            angle_starts_lines,
            // **A mark is only read as one in a file that also marks its lines**, which is the
            // second signal that makes dropping an event safe. Recognising the mark rather than the
            // notation is what needs it: `%` alone is a percent sign, and a file that opens every
            // line with `<` and prefixes a quarter of its events with `%` is not writing lyrics
            // that begin with a percent sign a quarter of the time. No file in the corpus sample
            // uses the one habit without the other.
            annotations_are_marked: angle_starts_lines
                && marked * 100 / judged >= ANNOTATION_SHARE_PERCENT,
            harmonica_tabs: tabbed * 100 / judged >= TAB_SHARE_PERCENT,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Break;
    use super::*;

    #[test]
    fn a_harmonica_tab_is_a_hole_and_how_it_is_played() {
        for tab in ["6", "-6", "+4", "10", "6b", "-3''", "--7", "6o", " 5 "] {
            assert!(is_harmonica_tab(tab), "{tab:?} is a tab");
        }
        for word in ["", "-", "Do", "10a", "100", "100%", "6bbbb", "---7", "b6"] {
            assert!(!is_harmonica_tab(word), "{word:?} is not a tab");
        }
    }

    /// The shapes one sequencer opens its lyrics with, and near misses that are not one.
    #[test]
    fn a_key_annotation_names_a_key_with_its_own_signature() {
        for annotation in [
            "B=#####__C= ",
            "G=# ",
            "C=",
            "Eb=$$$",
            "E=####__Db=$$$$$__",
            "G=#__Acid.__C#__Bb ",
            "G=#___Ab=$$$$ ",
            "Bb=bb",
        ] {
            assert_eq!(
                key_annotation_end(annotation),
                Some(annotation.len()),
                "{annotation:?} is a key"
            );
        }
        // The count is not the key's.
        let wrong_count = ["B=### ", "G=## ", "F=# ", "C=#"];
        // No key at all, or a word beside one.
        let no_key = ["#####", "A ", "G=# love", "x=y", ""];
        for not_one in wrong_count.into_iter().chain(no_key) {
            assert_ne!(
                key_annotation_end(not_one),
                Some(not_one.len()),
                "{not_one:?} is not a key"
            );
        }
    }

    /// The mark is read wherever the notation after it goes, which is the point of reading the
    /// mark: one sampled file spells its chords in Latin note names and another in English ones.
    #[test]
    fn the_mark_is_what_is_read_and_not_the_notation_after_it() {
        for marked in [
            "%SOL", "%LA-", "%FA7+", "%Bm7", "%F#m7", "%A7+/D", "%E4_7", "%SOL\0",
        ] {
            assert!(opens_with(marked, ANNOTATION_MARK), "{marked}");
        }
        assert!(!opens_with("100% PURE LOVE", ANNOTATION_MARK));
        assert!(!opens_with("", ANNOTATION_MARK));
    }

    /// Too few events to have a habit, and one more than too few.
    #[test]
    fn a_file_is_not_judged_until_it_has_enough_events_to_have_a_habit() {
        let events: Vec<&str> = (0..MIN_JUDGED_EVENTS)
            .map(|i| {
                if i % 2 == 0 {
                    "%SOL"
                } else {
                    "<A LINE OF WORDS"
                }
            })
            .collect();
        assert_eq!(Dialect::of(events[1..].iter().copied()), Dialect::default());
        assert_eq!(
            Dialect::of(events.iter().copied()),
            Dialect {
                angle_starts_lines: true,
                annotations_are_marked: true,
                harmonica_tabs: false,
            }
        );
    }

    /// A bracket opens a line and never closes one, unlike every other mark.
    #[test]
    fn a_bracket_is_a_leading_mark_only() {
        let reading = Dialect {
            angle_starts_lines: true,
            annotations_are_marked: true,
            harmonica_tabs: false,
        };
        assert_eq!(
            split_marks("<a line", reading),
            (Break::Line, "a line", Break::None)
        );
        assert_eq!(split_marks("<", reading), (Break::Line, "", Break::None));
        assert_eq!(
            split_marks("a line<", reading),
            (Break::None, "a line<", Break::None)
        );
        assert_eq!(
            split_marks("<a line", Dialect::default()),
            (Break::None, "<a line", Break::None)
        );
    }
}
