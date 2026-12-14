//! The keys held down on a MIDI instrument, from its messages, apart from any device: what the
//! input's callback keeps, and what the screen lights.

use std::sync::atomic::{AtomicU64, Ordering};

use pm_song::{GM_DRUM_CHANNELS, drum_part_change, is_drums};

/// Controller 120, All Sound Off.
const ALL_SOUND_OFF: u8 = 120;
/// Controller 123, All Notes Off.
const ALL_NOTES_OFF: u8 = 123;

/// The keys held on each channel of one input. The sustain pedal is not a key held: a key lights
/// while it is down, which is what the player did, whatever still sounds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldKeys {
    /// One bit per key, one word per channel.
    keys: [u128; 16],
    /// The channels that are drum parts, one bit per channel: channel 10, as General MIDI has
    /// it, until the input sends a GS "Use for Rhythm Part" SysEx or a reset.
    drums: u16,
}

impl Default for HeldKeys {
    fn default() -> Self {
        Self {
            keys: [0; 16],
            drums: GM_DRUM_CHANNELS,
        }
    }
}

impl HeldKeys {
    /// Learns from one message. Returns whether the keys held, or which of them are drums,
    /// changed.
    pub fn hear(&mut self, message: &[u8]) -> bool {
        let before = (self.keys, self.drums);
        match *message {
            [0xF0, ..] => {
                if let Some(change) = drum_part_change(message) {
                    self.drums = change.apply(self.drums);
                }
            }
            [status, key, velocity, ..] => {
                let channel = usize::from(status & 0x0F);
                let bit = 1u128 << (key & 0x7F);
                match status & 0xF0 {
                    0x90 if velocity > 0 => self.keys[channel] |= bit,
                    // A note-on with velocity 0 is a note-off.
                    0x80 | 0x90 => self.keys[channel] &= !bit,
                    0xB0 if matches!(key, ALL_SOUND_OFF | ALL_NOTES_OFF) => {
                        self.keys[channel] = 0;
                    }
                    _ => {}
                }
            }
            // System Reset.
            [0xFF] => self.keys = [0; 16],
            _ => {}
        }
        (self.keys, self.drums) != before
    }

    /// Every key held, on any channel, one bit per key.
    pub fn all(&self) -> u128 {
        self.keys.iter().fold(0, |all, keys| all | keys)
    }

    /// The keys held outside the drum channels (10, unless the input said otherwise), one bit per
    /// key: what lights piano keys.
    pub fn melodic(&self) -> u128 {
        self.on_channels(|channel| !is_drums(self.drums, channel))
    }

    /// The keys held on the drum channels, one bit per key: drum sounds, not pitches.
    pub fn drums(&self) -> u128 {
        self.on_channels(|channel| is_drums(self.drums, channel))
    }

    /// Whether `channel` (0–15) is a drum part: 10, unless the input said otherwise.
    pub fn is_drum_channel(&self, channel: u8) -> bool {
        is_drums(self.drums, channel)
    }

    fn on_channels(&self, take: impl Fn(u8) -> bool) -> u128 {
        (0..16u8)
            .zip(self.keys)
            .filter(|&(channel, _)| take(channel))
            .fold(0, |all, (_, keys)| all | keys)
    }
}

/// Controller 64, the sustain pedal.
const SUSTAIN: u8 = 64;

/// Which of an input's messages are played through (thru): note-ons and the sustain pedal while
/// thru is on, and whatever ends a note or a pedal it let through, even once thru is off, so no
/// note is left hanging when it is turned off with a key down.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ThruFilter {
    /// The keys let through and not yet released, one word per channel.
    keys: [u128; 16],
    /// The channels whose pedal was let through down, one bit per channel.
    pedals: u16,
}

impl ThruFilter {
    /// The message to play for `message`, with thru `on` or off, if any.
    pub fn pass(&mut self, on: bool, message: &[u8]) -> Option<[u8; 3]> {
        let [status, data1, data2] = *message else {
            return None;
        };
        let channel = usize::from(status & 0x0F);
        let bit = 1u128 << (data1 & 0x7F);
        let pedal = 1u16 << channel;
        let pass = match status & 0xF0 {
            0x90 if data2 > 0 => {
                if on {
                    self.keys[channel] |= bit;
                }
                on
            }
            0x80 | 0x90 => {
                let was = self.keys[channel] & bit != 0;
                self.keys[channel] &= !bit;
                was
            }
            0xB0 if data1 == SUSTAIN => {
                let was = self.pedals & pedal != 0;
                if on && data2 >= 64 {
                    self.pedals |= pedal;
                } else {
                    self.pedals &= !pedal;
                }
                on || was
            }
            _ => false,
        };
        pass.then_some([status, data1, data2])
    }

    /// Ends whatever it let through and is still down, for an input that is gone and will send
    /// no more ends: a note-off for each key, then the pedal up on each channel. Forgets them.
    pub fn release(&mut self, mut send: impl FnMut([u8; 3])) {
        for (channel, keys) in self.keys.iter_mut().enumerate() {
            for key in 0..128u8 {
                if *keys & (1u128 << key) != 0 {
                    send([0x80 | channel as u8, key, 0]);
                }
            }
            *keys = 0;
        }
        for channel in 0..16u8 {
            if self.pedals & (1 << channel) != 0 {
                send([0xB0 | channel, SUSTAIN, 0]);
            }
        }
        self.pedals = 0;
    }
}

/// The keys held, shared between the input's callback and the screen without a lock: the low
/// and high 64 keys.
#[derive(Debug, Default)]
pub(crate) struct SharedKeys([AtomicU64; 2]);

impl SharedKeys {
    pub(crate) fn store(&self, keys: u128) {
        self.0[0].store(keys as u64, Ordering::Release);
        self.0[1].store((keys >> 64) as u64, Ordering::Release);
    }

    pub(crate) fn load(&self) -> u128 {
        u128::from(self.0[0].load(Ordering::Acquire))
            | (u128::from(self.0[1].load(Ordering::Acquire)) << 64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(list: &[u8]) -> u128 {
        list.iter().fold(0, |all, key| all | (1u128 << key))
    }

    #[test]
    fn keys_light_while_held() {
        let mut held = HeldKeys::default();
        assert!(held.hear(&[0x90, 60, 100]));
        assert!(held.hear(&[0x90, 64, 1]));
        assert_eq!(held.all(), keys(&[60, 64]));
        assert!(held.hear(&[0x80, 60, 64]));
        assert!(held.hear(&[0x90, 64, 0]), "velocity 0 is a release");
        assert_eq!(held.all(), 0);
        assert!(!held.hear(&[0x80, 70, 0]), "nothing to release");
    }

    #[test]
    fn the_pedal_and_other_messages_change_nothing() {
        let mut held = HeldKeys::default();
        held.hear(&[0x90, 60, 100]);
        assert!(!held.hear(&[0xB0, 64, 127]), "sustain down");
        held.hear(&[0x80, 60, 0]);
        assert_eq!(held.all(), 0, "released under the pedal: not held");
        for message in [&[0xC0, 5][..], &[0xE0, 0, 64], &[0xD0, 90], &[0xFE], &[]] {
            assert!(!held.hear(message), "{message:?}");
        }
    }

    #[test]
    fn a_key_held_on_two_channels_lights_until_both_let_go() {
        let mut held = HeldKeys::default();
        held.hear(&[0x90, 60, 100]);
        held.hear(&[0x91, 60, 100]);
        held.hear(&[0x80, 60, 0]);
        assert_eq!(held.all(), keys(&[60]));
        held.hear(&[0x81, 60, 0]);
        assert_eq!(held.all(), 0);
    }

    #[test]
    fn the_drum_channel_is_kept_apart() {
        let mut held = HeldKeys::default();
        held.hear(&[0x90, 60, 100]);
        held.hear(&[0x99, 36, 100]);
        assert_eq!(held.melodic(), keys(&[60]));
        assert_eq!(held.drums(), keys(&[36]));
        assert_eq!(held.all(), keys(&[36, 60]));
    }

    #[test]
    fn a_gs_rhythm_part_sysex_makes_its_channel_drums() {
        let mut held = HeldKeys::default();
        // Part 11 (channel 11) to drum map 1.
        let part_11_drums = [
            0xF0, 0x41, 0x10, 0x42, 0x12, 0x40, 0x1A, 0x15, 0x01, 0x10, 0xF7,
        ];
        assert!(held.hear(&part_11_drums));
        held.hear(&[0x9A, 36, 100]);
        held.hear(&[0x90, 60, 100]);
        assert_eq!(held.drums(), keys(&[36]));
        assert_eq!(held.melodic(), keys(&[60]));
        // GM System On puts it back.
        assert!(held.hear(&[0xF0, 0x7E, 0x7F, 0x09, 0x01, 0xF7]));
        assert_eq!(held.melodic(), keys(&[36, 60]));
    }

    #[test]
    fn all_notes_off_and_reset_let_go() {
        let mut held = HeldKeys::default();
        held.hear(&[0x90, 60, 100]);
        held.hear(&[0x91, 62, 100]);
        held.hear(&[0xB0, 123, 0]);
        assert_eq!(held.all(), keys(&[62]), "only on its channel");
        held.hear(&[0xB1, 120, 0]);
        assert_eq!(held.all(), 0);
        held.hear(&[0x90, 0, 100]);
        held.hear(&[0x90, 127, 100]);
        assert_eq!(held.all(), keys(&[0, 127]));
        held.hear(&[0xFF]);
        assert_eq!(held.all(), 0);
    }

    #[test]
    fn thru_passes_notes_and_the_pedal_and_never_leaves_one_hanging() {
        let mut thru = ThruFilter::default();
        assert_eq!(thru.pass(false, &[0x90, 60, 100]), None, "off");
        assert_eq!(thru.pass(false, &[0x80, 60, 0]), None, "never let through");
        assert_eq!(thru.pass(true, &[0x90, 62, 100]), Some([0x90, 62, 100]));
        assert_eq!(thru.pass(true, &[0xB0, 64, 127]), Some([0xB0, 64, 127]));
        assert_eq!(thru.pass(true, &[0xB0, 7, 20]), None, "other controllers");
        assert_eq!(thru.pass(true, &[0xC0, 5]), None, "programs");
        // Turned off with the key and the pedal down: their ends still go through, once.
        assert_eq!(thru.pass(false, &[0x90, 62, 0]), Some([0x90, 62, 0]));
        assert_eq!(thru.pass(false, &[0x80, 62, 0]), None);
        assert_eq!(thru.pass(false, &[0xB0, 64, 0]), Some([0xB0, 64, 0]));
        assert_eq!(thru.pass(false, &[0xB0, 64, 0]), None);
    }

    #[test]
    fn release_ends_what_was_let_through() {
        let mut thru = ThruFilter::default();
        thru.pass(true, &[0x90, 62, 100]);
        thru.pass(true, &[0x93, 40, 100]);
        thru.pass(true, &[0xB3, 64, 127]);
        thru.pass(false, &[0x90, 70, 100]);
        thru.pass(true, &[0x90, 72, 100]);
        thru.pass(true, &[0x80, 72, 0]);
        let mut sent = Vec::new();
        thru.release(|bytes| sent.push(bytes));
        assert_eq!(
            sent,
            vec![[0x80, 62, 0], [0x83, 40, 0], [0xB3, 64, 0]],
            "the keys still down, then the pedal; not what was never let through or already ended"
        );
        sent.clear();
        thru.release(|bytes| sent.push(bytes));
        assert!(sent.is_empty(), "only once");
        assert_eq!(thru.pass(false, &[0x80, 62, 0]), None, "forgotten");
    }

    #[test]
    fn shared_keys_keep_all_128() {
        let shared = SharedKeys::default();
        let all = keys(&[0, 63, 64, 127]);
        shared.store(all);
        assert_eq!(shared.load(), all);
    }
}
