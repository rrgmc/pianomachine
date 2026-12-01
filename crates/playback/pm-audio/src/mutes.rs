//! Which parts are muted, shared between the UI thread and the player without locks.

use std::sync::atomic::{AtomicU64, Ordering};

/// One bit for every part number, [`pm_song::NO_PART`] included.
const WORDS: usize = 256 / 64;

/// One bit per part, set while the part is muted: its note-ons are not played. The notes in no
/// part have a bit too, [`pm_song::NO_PART`]'s, which the app sets while a part is soloed. Apart
/// from the parts, one bit per key of the drum channel, set while that drum sound is muted in
/// whatever part it is.
#[derive(Debug, Default)]
pub struct Mutes {
    bits: [AtomicU64; WORDS],
    /// The drum channel's keys, one bit each.
    drum_keys: [AtomicU64; 2],
    /// Raised on every change, so the player can tell when to silence what newly muted parts
    /// still sound.
    generation: AtomicU64,
}

impl Mutes {
    /// Whether `part` is muted; [`pm_song::NO_PART`] for the notes in no part.
    pub fn is_muted(&self, part: u8) -> bool {
        let part = usize::from(part);
        self.bits[part / 64].load(Ordering::Acquire) & (1 << (part % 64)) != 0
    }

    /// Mutes or unmutes `part`; [`pm_song::NO_PART`] for the notes in no part.
    pub fn set(&self, part: u8, muted: bool) {
        let part = usize::from(part);
        let bit = 1 << (part % 64);
        if muted {
            self.bits[part / 64].fetch_or(bit, Ordering::AcqRel);
        } else {
            self.bits[part / 64].fetch_and(!bit, Ordering::AcqRel);
        }
        self.generation.fetch_add(1, Ordering::AcqRel);
    }

    /// Whether the drum channel's `key` is muted.
    pub fn is_drum_key_muted(&self, key: u8) -> bool {
        let key = usize::from(key & 0x7F);
        self.drum_keys[key / 64].load(Ordering::Acquire) & (1 << (key % 64)) != 0
    }

    /// Mutes or unmutes the drum channel's `key`, in every part.
    pub fn set_drum_key(&self, key: u8, muted: bool) {
        let key = usize::from(key & 0x7F);
        let bit = 1 << (key % 64);
        if muted {
            self.drum_keys[key / 64].fetch_or(bit, Ordering::AcqRel);
        } else {
            self.drum_keys[key / 64].fetch_and(!bit, Ordering::AcqRel);
        }
        self.generation.fetch_add(1, Ordering::AcqRel);
    }

    /// Unmutes every part and every drum key.
    pub fn clear(&self) {
        for word in self.bits.iter().chain(&self.drum_keys) {
            word.store(0, Ordering::Release);
        }
        self.generation.fetch_add(1, Ordering::AcqRel);
    }

    /// A number that changes whenever a part is muted or unmuted.
    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Acquire)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pm_song::NO_PART;

    #[test]
    fn sets_and_clears_parts() {
        let mutes = Mutes::default();
        let before = mutes.generation();
        mutes.set(3, true);
        mutes.set(200, true);
        assert!(mutes.is_muted(3) && mutes.is_muted(200));
        assert!(!mutes.is_muted(4) && !mutes.is_muted(NO_PART));
        mutes.set(NO_PART, true);
        assert!(mutes.is_muted(NO_PART), "the notes in no part");
        mutes.set(3, false);
        assert!(!mutes.is_muted(3));
        mutes.set_drum_key(36, true);
        mutes.set_drum_key(100, true);
        assert!(mutes.is_drum_key_muted(36) && mutes.is_drum_key_muted(100));
        assert!(!mutes.is_drum_key_muted(38) && !mutes.is_muted(36));
        mutes.clear();
        assert!(!mutes.is_muted(200) && !mutes.is_muted(NO_PART));
        assert!(!mutes.is_drum_key_muted(36));
        assert!(mutes.generation() > before);
    }
}
