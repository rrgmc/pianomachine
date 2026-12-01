//! What a seek sends to bring the instruments to a position: the last value of each program,
//! controller, channel pressure and pitch bend before it on each channel, instead of every one.
//!
//! A song full of bends or expression sweeps has thousands of them before a position, which is
//! slow on a 31.25 kbaud MIDI port and needless work for the synthesizer. Keeping the last of each
//! is the same state, except where order matters, which is handled here:
//!
//! * **Drum parts**: the last drum part change on a channel ([`DRUM_PART`]) is sent first, so the
//!   bank and program after it find the channel's kind set.
//! * **Bank select and program**: the bank (controllers 0 and 32) is sent as it was when the
//!   program was chosen, then the program, then the bank as it is at the position if it changed
//!   since; so both a synthesizer that applies the bank at the program change and one that
//!   applies it at the next note end up as the song has them.
//! * **RPN and NRPN**: each parameter given a value (pitch-bend range, tuning, a GS drum key's
//!   pitch...) is selected and given its last data entry (controllers 6 and 38), in the order the
//!   parameters were first used; then the selection is put back as the song left it, so a later
//!   data entry goes to the same parameter.
//! * **Reset All Controllers** (121) forgets what it resets (modulation, expression, the pedals,
//!   the RPN and NRPN selection, pressure and bend), as the sink's own reset leaves them.
//!
//! What cannot be kept this way (data increment and decrement, controllers 96 and 97, whose effect
//! depends on the value before them, or more parameters on a channel than [`PARAMS`]) makes the
//! seek send everything in order, as before. All of it lives in fixed arrays, filled in place:
//! nothing allocates on the audio thread.

use pm_song::DRUM_PART;

use crate::sequencer::MidiSink;

/// The RPN and NRPN parameters kept per channel; past it, a seek replays everything.
pub const PARAMS: usize = 32;

/// A parameter number's MSB or LSB when none is selected.
const NULL: u8 = 127;

/// Which kind of parameter data entry goes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Selected {
    /// None since the reset: data entry goes nowhere.
    #[default]
    None,
    Rpn,
    Nrpn,
}

/// An RPN or NRPN parameter and the data last entered for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Param {
    nrpn: bool,
    number: (u8, u8),
    data_msb: Option<u8>,
    data_lsb: Option<u8>,
}

/// What one channel has been sent, as it stands.
#[derive(Debug, Clone)]
struct Channel {
    /// The last value of each controller not handled apart.
    controllers: [Option<u8>; 128],
    /// The program, with the bank (controllers 0 and 32) as it was when it was chosen.
    program: Option<(Option<u8>, Option<u8>, u8)>,
    /// The last drum part change ([`DRUM_PART`]): sent first, so the bank and program after it
    /// find the channel's kind set.
    drum_part: Option<u8>,
    pressure: Option<u8>,
    bend: Option<(u8, u8)>,
    rpn: (u8, u8),
    nrpn: (u8, u8),
    selected: Selected,
    params: [Param; PARAMS],
    used: usize,
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            controllers: [None; 128],
            program: None,
            drum_part: None,
            pressure: None,
            bend: None,
            rpn: (NULL, NULL),
            nrpn: (NULL, NULL),
            selected: Selected::None,
            params: [Param::default(); PARAMS],
            used: 0,
        }
    }
}

/// Controllers sent apart from the rest, or not at all: bank select, data entry, data
/// increment and decrement, the parameter numbers, and All Sound Off, Reset All Controllers and
/// All Notes Off.
fn handled_apart(controller: u8) -> bool {
    matches!(controller, 0 | 6 | 32 | 38 | 96..=101 | 120 | 121 | 123)
}

/// Controllers Reset All Controllers sets back: modulation, expression (with their fine parts)
/// and the four pedals.
const RESET_BY_121: [u8; 8] = [1, 33, 11, 43, 64, 65, 66, 67];

impl Channel {
    /// Takes one controller change. Returns `false` if it cannot be kept as a last value.
    fn controller(&mut self, controller: u8, value: u8) -> bool {
        match controller {
            6 | 38 => return self.data_entry(controller, value),
            96 | 97 => return false,
            99 => (self.nrpn.0, self.selected) = (value, Selected::Nrpn),
            98 => (self.nrpn.1, self.selected) = (value, Selected::Nrpn),
            101 => (self.rpn.0, self.selected) = (value, Selected::Rpn),
            100 => (self.rpn.1, self.selected) = (value, Selected::Rpn),
            120 | 123 => {}
            121 => {
                for c in RESET_BY_121 {
                    self.controllers[usize::from(c)] = None;
                }
                self.pressure = None;
                self.bend = None;
                self.rpn = (NULL, NULL);
                self.nrpn = (NULL, NULL);
                self.selected = Selected::None;
            }
            // Omni off and on, and mono and poly, are pairs: the last of each is the mode.
            124..=127 => {
                self.controllers[usize::from(controller ^ 1)] = None;
                self.controllers[usize::from(controller)] = Some(value);
            }
            _ => self.controllers[usize::from(controller & 0x7F)] = Some(value),
        }
        true
    }

    /// Data entry (6 or 38) for the parameter selected. Returns `false` if there is no room left
    /// for a new parameter.
    fn data_entry(&mut self, controller: u8, value: u8) -> bool {
        let (nrpn, number) = match self.selected {
            Selected::None => return true,
            Selected::Rpn => (false, self.rpn),
            Selected::Nrpn => (true, self.nrpn),
        };
        if number == (NULL, NULL) {
            return true;
        }
        let used = &self.params[..self.used];
        let index = match used
            .iter()
            .position(|p| p.nrpn == nrpn && p.number == number)
        {
            Some(index) => index,
            None if self.used < PARAMS => {
                self.params[self.used] = Param {
                    nrpn,
                    number,
                    data_msb: None,
                    data_lsb: None,
                };
                self.used += 1;
                self.used - 1
            }
            None => return false,
        };
        let param = &mut self.params[index];
        if controller == 6 {
            param.data_msb = Some(value);
        } else {
            param.data_lsb = Some(value);
        }
        true
    }

    /// Sends this channel's state, as described in the module's documentation.
    fn send<S: MidiSink>(&self, channel: u8, sink: &mut S) {
        let cc = |sink: &mut S, controller: u8, value: u8| {
            sink.message(channel, 0xB0, controller, value);
        };
        let bank = (self.controllers[0], self.controllers[32]);
        let mut bank_sent = (None, None);
        if let Some(map) = self.drum_part {
            sink.message(channel, DRUM_PART, map, 0);
        }
        if let Some((msb, lsb, program)) = self.program {
            if let Some(msb) = msb {
                cc(sink, 0, msb);
            }
            if let Some(lsb) = lsb {
                cc(sink, 32, lsb);
            }
            sink.message(channel, 0xC0, program, 0);
            bank_sent = (msb, lsb);
        }
        if let Some(msb) = bank.0.filter(|_| bank.0 != bank_sent.0) {
            cc(sink, 0, msb);
        }
        if let Some(lsb) = bank.1.filter(|_| bank.1 != bank_sent.1) {
            cc(sink, 32, lsb);
        }
        for (controller, value) in self.controllers.iter().enumerate() {
            let controller = controller as u8;
            if let Some(value) = value
                && !handled_apart(controller)
            {
                cc(sink, controller, *value);
            }
        }
        let select = |sink: &mut S, nrpn: bool, (msb, lsb): (u8, u8)| {
            let (msb_cc, lsb_cc) = if nrpn { (99, 98) } else { (101, 100) };
            cc(sink, msb_cc, msb);
            cc(sink, lsb_cc, lsb);
        };
        let params = &self.params[..self.used];
        for param in params {
            select(sink, param.nrpn, param.number);
            if let Some(msb) = param.data_msb {
                cc(sink, 6, msb);
            }
            if let Some(lsb) = param.data_lsb {
                cc(sink, 38, lsb);
            }
        }
        // The selection as the song left it, the kind selected last.
        let touched = |nrpn: bool, number: (u8, u8)| {
            number != (NULL, NULL) || params.iter().any(|p| p.nrpn == nrpn)
        };
        let order = if self.selected == Selected::Nrpn {
            [(false, self.rpn), (true, self.nrpn)]
        } else {
            [(true, self.nrpn), (false, self.rpn)]
        };
        // Once anything was selected here, the kind selected last is sent even if null, so data
        // entry goes where the song left it.
        let mut selected_any = !params.is_empty();
        for (i, (nrpn, number)) in order.into_iter().enumerate() {
            if touched(nrpn, number) || (i == 1 && selected_any) {
                select(sink, nrpn, number);
                selected_any = true;
            }
        }
        if let Some(pressure) = self.pressure {
            sink.message(channel, 0xD0, pressure, 0);
        }
        if let Some((lsb, msb)) = self.bend {
            sink.message(channel, 0xE0, lsb, msb);
        }
    }
}

/// The state of every channel at a position, built by [`Chase::hear`]ing every event before it.
#[derive(Debug, Clone, Default)]
pub struct Chase {
    channels: [Channel; 16],
    /// Something was heard that cannot be kept as a last value: replay everything instead.
    replay_all: bool,
}

impl Chase {
    /// Forgets everything, as after a reset. In place: no allocation.
    pub fn clear(&mut self) {
        for channel in &mut self.channels {
            *channel = Channel::default();
        }
        self.replay_all = false;
    }

    /// Takes one channel message other than a note: a controller, program, channel pressure,
    /// pitch bend or drum part change ([`DRUM_PART`]). Notes and key pressure are ignored.
    pub fn hear(&mut self, channel: u8, command: u8, data1: u8, data2: u8) {
        let state = &mut self.channels[usize::from(channel & 0x0F)];
        let (data1, data2) = (data1 & 0x7F, data2 & 0x7F);
        match command {
            0xB0 => {
                if !state.controller(data1, data2) {
                    self.replay_all = true;
                }
            }
            0xC0 => state.program = Some((state.controllers[0], state.controllers[32], data1)),
            0xD0 => state.pressure = Some(data1),
            0xE0 => state.bend = Some((data1, data2)),
            DRUM_PART => state.drum_part = Some(data1),
            _ => {}
        }
    }

    /// Whether the events heard must be sent again in full, in order, instead of [`Chase::send`].
    pub fn replay_all(&self) -> bool {
        self.replay_all
    }

    /// Sends the state of every channel, channel by channel.
    pub fn send(&self, sink: &mut impl MidiSink) {
        for (channel, state) in self.channels.iter().enumerate() {
            state.send(channel as u8, sink);
        }
    }
}
