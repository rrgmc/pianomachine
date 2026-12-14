//! The MIDI thread: its connections to the chosen output and input through `midir`, the port
//! checks, and sending each message when it falls due.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use midir::{Ignore, MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
use pm_audio::midi::message_len;
use pm_audio::{MidiEvent, MidiEvents, MidiMessage, Presses, Thru};
use pm_song::{DrumPartChange, GM_DRUM_CHANNELS, drum_part_sysex, is_drums};

use sm_midi_io::link::{Link, LinkAction as Action};
use sm_midi_io::liveness::{ACTIVE_SENSING, Presence, Verdict, Watch};
use sm_midi_io::ports::unique_names;

use crate::channels::{effective, is_yamaha_sysex, passes};
use crate::held::{HeldKeys, SharedKeys, ThruFilter};
use crate::level::Level;
use crate::schedule::{Pending, Sounding, should_send};
use crate::thin::{BEND_WINDOW, Thinner, is_bend};
use crate::{Status, lock};

/// The name the app gives itself as a MIDI client.
const CLIENT_NAME: &str = "PianoMachine";

/// How long the thread sleeps at most while an output is open, so a message that reaches the
/// queue goes out within about this long of its due time.
const CONNECTED_NAP: Duration = Duration::from_millis(1);

/// How long the thread sleeps at most while no output is open.
const IDLE_NAP: Duration = Duration::from_millis(10);

/// How often the thread looks at the port lists: for a chosen port to open, or an open one gone.
const PORT_CHECK: Duration = Duration::from_secs(1);

/// General MIDI System On, the universal SysEx that puts a device in General MIDI mode.
const GM_SYSTEM_ON: [u8; 6] = [0xF0, 0x7E, 0x7F, 0x09, 0x01, 0xF7];

/// How long a device is given after GM System On before anything else: the General MIDI
/// recommendation, since some devices drop what comes while they reset.
const GM_SYSTEM_ON_PAUSE: Duration = Duration::from_millis(100);

/// A request from the app to the thread.
pub(crate) enum Control {
    Output(Option<String>),
    Input(Option<String>),
    /// The queue of a new audio output's player, which replaces the old one.
    Events(MidiEvents),
    /// End the notes sounding, as a pause does.
    NotesOff,
    /// Thin the song's messages for a slow link, or stop.
    Thin(bool),
    /// Send the song at this level.
    Level(Level),
    Stop,
}

/// What the input's callback shares with the app and the thread.
pub(crate) struct Tap {
    /// The keys held on the input open now, outside its drum channel.
    pub(crate) held: SharedKeys,
    /// The keys held on the input's drum channel.
    pub(crate) held_drums: SharedKeys,
    /// Whether the input's notes are played through.
    pub(crate) thru_on: AtomicBool,
    /// Whether thru is held back because the input is the output's own port: the instrument
    /// already sounds what is played on it ([`thru_held_back`]).
    pub(crate) thru_held: AtomicBool,
    /// Where thru's notes go, what was let through, and where key presses are counted. Locked by
    /// the callback for each message, by the thread when it closes the input, and by the app when
    /// a new audio output replaces the queues; never by the audio thread, which holds the other
    /// end of the queue and reads the presses' atomics.
    pub(crate) to_player: Mutex<ToPlayer>,
    /// The number of the connection whose messages count; 0 for none. A callback of a connection
    /// being closed may still run; it is ignored.
    current: AtomicU64,
    /// The number of the connection whose Active Sensing counts: the input of the output's own
    /// device, the chosen input or one opened only to listen for it; 0 for none.
    sensing_id: AtomicU64,
    /// When that connection last sent Active Sensing, until the thread takes it.
    sensing: Mutex<Option<Instant>>,
    /// The channels chosen for the input (`--midi-in-channels`), or [`NOT_CHOSEN`].
    chosen_channels: AtomicU32,
    /// Whether the input open has sent Yamaha SysEx; forgotten when another input opens.
    yamaha: AtomicBool,
}

/// [`Tap::chosen_channels`] when no channels were chosen.
const NOT_CHOSEN: u32 = u32::MAX;

impl Tap {
    pub(crate) fn new(thru: Thru, presses: Arc<Presses>) -> Self {
        Self {
            held: SharedKeys::default(),
            held_drums: SharedKeys::default(),
            thru_on: AtomicBool::new(false),
            thru_held: AtomicBool::new(false),
            to_player: Mutex::new(ToPlayer {
                queue: thru,
                filter: ThruFilter::default(),
                presses,
            }),
            current: AtomicU64::new(0),
            sensing_id: AtomicU64::new(0),
            sensing: Mutex::new(None),
            chosen_channels: AtomicU32::new(NOT_CHOSEN),
            yamaha: AtomicBool::new(false),
        }
    }

    pub(crate) fn set_chosen_channels(&self, channels: Option<u16>) {
        let value = channels.map_or(NOT_CHOSEN, u32::from);
        self.chosen_channels.store(value, Ordering::Release);
    }

    /// The channels the input is read on now ([`effective`]).
    pub(crate) fn channels(&self) -> u16 {
        let chosen = self.chosen_channels.load(Ordering::Acquire);
        let chosen = (chosen != NOT_CHOSEN).then_some(chosen as u16);
        effective(chosen, self.yamaha.load(Ordering::Acquire))
    }

    /// Notes Active Sensing from connection `id` if it is the one watched. Returns whether the
    /// message was Active Sensing, which nothing else looks at.
    fn sense(&self, id: u64, message: &[u8]) -> bool {
        if message != [ACTIVE_SENSING] {
            return false;
        }
        if self.sensing_id.load(Ordering::Acquire) == id {
            *lock(&self.sensing) = Some(Instant::now());
        }
        true
    }

    /// When the watched connection last sent Active Sensing, since the last call.
    fn take_sensing(&self) -> Option<Instant> {
        lock(&self.sensing).take()
    }

    /// Handles one message from connection `id`, on `midir`'s thread.
    fn hear(&self, id: u64, held: &mut HeldKeys, message: &[u8]) {
        if self.sense(id, message) || self.current.load(Ordering::Acquire) != id {
            return;
        }
        if message.first() == Some(&0xF0) {
            if is_yamaha_sysex(message) && !self.yamaha.swap(true, Ordering::AcqRel) {
                tracing::info!("MIDI in: a Yamaha instrument; reading its hands, channels 1 to 4");
            }
            // A GS instrument may make another channel a drum part.
            if held.hear(message) {
                self.held.store(held.melodic());
                self.held_drums.store(held.drums());
            }
            return;
        }
        if !passes(self.channels(), message) {
            return;
        }
        if held.hear(message) {
            self.held.store(held.melodic());
            self.held_drums.store(held.drums());
        }
        let on = self.thru_on.load(Ordering::Acquire) && !self.thru_held.load(Ordering::Acquire);
        let mut thru = lock(&self.to_player);
        // A key struck, for wait mode: every note-on, also of a key already down on another
        // channel, apart on the drum channels as the keys held are.
        if let [status, key, velocity, ..] = *message
            && status & 0xF0 == 0x90
            && velocity > 0
        {
            thru.presses.press(key, held.is_drum_channel(status & 0x0F));
        }
        if let Some(bytes) = thru.filter.pass(on, message)
            && thru.queue.push(bytes).is_err()
        {
            tracing::debug!("MIDI in: the thru queue is full; dropped {bytes:?}");
        }
    }

    /// Ends the notes and pedals thru let through that are still down: the input that would
    /// have ended them is gone.
    fn end_thru(&self) {
        let mut thru = lock(&self.to_player);
        let ToPlayer { queue, filter, .. } = &mut *thru;
        filter.release(|bytes| {
            if queue.push(bytes).is_err() {
                tracing::debug!("MIDI in: the thru queue is full; dropped {bytes:?}");
            }
        });
    }
}

/// What the input hands the player: the thru queue and the filter that says what goes into it,
/// and the key presses wait mode reads; behind one mutex, replaced together with a new audio
/// output's queues.
pub(crate) struct ToPlayer {
    /// The player's thru queue.
    pub(crate) queue: Thru,
    /// What thru let through and has not ended yet.
    filter: ThruFilter,
    /// The keys struck, counted.
    pub(crate) presses: Arc<Presses>,
}

/// How late the messages sent to the output went: from when each was due (when the audio it
/// stands for would have been heard) to when it was handed to the system.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Lateness {
    /// Messages sent.
    pub sent: u64,
    /// Note-ons dropped as too late (over 50 ms).
    pub dropped: u64,
    /// Messages left out by thinning.
    pub thinned: u64,
    /// The sum of the lateness of every message sent, in microseconds.
    pub total_us: u64,
    /// The latest a message went, in microseconds.
    pub max_us: u64,
    /// Messages sent within 1 ms of their time.
    pub within_1ms: u64,
    /// Messages sent within 2 ms of their time.
    pub within_2ms: u64,
    /// Messages sent within 5 ms of their time.
    pub within_5ms: u64,
}

impl Lateness {
    /// The mean lateness, in microseconds.
    pub fn mean_us(&self) -> u64 {
        self.total_us.checked_div(self.sent).unwrap_or(0)
    }

    fn record(&mut self, late: Duration) {
        let us = late.as_micros() as u64;
        self.sent += 1;
        self.total_us += us;
        self.max_us = self.max_us.max(us);
        self.within_1ms += u64::from(us <= 1_000);
        self.within_2ms += u64::from(us <= 2_000);
        self.within_5ms += u64::from(us <= 5_000);
    }
}

/// The output names the system reports now, sorted, from `lister` or a new client.
pub(crate) fn output_names(lister: Option<&MidiOutput>) -> Vec<String> {
    let owned;
    let output = match lister {
        Some(lister) => lister,
        None => match MidiOutput::new(CLIENT_NAME) {
            Ok(output) => {
                owned = output;
                &owned
            }
            Err(e) => {
                tracing::warn!("MIDI out: cannot list the outputs: {e}");
                return Vec::new();
            }
        },
    };
    let mut names = unique_names(&system_names(output, &output.ports()));
    names.sort();
    names
}

/// The input names the system reports now, sorted, from `lister` or a new client.
pub(crate) fn input_names(lister: Option<&MidiInput>) -> Vec<String> {
    let owned;
    let input = match lister {
        Some(lister) => lister,
        None => match MidiInput::new(CLIENT_NAME) {
            Ok(input) => {
                owned = input;
                &owned
            }
            Err(e) => {
                tracing::warn!("MIDI in: cannot list the inputs: {e}");
                return Vec::new();
            }
        },
    };
    let mut names = unique_names(&system_names(input, &input.ports()));
    names.sort();
    names
}

/// The names the system gives `ports`, in its order; one it cannot name is listed empty, so the
/// names still line up with the ports.
fn system_names<T: midir::MidiIO>(io: &T, ports: &[T::Port]) -> Vec<String> {
    ports
        .iter()
        .map(|port| io.port_name(port).unwrap_or_default())
        .collect()
}

/// The port listed as `name` (by [`unique_names`]) among `io`'s.
fn find_named<T: midir::MidiIO>(io: &T, name: &str) -> Option<T::Port> {
    let ports = io.ports();
    let names = unique_names(&system_names(io, &ports));
    let index = names.iter().position(|n| n == name)?;
    ports.into_iter().nth(index)
}

/// The thread's state.
pub(crate) struct Worker {
    requests: Receiver<Control>,
    events: MidiEvents,
    output: Link,
    output_status: Arc<Mutex<Status>>,
    connection: Option<MidiOutputConnection>,
    pending: Pending,
    sounding: Sounding,
    /// The channels the port's device is told are drum parts, one bit per channel: General
    /// MIDI's until a song changes them ([`MidiMessage::DrumPart`]); a reset puts them back.
    drum_parts: u16,
    /// The values sent, while thinning is on; `None` while it is off.
    thinner: Option<Thinner>,
    /// What the song's channel volumes are scaled by on their way out.
    level: Level,
    output_lister: Option<MidiOutput>,
    input: Link,
    input_status: Arc<Mutex<Status>>,
    input_connection: Option<MidiInputConnection<()>>,
    input_lister: Option<MidiInput>,
    tap: Arc<Tap>,
    last_id: u64,
    /// The Active Sensing seen from the output's device.
    watch: Watch,
    /// The name of the output port the watch is about: the one last opened for the choice.
    watched: Option<String>,
    /// An input opened only to hear the output's device's Active Sensing, when the chosen input
    /// is another port or none.
    listener: Option<Listener>,
    next_check: Instant,
    lateness: Arc<Mutex<Lateness>>,
}

/// An input opened only for Active Sensing.
struct Listener {
    name: String,
    connection: MidiInputConnection<()>,
}

impl Worker {
    pub(crate) fn new(
        requests: Receiver<Control>,
        events: MidiEvents,
        output_status: Arc<Mutex<Status>>,
        input_status: Arc<Mutex<Status>>,
        tap: Arc<Tap>,
        lateness: Arc<Mutex<Lateness>>,
    ) -> Self {
        Self {
            requests,
            events,
            output: Link::default(),
            output_status,
            connection: None,
            pending: Pending::default(),
            sounding: Sounding::default(),
            drum_parts: GM_DRUM_CHANNELS,
            thinner: None,
            level: Level::default(),
            output_lister: None,
            input: Link::default(),
            input_status,
            input_connection: None,
            input_lister: None,
            tap,
            last_id: 0,
            watch: Watch::default(),
            watched: None,
            listener: None,
            next_check: Instant::now() + PORT_CHECK,
            lateness,
        }
    }

    pub(crate) fn run(mut self) {
        loop {
            loop {
                let control = match self.requests.try_recv() {
                    Ok(control) => control,
                    Err(TryRecvError::Disconnected) => Control::Stop,
                    Err(TryRecvError::Empty) => break,
                };
                match control {
                    Control::Output(pattern) => self.select_output(pattern),
                    Control::Input(pattern) => self.select_input(pattern),
                    Control::Events(events) => {
                        // What the old player sent before it stopped still goes out.
                        self.take_events();
                        self.events = events;
                    }
                    Control::NotesOff => {
                        self.take_events();
                        let event = MidiEvent {
                            at: Instant::now(),
                            message: MidiMessage::NotesOff,
                        };
                        if self.connection.is_some() && !self.pending.push(event) {
                            tracing::warn!("MIDI out: too many messages waiting; dropped one");
                        }
                    }
                    Control::Thin(on) => {
                        self.thinner = on.then(Thinner::default);
                        tracing::info!("MIDI out: thinning {}", if on { "on" } else { "off" });
                    }
                    Control::Level(level) => {
                        self.level = level;
                        tracing::info!("MIDI out: level {}%", level.percent());
                        self.send_volumes();
                    }
                    Control::Stop => {
                        self.close_output();
                        self.close_input();
                        self.close_listener();
                        return;
                    }
                }
            }
            let now = Instant::now();
            let check = now >= self.next_check;
            if check {
                self.next_check = now + PORT_CHECK;
            }
            let listen = self.watch_output(check, now);
            if check {
                self.check_input();
                self.follow_sensing(listen);
            }
            self.tap.thru_held.store(
                thru_held_back(self.input.open.as_deref(), self.output.open.as_deref()),
                Ordering::Release,
            );
            self.take_events();
            self.send_due();
            self.nap();
        }
    }

    /// Sleeps until the next message is due, the next port check, or the nap's end.
    fn nap(&self) {
        let now = Instant::now();
        let nap = if self.connection.is_some() {
            CONNECTED_NAP
        } else {
            IDLE_NAP
        };
        let mut until = (now + nap).min(self.next_check);
        if let Some(due) = self.pending.next_due() {
            until = until.min(due);
        }
        if until > now {
            thread::sleep(until - now);
        }
    }

    fn set_output_status(&self, status: Status) {
        set_status(&self.output_status, "MIDI out", &self.output.wanted, status);
    }

    fn set_input_status(&self, status: Status) {
        set_status(&self.input_status, "MIDI in", &self.input.wanted, status);
    }

    fn select_output(&mut self, pattern: Option<String>) {
        self.close_output();
        self.output = Link {
            wanted: pattern,
            open: None,
        };
        *lock(&self.lateness) = Lateness::default();
        self.watch = Watch::default();
        self.watched = None;
        self.set_output_status(Status::Off);
        self.check_output();
        self.follow_sensing(false);
    }

    fn select_input(&mut self, pattern: Option<String>) {
        self.close_input();
        self.input = Link {
            wanted: pattern,
            open: None,
        };
        self.set_input_status(Status::Off);
        self.check_input();
        self.follow_sensing(false);
    }

    /// Follows the output's device's Active Sensing, and at a port check (`check`) looks at the
    /// output list. Returns whether the device is still silent at a check, so the input that
    /// hears it must be opened afresh: once switched off, its old connections may stay dead.
    fn watch_output(&mut self, check: bool, now: Instant) -> bool {
        if let Some(at) = self.tap.take_sensing() {
            if self.watch.presence(at) == Presence::Unknown {
                tracing::info!("MIDI out: {:?} sends Active Sensing", self.watched);
            }
            self.watch.heard(at);
        }
        match self.watch.action(self.connection.is_some(), check, now) {
            Verdict::Keep if check => self.check_output(),
            Verdict::Keep => {}
            Verdict::Drop => {
                tracing::info!(
                    "MIDI out: no Active Sensing from {:?}; it seems switched off",
                    self.watched
                );
                self.lose_output();
            }
            Verdict::Open => self.check_output(),
            Verdict::Listen => {
                self.set_output_status(Status::Missing);
                return true;
            }
        }
        false
    }

    /// Makes the input of the output's device the one whose Active Sensing counts: the chosen
    /// input when it is that port, or else a listener opened on it. With `afresh`, that input is
    /// closed and opened again.
    fn follow_sensing(&mut self, afresh: bool) {
        let Some(name) = self.watched.clone() else {
            self.close_listener();
            self.set_sensing_id(0);
            return;
        };
        if self.input.open.as_deref() == Some(name.as_str()) {
            self.close_listener();
            if afresh {
                self.close_input();
                self.check_input();
            }
            if self.input.open.is_some() {
                self.set_sensing_id(self.tap.current.load(Ordering::Acquire));
            }
            return;
        }
        if afresh || self.listener.as_ref().is_some_and(|l| l.name != name) {
            self.close_listener();
        }
        if self.listener.is_none() {
            self.open_listener(name);
        }
    }

    /// Points the callbacks at connection `id` for Active Sensing. A new connection must show
    /// its own, so what the old one heard is forgotten.
    fn set_sensing_id(&mut self, id: u64) {
        if self.tap.sensing_id.swap(id, Ordering::AcqRel) != id {
            self.tap.take_sensing();
            self.watch.input_closed();
        }
    }

    /// Opens an input on `name` that only listens for Active Sensing, if the port is listed.
    fn open_listener(&mut self, name: String) {
        if !input_names(self.input_lister.as_ref()).contains(&name) {
            self.set_sensing_id(0);
            return;
        }
        self.last_id += 1;
        let id = self.last_id;
        let tap = Arc::clone(&self.tap);
        let callback = move |_stamp: u64, message: &[u8], _: &mut ()| {
            tap.sense(id, message);
        };
        let connection = MidiInput::new(CLIENT_NAME)
            .map_err(|e| e.to_string())
            .and_then(|mut input| {
                input.ignore(Ignore::SysexAndTime);
                let port =
                    find_named(&input, &name).ok_or_else(|| "no longer listed".to_owned())?;
                input
                    .connect(&port, CLIENT_NAME, callback, ())
                    .map_err(|e| e.to_string())
            });
        match connection {
            Ok(connection) => {
                self.listener = Some(Listener { name, connection });
                self.set_sensing_id(id);
            }
            Err(reason) => {
                tracing::debug!("MIDI out: cannot listen to {name:?} for Active Sensing: {reason}");
                self.set_sensing_id(0);
            }
        }
    }

    fn close_listener(&mut self) {
        if let Some(listener) = self.listener.take() {
            listener.connection.close();
        }
    }

    /// Looks at the output list and opens, keeps or drops the output to match.
    fn check_output(&mut self) {
        if self.output.wanted.is_none() {
            return;
        }
        if self.output_lister.is_none() {
            self.output_lister = MidiOutput::new(CLIENT_NAME).ok();
        }
        let names = output_names(self.output_lister.as_ref());
        match self.output.check(&names) {
            Action::Keep if self.connection.is_none() => {
                // Still not there; a failure to open stays as it is until the next try.
                if !matches!(*lock(&self.output_status), Status::Failed(_)) {
                    self.set_output_status(Status::Missing);
                }
            }
            Action::Keep => {}
            Action::Open(name) => self.open_output(name),
            Action::Lost => self.lose_output(),
        }
    }

    fn open_output(&mut self, name: String) {
        match connect_output(&name) {
            Ok(mut connection) => {
                // Songs are General MIDI: put an XG or GS instrument in General MIDI mode, where
                // channel 10 is drums and bank selects are ignored. A Yamaha keyboard otherwise
                // turns channel 10 into a piano at a song's own bank 0, program 0.
                let reset = match connection.send(&GM_SYSTEM_ON) {
                    Ok(()) => {
                        thread::sleep(GM_SYSTEM_ON_PAUSE);
                        true
                    }
                    Err(e) => {
                        tracing::debug!("MIDI out: GM System On not sent to {name:?}: {e}");
                        false
                    }
                };
                self.connection = Some(connection);
                self.pending.clear();
                self.sounding = Sounding::default();
                if let Some(thinner) = &mut self.thinner {
                    thinner.forget();
                }
                self.output.open = Some(name.clone());
                if self.watched.as_ref() != Some(&name) {
                    self.watch = Watch::default();
                    self.watched = Some(name.clone());
                    self.follow_sensing(false);
                }
                // A device may pause Active Sensing while it resets: that is not it going away.
                if reset {
                    self.watch.excuse(Instant::now());
                }
                self.set_output_status(Status::Connected(name));
            }
            Err(reason) => self.set_output_status(Status::Failed(reason)),
        }
    }

    /// The open output went away: close it with nothing more sent, and look for it again.
    fn lose_output(&mut self) {
        self.connection = None;
        self.output.open = None;
        self.pending.clear();
        self.sounding = Sounding::default();
        self.set_output_status(Status::Missing);
    }

    /// Silences the open output and closes it, for another choice or the end.
    fn close_output(&mut self) {
        if let Some(mut connection) = self.connection.take() {
            for message in self.sounding.notes_off() {
                if connection.send(&message).is_err() {
                    break;
                }
            }
            connection.close();
        }
        self.output.open = None;
        self.pending.clear();
        self.sounding = Sounding::default();
    }

    /// Looks at the input list and opens, keeps or drops the input to match.
    fn check_input(&mut self) {
        if self.input.wanted.is_none() {
            return;
        }
        if self.input_lister.is_none() {
            self.input_lister = MidiInput::new(CLIENT_NAME).ok();
        }
        let names = input_names(self.input_lister.as_ref());
        match self.input.check(&names) {
            Action::Keep if self.input_connection.is_none() => {
                if !matches!(*lock(&self.input_status), Status::Failed(_)) {
                    self.set_input_status(Status::Missing);
                }
            }
            Action::Keep => {}
            Action::Open(name) => self.open_input(name),
            Action::Lost => {
                self.close_input();
                self.set_input_status(Status::Missing);
            }
        }
    }

    fn open_input(&mut self, name: String) {
        // A port takes one connection only: the listener on it gives way.
        if self.listener.as_ref().is_some_and(|l| l.name == name) {
            self.close_listener();
        }
        self.last_id += 1;
        let id = self.last_id;
        let tap = Arc::clone(&self.tap);
        let mut held = HeldKeys::default();
        let callback = move |_stamp: u64, message: &[u8], _: &mut ()| {
            tap.hear(id, &mut held, message);
        };
        let connection = MidiInput::new(CLIENT_NAME)
            .map_err(|e| e.to_string())
            .and_then(|mut input| {
                // Notes, controllers, Active Sensing and SysEx (to tell a Yamaha instrument)
                // matter: leave out clock.
                input.ignore(Ignore::Time);
                let port =
                    find_named(&input, &name).ok_or_else(|| "no longer listed".to_owned())?;
                input
                    .connect(&port, CLIENT_NAME, callback, ())
                    .map_err(|e| e.to_string())
            });
        match connection {
            Ok(connection) => {
                // A new input shows its own SysEx before it counts as Yamaha.
                self.tap.yamaha.store(false, Ordering::Release);
                self.tap.current.store(id, Ordering::Release);
                self.input_connection = Some(connection);
                self.input.open = Some(name.clone());
                self.set_input_status(Status::Connected(name));
            }
            Err(reason) => self.set_input_status(Status::Failed(reason)),
        }
    }

    /// Closes the input, if one is open, and lets go of its keys.
    fn close_input(&mut self) {
        self.tap.current.store(0, Ordering::Release);
        if let Some(connection) = self.input_connection.take() {
            connection.close();
        }
        self.tap.end_thru();
        self.tap.held.store(0);
        self.tap.held_drums.store(0);
        self.input.open = None;
    }

    /// Moves the audio thread's messages into the pending list, or drops them while no output
    /// is open.
    fn take_events(&mut self) {
        while let Ok(event) = self.events.pop() {
            if self.connection.is_some() && !self.pending.push(event) {
                tracing::warn!("MIDI out: too many messages waiting; dropped one");
            }
        }
    }

    /// Sends every pending message that is due, dropping note-ons too late to play.
    fn send_due(&mut self) {
        if self.connection.is_none() {
            self.pending.clear();
            return;
        }
        let now = Instant::now();
        let mut lateness = *lock(&self.lateness);
        let mut failed = None;
        while let Some(event) = self.pending.pop_due(now) {
            if !should_send(&event, Instant::now()) {
                lateness.dropped += 1;
                continue;
            }
            if self.thinned(&event) {
                lateness.thinned += 1;
                continue;
            }
            if let Err(e) = self.send(&event, &mut lateness) {
                failed = Some(e);
                break;
            }
        }
        *lock(&self.lateness) = lateness;
        if let Some(e) = failed {
            tracing::warn!("MIDI out: send failed: {e}");
            self.lose_output();
        }
    }

    /// Sends the song's channel volumes again at the level now ([`Sounding::volumes`]), so a
    /// change is heard at once and not only at the song's next volume message. Goes past the
    /// thinner, which knows what the song set and not what the level made of it. Nothing to do
    /// with no output open, or before the song has touched a channel.
    fn send_volumes(&mut self) {
        let (level, volumes) = (self.level, self.sounding.volumes());
        let Some(connection) = self.connection.as_mut() else {
            return;
        };
        let mut failed = None;
        for bytes in volumes {
            if let Err(e) = connection.send(&level.apply(bytes)) {
                failed = Some(e.to_string());
                break;
            }
        }
        if let Some(e) = failed {
            tracing::warn!("MIDI out: send failed: {e}");
            self.lose_output();
        }
    }

    /// Whether thinning leaves out this song message: a pitch bend a newer one replaces soon,
    /// or a value the channel already has.
    fn thinned(&mut self, event: &MidiEvent) -> bool {
        let (Some(thinner), MidiMessage::Channel(bytes)) = (&mut self.thinner, event.message)
        else {
            return false;
        };
        if is_bend(bytes) && self.pending.bend_waits(bytes, event.at + BEND_WINDOW) {
            return true;
        }
        !thinner.keep(bytes)
    }

    /// Sends one event: a channel message, or what a pause or a reset stands for.
    ///
    /// Only the song's own messages count in [`Lateness`] and in [`Sounding::track`]: a batch
    /// goes out back to back, so its last message is late by the time the rest took, and
    /// [`Sounding::notes_off`] and [`Sounding::reset`] have already updated what sounds.
    fn send(&mut self, event: &MidiEvent, lateness: &mut Lateness) -> Result<(), String> {
        let Some(connection) = self.connection.as_mut() else {
            return Ok(());
        };
        match event.message {
            MidiMessage::Channel(bytes) => {
                let len = message_len(bytes[0]);
                lateness.record(Instant::now().saturating_duration_since(event.at));
                if let Some(off) = self.sounding.end_first(bytes) {
                    connection.send(&off).map_err(|e| e.to_string())?;
                    self.sounding.track(&off);
                }
                // The level scales the message on its way out; what is tracked is what the song
                // sent, so the level can be applied to it again when it changes.
                connection
                    .send(&self.level.apply(bytes)[..len])
                    .map_err(|e| e.to_string())?;
                self.sounding.track(&bytes[..len]);
            }
            MidiMessage::DrumPart { channel, map } => {
                connection
                    .send(&drum_part_sysex(channel, map))
                    .map_err(|e| e.to_string())?;
                self.drum_parts = DrumPartChange::Part { channel, map }.apply(self.drum_parts);
            }
            MidiMessage::NotesOff | MidiMessage::Reset | MidiMessage::SongReset => {
                if event.message == MidiMessage::SongReset {
                    for bytes in self.sounding.notes_off() {
                        let message = &bytes[..message_len(bytes[0])];
                        connection.send(message).map_err(|e| e.to_string())?;
                    }
                    if connection.send(&GM_SYSTEM_ON).is_ok() {
                        thread::sleep(GM_SYSTEM_ON_PAUSE);
                        // A device may pause Active Sensing while it resets.
                        self.watch.excuse(Instant::now());
                        // General MIDI mode is every channel and drum part as the reset below
                        // would leave them, and more: nothing is left to send.
                        self.drum_parts = GM_DRUM_CHANNELS;
                        self.sounding.reset();
                        if let Some(thinner) = &mut self.thinner {
                            thinner.forget();
                        }
                        return Ok(());
                    }
                    // A port that refuses the SysEx gets the reset a seek gets.
                }
                let batch = if event.message != MidiMessage::NotesOff {
                    // The drum parts the song changed go back first, so the reset's banks and
                    // programs reach a channel of the kind General MIDI has it.
                    let changed = self.drum_parts ^ GM_DRUM_CHANNELS;
                    for channel in (0..16u8).filter(|&c| is_drums(changed, c)) {
                        let map = u8::from(is_drums(GM_DRUM_CHANNELS, channel));
                        connection
                            .send(&drum_part_sysex(channel, map))
                            .map_err(|e| e.to_string())?;
                    }
                    self.drum_parts = GM_DRUM_CHANNELS;
                    self.sounding.reset()
                } else {
                    self.sounding.notes_off()
                };
                // A reset puts values back and a pause lifts the pedals: what was sent before
                // is no longer known to be set.
                if let Some(thinner) = &mut self.thinner {
                    thinner.forget();
                }
                for bytes in batch {
                    // The reset's channel volumes go out at the level, as the song's do.
                    let message = self.level.apply(bytes);
                    connection
                        .send(&message[..message_len(bytes[0])])
                        .map_err(|e| e.to_string())?;
                }
            }
        }
        Ok(())
    }
}

/// Whether thru is held back: the input open is the output open, one instrument's port both
/// ways, so it already sounds what is played on it and thru would sound it twice. Ports are the
/// same port when their names are, as TickTapDrum takes a keyboard's input and output.
pub(crate) fn thru_held_back(input: Option<&str>, output: Option<&str>) -> bool {
    input.is_some() && input == output
}

/// Opens the output port with this exact name.
fn connect_output(name: &str) -> Result<MidiOutputConnection, String> {
    let output = MidiOutput::new(CLIENT_NAME).map_err(|e| e.to_string())?;
    let port = find_named(&output, name).ok_or_else(|| "no longer listed".to_owned())?;
    output
        .connect(&port, CLIENT_NAME)
        .map_err(|e| e.to_string())
}

/// Sets a status, logging the change.
fn set_status(slot: &Mutex<Status>, way: &str, wanted: &Option<String>, status: Status) {
    let mut current = lock(slot);
    if *current == status {
        return;
    }
    match &status {
        Status::Off => tracing::info!("{way}: off"),
        Status::Connected(name) => tracing::info!("{way}: connected to {name:?}"),
        Status::Missing => tracing::info!("{way}: {wanted:?} is not there"),
        Status::Failed(reason) => tracing::warn!("{way}: cannot open {wanted:?}: {reason}"),
    }
    *current = status;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Midi;

    /// Waits up to ten seconds for `ok`: listing ports can take a while on a busy machine.
    fn wait_for(status: impl Fn() -> Status, ok: impl Fn(&Status) -> bool) -> Status {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let now = status();
            if ok(&now) || Instant::now() > deadline {
                return now;
            }
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn a_port_not_there_is_missing_and_its_messages_are_dropped() {
        let (mut ours, queues) = queues();
        let midi = Midi::start(queues);
        assert_eq!(midi.output_status(), Status::Off);
        midi.select_output(Some("No such output, surely".into()));
        midi.select_input(Some("No such input, surely".into()));
        // Without a MIDI system at all (a bare Linux machine), the client fails instead.
        let absent = |s: &Status| matches!(s, Status::Missing | Status::Failed(_));
        let status = wait_for(|| midi.output_status(), absent);
        assert!(absent(&status), "{status:?}");
        let status = wait_for(|| midi.input_status(), absent);
        assert!(absent(&status), "{status:?}");
        for _ in 0..16 {
            let event = MidiEvent {
                at: Instant::now(),
                message: MidiMessage::Channel([0x90, 60, 100]),
            };
            ours.push(event).ok();
        }
        let deadline = Instant::now() + Duration::from_secs(1);
        while ours.slots() < pm_audio::midi::MIDI_QUEUE_CAPACITY && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(
            ours.slots(),
            pm_audio::midi::MIDI_QUEUE_CAPACITY,
            "the thread empties the queue"
        );
        assert_eq!(midi.held(), 0);
        midi.select_output(None);
        assert_eq!(
            wait_for(|| midi.output_status(), |s| *s == Status::Off),
            Status::Off
        );
        drop(midi);
        assert!(ours.is_abandoned(), "dropping ends the thread");
    }

    #[test]
    fn a_new_audio_output_replaces_the_queues() {
        let (old, queues) = queues();
        let midi = Midi::start(queues);
        drop(old);
        let (mut ours, queues) = queues_with_thru();
        midi.replace_queues(queues.0);
        for _ in 0..16 {
            let event = MidiEvent {
                at: Instant::now(),
                message: MidiMessage::Channel([0x90, 60, 100]),
            };
            ours.push(event).ok();
        }
        let deadline = Instant::now() + Duration::from_secs(5);
        while ours.slots() < pm_audio::midi::MIDI_QUEUE_CAPACITY && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(
            ours.slots(),
            pm_audio::midi::MIDI_QUEUE_CAPACITY,
            "the thread drains the new queue"
        );
        // The input's thru goes to the new queue too.
        let mut thru_rx = queues.1;
        midi.set_thru(true);
        let mut held = HeldKeys::default();
        midi.tap.current.store(7, Ordering::Release);
        midi.tap.hear(7, &mut held, &[0x90, 64, 90]);
        assert_eq!(thru_rx.pop(), Ok([0x90, 64, 90]));
        assert_eq!(
            queues.2.count(64, false),
            1,
            "and its presses are counted there"
        );
    }

    #[test]
    fn note_ons_are_counted_on_the_channels_read_and_drums_apart() {
        let (thru, _thru_rx) = rtrb::RingBuffer::new(16);
        let presses = Arc::new(Presses::default());
        let tap = Tap::new(thru, Arc::clone(&presses));
        tap.current.store(1, Ordering::Release);
        let mut held = HeldKeys::default();
        for message in [
            &[0x90, 60, 100][..],
            &[0x80, 60, 0],
            &[0x90, 60, 0],
            &[0x91, 60, 80],
            &[0x99, 36, 100],
            &[0xB0, 64, 127],
        ] {
            tap.hear(1, &mut held, message);
        }
        assert_eq!(
            presses.count(60, false),
            2,
            "struck on two channels; a release is not"
        );
        assert_eq!(presses.count(36, true), 1);
        assert_eq!(presses.count(36, false), 0);
        // A connection being closed is not heard.
        tap.hear(2, &mut held, &[0x90, 60, 100]);
        assert_eq!(presses.count(60, false), 2);
        // Channels left out are not read.
        tap.set_chosen_channels(Some(0b1));
        tap.hear(1, &mut held, &[0x91, 60, 100]);
        assert_eq!(presses.count(60, false), 2);
        tap.hear(1, &mut held, &[0x90, 60, 100]);
        assert_eq!(presses.count(60, false), 3);
    }

    #[test]
    fn a_gs_rhythm_part_makes_its_presses_drums() {
        let (thru, _thru_rx) = rtrb::RingBuffer::new(16);
        let presses = Arc::new(Presses::default());
        let tap = Tap::new(thru, Arc::clone(&presses));
        tap.current.store(1, Ordering::Release);
        let mut held = HeldKeys::default();
        // Part 11 (channel 11) to drum map 1.
        let part_11_drums = [
            0xF0, 0x41, 0x10, 0x42, 0x12, 0x40, 0x1A, 0x15, 0x01, 0x10, 0xF7,
        ];
        tap.hear(1, &mut held, &part_11_drums);
        tap.hear(1, &mut held, &[0x9A, 38, 100]);
        tap.hear(1, &mut held, &[0x99, 38, 100]);
        assert_eq!(presses.count(38, true), 2);
        assert_eq!(presses.count(38, false), 0);
    }

    #[test]
    fn thru_is_held_back_only_when_the_input_is_the_output_port() {
        assert!(thru_held_back(Some("MD-BT01"), Some("MD-BT01")));
        assert!(!thru_held_back(Some("MD-BT01"), Some("Digital Keyboard-1")));
        assert!(
            !thru_held_back(Some("MD-BT01"), None),
            "the built-in synthesizer"
        );
        assert!(!thru_held_back(None, None));
    }

    #[test]
    fn held_back_thru_passes_nothing_new_but_ends_what_it_let_through() {
        let (thru, mut thru_rx) = rtrb::RingBuffer::new(16);
        let tap = Tap::new(thru, Arc::default());
        tap.thru_on.store(true, Ordering::Release);
        tap.current.store(1, Ordering::Release);
        let mut held = HeldKeys::default();
        tap.hear(1, &mut held, &[0x90, 60, 100]);
        assert_eq!(thru_rx.pop(), Ok([0x90, 60, 100]));
        // The output becomes the same keyboard while 60 is down.
        tap.thru_held.store(true, Ordering::Release);
        tap.hear(1, &mut held, &[0x90, 62, 100]);
        tap.hear(1, &mut held, &[0x80, 62, 0]);
        tap.hear(1, &mut held, &[0x80, 60, 0]);
        let passed: Vec<_> = std::iter::from_fn(|| thru_rx.pop().ok()).collect();
        assert_eq!(
            passed,
            vec![[0x80, 60, 0]],
            "only the end of the note let through"
        );
        assert_eq!(held.melodic(), 0, "the keys are still marked as played");
    }

    #[test]
    fn closing_the_input_ends_the_thru_notes_still_down() {
        let (thru, mut thru_rx) = rtrb::RingBuffer::new(16);
        let tap = Tap::new(thru, Arc::default());
        tap.thru_on.store(true, Ordering::Release);
        tap.current.store(1, Ordering::Release);
        let mut held = HeldKeys::default();
        tap.hear(1, &mut held, &[0x90, 60, 100]);
        tap.hear(1, &mut held, &[0xB0, 64, 127]);
        tap.hear(1, &mut held, &[0x90, 62, 100]);
        tap.hear(1, &mut held, &[0x80, 62, 0]);
        let passed: Vec<_> = std::iter::from_fn(|| thru_rx.pop().ok()).collect();
        assert_eq!(passed.len(), 4);
        // The input is lost with 60 and the pedal down.
        tap.current.store(0, Ordering::Release);
        tap.end_thru();
        let ended: Vec<_> = std::iter::from_fn(|| thru_rx.pop().ok()).collect();
        assert_eq!(ended, vec![[0x80, 60, 0], [0xB0, 64, 0]]);
        tap.end_thru();
        assert!(thru_rx.pop().is_err(), "only once");
    }

    /// The queues for the MIDI thread, the thru queue's receiving end and the presses.
    type TheirEnds = (pm_audio::MidiQueues, rtrb::Consumer<[u8; 3]>, Arc<Presses>);

    /// A queue like the audio thread's and the thru queue, with the ends the test keeps.
    fn queues_with_thru() -> (rtrb::Producer<MidiEvent>, TheirEnds) {
        let (events, events_rx) = rtrb::RingBuffer::new(pm_audio::midi::MIDI_QUEUE_CAPACITY);
        let (thru, thru_rx) = rtrb::RingBuffer::new(16);
        let presses = Arc::new(Presses::default());
        (
            events,
            (
                pm_audio::MidiQueues {
                    events: events_rx,
                    thru,
                    presses: Arc::clone(&presses),
                },
                thru_rx,
                presses,
            ),
        )
    }

    /// A queue like the audio thread's, with its sending end.
    fn queues() -> (rtrb::Producer<MidiEvent>, pm_audio::MidiQueues) {
        let (events, events_rx) = rtrb::RingBuffer::new(pm_audio::midi::MIDI_QUEUE_CAPACITY);
        let (thru, _thru_rx) = rtrb::RingBuffer::new(16);
        (
            events,
            pm_audio::MidiQueues {
                events: events_rx,
                thru,
                presses: Arc::default(),
            },
        )
    }

    #[test]
    fn lateness_counts_and_averages() {
        let mut lateness = Lateness::default();
        assert_eq!(lateness.mean_us(), 0);
        lateness.record(Duration::from_micros(500));
        lateness.record(Duration::from_micros(1_500));
        lateness.record(Duration::from_micros(6_000));
        assert_eq!(lateness.mean_us(), 2_666);
        assert_eq!(lateness.max_us, 6_000);
        assert_eq!(
            (
                lateness.within_1ms,
                lateness.within_2ms,
                lateness.within_5ms
            ),
            (1, 2, 2)
        );
    }
}
