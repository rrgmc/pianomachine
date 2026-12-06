//! Pocket's sound: the bank, the audio output and the song it plays, the practice aids, the parts
//! muted, MIDI out and in, and where the song is.
//!
//! The pieces are the machine's ([`pm_machine_core::bank`], [`pm_machine_core::audio`],
//! [`pm_machine_core::clock`], [`pm_machine_core::practice`], `pm_machine_core::midi`); this joins
//! them for one song at a time.
//!
//! **What is heard follows the screen** ([`Player::hear`]): on All the whole song, nothing muted,
//! played at once with no count-in, as All is the quick look at a song; on the lanes the parts
//! muted there, and the count-in when the player has it on. The speed, the loop, the transpose and
//! the metronome are the same on both.
//!
//! When the output is lost (a device unplugged) the song waits where it was and the next Play
//! opens it again, as in the full app; with the `midi` feature MIDI follows the new output.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Instant;

use pm_audio::{AudioOutput, Command};
use pm_machine_core::audio::{Device, SongPlace, restore_commands, set_mutes};
use pm_machine_core::clock::Clock;
#[cfg(feature = "midi")]
use pm_machine_core::midi::{Choices, MidiState};
use pm_machine_core::practice::{LoopSet, Practice};
use pm_song::{Parts, Song};
use rustysynth::SoundFont;

/// What is heard: the whole song, or the parts as the lanes switch them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heard {
    /// The whole song, with no count-in: All.
    Whole,
    /// The parts muted and soloed here, by part number, counted in if the count-in is on: the lanes.
    Lanes(Vec<bool>, Vec<bool>),
}

/// The song shown, the bank and the output that plays it.
pub struct Player {
    /// The bank the output plays with; `None` when none loaded at all.
    pub soundfont: Option<Arc<SoundFont>>,
    /// The output, while it is open.
    pub audio: Option<AudioOutput>,
    /// Whether the output is open, and where the song waits when it is not.
    pub device: Device,
    /// Where the song waits while no output is open but the device is taken as open, before the
    /// start tries it: a screenshot's `--at`, which [`Device::seek`] drops while `Open`.
    waiting_us: u64,
    /// The song's time as shown.
    clock: Clock,
    /// The practice aids as the player set them: the count-in heard only on the lanes.
    pub practice: Practice,
    /// How much later than the sound the notes are drawn, in milliseconds: the person's note
    /// timing, as the full app's.
    pub note_timing_ms: i16,
    /// What is heard now.
    heard: Heard,
    /// The song loaded, with the number the output knows it by.
    song: Option<(Arc<Song>, Arc<Parts>, u64)>,
    /// The number of the last song loaded.
    number: u64,
    /// MIDI out and in, once an output has opened.
    #[cfg(feature = "midi")]
    pub midi: Option<MidiState>,
    /// What the command line chose for MIDI, until it starts.
    #[cfg(feature = "midi")]
    pub midi_choices: Choices,
}

impl Player {
    /// A player with `soundfont` and the practice aids `practice`, its output not open yet
    /// ([`Player::open`]).
    #[must_use]
    pub fn new(soundfont: Option<Arc<SoundFont>>, practice: Practice) -> Self {
        Self {
            soundfont,
            audio: None,
            // Taken as open until the start tries it, as the full app does: a screenshot never
            // opens it, and shows no problem for it.
            device: Device::Open,
            waiting_us: 0,
            clock: Clock::default(),
            practice,
            note_timing_ms: 0,
            heard: Heard::Whole,
            song: None,
            number: 0,
            #[cfg(feature = "midi")]
            midi: None,
            #[cfg(feature = "midi")]
            midi_choices: Choices::default(),
        }
    }

    /// The practice aids as the output is told them: the count-in only where it is heard.
    fn told(&self) -> Practice {
        Practice {
            count_in: self.practice.count_in && matches!(self.heard, Heard::Lanes(_, _)),
            ..self.practice.clone()
        }
    }

    /// Opens the output and brings it to where the song is; says why when it does not open.
    pub fn open(&mut self) -> Result<(), String> {
        #[cfg(not(feature = "midi"))]
        let mut audio = AudioOutput::open().map_err(|e| e.to_string())?;
        // MIDI keeps the audio output's clock, so it starts with it, and takes the queues of
        // every output opened after, as in the full app.
        #[cfg(feature = "midi")]
        let mut audio = {
            let (audio, queues) = AudioOutput::open_with_midi().map_err(|e| e.to_string())?;
            match &mut self.midi {
                Some(midi) => midi.replace_queues(queues),
                None => self.midi = Some(MidiState::start(queues, self.midi_choices.clone())),
            }
            audio
        };
        if let Some(soundfont) = &self.soundfont {
            audio.set_soundfont(soundfont).map_err(|e| e.to_string())?;
        }
        self.set_mutes_of(&audio);
        let place = self.song.as_ref().map(|(song, parts, number)| SongPlace {
            song: Arc::clone(song),
            parts: Arc::clone(parts),
            number: *number,
            position_us: self.waiting_at_us(),
        });
        for command in restore_commands(&self.told(), place, self.to_midi()) {
            audio.send(command);
        }
        self.audio = Some(audio);
        self.device = Device::Open;
        Ok(())
    }

    /// Whether the song goes to a MIDI port.
    fn to_midi(&self) -> bool {
        #[cfg(feature = "midi")]
        return self.midi.as_ref().is_some_and(MidiState::to_port);
        #[cfg(not(feature = "midi"))]
        false
    }

    /// Hands `song` to the output, paused at its start; the loop and the transpose are the
    /// song's, so they start again.
    pub fn load(&mut self, song: Arc<Song>, parts: Arc<Parts>) {
        self.number += 1;
        self.clock = Clock::default();
        self.device.seek(0);
        self.waiting_us = 0;
        self.practice.for_new_song();
        self.heard = Heard::Whole;
        if let Some(audio) = &mut self.audio {
            audio.shared().mutes.clear();
            audio.send(Command::Load(
                Arc::clone(&song),
                Arc::clone(&parts),
                self.number,
            ));
            for command in [Command::Loop(None), Command::Transpose(0)] {
                audio.send(command);
            }
            audio.send(Command::CountIn(false));
        }
        self.song = Some((song, parts, self.number));
    }

    /// Hears `heard` from now on: its mutes and its count-in.
    pub fn hear(&mut self, heard: Heard) {
        if self.heard == heard {
            return;
        }
        self.heard = heard;
        if let Some(audio) = &self.audio {
            self.set_mutes_of(audio);
        }
        let count_in = self.told().count_in;
        self.send(Command::CountIn(count_in));
    }

    /// Sets `audio`'s mutes to what is heard.
    fn set_mutes_of(&self, audio: &AudioOutput) {
        let mutes = &audio.shared().mutes;
        match &self.heard {
            Heard::Whole => mutes.clear(),
            Heard::Lanes(muted, solo) => set_mutes(mutes, (muted, solo), |_| true),
        }
    }

    /// Stops the song, leaving it where it is, for the song list.
    pub fn pause(&mut self) {
        if self.position(Instant::now()).1 {
            self.send(Command::Pause);
        }
    }

    /// Plays the song, or pauses it while it plays. A lost output is opened again first.
    pub fn play_pause(&mut self) {
        let (_, playing) = self.position(Instant::now());
        if playing {
            self.send(Command::Pause);
        } else if !self.device.is_lost() || self.open().is_ok() {
            self.send(Command::Play);
        }
    }

    /// Moves the song to `position_us`.
    pub fn seek(&mut self, position_us: u64) {
        self.send(Command::Seek(position_us));
    }

    /// Back to the start, or to A while a loop starts there.
    pub fn home(&mut self) {
        self.seek(self.practice.home());
    }

    /// One step faster (`up`) or slower, by `step` percent; whether it changed.
    pub fn step_speed(&mut self, up: bool, step: u16) -> bool {
        let command = self.practice.step_speed_by(up, step);
        self.send_some(command)
    }

    /// A semitone up (`up`) or down; whether it changed.
    pub fn step_transpose(&mut self, up: bool) -> bool {
        let command = self.practice.step_transpose(up);
        self.send_some(command)
    }

    /// The click louder (`up`) or quieter; whether it changed.
    pub fn step_click_volume(&mut self, up: bool) -> bool {
        let command = self.practice.step_click_volume(up);
        self.send_some(command)
    }

    /// The metronome on or off.
    pub fn toggle_metronome(&mut self) {
        let command = self.practice.toggle_metronome();
        self.send(command);
    }

    /// The count-in on or off: heard on the lanes only.
    pub fn toggle_count_in(&mut self) {
        self.practice.count_in = !self.practice.count_in;
        let count_in = self.told().count_in;
        self.send(Command::CountIn(count_in));
    }

    /// Sets A where the song is now.
    pub fn set_a(&mut self) {
        let (now, _) = self.position(Instant::now());
        let command = self.practice.set_a(now);
        self.send(command);
    }

    /// Sets B where the song is now, closing the loop; the message id of why not, when refused.
    pub fn set_b(&mut self) -> Result<(), &'static str> {
        let (now, _) = self.position(Instant::now());
        match self.practice.set_b(now) {
            LoopSet::Set(commands) => {
                for command in commands {
                    self.send(command);
                }
                Ok(())
            }
            LoopSet::Refused(why) => Err(why),
        }
    }

    /// Clears the loop.
    pub fn clear_loop(&mut self) {
        let command = self.practice.clear_loop();
        self.send(command);
    }

    /// Sends `command` if there is one; whether there was.
    fn send_some(&mut self, command: Option<Command>) -> bool {
        command.map(|c| self.send(c)).is_some()
    }

    /// Sends an order to the output. While it is gone, a seek moves where the song waits and the
    /// rest is dropped: the practice aids are told again when it opens.
    pub fn send(&mut self, command: Command) {
        match (&mut self.audio, command) {
            (Some(audio), command) => {
                audio.send(command);
            }
            (None, Command::Seek(position_us)) => {
                let end = self
                    .song
                    .as_ref()
                    .map_or(0, |(song, _, _)| song.duration_us);
                self.device.seek(position_us.min(end));
                self.waiting_us = position_us.min(end);
            }
            (None, _) => {}
        }
    }

    /// Where the song waits while the output is not open.
    fn waiting_at_us(&self) -> u64 {
        self.device.paused_at_us().unwrap_or(self.waiting_us)
    }

    /// Where the song is, as heard at `now`, and whether it plays.
    pub fn position(&mut self, now: Instant) -> (u64, bool) {
        let Some(audio) = &self.audio else {
            return (self.waiting_at_us(), false);
        };
        let shared = audio.shared();
        if shared.song.load(Ordering::Acquire) != self.number {
            return (0, false);
        }
        let playing = shared.playing.load(Ordering::Acquire);
        let reported = shared.position_us.load(Ordering::Acquire);
        let moving = playing && shared.counting_in.load(Ordering::Acquire) == 0;
        // What is shown is what is heard: behind the reports by the lag the audio measures, and
        // the person's note timing.
        let heard_lag = shared.heard_lag_us.load(Ordering::Relaxed) as i64;
        let behind = heard_lag + i64::from(self.note_timing_ms) * 1_000;
        let now_us = self
            .clock
            .now_at(reported, moving, self.practice.speed, behind, now);
        (now_us, playing)
    }

    /// The beats of the count-in left, while it counts.
    #[must_use]
    pub fn counting_in(&self) -> u8 {
        self.audio
            .as_ref()
            .map_or(0, |a| a.shared().counting_in.load(Ordering::Acquire))
    }

    /// Takes back what the audio thread is done with, follows the MIDI ports, and, when the
    /// output stopped, keeps where the song was and tries another at once on what is now the
    /// default device. Returns the notices to show.
    pub fn tend(&mut self) -> Vec<String> {
        let mut notices = Vec::new();
        #[cfg(feature = "midi")]
        if let Some(midi) = &mut self.midi {
            let changes = midi.poll();
            notices.extend(changes.notices);
            if let Some(command) = changes.command {
                self.send(command);
            }
        }
        let Some(audio) = self.audio.as_mut() else {
            return notices;
        };
        audio.collect_retired();
        let Some(reason) = audio.failure().map(str::to_owned) else {
            return notices;
        };
        let (now, playing) = self.position(Instant::now());
        self.audio = None;
        let notice = self.device.stopped(&reason, now);
        match self.open() {
            Ok(()) => {
                tracing::info!("audio output open again on the default device");
                if playing {
                    self.send(Command::Play);
                }
                notices.push(self.device.reopened());
            }
            Err(e) => {
                tracing::warn!("audio output not open again: {e}");
                self.device.still_lost(&e);
                notices.push(notice);
            }
        }
        notices
    }

    /// The keys held on the MIDI input, one bit per key: outside its drum channel, and on it.
    #[must_use]
    pub fn held(&self) -> (u128, u128) {
        #[cfg(feature = "midi")]
        if let Some(midi) = &self.midi {
            return midi.held();
        }
        (0, 0)
    }

    /// Plays `soundfont` from now on: on the output, and on an output opened later. Says why
    /// the output refused it.
    pub fn set_soundfont(&mut self, soundfont: Arc<SoundFont>) -> Result<(), String> {
        if let Some(audio) = &mut self.audio {
            audio.set_soundfont(&soundfont).map_err(|e| e.to_string())?;
        }
        self.soundfont = Some(soundfont);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_count_in_is_told_on_the_lanes_only() {
        let mut player = Player::new(None, Practice::default());
        assert!(player.practice.count_in);
        assert!(!player.told().count_in, "All plays at once");
        player.hear(Heard::Lanes(vec![true, false], vec![false, false]));
        assert!(player.told().count_in);
        player.toggle_count_in();
        assert!(!player.told().count_in);
        player.hear(Heard::Whole);
        player.toggle_count_in();
        assert!(player.practice.count_in && !player.told().count_in);
    }

    #[test]
    fn a_new_song_starts_its_loop_and_transpose_again_and_keeps_the_rest() {
        let mut player = Player::new(None, Practice::default());
        player.step_speed(false, 5);
        player.step_transpose(true);
        player.practice.loop_a = Some(1);
        player.toggle_metronome();
        player.load(Arc::new(Song::default()), Arc::new(Parts::default()));
        assert_eq!(player.practice.speed, 95);
        assert_eq!(player.practice.transpose, 0);
        assert_eq!(player.practice.loop_a, None);
        assert!(player.practice.metronome);
    }

    #[test]
    fn a_seek_before_the_output_opens_moves_where_the_song_waits() {
        let mut player = Player::new(None, Practice::default());
        let song = Song {
            duration_us: 30_000_000,
            ..Song::default()
        };
        player.load(Arc::new(song), Arc::new(Parts::default()));
        player.seek(15_000_000);
        assert_eq!(player.position(Instant::now()), (15_000_000, false));
        player.seek(99_000_000);
        assert_eq!(
            player.position(Instant::now()).0,
            30_000_000,
            "held at the end"
        );
        player.load(Arc::new(Song::default()), Arc::new(Parts::default()));
        assert_eq!(
            player.position(Instant::now()).0,
            0,
            "a new song starts at the start"
        );
    }
}
