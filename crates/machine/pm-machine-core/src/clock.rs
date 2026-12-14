//! The song's time for the screen, smoothed between the audio thread's reports ([`Clock`]), and
//! how evenly frames come ([`FrameMeter`]): what any screen of falling notes needs from the loop.

use std::time::{Duration, Instant};

/// The song's time for the screen, moving smoothly between the audio thread's reports.
///
/// **The reports are uneven**: the audio thread reports once per buffer, when it fills one, and a
/// device fills them in bursts. An iPad's are longer than a desktop's, and it may fill two close
/// together and then none for a while. Snapping to each report made the falling notes jump a little
/// on every buffer, constantly. So what is shown runs on the wall clock at the song's speed, and is
/// steered a fraction of the way toward the reports each frame ([`STEER`], at most
/// [`STEER_MAX_US`]): a report early or late moves it a little over many frames, never back,
/// rather than at once.
///
/// **What is shown is what is heard**: a report is the position the audio thread has just
/// rendered, which the speakers play some tens of milliseconds later (42 ms on a desktop's own
/// output, more over Bluetooth). Shown as reported, the notes reached the keyboard before they were
/// heard. So the target runs behind the reports by the lag the audio thread measures, plus the
/// person's own note timing, and steering takes the screen there.
#[derive(Default)]
pub struct Clock {
    reported_us: u64,
    at: Option<Instant>,
    /// What was shown last, and when.
    shown: Option<(u64, Instant)>,
    /// When the song last started moving, and how many frames since: for the start's trace.
    started: Option<(Instant, u32)>,
    /// Whether the song has started moving and no report has come since: then nothing is carried
    /// forward. An iPad's audio took half a second to send its first report after Play, and
    /// carrying the time on through that ran the notes ahead and snapped them back, up and down.
    waiting: bool,
    /// Whether the last report went back from the one before: a seek or a loop, which is the
    /// only thing that moves what is shown back.
    went_back: bool,
    /// Where the song stands stopped at a wait point ([`Clock::hold`]): what is shown runs on to
    /// it and stops there.
    hold_us: Option<u64>,
}

/// How much of the gap between what is shown and the reports is closed each frame.
pub const STEER: i64 = 32;

/// The most a frame's step is changed by steering, in microseconds: about six percent of a 60 Hz
/// frame. Steering harder showed: on an iPad an eighth of the gap moved the song's time up to
/// 7 ms off the wall clock in one frame, which is a visible jump. The two clocks run at the same
/// rate, so a small, steady correction keeps up.
pub const STEER_MAX_US: i64 = 1_000;

/// A gap past which what is shown jumps to the reports at once: a seek or a loop, back only when
/// the reports went back.
const SNAP_US: i64 = 150_000;

/// The most time carried forward past the last report, should the reports stop.
const CARRY_US: u64 = 250_000;

impl Clock {
    /// Holds what is shown at `at_us` while the song stands stopped there in wait mode, or lets
    /// it go with `None`. The song stops on the point before it is heard, so what is shown keeps
    /// running on to it, as the sound does, rather than snapping to it; and does not run past it,
    /// as it would carrying the time on from the reports.
    pub fn hold(&mut self, at_us: Option<u64>) {
        self.hold_us = at_us;
    }

    /// The time to show at `now`, from the last report: `reported_us`, while `playing` at `speed`
    /// percent, `behind_us` of the wall clock behind the reports (less than none is ahead).
    pub fn now_at(
        &mut self,
        reported_us: u64,
        playing: bool,
        speed: u16,
        behind_us: i64,
        now: Instant,
    ) -> u64 {
        if reported_us != self.reported_us || self.at.is_none() {
            self.went_back = reported_us < self.reported_us;
            self.waiting = false;
            self.reported_us = reported_us;
            self.at = Some(now);
        }
        if !playing {
            self.shown = None;
            self.started = None;
            return reported_us;
        }
        if self.shown.is_none() {
            self.waiting = true;
        }
        let at_speed = |from: Instant| {
            now.saturating_duration_since(from).as_micros() as u64 * u64::from(speed) / 100
        };
        let carried = if self.waiting {
            0
        } else {
            self.at.map_or(0, at_speed).min(CARRY_US)
        };
        let behind = behind_us * i64::from(speed) / 100;
        let target = (reported_us + carried).saturating_add_signed(-behind);
        let shown = match self.shown {
            // Waiting for the music to move: so is what is shown, where it stopped; steering takes
            // it behind the reports once they move, rather than back at once.
            Some(_) if self.waiting => reported_us,
            Some((shown, then)) => {
                let ran = shown + at_speed(then);
                let gap = target as i64 - ran as i64;
                if gap > SNAP_US || (gap < -SNAP_US && self.went_back) {
                    target
                } else if gap < -SNAP_US {
                    // Ahead of the reports with no seek: wait for them rather than go back.
                    shown
                } else {
                    let steer = (gap / STEER).clamp(-STEER_MAX_US, STEER_MAX_US);
                    ran.saturating_add_signed(steer).max(shown)
                }
            }
            None => reported_us,
        };
        // Held at a wait point: up to it and never past it; never back, but for a seek or the
        // loop's jump landing on the point, shown ahead of the reports.
        let shown = match (self.hold_us, self.shown) {
            (Some(hold), Some((before, _))) if shown > hold && !self.went_back => hold.max(before),
            (Some(hold), _) if shown > hold => hold,
            _ => shown,
        };
        self.shown = Some((shown, now));
        // The first two seconds, frame by frame, at trace level: what jumps when a song starts.
        let (since, frames) = self.started.get_or_insert((now, 0));
        *frames += 1;
        if *frames <= 120 {
            tracing::trace!(
                target: "pianomachine::clock",
                ms = now.saturating_duration_since(*since).as_millis() as u64,
                reported_ms = reported_us / 1000,
                target_ms = target / 1000,
                shown_ms = shown / 1000,
                "clock"
            );
        }
        shown
    }
}

/// How evenly frames come, logged every [`FrameMeter::EVERY`] at debug level under
/// `pianomachine::frames`: for finding why the falling notes are not smooth on a device
/// (`RUST_LOG=info,pianomachine::frames=debug`).
///
/// Per frame: the time from one present to the next, the time spent on events and on drawing, and,
/// while a song plays, how far the song's time moved against the wall clock at the song's speed,
/// which is what a jump on screen is.
#[derive(Default)]
pub struct FrameMeter {
    since: Option<Instant>,
    last_present: Option<Instant>,
    last_song: Option<(u64, Instant)>,
    frames: u32,
    longest_us: u64,
    /// Frames more than 1.2 of a 60 Hz frame apart: a refresh likely missed.
    late: u32,
    events_us: u64,
    draw_us: u64,
    /// The largest gap between how far the song moved in a frame and how far it should have.
    step_off_us: u64,
}

impl FrameMeter {
    /// How often the meter logs what it measured.
    pub const EVERY: Duration = Duration::from_secs(5);

    /// Counts a frame that began at `start`, had its events handled by `events_done` and was
    /// drawn by `drawn`, while the song was at `song` (its time and speed in percent), if one
    /// plays. Nothing is measured unless the log asks for it.
    pub fn frame(
        &mut self,
        start: Instant,
        events_done: Instant,
        drawn: Instant,
        song: Option<(u64, u16)>,
    ) {
        if !tracing::enabled!(target: "pianomachine::frames", tracing::Level::DEBUG) {
            return;
        }
        let now = Instant::now();
        let us = |d: Duration| d.as_micros() as u64;
        self.frames += 1;
        self.events_us = self.events_us.max(us(events_done - start));
        self.draw_us = self.draw_us.max(us(drawn - events_done));
        if let Some(last) = self.last_present {
            let gap = us(now - last);
            self.longest_us = self.longest_us.max(gap);
            if gap > 20_000 {
                self.late += 1;
            }
        }
        self.last_present = Some(now);
        match (song, self.last_song) {
            (Some((at, speed)), Some((was, then))) => {
                let moved = at.saturating_sub(was);
                let should = us(start - then) * u64::from(speed) / 100;
                self.step_off_us = self.step_off_us.max(moved.abs_diff(should));
                self.last_song = Some((at, start));
            }
            (Some((at, _)), None) => self.last_song = Some((at, start)),
            (None, _) => self.last_song = None,
        }
        let since = *self.since.get_or_insert(now);
        if now - since >= Self::EVERY {
            let secs = (now - since).as_secs_f32();
            tracing::debug!(
                target: "pianomachine::frames",
                fps = format_args!("{:.1}", self.frames as f32 / secs),
                longest_ms = format_args!("{:.1}", self.longest_us as f32 / 1000.0),
                late = self.late,
                events_ms = format_args!("{:.1}", self.events_us as f32 / 1000.0),
                draw_ms = format_args!("{:.1}", self.draw_us as f32 / 1000.0),
                song_step_off_ms = format_args!("{:.1}", self.step_off_us as f32 / 1000.0),
                "frames"
            );
            *self = Self {
                last_present: self.last_present,
                last_song: self.last_song,
                ..Self::default()
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_runs_smoothly_through_uneven_reports() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut clock = Clock::default();
        assert_eq!(clock.now_at(1_000_000, true, 100, 0, at(0)), 1_000_000);
        // Frames every 16 ms; the audio reports every 40 ms but 10 ms late every other time.
        let mut last = 1_000_000;
        let mut worst_step = 0;
        for frame in 1..=60u64 {
            let ms = frame * 16;
            let buffer = ms / 40;
            let late = if buffer % 2 == 1 && ms % 40 < 10 {
                1
            } else {
                0
            };
            let reported = 1_000_000 + (buffer - late) * 40_000;
            let shown = clock.now_at(reported, true, 100, 0, at(ms));
            assert!(shown >= last, "never back, frame {frame}");
            // From the second frame after the music first moves: until then it waits.
            if frame > 4 {
                worst_step = worst_step.max((shown - last).abs_diff(16_000));
            }
            last = shown;
        }
        assert!(
            worst_step <= 1_000,
            "steps stay near a frame: worst off by {worst_step} us"
        );
        assert!(
            last.abs_diff(1_000_000 + 960_000) < 40_000,
            "and keep up: {last}"
        );
    }

    #[test]
    fn the_clock_waits_for_the_first_report_after_play() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut clock = Clock::default();
        // Paused long enough at 0 that carrying on would run to the limit.
        assert_eq!(clock.now_at(0, false, 100, 0, at(0)), 0);
        let mut last = 0;
        for frame in 1..=30u64 {
            let ms = 1_000 + frame * 16;
            // The audio reports nothing for the first 300 ms, then moves.
            let reported = if ms < 1_300 { 0 } else { (ms - 1_300) * 1_000 };
            let shown = clock.now_at(reported, true, 100, 0, at(ms));
            assert!(
                shown >= last,
                "never back, frame {frame}: {shown} after {last}"
            );
            assert!(
                shown <= reported + 20_000,
                "never ahead of the music, frame {frame}"
            );
            last = shown;
        }
    }

    #[test]
    fn the_clock_settles_behind_the_reports_by_what_the_sound_lags_without_going_back() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut clock = Clock::default();
        assert_eq!(
            clock.now_at(1_000_000, false, 100, 42_000, at(0)),
            1_000_000
        );
        // Play: the first frame shows where the song stopped, not 42 ms before it.
        assert_eq!(
            clock.now_at(1_000_000, true, 100, 42_000, at(16)),
            1_000_000
        );
        let mut last = 1_000_000;
        for frame in 2..=150u64 {
            let ms = frame * 16;
            // The audio reports every 10 ms from the frame after Play.
            let reported = 1_000_000 + (ms - 16) / 10 * 10_000;
            let shown = clock.now_at(reported, true, 100, 42_000, at(ms));
            assert!(shown >= last, "never back, frame {frame}");
            last = shown;
        }
        let heard = 1_000_000 + (150 * 16 - 16) * 1_000 - 42_000;
        assert!(last.abs_diff(heard) < 10_000, "{last} near {heard}");
        // At half speed the same lag is half as much of the song.
        let mut clock = Clock::default();
        clock.now_at(0, true, 50, 40_000, at(0));
        for frame in 1..=200u64 {
            last = clock.now_at(frame * 8_000, true, 50, 40_000, at(frame * 16));
        }
        assert!(last.abs_diff(200 * 8_000 - 20_000) < 5_000, "{last}");
    }

    #[test]
    fn the_clock_runs_on_to_a_wait_point_and_stops_there() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut clock = Clock::default();
        clock.now_at(0, true, 100, 40_000, at(0));
        // Playing, reported every 16 ms, until the song stops at a point at 1 s.
        let mut last = 0;
        for frame in 1..=62u64 {
            last = clock.now_at(frame * 16_000, true, 100, 40_000, at(frame * 16));
        }
        assert!(last < 960_000, "behind the reports by the lag: {last}");
        // Stopped at 1 s for half a second: what is shown runs on to it and stops.
        clock.hold(Some(1_000_000));
        let mut shown = Vec::new();
        for frame in 63..=94u64 {
            shown.push(clock.now_at(1_000_000, true, 100, 40_000, at(frame * 16)));
        }
        assert!(shown.windows(2).all(|w| w[1] >= w[0]), "never back");
        assert!(
            shown.iter().all(|&us| us <= 1_000_000),
            "never past the point"
        );
        assert_eq!(shown.last(), Some(&1_000_000), "and reaches it: {shown:?}");
        // Struck: it goes on from the point, never back.
        clock.hold(None);
        let mut before = 1_000_000;
        for frame in 95..=200u64 {
            let reported = 1_000_000 + (frame - 94) * 16_000;
            let now = clock.now_at(reported, true, 100, 40_000, at(frame * 16));
            assert!(now >= before, "never back, frame {frame}");
            before = now;
        }
        assert!(before > 1_000_000 + 1_000_000, "and moves on: {before}");
    }

    #[test]
    fn a_loop_landing_on_a_wait_point_takes_the_clock_back_to_it_even_shown_ahead() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut clock = Clock::default();
        // Shown 100 ms ahead of the reports, as for a television's late picture.
        clock.now_at(0, true, 100, -100_000, at(0));
        let mut last = 0;
        for frame in 1..=125u64 {
            last = clock.now_at(frame * 16_000, true, 100, -100_000, at(frame * 16));
        }
        assert!(last > 1_900_000, "near B: {last}");
        // The loop jumps to A at 0.5 s, where the song stops at a wait point.
        clock.hold(Some(500_000));
        let shown = clock.now_at(500_000, true, 100, -100_000, at(126 * 16));
        assert_eq!(shown, 500_000, "back at the point, not left at B");
    }

    #[test]
    fn the_clock_jumps_on_a_seek_and_stops_with_the_song() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut clock = Clock::default();
        clock.now_at(1_000_000, true, 100, 0, at(0));
        assert_eq!(clock.now_at(5_000_000, true, 100, 0, at(16)), 5_000_000);
        assert_eq!(clock.now_at(5_000_000, false, 100, 0, at(32)), 5_000_000);
        // At half speed, time moves half as fast, once the music moves.
        clock.now_at(0, true, 50, 0, at(100));
        assert_eq!(clock.now_at(10_000, true, 50, 0, at(120)), 10_000);
        assert_eq!(clock.now_at(10_000, true, 50, 0, at(160)), 30_000);
    }
}
