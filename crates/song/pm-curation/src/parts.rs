//! A song's parts as a curator edits them on its page: the operations, and what is wrong with a
//! set of parts.
//!
//! The operations are the Spec Editor's (`edit.rs`), moved here when its per-song editing moved to
//! the Package Builder: the ones that work out new selectors (split by key, time or track, merge,
//! add a channel, re-suggest) and the ones that change a field (rename, instrument, one selector).
//! Every one works on the parts as the manifest records them, against the song with its fixes
//! applied, on the file's own keys, as a package will match them.
//!
//! What they say is said in the page's language: the reasons an operation is refused, the problems
//! of a set of parts, and the names a split gives the two halves, which are data once made.

use pm_pkg::spec::suggested_parts;
use pm_pkg::{PartRecord, SelectorRecord};
use pm_song::{CHANNELS, GM_PROGRAMS, NO_PART, Part, Parts, Song};
use sm_locale::Catalog;

use crate::words::Said;

/// An operation on a song's parts. Parts are named by position, from 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PartOp {
    /// Split a part at a key: the notes below `key` and those from it up.
    SplitKey {
        /// The part.
        part: usize,
        /// The lowest key of the upper half, 1–127.
        key: u8,
    },
    /// Split a part at a moment: the notes starting before `ms` and those from it on.
    SplitTime {
        /// The part.
        part: usize,
        /// Milliseconds from the start.
        ms: u64,
    },
    /// Split a part into one per track its notes come from.
    SplitTrack {
        /// The part.
        part: usize,
    },
    /// Move `from`'s selectors into `into`, and remove `from`.
    Merge {
        /// The part that stays.
        into: usize,
        /// The part merged into it.
        from: usize,
    },
    /// Remove a part; its notes go to no part.
    Delete {
        /// The part.
        part: usize,
    },
    /// Move a part one place up (`up`) or down the list.
    Move {
        /// The part.
        part: usize,
        /// Toward the top.
        up: bool,
    },
    /// Add a part selecting a whole channel, 0–15.
    Add {
        /// The channel.
        channel: u8,
    },
    /// Give a part a new name.
    Rename {
        /// The part.
        part: usize,
        /// Its name; an empty one is refused.
        name: String,
    },
    /// Set the instrument a part plays: a GM program, or `None` for percussion.
    Program {
        /// The part.
        part: usize,
        /// The program, 0–127.
        program: Option<u8>,
    },
    /// Replace one of a part's selectors.
    SetSelector {
        /// The part.
        part: usize,
        /// The selector, by position.
        index: usize,
        /// What it becomes.
        selector: SelectorRecord,
    },
    /// Add a selector for the whole of a channel to a part.
    AddSelector {
        /// The part.
        part: usize,
        /// The channel, 0–15.
        channel: u8,
    },
    /// Remove one of a part's selectors; its last one cannot be.
    RemoveSelector {
        /// The part.
        part: usize,
        /// The selector, by position.
        index: usize,
    },
    /// Replace every part with the suggested ones.
    Resuggest,
}

/// Applies `op` to `parts`. `song` is the song with its fixes applied, on the file's own keys;
/// `catalog` says the names a split makes. Answers why, when it cannot be done, and leaves `parts`
/// as they were.
pub fn apply(
    parts: &mut Vec<PartRecord>,
    song: &Song,
    op: &PartOp,
    catalog: &Catalog,
) -> Result<(), Said> {
    let check = |i: usize, parts: &[PartRecord]| {
        if i < parts.len() {
            Ok(i)
        } else {
            Err(Said::new("part-refused-no-part").with("part", i + 1))
        }
    };
    let check_channel = |channel: u8| {
        if usize::from(channel) < CHANNELS {
            Ok(channel)
        } else {
            Err(Said::new("part-refused-channel"))
        }
    };
    let named = |key: &'static str, name: &str, value: Option<String>| {
        let mut said = Said::new(key).with("name", name);
        if let Some(value) = value {
            said = said.with("value", value);
        }
        said.in_catalog(catalog)
    };
    match op {
        PartOp::SplitKey { part, key } => {
            let i = check(*part, parts)?;
            let key = *key;
            if key == 0 || key > 127 {
                return Err(Said::new("part-refused-key"));
            }
            let (low, high) = split(&parts[i], |s| {
                let [lo, hi] = s.keys.unwrap_or([0, 127]);
                let below = (lo < key).then(|| SelectorRecord {
                    keys: Some([lo, hi.min(key - 1)]),
                    ..*s
                });
                let above = (hi >= key).then(|| SelectorRecord {
                    keys: Some([lo.max(key), hi]),
                    ..*s
                });
                (below, above)
            });
            let name = parts[i].name.clone();
            let at = key_name(key);
            replace(
                parts,
                i,
                low,
                high,
                &named("part-name-below", &name, Some(at.clone())),
                &named("part-name-from-key", &name, Some(at)),
            )
        }
        PartOp::SplitTime { part, ms } => {
            let i = check(*part, parts)?;
            let ms = *ms;
            let end = song.duration_us / 1000 + 1;
            let (before, after) = split(&parts[i], |s| {
                let [from, to] = s.time_ms.unwrap_or([0, end.max(ms + 1)]);
                let before = (from < ms).then(|| SelectorRecord {
                    time_ms: Some([from, to.min(ms)]),
                    ..*s
                });
                let after = (to > ms).then(|| SelectorRecord {
                    time_ms: Some([from.max(ms), to]),
                    ..*s
                });
                (before, after)
            });
            let name = parts[i].name.clone();
            let at = clock(ms);
            replace(
                parts,
                i,
                before,
                after,
                &named("part-name-until", &name, Some(at.clone())),
                &named("part-name-from-time", &name, Some(at)),
            )
        }
        PartOp::SplitTrack { part } => {
            let i = check(*part, parts)?;
            let tracks = tracks_of(song, parts, i);
            if tracks.len() < 2 {
                return Err(Said::new("part-refused-one-track").with("name", &parts[i].name));
            }
            // Which tracks each channel plays notes on: a selector is kept for a track only where
            // its channel plays there, and needs the track only where its channel plays on others.
            let mut on: [std::collections::BTreeSet<u16>; CHANNELS] = Default::default();
            for n in &song.notes {
                on[usize::from(n.channel) % CHANNELS].insert(n.track);
            }
            let original = parts.remove(i);
            for (n, &track) in tracks.iter().enumerate() {
                let selectors = original
                    .selectors
                    .iter()
                    .filter(|s| s.track.is_none_or(|t| t == track))
                    .filter(|s| on[usize::from(s.channel) % CHANNELS].contains(&track))
                    .map(|s| SelectorRecord {
                        track: (on[usize::from(s.channel) % CHANNELS].len() > 1).then_some(track),
                        ..*s
                    })
                    .collect();
                parts.insert(
                    i + n,
                    PartRecord {
                        name: named("part-name-track", &original.name, Some(track.to_string())),
                        program: original.program,
                        selectors,
                    },
                );
            }
            Ok(())
        }
        PartOp::Merge { into, from } => {
            let (into, from) = (check(*into, parts)?, check(*from, parts)?);
            if into == from {
                return Err(Said::new("part-refused-merge-itself"));
            }
            let moved = parts[from].selectors.clone();
            for s in moved {
                if !parts[into].selectors.contains(&s) {
                    parts[into].selectors.push(s);
                }
            }
            tidy(&mut parts[into].selectors, song.duration_us / 1000);
            parts.remove(from);
            Ok(())
        }
        PartOp::Delete { part } => {
            let i = check(*part, parts)?;
            parts.remove(i);
            Ok(())
        }
        PartOp::Move { part, up } => {
            let i = check(*part, parts)?;
            let j = if *up {
                i.checked_sub(1)
            } else {
                (i + 1 < parts.len()).then_some(i + 1)
            };
            if let Some(j) = j {
                parts.swap(i, j);
            }
            Ok(())
        }
        PartOp::Add { channel } => {
            let channel = check_channel(*channel)?;
            let program = first_program(song, channel);
            // The drum channels are the song's: channel 10, and any a GS message makes one.
            let drums = song.is_drums(channel);
            let name = match (drums, program) {
                (true, _) => Said::new("part-name-drums").in_catalog(catalog),
                (_, Some(p)) => GM_PROGRAMS[usize::from(p & 0x7F)].to_owned(),
                (_, None) => Said::new("part-name-channel")
                    .with("channel", channel + 1)
                    .in_catalog(catalog),
            };
            parts.push(PartRecord {
                name,
                program: (!drums).then_some(program.unwrap_or(0)),
                selectors: vec![whole(channel)],
            });
            Ok(())
        }
        PartOp::Rename { part, name } => {
            let i = check(*part, parts)?;
            let name = name.trim();
            if name.is_empty() {
                return Err(Said::new("part-refused-no-name"));
            }
            name.clone_into(&mut parts[i].name);
            Ok(())
        }
        PartOp::Program { part, program } => {
            let i = check(*part, parts)?;
            parts[i].program = program.map(|p| p & 0x7F);
            Ok(())
        }
        PartOp::SetSelector {
            part,
            index,
            selector,
        } => {
            let i = check(*part, parts)?;
            check_channel(selector.channel)?;
            if let Some([lo, hi]) = selector.keys
                && (lo > hi || hi > 127)
            {
                return Err(Said::new("part-refused-keys"));
            }
            if let Some([from, to]) = selector.time_ms
                && from >= to
            {
                return Err(Said::new("part-refused-times"));
            }
            let slot = parts[i]
                .selectors
                .get_mut(*index)
                .ok_or_else(|| Said::new("part-refused-no-selector"))?;
            *slot = *selector;
            Ok(())
        }
        PartOp::AddSelector { part, channel } => {
            let i = check(*part, parts)?;
            let channel = check_channel(*channel)?;
            parts[i].selectors.push(whole(channel));
            Ok(())
        }
        PartOp::RemoveSelector { part, index } => {
            let i = check(*part, parts)?;
            if *index >= parts[i].selectors.len() {
                return Err(Said::new("part-refused-no-selector"));
            }
            if parts[i].selectors.len() == 1 {
                return Err(Said::new("part-refused-last-selector"));
            }
            parts[i].selectors.remove(*index);
            Ok(())
        }
        PartOp::Resuggest => {
            *parts = suggested_parts(song);
            Ok(())
        }
    }
}

/// What is wrong with a song's parts, each said for the curator: no parts at all, a selector
/// naming a channel or track the file plays nothing on, a part selecting no note, and notes two
/// parts both select (the first few named, then how many more). Empty when a package can take them.
/// `song` has its fixes applied.
pub fn problems(song: &Song, parts: &[PartRecord]) -> Vec<Said> {
    const NAMED: usize = 5;
    let mut out = Vec::new();
    if parts.is_empty() {
        out.push(Said::new("problem-no-parts"));
        return out;
    }
    let mut channels = [false; CHANNELS];
    let mut tracks = std::collections::BTreeSet::new();
    for n in &song.notes {
        channels[usize::from(n.channel) % CHANNELS] = true;
        tracks.insert(n.track);
    }
    for part in parts {
        for s in &part.selectors {
            if !channels
                .get(usize::from(s.channel))
                .copied()
                .unwrap_or(false)
            {
                out.push(
                    Said::new("problem-no-channel")
                        .with("name", &part.name)
                        .with("channel", s.channel + 1),
                );
            } else if let Some(track) = s.track
                && !tracks.contains(&track)
            {
                out.push(
                    Said::new("problem-no-track")
                        .with("name", &part.name)
                        .with("track", track),
                );
            }
        }
    }
    let records: Vec<Part> = parts.iter().map(Part::from).collect();
    let mut used = vec![false; parts.len()];
    let mut overlapping = 0usize;
    for note in &song.notes {
        let mut matching = records.iter().enumerate().filter(|(_, p)| {
            p.selectors
                .iter()
                .any(|s| s.matches(note.track, note.channel, note.key, note.start_us))
        });
        let first = matching.next();
        if let Some((i, _)) = first {
            used[i] = true;
        }
        if let (Some((_, a)), Some((_, b))) = (first, matching.next()) {
            overlapping += 1;
            if overlapping <= NAMED {
                out.push(
                    Said::new("problem-overlap")
                        .with("first", &a.name)
                        .with("second", &b.name)
                        .with("key", key_name(note.key))
                        .with("channel", note.channel + 1)
                        .with("at", clock(note.start_us / 1000)),
                );
            }
        }
    }
    if overlapping > NAMED {
        out.push(Said::new("problem-overlap-more").with("count", overlapping - NAMED));
    }
    for (part, used) in parts.iter().zip(used) {
        if !used {
            out.push(Said::new("problem-empty-part").with("name", &part.name));
        }
    }
    out
}

/// Every selector of `parts` that names a channel or track `song` plays nothing on: what stops
/// parts made for one file from being given to another.
pub fn foreign_selectors(song: &Song, parts: &[PartRecord]) -> Vec<Said> {
    problems(song, parts)
        .into_iter()
        .filter(|p| matches!(p.key, "problem-no-channel" | "problem-no-track"))
        .collect()
}

/// Joins selectors that differ only in a time range where the ranges meet or overlap, and drops
/// the range of one that then covers the whole song (`duration_ms` long): merging the two halves
/// of a split gives back the selector it was split from.
fn tidy(selectors: &mut Vec<SelectorRecord>, duration_ms: u64) {
    let mut out: Vec<SelectorRecord> = Vec::new();
    for s in selectors.drain(..) {
        let same =
            |o: &SelectorRecord| o.channel == s.channel && o.track == s.track && o.keys == s.keys;
        if out.iter().any(|o| same(o) && o.time_ms.is_none()) {
            continue;
        }
        if s.time_ms.is_none() {
            out.retain(|o| !same(o));
            out.push(s);
            continue;
        }
        out.push(s);
    }
    // Join the ranges of each group, earliest first.
    out.sort_by_key(|s| s.time_ms.map(|[from, _]| from));
    let mut joined: Vec<SelectorRecord> = Vec::new();
    for s in out {
        let Some([from, to]) = s.time_ms else {
            joined.push(s);
            continue;
        };
        let meets = joined.iter_mut().find(|o| {
            o.channel == s.channel
                && o.track == s.track
                && o.keys == s.keys
                && o.time_ms.is_some_and(|[a, b]| from <= b && a <= to)
        });
        match meets {
            Some(o) => {
                let [a, b] = o.time_ms.expect("found by its range");
                o.time_ms = Some([a.min(from), b.max(to)]);
            }
            None => joined.push(s),
        }
    }
    for s in &mut joined {
        if let Some([from, to]) = s.time_ms
            && from == 0
            && to > duration_ms
        {
            s.time_ms = None;
        }
    }
    *selectors = joined;
}

/// A selector taking every note of `channel`.
fn whole(channel: u8) -> SelectorRecord {
    SelectorRecord {
        channel,
        track: None,
        keys: None,
        time_ms: None,
    }
}

/// The program `channel` is first set to, if it ever is.
fn first_program(song: &Song, channel: u8) -> Option<u8> {
    song.events
        .iter()
        .find(|e| e.channel == channel && e.command == 0xC0)
        .map(|e| e.data1)
}

/// Splits a part's selectors in two with `cut`, which says what each selector keeps on either side.
fn split(
    part: &PartRecord,
    cut: impl Fn(&SelectorRecord) -> (Option<SelectorRecord>, Option<SelectorRecord>),
) -> (Vec<SelectorRecord>, Vec<SelectorRecord>) {
    let mut first = Vec::new();
    let mut second = Vec::new();
    for s in &part.selectors {
        let (a, b) = cut(s);
        first.extend(a);
        second.extend(b);
    }
    (first, second)
}

/// Puts the two halves of part `i` in its place, refusing a split that leaves one side empty.
fn replace(
    parts: &mut Vec<PartRecord>,
    i: usize,
    first: Vec<SelectorRecord>,
    second: Vec<SelectorRecord>,
    first_name: &str,
    second_name: &str,
) -> Result<(), Said> {
    if first.is_empty() || second.is_empty() {
        return Err(Said::new("part-refused-one-side").with("name", &parts[i].name));
    }
    let program = parts[i].program;
    parts[i] = PartRecord {
        name: first_name.to_owned(),
        program,
        selectors: first,
    };
    parts.insert(
        i + 1,
        PartRecord {
            name: second_name.to_owned(),
            program,
            selectors: second,
        },
    );
    Ok(())
}

/// The tracks part `i`'s notes come from, in order.
fn tracks_of(song: &Song, parts: &[PartRecord], i: usize) -> Vec<u16> {
    let assigned = Parts::new(song, parts.iter().map(Part::from).collect());
    let mut tracks: Vec<u16> = song
        .notes
        .iter()
        .zip(&assigned.note_part)
        .filter(|&(_, &p)| p != NO_PART && usize::from(p) == i)
        .map(|(n, _)| n.track)
        .collect();
    tracks.sort_unstable();
    tracks.dedup();
    tracks
}

/// A key's name, such as `C4` for 60 or `F#2` for 42.
#[must_use]
pub fn key_name(key: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    format!(
        "{}{}",
        NAMES[usize::from(key % 12)],
        i32::from(key / 12) - 1
    )
}

/// `m:ss`, or `m:ss.mmm` when not on a whole second.
#[must_use]
pub fn clock(ms: u64) -> String {
    let (s, rest) = (ms / 1000, ms % 1000);
    if rest == 0 {
        format!("{}:{:02}", s / 60, s % 60)
    } else {
        format!("{}:{:02}.{rest:03}", s / 60, s % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(channel: u8, time_ms: Option<[u64; 2]>) -> SelectorRecord {
        SelectorRecord {
            channel,
            track: None,
            keys: None,
            time_ms,
        }
    }

    #[test]
    fn the_halves_of_a_split_merge_back_into_one_selector() {
        let mut halves = vec![
            at(0, Some([145_032, 150_185])),
            at(0, Some([0, 145_032])),
            at(1, Some([0, 1000])),
        ];
        tidy(&mut halves, 150_184);
        assert_eq!(halves, vec![at(0, None), at(1, Some([0, 1000]))]);

        let mut apart = vec![at(2, Some([0, 1000])), at(2, Some([2000, 3000]))];
        tidy(&mut apart, 10_000);
        assert_eq!(apart.len(), 2, "ranges that do not meet stay apart");

        let mut covered = vec![at(3, Some([0, 1000])), at(3, None)];
        tidy(&mut covered, 10_000);
        assert_eq!(covered, vec![at(3, None)]);
    }

    #[test]
    fn keys_are_named_with_middle_c_as_c4() {
        assert_eq!(key_name(60), "C4");
        assert_eq!(key_name(0), "C-1");
        assert_eq!(key_name(127), "G9");
        assert_eq!(clock(83_500), "1:23.500");
    }
}
