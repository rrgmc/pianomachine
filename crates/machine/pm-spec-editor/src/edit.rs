//! The parts editor's operations that need more than a field changed: splitting, merging, adding
//! and re-suggesting parts.
//!
//! Renaming a part, changing its program and editing its selectors one by one are done on the page
//! and sent back as the whole song; these are the ones that work out new selectors.

use pm_pkg::spec::suggested_parts;
use pm_pkg::{PartRecord, SelectorRecord, SongEntry};
use pm_song::{NO_PART, Part, Parts, Song};
use serde::Deserialize;

/// An operation on a song's parts, as the page sends it.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum PartOp {
    /// Split a part at a key: the notes below `key` and those from it up.
    SplitKey {
        /// The part, by position.
        part: usize,
        /// The lowest key of the upper half.
        key: u8,
    },
    /// Split a part at a moment: the notes starting before `ms` and those from it on.
    SplitTime {
        /// The part, by position.
        part: usize,
        /// Milliseconds from the start.
        ms: u64,
    },
    /// Split a part into one per track its notes come from.
    SplitTrack {
        /// The part, by position.
        part: usize,
    },
    /// Move `from`'s selectors into `into`, and remove `from`.
    Merge {
        /// The part that stays.
        into: usize,
        /// The part merged into it.
        from: usize,
    },
    /// Remove a part.
    Delete {
        /// The part, by position.
        part: usize,
    },
    /// Add a part selecting a whole channel.
    Add {
        /// The channel, 0–15.
        channel: u8,
    },
    /// Replace every part with the suggested ones.
    Resuggest,
}

/// Applies `op` to `entry`'s parts. `song` is the song with the entry's fixes applied (on the
/// file's own keys). Returns why, if it cannot be done.
pub fn apply(entry: &mut SongEntry, song: &Song, op: &PartOp) -> Result<(), String> {
    let parts = &mut entry.parts;
    let check = |i: usize| {
        if i < parts.len() {
            Ok(i)
        } else {
            Err(format!("there is no part {}", i + 1))
        }
    };
    match *op {
        PartOp::SplitKey { part, key } => {
            let i = check(part)?;
            if key == 0 || key > 127 {
                return Err("split at a key from 1 to 127".to_owned());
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
            replace(
                parts,
                i,
                low,
                high,
                &format!("{name} low"),
                &format!("{name} high"),
            )
        }
        PartOp::SplitTime { part, ms } => {
            let i = check(part)?;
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
                &format!("{name} to {at}"),
                &format!("{name} from {at}"),
            )
        }
        PartOp::SplitTrack { part } => {
            let i = check(part)?;
            let tracks = tracks_of(song, parts, i);
            if tracks.len() < 2 {
                return Err(format!(
                    "part \"{}\" plays on one track only; there is nothing to split",
                    parts[i].name
                ));
            }
            let original = parts.remove(i);
            for (n, &track) in tracks.iter().enumerate() {
                let selectors = original
                    .selectors
                    .iter()
                    .filter(|s| s.track.is_none_or(|t| t == track))
                    .map(|s| SelectorRecord {
                        track: Some(track),
                        ..*s
                    })
                    .collect();
                parts.insert(
                    i + n,
                    PartRecord {
                        name: format!("{} track {track}", original.name),
                        program: original.program,
                        selectors,
                    },
                );
            }
            Ok(())
        }
        PartOp::Merge { into, from } => {
            let (into, from) = (check(into)?, check(from)?);
            if into == from {
                return Err("a part cannot be merged with itself".to_owned());
            }
            let moved = parts[from].selectors.clone();
            for s in moved {
                if !parts[into].selectors.contains(&s) {
                    parts[into].selectors.push(s);
                }
            }
            parts.remove(from);
            Ok(())
        }
        PartOp::Delete { part } => {
            let i = check(part)?;
            parts.remove(i);
            Ok(())
        }
        PartOp::Add { channel } => {
            if channel > 15 {
                return Err("channels are 0-15".to_owned());
            }
            let program = song
                .events
                .iter()
                .find(|e| e.channel == channel && e.command == 0xC0)
                .map(|e| e.data1);
            let drums = song.is_drums(channel);
            let name = match (drums, program) {
                (true, _) => "Drums".to_owned(),
                (_, Some(p)) => pm_song::GM_PROGRAMS[usize::from(p & 0x7F)].to_owned(),
                (_, None) => format!("Channel {channel}"),
            };
            parts.push(PartRecord {
                name,
                program: (!drums).then_some(program.unwrap_or(0)),
                selectors: vec![SelectorRecord {
                    channel,
                    track: None,
                    keys: None,
                    time_ms: None,
                }],
            });
            Ok(())
        }
        PartOp::Resuggest => {
            *parts = suggested_parts(song);
            Ok(())
        }
    }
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
) -> Result<(), String> {
    if first.is_empty() || second.is_empty() {
        return Err(format!(
            "part \"{}\" has nothing on one side of that point",
            parts[i].name
        ));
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

/// `m:ss`, or `m:ss.mmm` when not on a whole second.
fn clock(ms: u64) -> String {
    let (s, rest) = (ms / 1000, ms % 1000);
    if rest == 0 {
        format!("{}:{:02}", s / 60, s % 60)
    } else {
        format!("{}:{:02}.{rest:03}", s / 60, s % 60)
    }
}
