//! Pocket's sound: the bank, the audio output and the song it plays, and where that song is.
//!
//! The pieces are the machine's ([`pm_machine_core::bank`], [`pm_machine_core::audio`],
//! [`pm_machine_core::clock`]); this joins them for one song at a time. A song is heard whole:
//! nothing is muted, and it plays at once from where it is, with no count-in, as All is the quick
//! look at a song. When the output is lost (a device unplugged) the song waits where it was and the
//! next Play opens it again, as in the full app.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Instant;

use pm_audio::{AudioOutput, Command};
use pm_machine_core::audio::{Device, SongPlace, restore_commands};
use pm_machine_core::clock::Clock;
use pm_machine_core::practice::Practice;
use pm_song::{Parts, Song};
use rustysynth::SoundFont;

/// The song shown, the bank and the output that plays it.
pub struct Player {
    /// The bank the output plays with; `None` when none loaded at all.
    soundfont: Option<Arc<SoundFont>>,
    /// The output, while it is open.
    audio: Option<AudioOutput>,
    /// Whether the output is open, and where the song waits when it is not.
    pub device: Device,
    /// The song's time as shown.
    clock: Clock,
    /// The practice aids: none in use in All, and no count-in.
    practice: Practice,
    /// The song loaded, with the number the output knows it by.
    song: Option<(Arc<Song>, Arc<Parts>, u64)>,
    /// The number of the last song loaded.
    number: u64,
}

impl Player {
    /// A player with `soundfont`, its output not open yet ([`Player::open`]).
    #[must_use]
    pub fn new(soundfont: Option<Arc<SoundFont>>) -> Self {
        Self {
            soundfont,
            audio: None,
            device: Device::never_opened(String::new()),
            clock: Clock::default(),
            practice: Practice {
                count_in: false,
                ..Practice::default()
            },
            song: None,
            number: 0,
        }
    }

    /// Opens the output and brings it to where the song is; says why when it does not open.
    pub fn open(&mut self) -> Result<(), String> {
        let mut audio = AudioOutput::open().map_err(|e| e.to_string())?;
        if let Some(soundfont) = &self.soundfont {
            audio.set_soundfont(soundfont).map_err(|e| e.to_string())?;
        }
        let place = self.song.as_ref().map(|(song, parts, number)| SongPlace {
            song: Arc::clone(song),
            parts: Arc::clone(parts),
            number: *number,
            position_us: self.device.paused_at_us().unwrap_or(0),
        });
        for command in restore_commands(&self.practice, place, false) {
            audio.send(command);
        }
        self.audio = Some(audio);
        self.device = Device::Open;
        Ok(())
    }

    /// Hands `song` to the output, paused at its start.
    pub fn load(&mut self, song: Arc<Song>, parts: Arc<Parts>) {
        self.number += 1;
        self.clock = Clock::default();
        self.device.seek(0);
        if let Some(audio) = &mut self.audio {
            audio.shared().mutes.clear();
            audio.send(Command::Load(
                Arc::clone(&song),
                Arc::clone(&parts),
                self.number,
            ));
        }
        self.song = Some((song, parts, self.number));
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

    /// Sends an order to the output. While it is gone, a seek moves where the song waits and the
    /// rest is dropped.
    fn send(&mut self, command: Command) {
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
            }
            (None, _) => {}
        }
    }

    /// Where the song is, as heard at `now`, and whether it plays.
    pub fn position(&mut self, now: Instant) -> (u64, bool) {
        let Some(audio) = &self.audio else {
            return (self.device.paused_at_us().unwrap_or(0), false);
        };
        let shared = audio.shared();
        if shared.song.load(Ordering::Acquire) != self.number {
            return (0, false);
        }
        let playing = shared.playing.load(Ordering::Acquire);
        let reported = shared.position_us.load(Ordering::Acquire);
        let moving = playing && shared.counting_in.load(Ordering::Acquire) == 0;
        // What is shown is what is heard: behind the reports by the lag the audio measures.
        let behind = shared.heard_lag_us.load(Ordering::Relaxed) as i64;
        let now_us = self
            .clock
            .now_at(reported, moving, self.practice.speed, behind, now);
        (now_us, playing)
    }

    /// Takes back what the audio thread is done with, and, when the output stopped, keeps where
    /// the song was and tries another at once on what is now the default device. Returns the
    /// notice to show, if any.
    pub fn tend(&mut self) -> Option<String> {
        let audio = self.audio.as_mut()?;
        audio.collect_retired();
        let reason = audio.failure().map(str::to_owned)?;
        let (now, playing) = self.position(Instant::now());
        self.audio = None;
        let notice = self.device.stopped(&reason, now);
        match self.open() {
            Ok(()) => {
                tracing::info!("audio output open again on the default device");
                if playing {
                    self.send(Command::Play);
                }
                Some(self.device.reopened())
            }
            Err(e) => {
                tracing::warn!("audio output not open again: {e}");
                self.device.still_lost(&e);
                Some(notice)
            }
        }
    }
}
