//! The practice aids as the player has set them: the UI's copy, sent to the audio thread as
//! [`Command`]s and shown in the status line.

use pm_audio::Command;
use pm_display::{WaitChord, WaitDoubles, WaitOctaves};
use pm_song::Song;

/// A song's own tempo, in percent: the speed a song opens at until the player sets another for it.
pub const SPEED_FULL: u16 = 100;
/// The speed's step, and its slowest and fastest, in percent.
pub const SPEED_STEP: u16 = 5;
/// The speed's larger step, in percent, on a right-click in the Practice panel.
pub const SPEED_BIG_STEP: u16 = 10;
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

/// How late a player marks a loop's end in a song playing, in microseconds of real time: they
/// press once they have heard the beat.
const PRESS_LATE_US: u64 = 150_000;

/// The practice aids' settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Practice {
    /// How fast the song plays, in percent of its tempo.
    pub speed: u16,
    /// The loop's start, in microseconds; with no B it does not loop yet.
    pub loop_a: Option<u64>,
    /// The loop's end, in microseconds, always after A.
    pub loop_b: Option<u64>,
    /// Where [`Practice::press_a`] put A, which closing the loop can move ahead for a note played
    /// early: closing it again starts from here. `None` with A set at an exact moment.
    pub loop_beat: Option<u64>,
    /// Semitones the player transposes by, on top of a package's own transpose.
    pub transpose: i8,
    /// Whether a click sounds on every beat.
    pub metronome: bool,
    /// Whether playing from the start or from A counts a bar in first.
    pub count_in: bool,
    /// How loud the metronome's and count-in's clicks are, in percent of their own level.
    pub click_volume: u16,
    /// Wait mode: the song stops at each note of the wait lane until the player strikes it. The
    /// song's own, kept beside its speed.
    pub wait: bool,
    /// In which octaves wait mode takes a note awaited: the player's keyboard's, carried from
    /// song to song.
    pub wait_octaves: WaitOctaves,
    /// How long apart wait mode takes the keys of one chord: the player's, carried from song to
    /// song.
    pub wait_chord: WaitChord,
    /// Which keys of a note doubled in a chord wait mode goes on without: the player's, carried
    /// from song to song.
    pub wait_doubles: WaitDoubles,
}

/// What the audio thread is told for `doubles`.
fn doubles(doubles: WaitDoubles) -> pm_audio::Doubles {
    match doubles {
        WaitDoubles::All => pm_audio::Doubles::All,
        WaitDoubles::NoBass => pm_audio::Doubles::NoBass,
        WaitDoubles::One => pm_audio::Doubles::One,
    }
}

impl Default for Practice {
    fn default() -> Self {
        Self {
            speed: SPEED_FULL,
            loop_a: None,
            loop_b: None,
            loop_beat: None,
            transpose: 0,
            metronome: false,
            count_in: true,
            click_volume: 100,
            wait: false,
            wait_octaves: WaitOctaves::default(),
            wait_chord: WaitChord::default(),
            wait_doubles: WaitDoubles::default(),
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
    /// What a newly opened song starts with: the loop and the transpose are the song's, and so are
    /// the speed, `speed` (what it was left at, or [`SPEED_FULL`]), and wait mode, `wait` (as it
    /// was left, or off); the rest carries over.
    pub fn for_new_song(&mut self, speed: u16, wait: bool) {
        self.speed = speed.clamp(SPEED_MIN, SPEED_MAX);
        self.wait = wait;
        self.loop_a = None;
        self.loop_b = None;
        self.loop_beat = None;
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

    /// What the player marked by pressing at `now_us`: a little before it in a song `playing`, by
    /// how far the song moves, at its speed, in the time they are late ([`PRESS_LATE_US`]).
    fn marked(&self, now_us: u64, playing: bool) -> u64 {
        let late = if playing {
            PRESS_LATE_US * u64::from(self.speed) / 100
        } else {
            0
        };
        now_us.saturating_sub(late)
    }

    /// Sets A where a press at `now_us` marks it in `song`: on the beat
    /// ([`Song::loop_start`]).
    pub fn press_a(&mut self, song: &Song, now_us: u64, playing: bool) -> Command {
        let a = song.loop_start(self.marked(now_us, playing));
        let command = self.set_a(a);
        self.loop_beat = Some(a);
        command
    }

    /// Sets B where a press at `now_us` marks it in `song`, making whole bars or beats with A
    /// ([`Song::loop_end`]), which can move A a little ahead; refused as [`Practice::set_b`] is.
    pub fn press_b(&mut self, song: &Song, now_us: u64, playing: bool) -> LoopSet {
        let Some(a) = self.loop_beat.or(self.loop_a) else {
            return LoopSet::Refused("notice-loop-a-first");
        };
        if now_us <= a {
            return LoopSet::Refused("notice-loop-b-after-a");
        }
        let (a, b) = song.loop_end(a, self.marked(now_us, playing), MIN_LOOP_US);
        self.close_loop(a, b)
    }

    /// Sets A at `now_us` exactly, dropping B: the loop waits for a new B.
    pub fn set_a(&mut self, now_us: u64) -> Command {
        self.loop_a = Some(now_us);
        self.loop_beat = None;
        self.loop_b = None;
        Command::Loop(None)
    }

    /// Sets B at `now_us` exactly, closing the loop and going back to A; refused without an A
    /// before it.
    pub fn set_b(&mut self, now_us: u64) -> LoopSet {
        let Some(a) = self.loop_a else {
            return LoopSet::Refused("notice-loop-a-first");
        };
        if now_us < a + MIN_LOOP_US {
            return LoopSet::Refused("notice-loop-b-after-a");
        }
        self.close_loop(a, now_us)
    }

    /// Loops from `a` to `b`, going back to A.
    fn close_loop(&mut self, a: u64, b: u64) -> LoopSet {
        self.loop_a = Some(a);
        self.loop_b = Some(b);
        LoopSet::Set(vec![Command::Loop(Some((a, b))), Command::Seek(a)])
    }

    /// Clears the loop.
    pub fn clear_loop(&mut self) -> Command {
        self.loop_a = None;
        self.loop_b = None;
        self.loop_beat = None;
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
    pub fn lasting(&self) -> [Command; 7] {
        [
            Command::Speed(self.speed),
            Command::Metronome(self.metronome),
            Command::CountIn(self.count_in),
            Command::ClickVolume(self.click_volume),
            Command::WaitOctaves(self.wait_octaves.reach()),
            Command::WaitChordTime(self.wait_chord.micros()),
            Command::WaitDoubles(doubles(self.wait_doubles)),
        ]
    }

    /// Sets how long apart wait mode takes a chord's keys; the command to send, if it changed.
    pub fn set_wait_chord(&mut self, chord: WaitChord) -> Option<Command> {
        (chord != self.wait_chord).then(|| {
            self.wait_chord = chord;
            Command::WaitChordTime(chord.micros())
        })
    }

    /// Sets which keys of a note doubled in a chord wait mode goes on without; the command to
    /// send, if it changed.
    pub fn set_wait_doubles(&mut self, choice: WaitDoubles) -> Option<Command> {
        (choice != self.wait_doubles).then(|| {
            self.wait_doubles = choice;
            Command::WaitDoubles(doubles(choice))
        })
    }

    /// Sets in which octaves wait mode takes a note; the command to send, if it changed.
    pub fn set_wait_octaves(&mut self, octaves: WaitOctaves) -> Option<Command> {
        (octaves != self.wait_octaves).then(|| {
            self.wait_octaves = octaves;
            Command::WaitOctaves(octaves.reach())
        })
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
        self.step_speed_by(up, SPEED_STEP)
    }

    /// Faster (`up`) or slower by `step` percent; the command to send, if the speed changed.
    pub fn step_speed_by(&mut self, up: bool, step: u16) -> Option<Command> {
        let speed = if up {
            (self.speed + step).min(SPEED_MAX)
        } else {
            self.speed.saturating_sub(step).max(SPEED_MIN)
        };
        (speed != self.speed).then(|| {
            self.speed = speed;
            Command::Speed(speed)
        })
    }
}

impl Practice {
    /// Reads `option`, a practice aid's switch on the command line, taking its value from
    /// `value`: `--speed`, `--transpose`, `--loop`, `--metronome`, `--no-count-in`,
    /// `--click-volume`, `--wait-octaves`, `--wait-chord`, `--wait-doubles` and `--wait-bass` (its
    /// older form: `needed` is `all`, `optional` is `no-bass`). Returns whether it was one.
    pub fn option(
        &mut self,
        option: &str,
        value: impl FnOnce() -> Option<std::ffi::OsString>,
    ) -> anyhow::Result<bool> {
        use anyhow::Context;
        match option {
            "--metronome" => self.metronome = true,
            "--wait-octaves" => {
                self.wait_octaves = value()
                    .and_then(|s| WaitOctaves::from_name(s.to_str()?))
                    .context("--wait-octaves needs exact, near or any")?;
            }
            "--wait-chord" => {
                self.wait_chord = value()
                    .and_then(|s| WaitChord::from_name(s.to_str()?))
                    .context("--wait-chord needs 1s, 2s or 3s")?;
            }
            "--wait-doubles" => {
                self.wait_doubles = value()
                    .and_then(|s| WaitDoubles::from_name(s.to_str()?))
                    .context("--wait-doubles needs all, no-bass or one")?;
            }
            "--wait-bass" => {
                self.wait_doubles = match value().as_ref().and_then(|s| s.to_str()) {
                    Some("optional") => WaitDoubles::NoBass,
                    Some("needed") => WaitDoubles::All,
                    _ => anyhow::bail!("--wait-bass needs optional or needed"),
                };
            }
            "--no-count-in" => self.count_in = false,
            "--click-volume" => {
                self.click_volume = value()
                    .and_then(|s| s.to_str()?.trim_end_matches('%').parse().ok())
                    .filter(|p| pm_audio::CLICK_VOLUME_RANGE.contains(p))
                    .with_context(|| {
                        format!(
                            "--click-volume needs a percent from {} to {}",
                            pm_audio::CLICK_VOLUME_RANGE.start(),
                            pm_audio::CLICK_VOLUME_RANGE.end()
                        )
                    })?;
            }
            "--loop" => {
                let (a, b) = value()
                    .as_ref()
                    .and_then(|s| s.to_str())
                    .and_then(parse_loop)
                    .context("--loop needs A,B in seconds, B at least a quarter second after A")?;
                self.loop_a = Some(a);
                self.loop_b = Some(b);
            }
            "--transpose" => {
                self.transpose = value()
                    .and_then(|s| s.to_str()?.trim_start_matches('+').parse().ok())
                    .filter(|t: &i8| t.abs() <= TRANSPOSE_MAX)
                    .with_context(|| {
                        format!(
                            "--transpose needs semitones from -{TRANSPOSE_MAX} to {TRANSPOSE_MAX}"
                        )
                    })?;
            }
            "--speed" => {
                self.speed = value()
                    .and_then(|s| s.to_str()?.trim_end_matches('%').parse().ok())
                    .filter(|p| pm_audio::SPEED_RANGE.contains(p))
                    .with_context(|| {
                        format!(
                            "--speed needs a percent from {} to {}",
                            pm_audio::SPEED_RANGE.start(),
                            pm_audio::SPEED_RANGE.end()
                        )
                    })?;
            }
            _ => return Ok(false),
        }
        Ok(true)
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
        assert!(matches!(
            practice.step_speed(false),
            Some(Command::Speed(95))
        ));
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
    fn speed_big_steps_go_by_ten_and_stop_at_the_ends() {
        let mut practice = Practice::default();
        assert!(matches!(
            practice.step_speed_by(false, SPEED_BIG_STEP),
            Some(Command::Speed(90))
        ));
        assert!(matches!(
            practice.step_speed_by(false, SPEED_BIG_STEP),
            Some(Command::Speed(80))
        ));
        practice.speed = 30;
        assert!(matches!(
            practice.step_speed_by(false, SPEED_BIG_STEP),
            Some(Command::Speed(SPEED_MIN))
        ));
        assert!(practice.step_speed_by(false, SPEED_BIG_STEP).is_none());
        assert!(matches!(
            practice.step_speed_by(true, SPEED_BIG_STEP),
            Some(Command::Speed(35))
        ));
        practice.speed = 145;
        assert!(matches!(
            practice.step_speed_by(true, SPEED_BIG_STEP),
            Some(Command::Speed(SPEED_MAX))
        ));
        assert!(practice.step_speed_by(true, SPEED_BIG_STEP).is_none());
    }

    #[test]
    fn b_closes_a_loop_only_after_a() {
        let mut practice = Practice::default();
        assert!(matches!(practice.set_b(5_000_000), LoopSet::Refused(_)));
        practice.set_a(10_000_000);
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
        assert_eq!(practice.home(), 10_000_000);
        assert!(
            matches!(practice.set_a(12_000_000), Command::Loop(None)),
            "a new A waits for B"
        );
        practice.clear_loop();
        assert_eq!(practice.home(), 0);
    }

    /// 16 bars of 4/4 at 120 beats a minute, a note on each beat; the one on beat 8 is 20 ms early.
    fn song() -> Song {
        let beat = |i: u64| i * 500_000;
        Song {
            notes: (0..64)
                .map(|i| pm_song::Note {
                    start_us: beat(i) - if i == 8 { 20_000 } else { 0 },
                    end_us: beat(i) + 100_000,
                    key: 60,
                    velocity: 80,
                    channel: 0,
                    track: 0,
                    drums: false,
                    bend: pm_song::Bend::NONE,
                })
                .collect(),
            duration_us: beat(64),
            tempo_map: pm_song::TempoMap {
                beats: (0..64)
                    .map(|i| pm_song::Beat {
                        time_us: beat(i),
                        bar: (i / 4) as u32,
                        beat: (i % 4) as u8,
                        beats_in_bar: 4,
                    })
                    .collect(),
                ..pm_song::TempoMap::default()
            },
            ..Song::default()
        }
    }

    #[test]
    fn a_press_marks_the_beat_just_heard() {
        let song = song();
        let mut practice = Practice::default();
        // 350 ms after beat 4: nearer beat 5, but a player is late while the song plays.
        practice.press_a(&song, 2_350_000, true);
        assert_eq!(practice.loop_a, Some(2_000_000));
        practice.press_a(&song, 2_350_000, false);
        assert_eq!(practice.loop_a, Some(2_500_000), "stopped, where it stands");
        // At half speed the song moves half as far in that time.
        practice.speed = 50;
        practice.press_a(&song, 2_350_000, true);
        assert_eq!(practice.loop_a, Some(2_500_000));
    }

    #[test]
    fn a_pressed_loop_is_whole_bars_and_closing_it_again_starts_from_its_beat() {
        let song = song();
        let mut practice = Practice::default();
        assert!(matches!(
            practice.press_b(&song, 5_000_000, true),
            LoopSet::Refused("notice-loop-a-first")
        ));
        practice.press_a(&song, 2_100_000, true);
        assert!(matches!(
            practice.press_b(&song, 1_900_000, true),
            LoopSet::Refused("notice-loop-b-after-a")
        ));
        // To beat 8, whose note is 20 ms early: both ends go ahead with it.
        let LoopSet::Set(commands) = practice.press_b(&song, 4_200_000, true) else {
            panic!("B refused");
        };
        assert!(matches!(
            commands[..],
            [
                Command::Loop(Some((1_980_000, 3_980_000))),
                Command::Seek(1_980_000)
            ]
        ));
        // To beat 12 instead: no note is early there, and A is back on its beat.
        practice.press_b(&song, 6_200_000, true);
        assert_eq!(
            (practice.loop_a, practice.loop_b),
            (Some(2_000_000), Some(6_000_000))
        );
        // An exact B stays where it is pressed.
        practice.set_b(5_123_456);
        assert_eq!(practice.loop_b, Some(5_123_456));
    }

    #[test]
    fn the_click_volume_steps_within_its_range_and_carries_over() {
        let mut practice = Practice::default();
        assert!(matches!(
            practice.step_click_volume(false),
            Some(Command::ClickVolume(90))
        ));
        for _ in 0..30 {
            practice.step_click_volume(false);
        }
        assert_eq!(practice.click_volume, 10);
        assert!(practice.step_click_volume(false).is_none());
        for _ in 0..30 {
            practice.step_click_volume(true);
        }
        assert_eq!(practice.click_volume, 200);
        practice.for_new_song(SPEED_FULL, false);
        assert_eq!(practice.click_volume, 200);
        assert!(matches!(practice.lasting()[4], Command::WaitOctaves(1)));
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
        for _ in 0..30 {
            practice.step_transpose(false);
        }
        assert_eq!(practice.transpose, -TRANSPOSE_MAX);
        assert!(practice.step_transpose(false).is_none());
        practice.for_new_song(SPEED_FULL, false);
        assert_eq!(practice.transpose, 0);
    }

    #[test]
    fn a_new_song_plays_at_the_speed_it_was_left_at_within_the_speeds_reached() {
        let mut practice = Practice::default();
        practice.step_speed(false);
        practice.metronome = true;
        practice.for_new_song(70, false);
        assert_eq!(
            practice.speed, 70,
            "the song's own speed, not the last song's"
        );
        assert!(practice.metronome, "the player's switches carry over");
        practice.for_new_song(5, false);
        assert_eq!(practice.speed, SPEED_MIN);
        practice.for_new_song(SPEED_FULL, false);
        assert_eq!(practice.speed, SPEED_FULL);
    }

    #[test]
    fn wait_mode_starts_off_and_is_the_song_s_own() {
        let mut practice = Practice::default();
        assert!(!practice.wait, "off by default");
        practice.for_new_song(SPEED_FULL, true);
        assert!(practice.wait, "a song left waiting opens waiting");
        practice.for_new_song(SPEED_FULL, false);
        assert!(!practice.wait, "not carried to the next song");
    }

    #[test]
    fn wait_octaves_carry_over_and_are_sent_when_changed() {
        let mut practice = Practice::default();
        assert_eq!(practice.wait_octaves, WaitOctaves::Near);
        assert!(practice.set_wait_octaves(WaitOctaves::Near).is_none());
        assert!(matches!(
            practice.set_wait_octaves(WaitOctaves::Any),
            Some(Command::WaitOctaves(u8::MAX))
        ));
        practice.for_new_song(SPEED_FULL, true);
        assert_eq!(
            practice.wait_octaves,
            WaitOctaves::Any,
            "the keyboard's, not the song's"
        );
        let read = practice.option("--wait-octaves", || Some("exact".into()));
        assert!(read.unwrap());
        assert_eq!(practice.wait_octaves, WaitOctaves::Exact);
        assert!(
            practice
                .option("--wait-octaves", || Some("two".into()))
                .is_err()
        );
    }

    #[test]
    fn the_chord_time_and_the_doubled_notes_carry_over_and_are_sent() {
        let mut practice = Practice::default();
        assert_eq!(practice.wait_chord, WaitChord::Quick);
        assert_eq!(practice.wait_doubles, WaitDoubles::All);
        assert!(matches!(
            practice.lasting()[5..],
            [
                Command::WaitChordTime(1_000_000),
                Command::WaitDoubles(pm_audio::Doubles::All)
            ]
        ));
        assert!(practice.set_wait_chord(WaitChord::Quick).is_none());
        assert!(matches!(
            practice.set_wait_chord(WaitChord::Slow),
            Some(Command::WaitChordTime(3_000_000))
        ));
        assert!(matches!(
            practice.set_wait_doubles(WaitDoubles::One),
            Some(Command::WaitDoubles(pm_audio::Doubles::One))
        ));
        assert!(practice.set_wait_doubles(WaitDoubles::One).is_none());
        practice.for_new_song(SPEED_FULL, true);
        assert_eq!(practice.wait_chord, WaitChord::Slow);
        assert_eq!(practice.wait_doubles, WaitDoubles::One);
        assert!(
            practice
                .option("--wait-chord", || Some("2s".into()))
                .unwrap()
        );
        assert_eq!(practice.wait_chord, WaitChord::Steady);
        assert!(
            practice
                .option("--wait-chord", || Some("5s".into()))
                .is_err()
        );
        assert!(
            practice
                .option("--wait-bass", || Some("needed".into()))
                .unwrap()
        );
        assert_eq!(practice.wait_doubles, WaitDoubles::All);
        assert!(
            practice
                .option("--wait-bass", || Some("optional".into()))
                .unwrap()
        );
        assert_eq!(practice.wait_doubles, WaitDoubles::NoBass);
        assert!(practice.option("--wait-bass", || None).is_err());
        assert!(
            practice
                .option("--wait-doubles", || Some("one".into()))
                .unwrap()
        );
        assert_eq!(practice.wait_doubles, WaitDoubles::One);
        assert!(
            practice
                .option("--wait-doubles", || Some("two".into()))
                .is_err()
        );
    }
}
