//! When the main loop draws a frame.
//!
//! A song playing redraws every frame, as its notes move. Otherwise the screen changes only when
//! something happens: input, a key held on a MIDI instrument, a fling or a fade still running. So
//! the loop draws at the display's rate while something happens and for [`LINGER`] after, and
//! otherwise only every [`IDLE_EVERY`], which shows what changes on its own (a download's
//! progress, a notice going away) without drawing sixty frames a second of the same picture.
//! Profiled on an iPad, a paused song cost as much as a playing one (2026-12-05).

use std::time::{Duration, Instant};

/// How long after the last thing that happened the loop still draws every frame, so what follows
/// from it (an answer from another thread, an animation it starts) is shown at once.
pub const LINGER: Duration = Duration::from_secs(1);

/// How often the screen is drawn while nothing happens.
pub const IDLE_EVERY: Duration = Duration::from_millis(250);

/// How long the loop rests when it does not draw: about a frame, so input is still taken at
/// once.
pub const REST: Duration = Duration::from_millis(16);

/// What the screen shows that changes without an event: the song's position, whether it plays,
/// and the keys held on a MIDI instrument.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Shown {
    /// The song's position, in microseconds.
    pub position_us: u64,
    /// Whether the song plays.
    pub playing: bool,
    /// The keys held on a MIDI instrument, one bit per key: outside the drum channel, and on it.
    pub held: (u128, u128),
}

/// Decides, each time round the loop, whether to draw.
#[derive(Debug, Default)]
pub struct Pacing {
    shown: Shown,
    busy_at: Option<Instant>,
    drawn_at: Option<Instant>,
}

impl Pacing {
    /// Whether to draw at `now`: `busy` when something happened this time round (an event, an
    /// animation running), and `shown` what the screen would show.
    pub fn draw(&mut self, now: Instant, busy: bool, shown: Shown) -> bool {
        if busy || shown.playing || shown != self.shown {
            self.busy_at = Some(now);
        }
        self.shown = shown;
        let lingering = self.busy_at.is_some_and(|at| now - at < LINGER);
        let due = self.drawn_at.is_none_or(|at| now - at >= IDLE_EVERY);
        let draw = lingering || due;
        if draw {
            self.drawn_at = Some(now);
        }
        draw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(start: Instant, ms: u64) -> Instant {
        start + Duration::from_millis(ms)
    }

    #[test]
    fn a_quiet_screen_is_drawn_four_times_a_second() {
        let start = Instant::now();
        let mut pacing = Pacing::default();
        let shown = Shown::default();
        let drawn: Vec<u64> = (0..60)
            .map(|i| i * 16)
            .filter(|&t| pacing.draw(ms(start, t), false, shown))
            .collect();
        assert_eq!(drawn, vec![0, 256, 512, 768]);
    }

    #[test]
    fn a_playing_song_is_drawn_every_frame() {
        let start = Instant::now();
        let mut pacing = Pacing::default();
        for i in 0..120u64 {
            let shown = Shown {
                position_us: i * 16_000,
                playing: true,
                held: (0, 0),
            };
            assert!(pacing.draw(ms(start, i * 16), false, shown), "frame {i}");
        }
    }

    #[test]
    fn an_event_keeps_every_frame_drawn_for_a_while() {
        let start = Instant::now();
        let mut pacing = Pacing::default();
        let shown = Shown::default();
        assert!(pacing.draw(ms(start, 0), false, shown));
        assert!(!pacing.draw(ms(start, 16), false, shown));
        assert!(pacing.draw(ms(start, 32), true, shown));
        assert!(pacing.draw(ms(start, 48), false, shown));
        assert!(pacing.draw(ms(start, 1_000), false, shown));
        assert!(!pacing.draw(ms(start, 1_040), false, shown));
    }

    #[test]
    fn a_key_held_on_an_instrument_is_drawn_at_once() {
        let start = Instant::now();
        let mut pacing = Pacing::default();
        assert!(pacing.draw(ms(start, 0), false, Shown::default()));
        assert!(!pacing.draw(ms(start, 16), false, Shown::default()));
        let held = Shown {
            held: (1 << 60, 0),
            ..Shown::default()
        };
        assert!(pacing.draw(ms(start, 32), false, held));
        let let_go = Shown::default();
        assert!(pacing.draw(ms(start, 48), false, let_go));
    }

    #[test]
    fn a_song_that_stops_is_drawn_once_stopped() {
        let start = Instant::now();
        let mut pacing = Pacing::default();
        let playing = Shown {
            position_us: 5_000_000,
            playing: true,
            held: (0, 0),
        };
        assert!(pacing.draw(ms(start, 0), false, playing));
        let stopped = Shown {
            playing: false,
            ..playing
        };
        assert!(pacing.draw(ms(start, 16), false, stopped));
    }
}
