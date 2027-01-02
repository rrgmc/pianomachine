//! The audio device lost and found again: what the app shows while it is gone, and the orders
//! that bring a newly opened output to where the song was.
//!
//! When the stream reports an error, or no device opened at the start, the song is paused where
//! it was and the reason is shown. The next Play opens the output again: a new
//! [`pm_audio::AudioOutput`], a synthesizer built from the SoundFont already loaded, and the song
//! loaded into it with its mutes, practice aids and position, then played. Nothing here touches a
//! device, so the transitions and the orders are tested on their own.

use std::sync::Arc;

use pm_audio::Command;
use pm_display::DrumTrack;
use pm_song::{NO_PART, Parts, Song};

use crate::practice::Practice;

/// Whether the audio output is open, and why not when it is not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Device {
    /// Open and running.
    Open,
    /// Not open: it failed, or never opened. The song waits at `paused_at_us` for the next Play,
    /// which opens it again.
    Lost {
        /// Why, as the library that failed said it.
        reason: String,
        /// Where the song is, in microseconds: where it stopped, or where it was moved to since.
        paused_at_us: u64,
    },
}

impl Device {
    /// No device opened at the start.
    pub fn never_opened(reason: impl Into<String>) -> Self {
        Self::Lost {
            reason: reason.into(),
            paused_at_us: 0,
        }
    }

    /// The open stream stopped with `reason` at `position_us`. Returns the notice to show.
    pub fn stopped(&mut self, reason: &str, position_us: u64) -> String {
        *self = Self::Lost {
            reason: reason.to_owned(),
            paused_at_us: position_us,
        };
        crate::words::say_hint_with(
            "audio-stopped",
            "audio-stopped-touch",
            &[("reason", reason.into())],
        )
    }

    /// Opening again failed with `reason`; the song still waits. Returns the notice to show.
    pub fn still_lost(&mut self, reason: &str) -> String {
        if let Self::Lost { reason: old, .. } = self {
            *old = reason.to_owned();
        }
        crate::words::say_with("audio-still-lost", &[("reason", reason.into())])
    }

    /// The output opened again. Returns the notice to show.
    pub fn reopened(&mut self) -> String {
        *self = Self::Open;
        crate::words::say("audio-back")
    }

    /// Whether the next Play has to open the output first.
    pub fn is_lost(&self) -> bool {
        matches!(self, Self::Lost { .. })
    }

    /// Where the song waits while the output is gone; `None` while it is open.
    pub fn paused_at_us(&self) -> Option<u64> {
        match self {
            Self::Open => None,
            Self::Lost { paused_at_us, .. } => Some(*paused_at_us),
        }
    }

    /// Moves where the song waits, as a seek would; nothing while the output is open, where the
    /// player seeks.
    pub fn seek(&mut self, position_us: u64) {
        if let Self::Lost { paused_at_us, .. } = self {
            *paused_at_us = position_us;
        }
    }

    /// The problem to show on both screens while the output is gone.
    pub fn problem(&self) -> Option<String> {
        match self {
            Self::Open => None,
            Self::Lost { reason, .. } => Some(crate::words::say_with(
                "audio-lost",
                &[("reason", reason.as_str().into())],
            )),
        }
    }
}

/// The song to bring back into a new output, and where it was.
pub struct SongPlace {
    /// The song.
    pub song: Arc<Song>,
    /// Its parts.
    pub parts: Arc<Parts>,
    /// The [`Command::Load`] number the app knows it by, kept so its position still counts.
    pub number: u64,
    /// Where it was, in microseconds.
    pub position_us: u64,
}

/// The orders that bring a newly opened output to where the old one was, once it has its
/// synthesizer: the settings that carry from song to song, then the song, its loop and
/// transpose, its position, and the MIDI port when the song went there (`to_midi`). Playing is
/// left to the caller. The mutes are not orders: set them in the new output's
/// [`pm_audio::Shared::mutes`] before sending these.
pub fn restore_commands(
    practice: &Practice,
    song: Option<SongPlace>,
    to_midi: bool,
) -> Vec<Command> {
    let mut commands = Vec::from(practice.lasting());
    if let Some(song) = song {
        commands.push(Command::Load(song.song, song.parts, song.number));
        commands.extend(carry_on_commands(practice, song.position_us, false));
    }
    if to_midi {
        commands.push(Command::MidiOut(true));
    }
    commands
}

/// The orders that bring a song just loaded to where it was: its loop and transpose from
/// `practice`, at `position_us`, playing on when `playing`. A song regrouped is loaded again and
/// carries on with these, as an output opened again does.
pub fn carry_on_commands(practice: &Practice, position_us: u64, playing: bool) -> Vec<Command> {
    let mut commands = Vec::new();
    if let (Some(a), Some(b)) = (practice.loop_a, practice.loop_b) {
        commands.push(Command::Loop(Some((a, b))));
    }
    if practice.transpose != 0 {
        commands.push(Command::Transpose(practice.transpose));
    }
    if position_us > 0 {
        commands.push(Command::Seek(position_us));
    }
    if playing {
        commands.push(Command::Play);
    }
    commands
}

/// Whether `part` sounds as its switches say: not `muted`, and `solo`ed if any part is. The notes
/// in no part ([`NO_PART`]) are muted by nothing, and fall silent while a part is soloed.
#[must_use]
pub fn part_audible(muted: &[bool], solo: &[bool], part: usize) -> bool {
    let soloing = solo.contains(&true);
    !muted.get(part).copied().unwrap_or(false)
        && (!soloing || solo.get(part).copied().unwrap_or(false))
}

/// Sets `mutes`, which the audio thread reads, to the parts silent as `muted` and `solo` say, the
/// notes in no part, and the drum keys of the tracks not `drum_audible`.
pub fn set_mutes(
    mutes: &pm_audio::Mutes,
    (muted, solo): (&[bool], &[bool]),
    drum_audible: impl Fn(DrumTrack) -> bool,
) {
    for part in 0..muted.len() {
        // Part numbers fit in a byte: `Parts` holds at most `MAX_PARTS`.
        mutes.set(part as u8, !part_audible(muted, solo, part));
    }
    mutes.set(NO_PART, !part_audible(muted, solo, usize::from(NO_PART)));
    for key in 0..128 {
        mutes.set_drum_key(key, !drum_audible(DrumTrack::of_key(key)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_device_lost_waits_where_the_song_stopped_until_it_opens_again() {
        let mut device = Device::Open;
        assert!(!device.is_lost());
        assert_eq!(device.problem(), None);
        let notice = device.stopped("device not available", 42_000_000);
        assert!(notice.contains("device not available"), "{notice}");
        assert!(device.is_lost());
        assert_eq!(device.paused_at_us(), Some(42_000_000));
        device.seek(47_000_000);
        assert_eq!(
            device.paused_at_us(),
            Some(47_000_000),
            "the arrows still move"
        );
        let notice = device.still_lost("no audio output device");
        assert_eq!(notice, "Still no sound: no audio output device");
        assert_eq!(
            device.problem().as_deref(),
            Some("No sound: no audio output device")
        );
        assert_eq!(
            device.paused_at_us(),
            Some(47_000_000),
            "a failed try keeps it"
        );
        device.reopened();
        assert_eq!(device, Device::Open);
        assert_eq!(device.paused_at_us(), None);
        device.seek(1);
        assert_eq!(device, Device::Open, "the player seeks while it is open");
    }

    #[test]
    fn no_device_at_the_start_waits_at_the_start() {
        let device = Device::never_opened("no audio output device");
        assert!(device.is_lost());
        assert_eq!(device.paused_at_us(), Some(0));
    }

    fn song() -> SongPlace {
        let song = Arc::new(Song::default());
        let parts = Arc::new(Parts::automatic(&song));
        SongPlace {
            song,
            parts,
            number: 7,
            position_us: 30_000_000,
        }
    }

    #[test]
    fn a_new_output_gets_the_settings_the_song_and_its_place() {
        let practice = Practice {
            speed: 75,
            loop_a: Some(10_000_000),
            loop_b: Some(20_000_000),
            loop_beat: None,
            transpose: -2,
            metronome: true,
            count_in: false,
            click_volume: 60,
            wait: false,
            wait_octaves: pm_display::WaitOctaves::Any,
            wait_chord: pm_display::WaitChord::Steady,
            wait_doubles: pm_display::WaitDoubles::NoBass,
        };
        let commands = restore_commands(&practice, Some(song()), true);
        let names: Vec<String> = commands.iter().map(describe).collect();
        assert_eq!(
            names,
            [
                "Speed 75",
                "Metronome true",
                "CountIn false",
                "ClickVolume 60",
                "WaitOctaves 255",
                "WaitChordTime 2000000",
                "WaitDoubles NoBass",
                "Load 7",
                "Loop 10000000-20000000",
                "Transpose -2",
                "Seek 30000000",
                "MidiOut true",
            ]
        );
    }

    #[test]
    fn a_song_regrouped_carries_on_where_it_was() {
        let practice = Practice {
            loop_a: Some(10_000_000),
            loop_b: Some(20_000_000),
            transpose: 3,
            ..Practice::default()
        };
        let names: Vec<String> = carry_on_commands(&practice, 15_000_000, true)
            .iter()
            .map(describe)
            .collect();
        assert_eq!(
            names,
            [
                "Loop 10000000-20000000",
                "Transpose 3",
                "Seek 15000000",
                "Play"
            ]
        );
        assert!(
            carry_on_commands(&Practice::default(), 0, false).is_empty(),
            "paused at the start with nothing set: the load alone"
        );
    }

    #[test]
    fn what_is_not_set_is_not_sent() {
        let practice = Practice {
            loop_a: Some(10_000_000),
            ..Practice::default()
        };
        let mut at_start = song();
        at_start.position_us = 0;
        let names: Vec<String> = restore_commands(&practice, Some(at_start), false)
            .iter()
            .map(describe)
            .collect();
        assert_eq!(
            names,
            [
                "Speed 100",
                "Metronome false",
                "CountIn true",
                "ClickVolume 100",
                "WaitOctaves 1",
                "WaitChordTime 1000000",
                "WaitDoubles All",
                "Load 7"
            ],
            "A alone loops nothing, no transpose, no seek to the start, no MIDI"
        );
        let names: Vec<String> = restore_commands(&practice, None, true)
            .iter()
            .map(describe)
            .collect();
        assert_eq!(
            names,
            [
                "Speed 100",
                "Metronome false",
                "CountIn true",
                "ClickVolume 100",
                "WaitOctaves 1",
                "WaitChordTime 1000000",
                "WaitDoubles All",
                "MidiOut true"
            ],
            "no song: only the settings"
        );
    }

    /// A command as text, for comparing: [`Command`] holds a synthesizer and is not comparable.
    fn describe(command: &Command) -> String {
        match command {
            Command::Load(_, _, number) => format!("Load {number}"),
            Command::Play => "Play".into(),
            Command::Pause => "Pause".into(),
            Command::Seek(us) => format!("Seek {us}"),
            Command::Synth(_) => "Synth".into(),
            Command::Speed(percent) => format!("Speed {percent}"),
            Command::Loop(Some((a, b))) => format!("Loop {a}-{b}"),
            Command::Loop(None) => "Loop off".into(),
            Command::Transpose(semitones) => format!("Transpose {semitones}"),
            Command::Metronome(on) => format!("Metronome {on}"),
            Command::CountIn(on) => format!("CountIn {on}"),
            Command::ClickVolume(percent) => format!("ClickVolume {percent}"),
            Command::MidiOut(on) => format!("MidiOut {on}"),
            Command::Wait(points) => format!("Wait {}", points.is_some()),
            Command::WaitOctaves(octaves) => format!("WaitOctaves {octaves}"),
            Command::WaitChordTime(us) => format!("WaitChordTime {us}"),
            Command::WaitDoubles(doubles) => format!("WaitDoubles {doubles:?}"),
        }
    }
}
