//! The practice aids as the player has set them: the UI's copy, sent to the audio thread as
//! [`Command`]s and shown in the status line.

use pm_audio::Command;

/// The speed's step, and its slowest and fastest, in percent.
pub const SPEED_STEP: u16 = 5;
/// The slowest speed the keys reach, in percent.
pub const SPEED_MIN: u16 = 25;
/// The fastest speed the keys reach, in percent.
pub const SPEED_MAX: u16 = 150;

/// The practice aids' settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Practice {
    /// How fast the song plays, in percent of its tempo.
    pub speed: u16,
}

impl Default for Practice {
    fn default() -> Self {
        Self { speed: 100 }
    }
}

impl Practice {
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
            tags.push(format!("Speed {}%", self.speed));
        }
        tags
    }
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
}
