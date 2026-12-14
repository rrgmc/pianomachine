//! The song sent to an external MIDI port instead of the synthesizer, from the audio thread.
//!
//! The audio thread never calls a MIDI API: those calls can block. When the player is told to
//! play through MIDI ([`crate::Command::MidiOut`]), what the sequencer sends goes into a lock-free
//! queue of [`MidiEvent`]s instead of the synthesizer, each stamped with the moment the audio it
//! replaces would have been heard. A thread elsewhere (the `pm-midi` crate) sends each when it
//! falls due. The metronome's and the count-in's clicks go there too, as a wood block on the
//! drum channel ([`crate::click::CLICK_NOTES`]).
//!
//! The other way, notes played on a MIDI instrument can be played into the song's output
//! (MIDI thru): the MIDI input pushes them into a second queue, which the player drains every
//! block and sends where the song goes.
//!
//! None of this needs `midir`; a player with no queues ([`crate::Player::new`] alone) behaves as
//! before.

use std::sync::Arc;
use std::time::Instant;

use crate::wait::Presses;

/// How many messages the queue to the MIDI thread holds. A seek sends the instruments of the new
/// position at once, a few dozen messages per channel ([`crate::chase`]), or, in the rare song it
/// must replay in full, every program, controller and bend before it; what does not fit is
/// dropped and counted in [`crate::Shared::midi_dropped`].
pub const MIDI_QUEUE_CAPACITY: usize = 32_768;

/// How many messages the thru queue, from the MIDI input to the player, holds.
pub const THRU_QUEUE_CAPACITY: usize = 1_024;

/// What the player asks of the MIDI port.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidiMessage {
    /// A channel message, status byte first. Program change and channel pressure use two bytes,
    /// the rest three; [`MidiMessage::bytes`] gives the right length.
    Channel([u8; 3]),
    /// End every note sounding on the port, as pausing does.
    NotesOff,
    /// End every note and put every channel back as a synthesizer's reset does: what a seek
    /// starts with, before the instruments of the new position are sent.
    Reset,
    /// A new song: end every note, then put the port in General MIDI mode again (GM System On).
    /// That puts back what [`MidiMessage::Reset`] does not and a song may have changed for the
    /// next to inherit: channel 10's bank, which the reset leaves alone, the RPN settings (bend
    /// range, tuning), the reverb and chorus sends, and the drum parts.
    SongReset,
    /// Make `channel` a drum part with drum map `map` (1 or 2), or melodic with 0: a
    /// [`pm_song::DRUM_PART`] event, sent as GS "Use for Rhythm Part" ([`pm_song::drum_part_sysex`]).
    DrumPart {
        /// The channel, 0–15.
        channel: u8,
        /// The drum map, or 0.
        map: u8,
    },
}

impl MidiMessage {
    /// A channel message from the sequencer's parts: `command` is the upper nibble (`0x90`).
    pub fn channel(channel: u8, command: u8, data1: u8, data2: u8) -> Self {
        Self::Channel([
            (command & 0xF0) | (channel & 0x0F),
            data1 & 0x7F,
            data2 & 0x7F,
        ])
    }

    /// The bytes to send, for a channel message.
    pub fn bytes(&self) -> Option<&[u8]> {
        match self {
            Self::Channel(bytes) => Some(&bytes[..message_len(bytes[0])]),
            Self::NotesOff | Self::Reset | Self::SongReset | Self::DrumPart { .. } => None,
        }
    }
}

/// The length of a channel message with this status byte.
pub fn message_len(status: u8) -> usize {
    match status & 0xF0 {
        0xC0 | 0xD0 => 2,
        _ => 3,
    }
}

/// A message for the MIDI port and when it is due.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MidiEvent {
    /// When the message is due: the moment the audio it stands for would be heard.
    pub at: Instant,
    /// What to send.
    pub message: MidiMessage,
}

/// The receiving end of the queue to the MIDI thread.
pub type MidiEvents = rtrb::Consumer<MidiEvent>;

/// The sending end of the thru queue: channel messages from a MIDI input, played where the song
/// goes.
pub type Thru = rtrb::Producer<[u8; 3]>;

/// The ends of the two queues that are not the player's, for the MIDI thread and the MIDI input,
/// and the input's key presses, which the player's wait mode reads.
pub struct MidiQueues {
    /// What the player sends to the port.
    pub events: MidiEvents,
    /// Where the input's notes go to be played.
    pub thru: Thru,
    /// Where the input counts the keys struck.
    pub presses: Arc<Presses>,
}

/// The player's ends of the two queues, and the presses, made by [`queues`].
pub struct PlayerQueues {
    pub(crate) events: rtrb::Producer<MidiEvent>,
    pub(crate) thru: rtrb::Consumer<[u8; 3]>,
    pub(crate) presses: Arc<Presses>,
}

/// Makes the two queues and the presses: the player's ends, for [`crate::Player::with_midi`], and
/// the others.
pub fn queues() -> (PlayerQueues, MidiQueues) {
    let (events, events_rx) = rtrb::RingBuffer::new(MIDI_QUEUE_CAPACITY);
    let (thru_tx, thru) = rtrb::RingBuffer::new(THRU_QUEUE_CAPACITY);
    let presses = Arc::new(Presses::default());
    (
        PlayerQueues {
            events,
            thru,
            presses: Arc::clone(&presses),
        },
        MidiQueues {
            events: events_rx,
            thru: thru_tx,
            presses,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_messages_carry_their_length() {
        let on = MidiMessage::channel(3, 0x90, 60, 100);
        assert_eq!(on.bytes(), Some(&[0x93, 60, 100][..]));
        let program = MidiMessage::channel(9, 0xC0, 25, 0);
        assert_eq!(program.bytes(), Some(&[0xC9, 25][..]));
        assert_eq!(MidiMessage::Reset.bytes(), None);
        assert_eq!(
            MidiMessage::channel(0, 0xB0, 200, 255),
            MidiMessage::Channel([0xB0, 0x48, 0x7F]),
            "data kept in range"
        );
    }
}
