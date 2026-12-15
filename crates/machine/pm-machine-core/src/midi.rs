//! MIDI out and in, with the `midi` feature: the choices, the keys and the port lists that change
//! them, the fallback to the built-in synthesizer while the chosen output is not there, and the
//! status line's tags.

use pm_audio::{Command, MidiQueues};
use pm_display::ChoiceList;
use pm_midi::{
    ALL_CHANNELS, Direction, Follow, Level, Midi, Notice, Status, Tag, device_ports, find_port,
    format_channels, next_choice, status_tag,
};

use std::time::{Duration, Instant};

use crate::words::{say, say_hint, say_with};

/// The app's MIDI: the thread, what is chosen, and how each status was last seen.
pub struct MidiState {
    midi: Midi,
    /// The output chosen: a name or part of one; `None` for the built-in synthesizer.
    output: Option<String>,
    /// The input chosen; `None` for none.
    input: Option<String>,
    /// Whether the song's messages are thinned for a slow link.
    thin: bool,
    /// How loud the song is sent to the output.
    level: Level,
    output_follow: Follow,
    input_follow: Follow,
    /// The watch for a device paired from the Settings panel's Pair…, while it lasts.
    pairing: Option<Pairing>,
}

/// What the command line chose for MIDI, kept until an audio output opens and MIDI starts.
#[derive(Debug, Clone, Default)]
pub struct Choices {
    /// The output: a name or part of one (`--midi-out`).
    pub output: Option<String>,
    /// The input (`--midi-in`).
    pub input: Option<String>,
    /// Whether thru is on at the start (`--midi-thru`).
    pub thru: bool,
    /// Whether the song's messages are thinned for a slow link (`--midi-thin`).
    pub thin: bool,
    /// How loud the song is sent to the output: `--midi-level`, else the level remembered.
    pub level: Level,
    /// The input's channels to read (`--midi-in-channels`); `None` for every channel, or a
    /// Yamaha arranger's hands.
    pub in_channels: Option<u16>,
}

/// What a frame's look at the MIDI thread asks of the app.
#[derive(Default)]
pub struct Changes {
    /// For the player: the song to the port or back to the built-in synthesizer.
    pub command: Option<Command>,
    /// Notices to show.
    pub notices: Vec<String>,
}

impl MidiState {
    /// Starts the MIDI thread on the audio output's queues, with what the command line chose.
    pub fn start(queues: MidiQueues, choices: Choices) -> Self {
        let Choices {
            output,
            input,
            thru,
            thin,
            level,
            in_channels,
        } = choices;
        let midi = Midi::start(queues);
        midi.set_thin(thin);
        midi.set_level(level);
        midi.set_input_channels(in_channels);
        tracing::info!(outputs = ?Midi::outputs(), inputs = ?Midi::inputs(), "MIDI ports");
        if output.is_some() {
            midi.select_output(output.clone());
        }
        if input.is_some() {
            midi.select_input(input.clone());
        }
        midi.set_thru(thru);
        Self {
            midi,
            output,
            input,
            thin,
            level,
            output_follow: Follow::new(Direction::Out),
            input_follow: Follow::new(Direction::In),
            pairing: None,
        }
    }

    /// Starts watching for the device about to be paired (the Settings panel's Pair…): the
    /// first device port to show up after this is chosen, as the output and as the input, for
    /// [`Pairing::LASTS`].
    pub fn begin_pairing(&mut self) {
        self.pairing = Some(Pairing::new(
            &device_ports(Midi::outputs()),
            &device_ports(Midi::inputs()),
            Instant::now(),
        ));
    }

    /// Chooses the ports of a device paired since [`MidiState::begin_pairing`], looking once a
    /// second.
    fn follow_pairing(&mut self) {
        let Some(pairing) = &mut self.pairing else {
            return;
        };
        let now = Instant::now();
        if !pairing.due(now) {
            return;
        }
        if pairing.over(now) {
            self.pairing = None;
            return;
        }
        let found = pairing.look(
            &device_ports(Midi::outputs()),
            &device_ports(Midi::inputs()),
            now,
        );
        if pairing.done() {
            self.pairing = None;
        }
        if let Some(output) = found.output {
            tracing::info!(port = %output, "MIDI out: the device just paired");
            self.choose(Direction::Out, Some(output), false);
        }
        if let Some(input) = found.input {
            tracing::info!(port = %input, "MIDI in: the device just paired");
            self.choose(Direction::In, Some(input), false);
        }
    }

    /// Gives the MIDI thread the queues of an audio output opened again after the old one
    /// failed; the ports stay as they are.
    pub fn replace_queues(&self, queues: MidiQueues) {
        self.midi.replace_queues(queues);
    }

    /// Ends the notes the output has sounding, for a player that stopped without doing so.
    pub fn notes_off(&self) {
        self.midi.notes_off();
    }

    /// Whether the song goes to the MIDI output: one is chosen and open.
    pub fn to_port(&self) -> bool {
        self.output.is_some() && matches!(self.midi.output_status(), Status::Connected(_))
    }

    /// Looks at what the MIDI thread reports; call it every frame.
    pub fn poll(&mut self) -> Changes {
        self.follow_pairing();
        let mut changes = Changes::default();
        let status = self.midi.output_status();
        if let Some(update) = self.output_follow.update(self.output.as_deref(), &status) {
            changes.command = update.to_port.map(Command::MidiOut);
            changes
                .notices
                .extend(update.notice.map(|n| notice(Direction::Out, n)));
        }
        let status = self.midi.input_status();
        if let Some(update) = self.input_follow.update(self.input.as_deref(), &status) {
            changes
                .notices
                .extend(update.notice.map(|n| notice(Direction::In, n)));
        }
        changes
    }

    /// Chooses the next output: the built-in synthesizer, then each device's port, passing over
    /// the system's software ports (the list has them). Returns a notice when the choice is the
    /// built-in synthesizer; a port's comes when it opens.
    pub fn next_output(&mut self) -> Option<String> {
        self.pairing = None;
        let ports = device_ports(Midi::outputs());
        let next = next_choice(&ports, self.output.as_deref());
        self.choose(Direction::Out, next, ports.is_empty())
    }

    /// Chooses the next input: none, then each device's port, as [`MidiState::next_output`].
    /// Returns a notice when the choice is none.
    pub fn next_input(&mut self) -> Option<String> {
        self.pairing = None;
        let ports = device_ports(Midi::inputs());
        let next = next_choice(&ports, self.input.as_deref());
        self.choose(Direction::In, next, ports.is_empty())
    }

    /// The list of the ports of `direction` as they are now, on the one chosen. The output's
    /// list pairs each output with the input of the same name, where the device has both.
    pub fn port_list(&self, direction: Direction) -> PortList {
        self.port_list_of(direction, &ports())
    }

    /// The list of the ports of `direction` among `ports` (as [`ports`] read them), on the one
    /// chosen: for a list read a while ago and kept, as the API's description keeps one.
    pub fn port_list_of(&self, direction: Direction, ports: &Ports) -> PortList {
        match direction {
            Direction::Out => PortList::outputs(
                ports.outputs.clone(),
                self.output.as_deref(),
                &ports.inputs,
                self.input.as_deref(),
            ),
            Direction::In => {
                PortList::new(Direction::In, ports.inputs.clone(), self.input.as_deref())
            }
        }
    }

    /// Chooses what line `line` of `list` is. Returns a notice as [`MidiState::next_output`]
    /// does; a line that chooses a port and its input gives none, as both are ports.
    pub fn pick(&mut self, list: &PortList, line: usize) -> Option<String> {
        self.pairing = None;
        match list.choice(line)? {
            Choice::Nothing => self.choose(list.direction, None, list.no_ports),
            Choice::Port(name) => self.choose(list.direction, Some(name), list.no_ports),
            Choice::PortAndInput(name) => {
                self.choose(Direction::In, Some(name.clone()), false);
                self.choose(Direction::Out, Some(name), false)
            }
        }
    }

    /// Chooses `choice` for `direction` (`None`: the built-in synthesizer, or no input), with
    /// the notice for it; `no_ports` when the system lists none.
    fn choose(
        &mut self,
        direction: Direction,
        choice: Option<String>,
        no_ports: bool,
    ) -> Option<String> {
        match direction {
            Direction::Out => {
                self.output = choice;
                self.midi.select_output(self.output.clone());
                match (&self.output, no_ports) {
                    (None, true) => Some(say("midi-no-devices")),
                    (None, false) => Some(say("midi-builtin")),
                    (Some(_), _) => None,
                }
            }
            Direction::In => {
                self.input = choice;
                self.midi.select_input(self.input.clone());
                match (&self.input, no_ports) {
                    (None, true) => Some(say("midi-no-inputs")),
                    (None, false) => Some(say("midi-in-off")),
                    (Some(_), _) => None,
                }
            }
        }
    }

    /// Turns thru on or off; returns the notice.
    pub fn toggle_thru(&mut self) -> String {
        let on = !self.midi.thru();
        self.midi.set_thru(on);
        match (on, &self.input) {
            (true, None) => say("midi-thru-no-input"),
            (true, Some(_)) if self.midi.thru_held() => say("midi-thru-held"),
            (true, Some(_)) => say("midi-thru-on"),
            (false, _) => say("midi-thru-off"),
        }
    }

    /// Turns thinning the song for a slow link on or off; returns the notice.
    pub fn toggle_thin(&mut self) -> String {
        self.thin = !self.thin;
        self.midi.set_thin(self.thin);
        match (self.thin, &self.output) {
            (true, None) => say("midi-thin-no-output"),
            (true, Some(_)) => say("midi-thin-on"),
            (false, _) => say("midi-thin-off"),
        }
    }

    /// Sends the song one step quieter or louder to the output; returns the notice. The song's
    /// channel volumes are scaled, so an instrument that plays it louder than the person playing
    /// along on it can be brought down. The built-in synthesizer is not touched.
    pub fn step_level(&mut self, up: bool) -> String {
        self.level = self.level.stepped(up);
        self.midi.set_level(self.level);
        let percent = self.level.percent();
        match &self.output {
            None => say_with("midi-level-no-output", &[("percent", percent.into())]),
            Some(_) => say_with("midi-level", &[("percent", percent.into())]),
        }
    }

    /// How loud the song is sent to the output, in percent.
    pub fn level(&self) -> u16 {
        self.level.percent()
    }

    /// The MIDI settings as the Settings panel shows them.
    pub fn panel_settings(&self) -> pm_display::MidiSettings {
        pm_display::MidiSettings {
            output: self.output.clone(),
            input: self.input.clone(),
            thru: self.midi.thru(),
            thin: self.thin,
            level: self.level.percent(),
            channels: match self.midi.input_channels() {
                ALL_CHANNELS => None,
                channels => Some(format_channels(channels)),
            },
            bluetooth: crate::ioscfg::has_bluetooth_pairing(),
        }
    }

    /// Whether an input port is open: a keyboard of the player's own is connected and its keys
    /// are being read.
    pub fn input_open(&self) -> bool {
        matches!(self.midi.input_status(), Status::Connected(_))
    }

    /// The keys held on the input, one bit per key: outside the drum channel, and on it.
    pub fn held(&self) -> (u128, u128) {
        (self.midi.held(), self.midi.held_drums())
    }

    /// The status line's tags, each with the direction a click on it lists the ports of: the
    /// output always, the input when one is chosen, the level and thinning while a port is
    /// chosen, and thru.
    pub fn tags(&self) -> Vec<(String, Option<Direction>)> {
        let output = status_tag(
            Direction::Out,
            self.output.as_deref(),
            &self.midi.output_status(),
        );
        let input = status_tag(
            Direction::In,
            self.input.as_deref(),
            &self.midi.input_status(),
        )
        .map(|tag| match self.midi.input_channels() {
            ALL_CHANNELS => tag_words(&tag),
            channels => say_with(
                "tag-channels",
                &[
                    ("tag", tag_words(&tag).into()),
                    ("channels", format_channels(channels).into()),
                ],
            ),
        });
        let mut tags: Vec<(String, Option<Direction>)> = [
            output.map(|tag| (tag_words(&tag), Some(Direction::Out))),
            input.map(|tag| (tag, Some(Direction::In))),
        ]
        .into_iter()
        .flatten()
        .collect();
        if !self.level.is_full() && self.output.is_some() {
            tags.push((
                say_with(
                    "tag-midi-level",
                    &[("percent", self.level.percent().into())],
                ),
                None,
            ));
        }
        if self.thin && self.output.is_some() {
            tags.push((say("tag-thin"), None));
        }
        if self.midi.thru() {
            let id = if self.midi.thru_held() {
                "tag-thru-same"
            } else {
                "tag-thru"
            };
            tags.push((say(id), None));
        }
        tags
    }

    /// Logs how late the messages to the output went, for the record.
    pub fn log_lateness(&self, dropped: u64) {
        let lateness = self.midi.lateness();
        if lateness.sent > 0 || dropped > 0 {
            tracing::info!(
                sent = lateness.sent,
                mean_us = lateness.mean_us(),
                max_us = lateness.max_us,
                within_2ms = lateness.within_2ms,
                late_note_ons_dropped = lateness.dropped,
                dropped_queue_full = dropped,
                "MIDI out lateness"
            );
        }
    }
}

/// The watch for a device being paired: the device ports listed when Pair… was pressed, and
/// which directions still wait for a new one. A device that shows up then is the one paired, so
/// it becomes the output and the input, without a trip to the port lists. An output with an input
/// of the same name is one device, and its input wins over another new one.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Pairing {
    outputs: Vec<String>,
    inputs: Vec<String>,
    want_output: bool,
    want_input: bool,
    started: Instant,
    looked: Instant,
}

/// The ports a look at the lists found for a device just paired.
#[derive(Debug, Default, PartialEq, Eq)]
struct Found {
    output: Option<String>,
    input: Option<String>,
}

impl Pairing {
    /// How long after Pair… a new device is taken for the one paired: time to find it in the
    /// system's list or the shell's, and to connect.
    const LASTS: Duration = Duration::from_secs(180);
    /// How often the port lists are read meanwhile.
    const EVERY: Duration = Duration::from_secs(1);

    fn new(outputs: &[String], inputs: &[String], now: Instant) -> Self {
        Self {
            outputs: outputs.to_vec(),
            inputs: inputs.to_vec(),
            want_output: true,
            want_input: true,
            started: now,
            looked: now,
        }
    }

    /// Whether it is time to read the port lists again.
    fn due(&self, now: Instant) -> bool {
        now.duration_since(self.looked) >= Self::EVERY
    }

    /// Whether the watch has run its time.
    fn over(&self, now: Instant) -> bool {
        now.duration_since(self.started) >= Self::LASTS
    }

    /// Whether both directions have their port.
    fn done(&self) -> bool {
        !self.want_output && !self.want_input
    }

    /// Looks at the device ports listed now. A port that went away is forgotten, so a device
    /// unpaired and paired again counts as new.
    fn look(&mut self, outputs: &[String], inputs: &[String], now: Instant) -> Found {
        self.looked = now;
        let new = |before: &[String], now: &[String]| {
            now.iter().find(|port| !before.contains(port)).cloned()
        };
        let mut found = Found::default();
        if self.want_output
            && let Some(output) = new(&self.outputs, outputs)
        {
            if self.want_input && inputs.contains(&output) {
                found.input = Some(output.clone());
                self.want_input = false;
            }
            found.output = Some(output);
            self.want_output = false;
        }
        if self.want_input
            && let Some(input) = new(&self.inputs, inputs)
        {
            found.input = Some(input);
            self.want_input = false;
        }
        self.outputs = outputs.to_vec();
        self.inputs = inputs.to_vec();
        found
    }
}

/// What picking a line of a [`PortList`] chooses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    /// The first line: the built-in synthesizer for an output, no input for an input.
    Nothing,
    /// The port named, for the list's own direction.
    Port(String),
    /// The output port named, and the input port of the same name with it: the one device
    /// played and read at once.
    PortAndInput(String),
}

/// The MIDI ports the system lists, by name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ports {
    /// The outputs.
    pub outputs: Vec<String>,
    /// The inputs.
    pub inputs: Vec<String>,
}

/// The ports the system lists now.
pub fn ports() -> Ports {
    Ports {
        outputs: Midi::outputs(),
        inputs: Midi::inputs(),
    }
}

/// A list of ports open to pick from: the built-in synthesizer (or no input) on its first line,
/// then the ports as the system listed them when it opened. In the output's list, an output the
/// system also lists as an input is followed by a line that chooses both at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortList {
    /// Outputs or inputs.
    pub direction: Direction,
    /// Whether the system listed no port of this direction, which words the first line's notice.
    no_ports: bool,
    /// What each line chooses, from the first.
    lines: Vec<Choice>,
    /// The line the arrows are on.
    selected: usize,
    /// The line chosen now; `None` when the choice is a port not listed.
    current: Option<usize>,
}

impl PortList {
    /// The list of `ports` for `direction`, on the line `chosen` matches.
    pub fn new(direction: Direction, ports: Vec<String>, chosen: Option<&str>) -> Self {
        Self::build(direction, ports, chosen, &[], None)
    }

    /// The list of the output `ports`, on the line `chosen` matches. An output named as one of
    /// `inputs` is a device with a port each way, so it gets a second line that takes its input
    /// as well; that line is the one chosen while `chosen_input` is that same port.
    pub fn outputs(
        ports: Vec<String>,
        chosen: Option<&str>,
        inputs: &[String],
        chosen_input: Option<&str>,
    ) -> Self {
        Self::build(Direction::Out, ports, chosen, inputs, chosen_input)
    }

    fn build(
        direction: Direction,
        ports: Vec<String>,
        chosen: Option<&str>,
        inputs: &[String],
        chosen_input: Option<&str>,
    ) -> Self {
        let no_ports = ports.is_empty();
        let on = |names: &[String], pattern: Option<&str>| {
            pattern.and_then(|pattern| find_port(names, pattern).map(str::to_owned))
        };
        let (port, input) = (on(&ports, chosen), on(inputs, chosen_input));
        let mut lines = vec![Choice::Nothing];
        for port in ports {
            let both = inputs.contains(&port);
            lines.push(Choice::Port(port.clone()));
            if both {
                lines.push(Choice::PortAndInput(port));
            }
        }
        let current = match port {
            None => chosen.is_none().then_some(0),
            Some(port) => {
                let at = |wanted: &Choice| lines.iter().position(|line| line == wanted);
                (input.as_deref() == Some(port.as_str()))
                    .then(|| Choice::PortAndInput(port.clone()))
                    .as_ref()
                    .and_then(at)
                    .or_else(|| at(&Choice::Port(port)))
            }
        };
        Self {
            direction,
            no_ports,
            lines,
            selected: current.unwrap_or(0),
            current,
        }
    }

    /// How many lines the list has.
    fn lines(&self) -> usize {
        self.lines.len()
    }

    /// Moves the selection by `delta` lines, stopping at the ends.
    pub fn move_by(&mut self, delta: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(self.lines() - 1);
    }

    /// The line the arrows are on.
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// What line `line` chooses.
    pub fn choice(&self, line: usize) -> Option<Choice> {
        self.lines.get(line).cloned()
    }

    /// The line chosen now; `None` when the choice is a port not listed.
    pub fn current(&self) -> Option<usize> {
        self.current
    }

    /// Each line's words on its own, for a list drawn by someone else (the API's choice): as
    /// [`PortList::view`]'s, with the line that takes a device's input as well named for the
    /// device, since it is not drawn under it.
    pub fn labels(&self) -> Vec<String> {
        let first = match self.direction {
            Direction::Out => "midi-list-out-none",
            Direction::In => "midi-list-in-none",
        };
        (self.lines.iter())
            .map(|line| match line {
                Choice::Nothing => say(first),
                Choice::Port(name) => name.clone(),
                Choice::PortAndInput(name) => format!("{name} {}", say("midi-list-out-also")),
            })
            .collect()
    }

    /// The list as the screen draws it.
    pub fn view(&self) -> ChoiceList {
        let (title, first) = match self.direction {
            Direction::Out => ("midi-list-out", "midi-list-out-none"),
            Direction::In => ("midi-list-in", "midi-list-in-none"),
        };
        ChoiceList {
            qr: None,
            picture: None,
            beside: None,
            headings: Vec::new(),
            marked: Vec::new(),
            title: say(title),
            items: self
                .lines
                .iter()
                .map(|line| match line {
                    Choice::Nothing => say(first),
                    Choice::Port(name) => name.clone(),
                    Choice::PortAndInput(_) => say("midi-list-out-also"),
                })
                .collect(),
            selected: self.selected,
            current: self.current,
            hint: say_hint("list-hint", "list-hint-touch"),
            separators: Vec::new(),
        }
    }
}

/// A status line tag, in the language spoken now.
fn tag_words(tag: &Tag) -> String {
    let port = |id: &str, name: &str| say_with(id, &[("port", name.into())]);
    match tag {
        Tag::OutBuiltIn => say("tag-out-builtin"),
        Tag::Out(name) => port("tag-out", name),
        Tag::OutMissing(name) => port("tag-out-missing", name),
        Tag::In(name) => port("tag-in", name),
        Tag::InMissing(name) => port("tag-in-missing", name),
    }
}

/// What happened to a port of `direction`, as a notice in the language spoken now.
fn notice(direction: Direction, notice: Notice) -> String {
    let out = direction == Direction::Out;
    let id = |out_id, in_id| if out { out_id } else { in_id };
    match notice {
        Notice::Back(port) => say_with(
            id("midi-out-back", "midi-in-back"),
            &[("port", port.into())],
        ),
        Notice::Connected(port) => say_with(
            id("midi-out-connected", "midi-in-connected"),
            &[("port", port.into())],
        ),
        Notice::Lost(port) => say_with(
            id("midi-out-lost", "midi-in-lost"),
            &[("port", port.into())],
        ),
        Notice::NotFound(port) => say_with(
            id("midi-out-not-found", "midi-in-not-found"),
            &[("port", port.into())],
        ),
        Notice::Failed { port, reason } => say_with(
            id("midi-out-failed", "midi-in-failed"),
            &[("port", port.into()), ("reason", reason.into())],
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ports() -> Vec<String> {
        vec![
            "Microsoft GS Wavetable Synth".into(),
            "loopMIDI Port".into(),
        ]
    }

    #[test]
    fn a_port_list_starts_on_the_choice_and_picks_by_line() {
        let list = PortList::new(Direction::Out, ports(), None);
        assert_eq!((list.selected(), list.current), (0, Some(0)));
        assert_eq!(
            list.choice(0),
            Some(Choice::Nothing),
            "the built-in synthesizer"
        );
        assert_eq!(
            list.choice(2),
            Some(Choice::Port("loopMIDI Port".into())),
            "a port"
        );
        assert_eq!(list.choice(3), None);

        let list = PortList::new(Direction::Out, ports(), Some("loopmidi"));
        assert_eq!((list.selected(), list.current), (2, Some(2)), "a pattern");
        let view = list.view();
        assert_eq!(view.items[0], "Built-in synthesizer");
        assert_eq!(view.items.len(), 3);

        let list = PortList::new(Direction::In, ports(), Some("Keystation"));
        assert_eq!((list.selected(), list.current), (0, None), "not listed");
        assert_eq!(list.view().items[0], "No MIDI input");
    }

    #[test]
    fn an_output_that_is_also_an_input_gets_a_line_for_both() {
        let inputs = vec!["loopMIDI Port".to_owned(), "Keystation 49".to_owned()];
        let list = PortList::outputs(ports(), None, &inputs, None);
        assert_eq!(
            list.view().items,
            [
                "Built-in synthesizer",
                "Microsoft GS Wavetable Synth",
                "loopMIDI Port",
                "… and light the keys played on it",
            ],
            "only the output the system also lists as an input is paired"
        );
        assert_eq!(
            list.choice(3),
            Some(Choice::PortAndInput("loopMIDI Port".into()))
        );

        let list = PortList::outputs(ports(), Some("loopMIDI Port"), &inputs, None);
        assert_eq!(list.current, Some(2), "the output alone");
        let both = PortList::outputs(
            ports(),
            Some("loopMIDI Port"),
            &inputs,
            Some("loopMIDI Port"),
        );
        assert_eq!(both.current, Some(3), "the output with its input");
        let other = PortList::outputs(ports(), Some("loopMIDI Port"), &inputs, Some("Keystation"));
        assert_eq!(other.current, Some(2), "another input chosen");
    }

    #[test]
    fn a_list_drawn_elsewhere_names_the_device_on_its_line_for_both() {
        let inputs = vec!["loopMIDI Port".to_owned()];
        let list = PortList::outputs(ports(), Some("loopMIDI Port"), &inputs, None);
        assert_eq!(
            list.labels(),
            [
                "Built-in synthesizer",
                "Microsoft GS Wavetable Synth",
                "loopMIDI Port",
                "loopMIDI Port … and light the keys played on it",
            ]
        );
        assert_eq!(list.current(), Some(2));
        let none = PortList::new(Direction::In, Vec::new(), None);
        assert_eq!(none.labels(), ["No MIDI input"]);
        assert_eq!(none.current(), Some(0));
    }

    #[test]
    fn an_output_list_without_inputs_is_the_plain_list() {
        let list = PortList::outputs(ports(), Some("loopmidi"), &[], Some("loopMIDI Port"));
        assert_eq!(list.view().items.len(), 3);
        assert_eq!(list.current, Some(2));
    }

    #[test]
    fn the_selection_stops_at_the_ends() {
        let mut list = PortList::new(Direction::In, ports(), None);
        list.move_by(-1);
        assert_eq!(list.selected(), 0);
        list.move_by(5);
        assert_eq!(list.selected(), 2);
        let mut empty = PortList::new(Direction::In, Vec::new(), None);
        empty.move_by(1);
        assert_eq!(empty.selected(), 0, "only the first line");
    }

    fn names(names: &[&str]) -> Vec<String> {
        names.iter().map(|&name| name.to_owned()).collect()
    }

    #[test]
    fn a_device_paired_becomes_the_output_and_the_input() {
        let t0 = Instant::now();
        let before = names(&["USB Keys"]);
        let mut pairing = Pairing::new(&before, &before, t0);
        assert!(!pairing.due(t0), "not read again at once");
        let t1 = t0 + Pairing::EVERY;
        assert!(pairing.due(t1));
        assert_eq!(pairing.look(&before, &before, t1), Found::default());
        assert!(!pairing.due(t1), "read once a second");

        let now = names(&["USB Keys", "MD-BT01 Bluetooth", "Other BT"]);
        let inputs = names(&["USB Keys", "Other BT", "MD-BT01 Bluetooth"]);
        assert_eq!(
            pairing.look(&now, &inputs, t1 + Pairing::EVERY),
            Found {
                output: Some("MD-BT01 Bluetooth".into()),
                input: Some("MD-BT01 Bluetooth".into()),
            },
            "the input of the output's own name, over another new one"
        );
        assert!(pairing.done());
    }

    #[test]
    fn a_device_paired_one_way_at_a_time_gets_both() {
        let t0 = Instant::now();
        let before = names(&["USB Keys"]);
        let mut pairing = Pairing::new(&before, &[], t0);
        let found = pairing.look(&names(&["USB Keys", "BT Piano"]), &[], t0);
        assert_eq!(found.output.as_deref(), Some("BT Piano"));
        assert_eq!(found.input, None, "its input not listed yet");
        assert!(!pairing.done());
        let found = pairing.look(&names(&["USB Keys", "BT Piano"]), &names(&["BT Piano"]), t0);
        assert_eq!(
            found,
            Found {
                output: None,
                input: Some("BT Piano".into())
            }
        );
        assert!(pairing.done());
    }

    #[test]
    fn a_device_gone_and_back_counts_as_new_and_the_watch_ends() {
        let t0 = Instant::now();
        let keys = names(&["BT Piano"]);
        let mut pairing = Pairing::new(&keys, &keys, t0);
        assert_eq!(pairing.look(&[], &[], t0), Found::default());
        let found = pairing.look(&keys, &keys, t0);
        assert_eq!(found.output.as_deref(), Some("BT Piano"));
        assert!(!pairing.over(t0 + Pairing::LASTS / 2));
        assert!(pairing.over(t0 + Pairing::LASTS));
    }

    #[test]
    fn a_notice_is_worded_for_its_direction() {
        assert_eq!(
            notice(Direction::Out, Notice::Lost("USB Synth".into())),
            "MIDI out USB Synth lost: playing on the built-in synthesizer until it returns"
        );
        assert_eq!(
            notice(Direction::In, Notice::Back("Keys 49".into())),
            "MIDI in Keys 49 is back"
        );
        assert_eq!(
            tag_words(&Tag::OutMissing("Roland".into())),
            "Out: built-in (Roland missing)"
        );
    }
}
