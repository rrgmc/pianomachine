//! MIDI out and in, for the app's optional `midi` feature: the song played through an external
//! synthesizer, and the keys pressed on a MIDI instrument read so the screen lights them.
//!
//! [`Midi::start`] takes the ends of `pm-audio`'s MIDI queues ([`pm_audio::MidiQueues`]) and runs
//! one thread, `midi`, that owns the connections through `midir`:
//!
//! * **Out**: it drains the queue the audio thread fills while the song goes to MIDI and sends
//!   each message when it falls due, the moment the audio it stands for would have been heard.
//!   A reset or a pause from the player becomes the messages that silence the port and put its
//!   channels back ([`schedule`]).
//! * **In**: the chosen input's callback keeps the keys held ([`HeldKeys`]), which
//!   [`Midi::held`] reads without a lock; counts each key struck in the player's
//!   [`pm_audio::Presses`], which wait mode waits for; and, while thru is on, pushes notes into
//!   the thru queue for the player.
//! * **Ports come and go**: every second the thread looks at the port lists. A chosen port that
//!   is listed is opened; an open one no longer listed, or one a send fails on, is closed and
//!   looked for again ([`sm_midi_io::Link`]). [`Midi::output_status`] and [`Midi::input_status`]
//!   say how it goes; [`Follow`] turns that into the app's fallback to the built-in synthesizer
//!   and its notices.
//!
//! Port matching, reconnection tracking and Active Sensing liveness come from `sm-midi-io`.

use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;

use pm_audio::MidiQueues;

mod channels;
mod follow;
mod held;
mod level;
mod schedule;
mod thin;
mod worker;

pub use crate::channels::{ALL_CHANNELS, YAMAHA_HANDS, format_channels, parse_channels};
pub use crate::follow::{Direction, Follow, Notice, Tag, Update, status_tag};
pub use crate::held::{HeldKeys, ThruFilter};
pub use crate::level::{LEVEL_FULL, LEVEL_MIN, LEVEL_STEP, Level};
pub use crate::worker::Lateness;
pub use sm_midi_io::ports::{
    device_ports, find_port, is_software_port, next_choice, short_name, unique_names,
};

use crate::worker::{Control, Tap, Worker};

/// What the MIDI thread is doing with a chosen port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// No port is chosen, or the thread has not looked for it yet.
    Off,
    /// The port of this name is open.
    Connected(String),
    /// No listed port matches the choice (unplugged, or never there). The thread keeps looking
    /// and opens it when it appears.
    Missing,
    /// A matching port is listed but would not open, for example because another program holds
    /// it. The text is the system's reason. The thread keeps trying.
    Failed(String),
}

impl Status {
    /// Whether the two are the same kind of status: the same port connected, or both missing,
    /// or both failed for whatever reason.
    pub fn same_kind(&self, other: &Status) -> bool {
        match (self, other) {
            (Status::Connected(a), Status::Connected(b)) => a == b,
            (Status::Failed(_), Status::Failed(_)) => true,
            _ => std::mem::discriminant(self) == std::mem::discriminant(other),
        }
    }
}

/// The MIDI thread and what it shares.
pub struct Midi {
    control: Sender<Control>,
    output: Arc<Mutex<Status>>,
    input: Arc<Mutex<Status>>,
    tap: Arc<Tap>,
    lateness: Arc<Mutex<Lateness>>,
    thread: Option<JoinHandle<()>>,
}

impl Midi {
    /// Starts the MIDI thread with the queues from [`pm_audio::AudioOutput::open_with_midi`].
    /// It opens nothing until a port is chosen.
    pub fn start(queues: MidiQueues) -> Self {
        let (control, requests) = mpsc::channel();
        let output = Arc::new(Mutex::new(Status::Off));
        let input = Arc::new(Mutex::new(Status::Off));
        let tap = Arc::new(Tap::new(queues.thru, queues.presses));
        let lateness = Arc::new(Mutex::new(Lateness::default()));
        let worker = Worker::new(
            requests,
            queues.events,
            Arc::clone(&output),
            Arc::clone(&input),
            Arc::clone(&tap),
            Arc::clone(&lateness),
        );
        let thread = std::thread::Builder::new()
            .name("midi".into())
            .spawn(move || worker.run());
        let thread = match thread {
            Ok(thread) => Some(thread),
            Err(e) => {
                tracing::error!("MIDI: cannot start the thread: {e}");
                *lock(&output) = Status::Failed(e.to_string());
                *lock(&input) = Status::Failed(e.to_string());
                None
            }
        };
        Self {
            control,
            output,
            input,
            tap,
            lateness,
            thread,
        }
    }

    /// Ends the notes the output has sounding, as a pause does: for a player that stopped
    /// without saying so (its audio output failed). Never blocks.
    pub fn notes_off(&self) {
        let _ = self.control.send(Control::NotesOff);
    }

    /// Takes the queues of a new audio output, opened after the old one failed
    /// ([`pm_audio::AudioOutput::open_with_midi`]): the thread drains the new queue, and the
    /// input's thru and key presses go to the new player. The ports stay as they are.
    pub fn replace_queues(&self, queues: MidiQueues) {
        {
            let mut to_player = lock(&self.tap.to_player);
            to_player.queue = queues.thru;
            to_player.presses = queues.presses;
        }
        let _ = self.control.send(Control::Events(queues.events));
    }

    /// The output ports there are now, sorted. Enumerates afresh: call it on a key, not every
    /// frame.
    pub fn outputs() -> Vec<String> {
        worker::output_names(None)
    }

    /// The input ports there are now, sorted. Enumerates afresh: call it on a key, not every
    /// frame.
    pub fn inputs() -> Vec<String> {
        worker::input_names(None)
    }

    /// Chooses the output by name or part of one ([`find_port`]), or `None` for none. Never
    /// blocks: the thread opens it, and [`Midi::output_status`] says how it went.
    pub fn select_output(&self, pattern: Option<String>) {
        *lock(&self.output) = Status::Off;
        // A send fails only when the thread has ended, and then there is nothing to tell it.
        let _ = self.control.send(Control::Output(pattern));
    }

    /// Chooses the input by name or part of one, or `None` for none. Never blocks.
    pub fn select_input(&self, pattern: Option<String>) {
        *lock(&self.input) = Status::Off;
        let _ = self.control.send(Control::Input(pattern));
    }

    /// What the thread is doing with the chosen output. Cheap; call it every frame.
    pub fn output_status(&self) -> Status {
        lock(&self.output).clone()
    }

    /// What the thread is doing with the chosen input. Cheap; call it every frame.
    pub fn input_status(&self) -> Status {
        lock(&self.input).clone()
    }

    /// The keys held on the input now, outside its drum channel, one bit per key. No lock;
    /// call it every frame.
    pub fn held(&self) -> u128 {
        self.tap.held.load()
    }

    /// The keys held on the input's drum channel (10) now, one bit per key.
    pub fn held_drums(&self) -> u128 {
        self.tap.held_drums.load()
    }

    /// Plays the input's notes (and sustain pedal) where the song goes, or stops. Off at the
    /// start.
    pub fn set_thru(&self, on: bool) {
        self.tap.thru_on.store(on, Ordering::Release);
    }

    /// Reads the input only on `channels` (one bit per channel, channel 1 in bit 0), or with
    /// `None` on every channel, or on a Yamaha arranger's hands (channels 1 to 4) once the input
    /// has sent Yamaha SysEx. Never blocks.
    pub fn set_input_channels(&self, channels: Option<u16>) {
        self.tap.set_chosen_channels(channels);
    }

    /// The channels the input is read on now. Cheap; call it every frame.
    pub fn input_channels(&self) -> u16 {
        self.tap.channels()
    }

    /// Whether thru is on but held back, because the input is the output's own port and the
    /// instrument already sounds what is played on it.
    pub fn thru_held(&self) -> bool {
        self.tap.thru_held.load(Ordering::Acquire)
    }

    /// Whether thru is on.
    pub fn thru(&self) -> bool {
        self.tap.thru_on.load(Ordering::Acquire)
    }

    /// Thins the song's messages for a slow link, such as Bluetooth MIDI, or stops: repeated
    /// controller and pitch bend values are left out, and so is a pitch bend a newer one replaces
    /// within 5 ms. Off at the start. Never blocks.
    pub fn set_thin(&self, on: bool) {
        let _ = self.control.send(Control::Thin(on));
    }

    /// Sends the song at `level`: its channel volumes scaled on the way out, so an instrument
    /// that plays the song louder than the person playing along on it can be brought down
    /// ([`Level`]). Full at the start. The volumes the song has already set are sent again at
    /// the new level, so the change is heard at once. Never blocks.
    pub fn set_level(&self, level: Level) {
        let _ = self.control.send(Control::Level(level));
    }

    /// How late the messages sent to the output went, since it was chosen.
    pub fn lateness(&self) -> Lateness {
        *lock(&self.lateness)
    }
}

impl Drop for Midi {
    fn drop(&mut self) {
        let _ = self.control.send(Control::Stop);
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            tracing::error!("MIDI: the thread panicked");
        }
    }
}

/// Locks a mutex, taking it as it is if a holder panicked: what it holds is a status, always
/// whole.
fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
