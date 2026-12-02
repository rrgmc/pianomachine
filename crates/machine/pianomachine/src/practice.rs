//! The practice aids as the player has set them: the UI's copy, sent to the audio thread as
//! [`Command`]s and shown in the status line.

use pm_audio::Command;

use crate::words::{say, say_with};

/// The speed's step, and its slowest and fastest, in percent.
pub const SPEED_STEP: u16 = 5;
/// The slowest speed the keys reach, in percent.
pub const SPEED_MIN: u16 = 25;
/// The fastest speed the keys reach, in percent.
pub const SPEED_MAX: u16 = 150;

/// The furthest the player transposes, in semitones either way.
pub const TRANSPOSE_MAX: i8 = 12;

/// The click volume's step, in percent.
pub const CLICK_VOLUME_STEP: u16 = 10;

/// The shortest loop B can close, in microseconds.
pub const MIN_LOOP_US: u64 = 250_000;

/// The practice aids' settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Practice {
    /// How fast the song plays, in percent of its tempo.
    pub speed: u16,
    /// The loop's start, in microseconds; with no B it does not loop yet.
    pub loop_a: Option<u64>,
    /// The loop's end, in microseconds, always after A.
    pub loop_b: Option<u64>,
    /// Semitones the player transposes by, on top of a package's own transpose.
    pub transpose: i8,
    /// Whether a click sounds on every beat.
    pub metronome: bool,
    /// Whether playing from the start or from A counts a bar in first.
    pub count_in: bool,
    /// How loud the metronome's and count-in's clicks are, in percent of their own level.
    pub click_volume: u16,
}

impl Default for Practice {
    fn default() -> Self {
        Self {
            speed: 100,
            loop_a: None,
            loop_b: None,
            transpose: 0,
            metronome: false,
            count_in: true,
            click_volume: 100,
        }
    }
}

/// What setting a loop point did.
pub enum LoopSet {
    /// It was set: send these.
    Set(Vec<Command>),
    /// It was refused, for the reason this message id says.
    Refused(&'static str),
}

impl Practice {
    /// What a newly opened song starts with: the loop and the transpose are the song's, the rest
    /// carries over.
    pub fn for_new_song(&mut self) {
        self.loop_a = None;
        self.loop_b = None;
        self.transpose = 0;
    }

    /// A semitone up (`up`) or down; the command to send, if it changed.
    pub fn step_transpose(&mut self, up: bool) -> Option<Command> {
        let transpose = if up {
            (self.transpose + 1).min(TRANSPOSE_MAX)
        } else {
            (self.transpose - 1).max(-TRANSPOSE_MAX)
        };
        (transpose != self.transpose).then(|| {
            self.transpose = transpose;
            Command::Transpose(transpose)
        })
    }

    /// Sets A at `now_us`, dropping B: the loop waits for a new B.
    pub fn set_a(&mut self, now_us: u64) -> Command {
        self.loop_a = Some(now_us);
        self.loop_b = None;
        Command::Loop(None)
    }

    /// Sets B at `now_us`, closing the loop and going back to A; refused without an A before it.
    pub fn set_b(&mut self, now_us: u64) -> LoopSet {
        let Some(a) = self.loop_a else {
            return LoopSet::Refused("notice-loop-a-first");
        };
        if now_us < a + MIN_LOOP_US {
            return LoopSet::Refused("notice-loop-b-after-a");
        }
        self.loop_b = Some(now_us);
        LoopSet::Set(vec![Command::Loop(Some((a, now_us))), Command::Seek(a)])
    }

    /// Clears the loop.
    pub fn clear_loop(&mut self) -> Command {
        self.loop_a = None;
        self.loop_b = None;
        Command::Loop(None)
    }

    /// Turns the metronome on or off.
    pub fn toggle_metronome(&mut self) -> Command {
        self.metronome = !self.metronome;
        Command::Metronome(self.metronome)
    }

    /// Turns the count-in on or off.
    pub fn toggle_count_in(&mut self) -> Command {
        self.count_in = !self.count_in;
        Command::CountIn(self.count_in)
    }

    /// The commands that give the audio thread every setting that carries from song to song.
    pub fn lasting(&self) -> [Command; 4] {
        [
            Command::Speed(self.speed),
            Command::Metronome(self.metronome),
            Command::CountIn(self.count_in),
            Command::ClickVolume(self.click_volume),
        ]
    }

    /// The click one step louder (`up`) or quieter, within [`pm_audio::CLICK_VOLUME_RANGE`]; the
    /// command to send, if it changed.
    pub fn step_click_volume(&mut self, up: bool) -> Option<Command> {
        let (min, max) = (
            *pm_audio::CLICK_VOLUME_RANGE.start(),
            *pm_audio::CLICK_VOLUME_RANGE.end(),
        );
        let volume = if up {
            (self.click_volume + CLICK_VOLUME_STEP).min(max)
        } else {
            self.click_volume.saturating_sub(CLICK_VOLUME_STEP).max(min)
        };
        (volume != self.click_volume).then(|| {
            self.click_volume = volume;
            Command::ClickVolume(volume)
        })
    }

    /// Where Home goes: A when it is set, else the start.
    pub fn home(&self) -> u64 {
        self.loop_a.unwrap_or(0)
    }

    /// One step faster (`up`) or slower; the command to send, if the speed changed.
    pub fn step_speed(&mut self, up: bool) -> Option<Command> {
        let speed = if up {
            (self.speed + SPEED_STEP).min(SPEED_MAX)
        } else {
            self.speed.saturating_sub(SPEED_STEP).max(SPEED_MIN)
        };
        (speed != self.speed).then(|| {
            self.speed = speed;
            Command::Speed(speed)
        })
    }

    /// What is set, as short tags for the status line: nothing when everything is as the song
    /// is.
    pub fn tags(&self) -> Vec<String> {
        let mut tags = Vec::new();
        if self.speed != 100 {
            tags.push(say_with("tag-speed", &[("percent", self.speed.into())]));
        }
        if self.transpose != 0 {
            let signed = format!("{:+}", self.transpose);
            tags.push(say_with("tag-transpose", &[("signed", signed.into())]));
        }
        match (self.loop_a, self.loop_b) {
            (Some(a), Some(b)) => tags.push(say_with(
                "tag-loop",
                &[("from", clock_time(a).into()), ("to", clock_time(b).into())],
            )),
            (Some(a), None) => tags.push(say_with("tag-loop-a", &[("at", clock_time(a).into())])),
            _ => {}
        }
        if self.metronome {
            tags.push(say("tag-metronome"));
        }
        if !self.count_in {
            tags.push(say("tag-no-count-in"));
        }
        if self.click_volume != 100 {
            tags.push(say_with(
                "tag-click",
                &[("percent", self.click_volume.into())],
            ));
        }
        tags
    }
}

/// A loop given as `A,B` in seconds (`--loop 10,20.5`), in microseconds; `None` unless B is at
/// least [`MIN_LOOP_US`] after A, as the B key requires.
pub fn parse_loop(text: &str) -> Option<(u64, u64)> {
    let (a, b) = text.split_once(',')?;
    let seconds = |s: &str| {
        s.trim()
            .parse::<f64>()
            .ok()
            .filter(|s| s.is_finite() && *s >= 0.0)
            .map(|s| (s * 1_000_000.0).round() as u64)
    };
    let (a, b) = (seconds(a)?, seconds(b)?);
    (b >= a + MIN_LOOP_US).then_some((a, b))
}

/// `m:ss`.
pub fn clock_time(us: u64) -> String {
    let s = us / 1_000_000;
    format!("{}:{:02}", s / 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_steps_stop_at_the_ends() {
        let mut practice = Practice::default();
        assert!(practice.tags().is_empty());
        assert!(matches!(
            practice.step_speed(false),
            Some(Command::Speed(95))
        ));
        assert_eq!(practice.tags(), vec!["Speed 95%"]);
        for _ in 0..30 {
            practice.step_speed(false);
        }
        assert_eq!(practice.speed, SPEED_MIN);
        assert!(practice.step_speed(false).is_none());
        for _ in 0..30 {
            practice.step_speed(true);
        }
        assert_eq!(practice.speed, SPEED_MAX);
    }

    #[test]
    fn b_closes_a_loop_only_after_a() {
        let mut practice = Practice::default();
        assert!(matches!(practice.set_b(5_000_000), LoopSet::Refused(_)));
        practice.set_a(10_000_000);
        assert_eq!(practice.tags(), vec!["A 0:10"]);
        assert!(matches!(practice.set_b(10_100_000), LoopSet::Refused(_)));
        let LoopSet::Set(commands) = practice.set_b(20_000_000) else {
            panic!("B refused");
        };
        assert!(matches!(
            commands[..],
            [
                Command::Loop(Some((10_000_000, 20_000_000))),
                Command::Seek(10_000_000)
            ]
        ));
        assert_eq!(practice.tags(), vec!["Loop 0:10-0:20"]);
        assert_eq!(practice.home(), 10_000_000);
        assert!(
            matches!(practice.set_a(12_000_000), Command::Loop(None)),
            "a new A waits for B"
        );
        practice.clear_loop();
        assert_eq!(practice.home(), 0);
        assert!(practice.tags().is_empty());
    }

    #[test]
    fn the_click_volume_steps_within_its_range_and_carries_over() {
        let mut practice = Practice::default();
        assert!(matches!(
            practice.step_click_volume(false),
            Some(Command::ClickVolume(90))
        ));
        assert_eq!(practice.tags(), vec!["Click 90%"]);
        for _ in 0..30 {
            practice.step_click_volume(false);
        }
        assert_eq!(practice.click_volume, 10);
        assert!(practice.step_click_volume(false).is_none());
        for _ in 0..30 {
            practice.step_click_volume(true);
        }
        assert_eq!(practice.click_volume, 200);
        practice.for_new_song();
        assert_eq!(practice.click_volume, 200);
        assert!(matches!(practice.lasting()[3], Command::ClickVolume(200)));
    }

    #[test]
    fn a_loop_is_given_in_seconds() {
        assert_eq!(parse_loop("10,20.5"), Some((10_000_000, 20_500_000)));
        assert_eq!(parse_loop(" 0 , 0.25 "), Some((0, 250_000)));
        assert_eq!(parse_loop("10,10.1"), None, "too short");
        assert_eq!(parse_loop("20,10"), None, "B before A");
        assert_eq!(parse_loop("-1,10"), None);
        assert_eq!(parse_loop("10"), None);
        assert_eq!(parse_loop("a,b"), None);
    }

    #[test]
    fn transpose_steps_by_semitones_within_an_octave() {
        let mut practice = Practice::default();
        assert!(matches!(
            practice.step_transpose(true),
            Some(Command::Transpose(1))
        ));
        assert_eq!(practice.tags(), vec!["Transpose +1"]);
        for _ in 0..30 {
            practice.step_transpose(false);
        }
        assert_eq!(practice.transpose, -TRANSPOSE_MAX);
        assert!(practice.step_transpose(false).is_none());
        practice.for_new_song();
        assert_eq!(practice.transpose, 0);
    }
}
