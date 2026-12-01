//! Thinning the song's messages for a slow link, apart from any MIDI device: off unless chosen
//! (`Midi::set_thin`).
//!
//! A Bluetooth MIDI link carries fewer messages than a cable, and a busy song (runs of pitch
//! bends, a volume controller written again and again) backs up there, so its notes drag.
//! Thinning leaves out only what does not change the sound:
//!
//! * **A repeated value**: a controller or pitch bend that sets the value the channel already
//!   has. Controllers whose repeat means something always go: bank select (it applies at the next
//!   program change), data entry and its increments, the RPN and NRPN numbers, and the channel
//!   mode messages (All Sound Off and the rest).
//! * **A pitch bend replaced at once**: one for which a newer bend on the same channel is already
//!   waiting, due within [`BEND_WINDOW`]. Songs often write a bend as a run of values a tick
//!   apart; the last one is what is heard.

use std::time::Duration;

/// How soon a newer pitch bend must follow for the older one to be left out.
pub(crate) const BEND_WINDOW: Duration = Duration::from_millis(5);

/// Controller 121, Reset All Controllers.
const RESET_CONTROLLERS: u8 = 121;

/// The values each channel was last sent, to leave out repeats.
#[derive(Debug, Clone)]
pub(crate) struct Thinner {
    /// One per channel and controller; `None` while unknown.
    controllers: [[Option<u8>; 128]; 16],
    /// One per channel, the two data bytes; `None` while unknown.
    bends: [Option<[u8; 2]>; 16],
}

impl Default for Thinner {
    fn default() -> Self {
        Self {
            controllers: [[None; 128]; 16],
            bends: [None; 16],
        }
    }
}

impl Thinner {
    /// Whether a song message goes out: not when it repeats the value its channel has. Notes
    /// what it sets.
    pub(crate) fn keep(&mut self, bytes: [u8; 3]) -> bool {
        let [status, data1, data2] = bytes;
        let channel = usize::from(status & 0x0F);
        match status & 0xF0 {
            0xB0 if data1 == RESET_CONTROLLERS => {
                self.forget_channel(channel);
                true
            }
            0xB0 if always_sent(data1) => true,
            0xB0 => self.controllers[channel][usize::from(data1 & 0x7F)]
                .replace(data2)
                .is_none_or(|old| old != data2),
            0xE0 => self.bends[channel]
                .replace([data1, data2])
                .is_none_or(|old| old != [data1, data2]),
            _ => true,
        }
    }

    /// Forgets every value: after a reset or a pause, and on a port just opened, nothing is
    /// known to be set.
    pub(crate) fn forget(&mut self) {
        *self = Self::default();
    }

    fn forget_channel(&mut self, channel: usize) {
        self.controllers[channel] = [None; 128];
        self.bends[channel] = None;
    }
}

/// Whether a controller always goes, since its repeat means something.
fn always_sent(controller: u8) -> bool {
    matches!(controller, 0 | 32 | 6 | 38 | 96..=101 | 120..=127)
}

/// Whether `bytes` is a pitch bend.
pub(crate) fn is_bend(bytes: [u8; 3]) -> bool {
    bytes[0] & 0xF0 == 0xE0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repeated_controller_or_bend_is_left_out() {
        let mut thin = Thinner::default();
        assert!(thin.keep([0xB0, 7, 100]), "unknown before");
        assert!(!thin.keep([0xB0, 7, 100]), "the same again");
        assert!(thin.keep([0xB0, 7, 90]), "a new value");
        assert!(thin.keep([0xB1, 7, 90]), "another channel");
        assert!(thin.keep([0xE0, 0, 64]));
        assert!(!thin.keep([0xE0, 0, 64]));
        assert!(thin.keep([0xE0, 10, 64]));
    }

    #[test]
    fn notes_programs_and_meaningful_controllers_always_go() {
        let mut thin = Thinner::default();
        for bytes in [
            [0x90, 60, 100],
            [0x80, 60, 0],
            [0xC0, 5, 0],
            [0xB0, 0, 1],
            [0xB0, 32, 0],
            [0xB0, 6, 2],
            [0xB0, 96, 0],
            [0xB0, 101, 0],
            [0xB0, 123, 0],
        ] {
            assert!(thin.keep(bytes), "{bytes:?} once");
            assert!(thin.keep(bytes), "{bytes:?} again");
        }
    }

    #[test]
    fn reset_all_controllers_and_forgetting_make_values_unknown() {
        let mut thin = Thinner::default();
        thin.keep([0xB2, 7, 100]);
        thin.keep([0xE2, 0, 70]);
        thin.keep([0xB3, 7, 100]);
        assert!(thin.keep([0xB2, RESET_CONTROLLERS, 0]));
        assert!(thin.keep([0xB2, 7, 100]), "channel 2 forgot its volume");
        assert!(thin.keep([0xE2, 0, 70]), "and its bend");
        assert!(!thin.keep([0xB3, 7, 100]), "channel 3 did not");
        thin.forget();
        assert!(thin.keep([0xB3, 7, 100]));
    }
}
