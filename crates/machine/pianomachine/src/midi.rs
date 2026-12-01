//! MIDI out and in, with the `midi` feature: the choices, the keys that change them, the fallback
//! to the built-in synthesizer while the chosen output is not there, and the status line's tags.

use pm_audio::{Command, MidiQueues};
use pm_midi::{Direction, Follow, Midi, Status, next_choice, status_tag};

/// The app's MIDI: the thread, what is chosen, and how each status was last seen.
pub struct MidiState {
    midi: Midi,
    /// The output chosen: a name or part of one; `None` for the built-in synthesizer.
    output: Option<String>,
    /// The input chosen; `None` for none.
    input: Option<String>,
    output_follow: Follow,
    input_follow: Follow,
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
    /// Starts the MIDI thread on the audio output's queues, with the output and input given on
    /// the command line (`--midi-out`, `--midi-in`) and thru on or off.
    pub fn start(
        queues: MidiQueues,
        output: Option<String>,
        input: Option<String>,
        thru: bool,
    ) -> Self {
        let midi = Midi::start(queues);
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
            output_follow: Follow::new(Direction::Out),
            input_follow: Follow::new(Direction::In),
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
        let mut changes = Changes::default();
        let status = self.midi.output_status();
        if let Some(update) = self.output_follow.update(self.output.as_deref(), &status) {
            changes.command = update.to_port.map(Command::MidiOut);
            changes.notices.extend(update.notice);
        }
        let status = self.midi.input_status();
        if let Some(update) = self.input_follow.update(self.input.as_deref(), &status) {
            changes.notices.extend(update.notice);
        }
        changes
    }

    /// Chooses the next output: the built-in synthesizer, then each port. Returns a notice when
    /// the choice is the built-in synthesizer; a port's comes when it opens.
    pub fn next_output(&mut self) -> Option<String> {
        let ports = Midi::outputs();
        self.output = next_choice(&ports, self.output.as_deref());
        self.midi.select_output(self.output.clone());
        match (&self.output, ports.is_empty()) {
            (None, true) => Some("No MIDI outputs: playing on the built-in synthesizer".into()),
            (None, false) => Some("Playing on the built-in synthesizer".into()),
            (Some(_), _) => None,
        }
    }

    /// Chooses the next input: none, then each port. Returns a notice when the choice is none.
    pub fn next_input(&mut self) -> Option<String> {
        let ports = Midi::inputs();
        self.input = next_choice(&ports, self.input.as_deref());
        self.midi.select_input(self.input.clone());
        match (&self.input, ports.is_empty()) {
            (None, true) => Some("No MIDI inputs".into()),
            (None, false) => Some("MIDI in off".into()),
            (Some(_), _) => None,
        }
    }

    /// Turns thru on or off; returns the notice.
    pub fn toggle_thru(&mut self) -> String {
        let on = !self.midi.thru();
        self.midi.set_thru(on);
        match (on, &self.input) {
            (true, None) => "Thru on: choose a MIDI input with I".into(),
            (true, Some(_)) => "Thru on: what you play sounds with the song".into(),
            (false, _) => "Thru off".into(),
        }
    }

    /// The keys held on the input, one bit per key: outside the drum channel, and on it.
    pub fn held(&self) -> (u128, u128) {
        (self.midi.held(), self.midi.held_drums())
    }

    /// The status line's tags: the output always, the input when one is chosen, and thru.
    pub fn tags(&self) -> Vec<String> {
        let mut tags: Vec<String> = [
            status_tag(
                Direction::Out,
                self.output.as_deref(),
                &self.midi.output_status(),
            ),
            status_tag(
                Direction::In,
                self.input.as_deref(),
                &self.midi.input_status(),
            ),
        ]
        .into_iter()
        .flatten()
        .collect();
        if self.midi.thru() {
            tags.push("Thru".into());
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
