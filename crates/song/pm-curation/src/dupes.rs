//! Near-identical songs, as KaraokeMachine groups them: identical files are one song by
//! construction (a song's id is the hash of its bytes), and files that differ only in what does not
//! change the notes (a title, a program, a tempo meta event) share a fingerprint and are grouped,
//! the best of them shown. A group is not reviewed: it is a filter, undone by ticking *every
//! version*.

use pm_song::Song;
use sha2::{Digest, Sha256};

/// How many notes the fingerprint reads, from the start.
pub const FINGERPRINT_NOTES: usize = 128;

/// The fewest notes a song needs for a fingerprint: below it, too many unrelated songs would
/// match.
pub const MIN_NOTES: usize = 32;

/// How the songs are grouped.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GroupCounts {
    /// Groups of more than one version.
    pub groups: usize,
    /// Versions set aside behind their group's best.
    pub hidden: usize,
    /// Songs with more than one identical file.
    pub identical: usize,
}

/// The fingerprint of a song: its first notes' keys and channels, in order of start, hashed. Two
/// files sharing one play the same notes on the same channels, whatever else differs.
pub fn fingerprint(song: &Song) -> Option<String> {
    if song.notes.len() < MIN_NOTES {
        return None;
    }
    let mut first: Vec<(u64, u8, u8)> = song
        .notes
        .iter()
        .take(FINGERPRINT_NOTES * 2)
        .map(|n| (n.start_us, n.channel, n.key))
        .collect();
    first.sort_unstable();
    let mut hasher = Sha256::new();
    for (_, channel, key) in first.iter().take(FINGERPRINT_NOTES) {
        hasher.update([*channel, *key]);
    }
    let digest = hasher.finalize();
    Some(digest.iter().take(8).map(|b| format!("{b:02x}")).collect())
}
