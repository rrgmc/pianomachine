//! Which of the input's channels count, apart from any MIDI device: the keys lit and what thru
//! plays come only from them.
//!
//! An arranger keyboard sends more than the player's hands: a Yamaha PSR, Tyros or Genos sends
//! the right hand on channels 1 to 3 (its layered voices), the left hand on 4, and while a style
//! plays, its drums, chords and bass on 9 to 16. So an input that has sent Yamaha's SysEx is read
//! on channels 1 to 4 ([`YAMAHA_HANDS`]) unless the player chose channels (`--midi-in-channels`).
//!
//! A channel left out still ends what it began: its note-offs, sustain pedal up and All Notes
//! Off go through, so a key lit or a thru note started before the channels changed never hangs.

/// Every channel, one bit per channel from channel 1 in bit 0.
pub const ALL_CHANNELS: u16 = 0xFFFF;

/// Channels 1 to 4: the hands on a Yamaha arranger keyboard (Right 1, Right 2, Right 3, Left).
pub const YAMAHA_HANDS: u16 = 0x000F;

/// Yamaha's manufacturer ID, the byte after a SysEx's `F0`.
const YAMAHA_ID: u8 = 0x43;

/// The sustain pedal.
const SUSTAIN: u8 = 64;

/// Whether `message` is a SysEx from a Yamaha instrument.
pub(crate) fn is_yamaha_sysex(message: &[u8]) -> bool {
    matches!(message, [0xF0, YAMAHA_ID, ..])
}

/// The channels to read: those chosen, or else Yamaha's hands from a Yamaha input, or else all.
pub(crate) fn effective(chosen: Option<u16>, yamaha: bool) -> u16 {
    chosen.unwrap_or(if yamaha { YAMAHA_HANDS } else { ALL_CHANNELS })
}

/// Whether `message` counts with `channels` read: any message on a channel read, anything that
/// is not a channel message, and on another channel only what ends a note or the pedal.
pub(crate) fn passes(channels: u16, message: &[u8]) -> bool {
    let Some(&status) = message.first() else {
        return false;
    };
    if !(0x80..0xF0).contains(&status) || channels & (1 << (status & 0x0F)) != 0 {
        return true;
    }
    match (status & 0xF0, message.get(1), message.get(2)) {
        (0x80, ..) => true,
        (0x90, _, Some(0)) => true,
        (0xB0, Some(&SUSTAIN), Some(value)) => *value < 64,
        (0xB0, Some(120 | 123), _) => true,
        _ => false,
    }
}

/// Reads a list of channels such as `1-4`, `1,4,10` or `all`, each from 1 to 16.
pub fn parse_channels(text: &str) -> Result<u16, String> {
    if text.trim().eq_ignore_ascii_case("all") {
        return Ok(ALL_CHANNELS);
    }
    let channel = |s: &str| -> Result<u16, String> {
        match s.trim().parse::<u16>() {
            Ok(n @ 1..=16) => Ok(n),
            _ => Err(format!("{s:?} is not a channel from 1 to 16")),
        }
    };
    let mut mask = 0u16;
    for item in text.split(',') {
        let (from, to) = match item.split_once('-') {
            Some((from, to)) => (channel(from)?, channel(to)?),
            None => {
                let n = channel(item)?;
                (n, n)
            }
        };
        if from > to {
            return Err(format!("{item:?} runs backward"));
        }
        for n in from..=to {
            mask |= 1 << (n - 1);
        }
    }
    Ok(mask)
}

/// Writes channels the way [`parse_channels`] reads them, with runs as ranges: `1-4`, `1,4,10`.
pub fn format_channels(mask: u16) -> String {
    if mask == ALL_CHANNELS {
        return "all".into();
    }
    let mut parts = Vec::new();
    let mut n = 0u16;
    while n < 16 {
        if mask & (1 << n) == 0 {
            n += 1;
            continue;
        }
        let from = n;
        while n + 1 < 16 && mask & (1 << (n + 1)) != 0 {
            n += 1;
        }
        parts.push(if from == n {
            format!("{}", from + 1)
        } else {
            format!("{}-{}", from + 1, n + 1)
        });
        n += 1;
    }
    parts.join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_read_and_write_back() {
        assert_eq!(parse_channels("1-4"), Ok(0x000F));
        assert_eq!(parse_channels("1,4,10"), Ok(0b10_0000_1001));
        assert_eq!(parse_channels(" 1 - 2 , 16 "), Ok(0x8003));
        assert_eq!(parse_channels("ALL"), Ok(ALL_CHANNELS));
        for bad in ["0", "17", "4-1", "", "a", "1-"] {
            assert!(parse_channels(bad).is_err(), "{bad:?}");
        }
        assert_eq!(format_channels(0x000F), "1-4");
        assert_eq!(format_channels(0b10_0000_1001), "1,4,10");
        assert_eq!(format_channels(0x8003), "1-2,16");
        assert_eq!(format_channels(ALL_CHANNELS), "all");
    }

    #[test]
    fn a_yamaha_input_is_read_on_its_hands_unless_channels_are_chosen() {
        assert!(is_yamaha_sysex(&[0xF0, 0x43, 0x10, 0x4C, 0xF7]));
        assert!(!is_yamaha_sysex(&[0xF0, 0x41, 0x10, 0xF7]), "Roland");
        assert!(!is_yamaha_sysex(&[0x90, 0x43, 100]));
        assert_eq!(effective(None, false), ALL_CHANNELS);
        assert_eq!(effective(None, true), YAMAHA_HANDS);
        assert_eq!(effective(Some(0x0001), true), 0x0001);
    }

    #[test]
    fn a_channel_left_out_only_ends_what_it_began() {
        let hands = YAMAHA_HANDS;
        assert!(passes(hands, &[0x90, 60, 100]), "channel 1");
        assert!(passes(hands, &[0x93, 40, 100]), "channel 4");
        assert!(!passes(hands, &[0x9B, 60, 100]), "channel 12, a style part");
        assert!(!passes(hands, &[0x99, 36, 100]), "the style's drums");
        assert!(!passes(hands, &[0xBB, SUSTAIN, 127]), "its pedal down");
        assert!(passes(hands, &[0x8B, 60, 0]), "its note-off");
        assert!(passes(hands, &[0x9B, 60, 0]), "its note-on at velocity 0");
        assert!(passes(hands, &[0xBB, SUSTAIN, 0]), "its pedal up");
        assert!(passes(hands, &[0xBB, 123, 0]), "its All Notes Off");
        assert!(passes(hands, &[0xFF]), "System Reset");
        assert!(passes(ALL_CHANNELS, &[0x9B, 60, 100]));
    }
}
