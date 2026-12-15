//! The copy of the app's state the remote draws from: the last `StateDto` the app sent and its
//! version, kept current by the live channel's events, the presses shown before the app has them,
//! and the song's time carried forward between events.
//!
//! **An event is taken when it is the next version, skipped when already seen, and a gap fetches
//! the whole state again** ([`Applied::Gap`]), as the admin page does: the versions count every
//! change, so a missed one is always noticed.
//!
//! **A press is shown at once, over the app's state, until the app's state has it** ([`Press`]):
//! its change is kept apart from the state the app sent, and what is shown is that state with
//! each press still pending laid over it. A command's reply says the version its change is in by
//! (the API's `pm-version` header), so a press goes once the copy reaches that version, whether
//! the reply or the event came first; one refused goes at once, and the app's state shows. So the
//! once-a-second transport of a song playing never undoes a Pause pressed a moment before, and
//! where the two differ the app's wins.
//!
//! **The time moves on here**: the app sends the transport when it starts, stops, changes speed or
//! jumps, and once a second while playing, so between them the position is carried forward on
//! this device's clock at the song's speed ([`StateCopy::position_ms`]), and set again by each
//! transport the app sends. The app's own `Clock` steers between an audio thread's frequent
//! reports and carries at most a quarter of a second; these come a second apart, so this one
//! simply runs on, up to the song's end or the loop's.

use std::time::Instant;

use pm_api::dto::{PanelDto, SongDto, StageDto, StateDto, TransportDto};

use super::client::Event;

/// What an event did to the copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Applied {
    /// It was the next version, and is in the copy.
    Taken,
    /// It was seen already (or came before any state): nothing changed.
    Skipped,
    /// It skipped a version: the copy is behind, and the whole state is to be fetched again.
    Gap,
}

/// A press shown before the app has it, by number: what its request carries as its `tag`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Press(pub u64);

/// A change shown over the app's state.
type Change = Box<dyn Fn(&mut StateDto) + Send>;

/// A press pending: its change, and the version that ends it once the reply says.
struct Pending {
    press: Press,
    change: Change,
    /// The version its change is in by; `None` until the reply comes.
    until: Option<u64>,
    /// When it was pressed, for a change of the transport: the time carries forward from here.
    moved: Option<Instant>,
}

/// The copy of the state (see the module's documentation).
pub struct StateCopy {
    /// The state as the app sent it.
    sent: Option<StateDto>,
    /// When the app's transport was last set.
    told: Instant,
    pending: Vec<Pending>,
    /// The app's state with the pending presses over it; `None` while none is pending.
    shown: Option<StateDto>,
    last_press: u64,
}

impl std::fmt::Debug for StateCopy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StateCopy")
            .field("version", &self.version())
            .field("pending", &self.pending.len())
            .finish_non_exhaustive()
    }
}

impl Default for StateCopy {
    fn default() -> Self {
        Self {
            sent: None,
            told: Instant::now(),
            pending: Vec::new(),
            shown: None,
            last_press: 0,
        }
    }
}

impl StateCopy {
    /// The state shown: the app's, with the presses still pending over it; `None` until the app
    /// has sent one.
    #[must_use]
    pub fn state(&self) -> Option<&StateDto> {
        self.shown.as_ref().or(self.sent.as_ref())
    }

    /// The version of the last change the app sent; 0 before any.
    #[must_use]
    pub fn version(&self) -> u64 {
        self.sent.as_ref().map_or(0, |s| s.version)
    }

    /// How many presses are pending.
    #[must_use]
    pub fn pending(&self) -> usize {
        self.pending.len()
    }

    /// Takes the whole `state`, as `GET /state` or a `state` event give it, at `now`: never one
    /// older than the copy's.
    pub fn take(&mut self, state: StateDto, now: Instant) {
        if self
            .sent
            .as_ref()
            .is_some_and(|s| s.version > state.version)
        {
            return;
        }
        self.sent = Some(state);
        self.told = now;
        self.settle();
    }

    /// Takes `event` at `now`, if it is the next version.
    pub fn apply(&mut self, event: Event, now: Instant) -> Applied {
        if let Event::State(state) = event {
            self.take(*state, now);
            return Applied::Taken;
        }
        let Some(state) = &mut self.sent else {
            // Before the first state nothing can be counted: the channel's first event is one.
            return Applied::Skipped;
        };
        let version = event.version();
        if version <= state.version {
            return Applied::Skipped;
        }
        if version != state.version + 1 {
            return Applied::Gap;
        }
        state.version = version;
        match event {
            Event::State(_) => unreachable!("taken above"),
            Event::Song { song, .. } => state.song = song,
            Event::Transport { transport, .. } => {
                state.transport = transport;
                self.told = now;
            }
            Event::Setup { setup, .. } => state.setup = setup,
            Event::Stage { stage, .. } => state.stage = stage.map(|s| *s),
            Event::Panel { panel, .. } => put_panel(&mut state.panels, *panel),
            Event::Library { library, .. } => state.library = library,
            Event::Midi { midi, .. } => state.midi = midi,
            Event::Sounding { sounding, .. } => state.sounding = sounding,
            Event::App { app, .. } => state.app = app,
            Event::Other { .. } => {}
        }
        self.settle();
        Applied::Taken
    }

    /// Shows `change` over the app's state until the app has it: its request goes with the
    /// [`Press`] returned as its tag, and its answer comes back to [`StateCopy::answered`] or
    /// [`StateCopy::refused`].
    pub fn press(&mut self, change: impl Fn(&mut StateDto) + Send + 'static) -> Press {
        self.add(Box::new(change), None)
    }

    /// Shows a change of the transport as [`StateCopy::press`] does: what `change` leaves it,
    /// from where the song is at `now`, the time carried forward from `now`.
    pub fn press_transport(
        &mut self,
        now: Instant,
        change: impl Fn(&mut TransportDto) + Send + 'static,
    ) -> Press {
        let position_ms = self.position_ms(now);
        self.add(
            Box::new(move |state| {
                state.transport.position_ms = position_ms;
                change(&mut state.transport);
            }),
            Some(now),
        )
    }

    fn add(&mut self, change: Change, moved: Option<Instant>) -> Press {
        self.last_press += 1;
        let press = Press(self.last_press);
        self.pending.push(Pending {
            press,
            change,
            until: None,
            moved,
        });
        self.lay_over();
        press
    }

    /// The reply to `press` came, its change in the app's state by `version` (`None` from an app
    /// that does not say: then at once).
    pub fn answered(&mut self, press: Press, version: Option<u64>) {
        if let Some(pending) = self.pending.iter_mut().find(|p| p.press == press) {
            pending.until = Some(version.unwrap_or(0));
        }
        self.settle();
    }

    /// `press` was refused, or never reached the app: the app's state shows again.
    pub fn refused(&mut self, press: Press) {
        self.pending.retain(|p| p.press != press);
        self.lay_over();
    }

    /// Drops the presses the app's state now has, and lays the rest over it.
    fn settle(&mut self) {
        let version = self.version();
        self.pending
            .retain(|p| p.until.is_none_or(|until| until > version));
        self.lay_over();
    }

    /// What is shown: the app's state with the pending presses over it, in order.
    fn lay_over(&mut self) {
        self.shown = match (&self.sent, self.pending.is_empty()) {
            (Some(sent), false) => {
                let mut shown = sent.clone();
                for pending in &self.pending {
                    (pending.change)(&mut shown);
                }
                Some(shown)
            }
            _ => None,
        };
    }

    /// The song open, if any.
    #[must_use]
    pub fn song(&self) -> Option<&SongDto> {
        self.state()?.song.as_ref()
    }

    /// Whether the app's screen shows a song: one is open, and its song list is not over it.
    #[must_use]
    pub fn on_song(&self) -> bool {
        self.song().is_some_and(|song| !song.browsing)
    }

    /// The transport shown; the default before any state.
    #[must_use]
    pub fn transport(&self) -> TransportDto {
        self.state()
            .map(|s| s.transport.clone())
            .unwrap_or_default()
    }

    /// The Stage, with a song open.
    #[must_use]
    pub fn stage(&self) -> Option<&StageDto> {
        self.state()?.stage.as_ref()
    }

    /// Panel `id` described (`practice`, `view`, `settings`).
    #[must_use]
    pub fn panel(&self, id: &str) -> Option<&PanelDto> {
        self.state()?.panels.iter().find(|p| p.id == id)
    }

    /// Where the song is at `now`, in milliseconds: as told, carried forward while playing at its
    /// speed, never past its end, nor past the loop's end while the loop is set.
    #[must_use]
    pub fn position_ms(&self, now: Instant) -> u64 {
        let Some(state) = self.state() else {
            return 0;
        };
        let transport = &state.transport;
        if !transport.playing {
            return transport.position_ms;
        }
        // From the last press that moved the transport, else from the app's last word.
        let since = (self.pending.iter().rev())
            .find_map(|p| p.moved)
            .unwrap_or(self.told);
        let ran = now.saturating_duration_since(since).as_millis() as u64;
        let at = transport.position_ms + ran * u64::from(transport.speed) / 100;
        let end = match (transport.loop_start_ms, transport.loop_end_ms) {
            (Some(_), Some(end)) if transport.position_ms <= end => end,
            _ => transport.duration_ms,
        };
        at.min(end.max(transport.position_ms))
    }
}

/// Puts `panel` in place of the one of its name in `panels`, or adds it.
fn put_panel(panels: &mut Vec<PanelDto>, panel: PanelDto) {
    match panels.iter_mut().find(|p| p.id == panel.id) {
        Some(old) => *old = panel,
        None => panels.push(panel),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn state(version: u64) -> StateDto {
        StateDto {
            version,
            song: Some(SongDto {
                title: "Für Elise".into(),
                ..SongDto::default()
            }),
            transport: TransportDto {
                duration_ms: 60_000,
                speed: 100,
                ..TransportDto::default()
            },
            ..StateDto::default()
        }
    }

    fn transport(version: u64, playing: bool, position_ms: u64, speed: u16) -> Event {
        Event::Transport {
            version,
            transport: TransportDto {
                playing,
                position_ms,
                duration_ms: 60_000,
                speed,
                ..TransportDto::default()
            },
        }
    }

    #[test]
    fn the_next_version_is_taken_one_seen_is_skipped_and_a_gap_is_said() {
        let now = Instant::now();
        let mut copy = StateCopy::default();
        assert_eq!(
            copy.apply(transport(3, true, 0, 100), now),
            Applied::Skipped
        );
        copy.take(state(2), now);
        assert_eq!(
            copy.apply(transport(2, true, 0, 100), now),
            Applied::Skipped
        );
        assert_eq!(copy.apply(transport(3, true, 0, 100), now), Applied::Taken);
        assert_eq!(copy.version(), 3);
        assert_eq!(copy.apply(transport(5, false, 0, 100), now), Applied::Gap);
        assert_eq!(copy.version(), 3, "a gap changes nothing");
        assert!(copy.transport().playing);
        let other = Event::Other { version: 4 };
        assert_eq!(
            copy.apply(other, now),
            Applied::Taken,
            "a newer kind counts"
        );
        assert_eq!(copy.version(), 4);
        copy.take(state(2), now);
        assert_eq!(copy.version(), 4, "an older state is not taken");
    }

    #[test]
    fn the_time_runs_on_at_the_songs_speed_while_playing() {
        let then = Instant::now();
        let mut copy = StateCopy::default();
        copy.take(state(1), then);
        assert_eq!(
            copy.apply(transport(2, true, 10_000, 50), then),
            Applied::Taken
        );
        let later = then + Duration::from_secs(2);
        assert_eq!(copy.position_ms(later), 11_000, "two seconds at half speed");
        assert_eq!(copy.position_ms(then + Duration::from_secs(600)), 60_000);
        copy.press_transport(later, |t| t.playing = false);
        assert_eq!(copy.position_ms(later + Duration::from_secs(5)), 11_000);
    }

    #[test]
    fn the_time_stops_at_the_loops_end() {
        let then = Instant::now();
        let mut copy = StateCopy::default();
        copy.take(state(1), then);
        copy.press_transport(then, |t| {
            t.playing = true;
            t.position_ms = 4_000;
            t.loop_start_ms = Some(2_000);
            t.loop_end_ms = Some(5_000);
        });
        assert_eq!(copy.position_ms(then + Duration::from_secs(3)), 5_000);
    }

    #[test]
    fn a_press_stays_shown_until_the_app_has_it_whichever_comes_first() {
        let now = Instant::now();
        let mut copy = StateCopy::default();
        copy.take(state(1), now);
        copy.apply(transport(2, true, 1_000, 100), now);

        // Pause pressed: shown at once, and the playing song's next transport does not undo it.
        let pause = copy.press_transport(now, |t| t.playing = false);
        assert!(!copy.transport().playing);
        copy.apply(transport(3, true, 2_000, 100), now);
        assert!(!copy.transport().playing, "an event from before the press");
        // The reply says the change is in by version 4: still shown until the copy is there.
        copy.answered(pause, Some(4));
        assert_eq!(copy.pending(), 1);
        copy.apply(transport(4, false, 2_100, 100), now);
        assert_eq!(copy.pending(), 0);
        assert_eq!(copy.transport().position_ms, 2_100, "the app's word now");

        // The event first, then the reply: the press goes with the reply.
        let play = copy.press_transport(now, |t| t.playing = true);
        copy.apply(transport(5, true, 2_100, 100), now);
        assert_eq!(copy.pending(), 1);
        copy.answered(play, Some(5));
        assert_eq!(copy.pending(), 0);
        assert!(copy.transport().playing);
    }

    #[test]
    fn a_press_refused_shows_the_apps_state_again() {
        let now = Instant::now();
        let mut copy = StateCopy::default();
        copy.take(state(1), now);
        let browse = copy.press(|s| {
            if let Some(song) = &mut s.song {
                song.browsing = true;
            }
        });
        assert!(!copy.on_song());
        copy.refused(browse);
        assert!(copy.on_song());
        assert_eq!(copy.pending(), 0);
    }
}
