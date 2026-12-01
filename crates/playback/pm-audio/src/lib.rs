//! Sequencing a song into a SoundFont synthesizer, and the audio output.
//!
//! * [`sequencer`] sends a song's events into a [`MidiSink`] at the right moment, and seeks. It
//!   needs no device and no SoundFont, so timing and seeking are tested on their own.
//! * [`mutes`] says which parts are not played; the UI thread sets it, the sequencer reads it.
//! * [`chase`] is what a seek sends: the last program, controllers and bend of each channel.
//! * [`click`] is the metronome's click, a short tone mixed over the synthesizer.
//! * [`midi`] sends the song to an external MIDI port instead of the synthesizer, through a queue
//!   to a MIDI thread (in `pm-midi`), and plays what a MIDI input sends for thru.
//! * [`player`] joins a sequencer to a `rustysynth` synthesizer and fills audio buffers. It runs
//!   inside the audio callback and takes its orders through a lock-free queue.
//! * [`output`] opens the default output device with `cpal` and runs a player on it.
//!
//! **Real-time rule.** Nothing reached from the audio callback allocates, locks or does I/O. Songs
//! and synthesizers are built on the UI thread and handed over; the ones replaced are handed back
//! to be dropped there.

pub mod chase;
pub mod click;
pub mod midi;
pub mod mutes;
pub mod output;
pub mod player;
pub mod sequencer;

pub use crate::click::CLICK_VOLUME_RANGE;
pub use crate::midi::{MidiEvent, MidiEvents, MidiMessage, MidiQueues, Thru};
pub use crate::mutes::Mutes;
pub use crate::output::{AudioError, AudioOutput};
pub use crate::player::{Command, Player, Retired, Shared};
pub use crate::sequencer::{MidiSink, SPEED_RANGE, Sequencer};
