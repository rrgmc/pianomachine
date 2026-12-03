//! The level the song is sent at: its channel volumes scaled on the way to the port.
//!
//! An external instrument plays the song at its own loudness, which the app cannot hear and
//! cannot measure. On an arranger keyboard the song's parts come out far louder than the keys
//! the person presses themselves, because the file sets each part near the top of its range
//! while the keyboard part sits wherever its mixer was left. The level is what the app can do
//! about that from its side: it owns the stream, so it can send the parts quieter.
//!
//! Only the channel volume (controller 7) is scaled. Note velocities are the playing's own
//! dynamics, and on most instruments they choose the sound as well as its loudness, so scaling
//! them would make the song play softer rather than quieter; scaling both would take the cut
//! twice over.

/// Controller 7, channel volume.
const CC_VOLUME: u8 = 7;

/// The quietest level, in percent.
pub const LEVEL_MIN: u16 = 10;

/// The level that sends the song's own volumes, in percent.
pub const LEVEL_FULL: u16 = 100;

/// How far one step moves the level, in percent.
pub const LEVEL_STEP: u16 = 10;

/// What the song's channel volumes are multiplied by on their way to the port, in percent:
/// [`LEVEL_MIN`] to [`LEVEL_FULL`], full at the start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level(u16);

impl Default for Level {
    fn default() -> Self {
        Self(LEVEL_FULL)
    }
}

impl Level {
    /// The level at `percent`, held to [`LEVEL_MIN`]–[`LEVEL_FULL`].
    pub fn new(percent: u16) -> Self {
        Self(percent.clamp(LEVEL_MIN, LEVEL_FULL))
    }

    /// The level in percent.
    pub fn percent(self) -> u16 {
        self.0
    }

    /// Whether the song goes out as it is.
    pub fn is_full(self) -> bool {
        self.0 == LEVEL_FULL
    }

    /// One step quieter or louder, stopping at the ends.
    pub fn stepped(self, up: bool) -> Self {
        let percent = if up {
            self.0 + LEVEL_STEP
        } else {
            self.0.saturating_sub(LEVEL_STEP)
        };
        Self::new(percent)
    }

    /// What a channel volume of `value` becomes at this level, rounded to the nearest. A part
    /// the song can hear stays audible: only a volume of 0 scales to 0.
    pub fn volume(self, value: u8) -> u8 {
        if value == 0 {
            return 0;
        }
        let scaled = (u16::from(value) * self.0 + 50) / 100;
        u8::try_from(scaled.clamp(1, 127)).unwrap_or(127)
    }

    /// `bytes` as they go to the port: a channel volume scaled, anything else as it is.
    pub fn apply(self, bytes: [u8; 3]) -> [u8; 3] {
        let [status, data1, data2] = bytes;
        if status & 0xF0 == 0xB0 && data1 == CC_VOLUME {
            [status, data1, self.volume(data2)]
        } else {
            bytes
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_sends_the_songs_own_volumes() {
        let level = Level::default();
        assert!(level.is_full());
        assert_eq!(level.percent(), LEVEL_FULL);
        for value in 0..=127u8 {
            assert_eq!(level.volume(value), value, "volume {value}");
        }
    }

    #[test]
    fn a_volume_is_scaled_and_rounded_to_the_nearest() {
        let half = Level::new(50);
        assert_eq!(half.volume(100), 50);
        assert_eq!(half.volume(127), 64, "63.5 rounds up");
        assert_eq!(half.volume(0), 0, "a silent part stays silent");
        assert_eq!(Level::new(10).volume(1), 1, "an audible part stays audible");
        assert_eq!(Level::new(10).volume(127), 13);
    }

    #[test]
    fn only_a_channel_volume_is_scaled() {
        let level = Level::new(50);
        assert_eq!(level.apply([0xB3, 7, 100]), [0xB3, 7, 50]);
        assert_eq!(level.apply([0x93, 60, 100]), [0x93, 60, 100], "a note-on");
        assert_eq!(level.apply([0xB3, 11, 100]), [0xB3, 11, 100], "expression");
        assert_eq!(level.apply([0xB3, 10, 7]), [0xB3, 10, 7], "pan");
        assert_eq!(level.apply([0xC7, 7, 0]), [0xC7, 7, 0], "a program change");
    }

    #[test]
    fn stepping_stops_at_the_ends() {
        let mut level = Level::default();
        level = level.stepped(true);
        assert_eq!(level.percent(), LEVEL_FULL, "full is as loud as it goes");
        for _ in 0..20 {
            level = level.stepped(false);
        }
        assert_eq!(level.percent(), LEVEL_MIN);
        assert_eq!(Level::new(45).stepped(true).percent(), 55);
    }

    #[test]
    fn a_level_outside_the_range_is_held_to_it() {
        assert_eq!(Level::new(0).percent(), LEVEL_MIN);
        assert_eq!(Level::new(500).percent(), LEVEL_FULL);
    }
}
