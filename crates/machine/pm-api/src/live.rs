//! What the app shows a client, kept current, and the live channel that says what changed.
//!
//! **The app is the one state; a client follows it.** The app hands [`Live::publish`] what it
//! shows (a [`Snapshot`]: the song open, the transport, its lanes and parts, the panels described)
//! from its own frame, and this finds what changed and sends an [`Published`] event for each, a
//! version apiece. `GET /state` reads the whole state at its version; `GET /events` streams the
//! events as server-sent events, the whole state first.
//!
//! **Versions make a missed event visible.** Every event carries the next version, one more than
//! the last; a client applies an event of the version it expects, ignores one it has already seen,
//! and asks for the whole state again at a gap. The server never makes a gap of its own: a client
//! that falls more than [`CHANNEL_CAPACITY`] events behind is sent the whole state again, as it
//! is sent at first.
//!
//! **The position is not streamed.** A song playing moves every frame; a `transport` event goes
//! out when it starts, stops, changes speed or jumps, and once every [`TRANSPORT_EVERY`] while it
//! plays, and a client moves the position on by its own clock at the speed it was told, as
//! `km-api`'s remotes follow its words.
//!
//! The events, by kind (each its JSON in `data`, with `version`):
//!
//! | kind | when | carries |
//! |---|---|---|
//! | `state` | first, and after falling behind | the whole [`StateDto`] |
//! | `song` | a song opened or closed, its views changed, the song list shown over it or not | `song` |
//! | `transport` | played, paused, sped up, jumped, and every second playing | `transport` |
//! | `setup` | a lane or a part changed | `setup` |
//! | `stage` | a lane, a part or a box of the Stage changed, or their words | `stage` |
//! | `panel` | a control of a panel changed, or its words | `panel` |
//! | `library` | a package added, a favorites folder changed, a song opened (Recent) | `library` |
//! | `midi` | a MIDI port opened, closed or changed, its level, Thru, or their words | `midi` |
//! | `sounding` | a part started or stopped sounding, as the app's lights show it (told as often as the app publishes, ten times a second at most) | `sounding` |
//! | `app` | the app's language changed | `app` |

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde::Serialize;
use tokio::sync::broadcast;

use crate::dto::{
    AppDto, LibraryDto, MidiDto, PanelDto, SongDto, StageDto, StateDto, TransportDto,
};

/// The header every reply of the API carries but the live channel's: the version of the last
/// change the app had published when it answered, so a command's reply says the version its
/// change is in by (`docs/architecture/api.md#the-version-a-reply-carries`).
pub const VERSION_HEADER: &str = "pm-version";

/// How many events a slow client may fall behind before it is sent the whole state again.
pub const CHANNEL_CAPACITY: usize = 256;

/// How often a `transport` event goes out while a song plays and nothing else changes, so a
/// client's own clock is put right.
pub const TRANSPORT_EVERY: Duration = Duration::from_secs(1);

/// How far the position may stray from where a client following its own clock would put it
/// before a `transport` event says where it is: a seek, a loop going round.
pub const JUMP: Duration = Duration::from_millis(400);

/// What the app shows, as it hands it over each time: the state without its version.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Snapshot {
    /// The song open.
    pub song: Option<SongDto>,
    /// Playing or paused, where, and how fast.
    pub transport: TransportDto,
    /// The song open's lanes and parts.
    pub setup: Option<serde_json::Value>,
    /// The panels described.
    pub panels: Vec<PanelDto>,
    /// The song list as a whole.
    pub library: LibraryDto,
    /// The language the app speaks, as a tag.
    pub locale: String,
    /// The Stage and the song open's lanes and parts.
    pub stage: Option<StageDto>,
    /// The MIDI ports' tags; none without MIDI.
    pub midi: Option<MidiDto>,
    /// The parts sounding now, by number.
    pub sounding: Vec<usize>,
}

/// An event as it is sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Published {
    /// Its version.
    pub version: u64,
    /// Its kind: `song`, `transport`, `setup`, `stage`, `panel`, `library`, `midi`, `sounding`
    /// or `app`.
    pub kind: &'static str,
    /// Its JSON, `version` among it.
    pub json: String,
}

struct Inner {
    state: StateDto,
    /// The transport as the last `transport` event said it, and when.
    told: (TransportDto, Instant),
}

/// The state, and the channel its changes go out on.
pub struct Live {
    inner: Mutex<Inner>,
    sender: broadcast::Sender<Arc<Published>>,
}

impl std::fmt::Debug for Live {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Live")
            .field("version", &self.state().version)
            .finish_non_exhaustive()
    }
}

impl Live {
    /// The state of an app called `app`, at version 0, nothing open.
    #[must_use]
    pub fn new(app: AppDto) -> Self {
        let (sender, _) = broadcast::channel(CHANNEL_CAPACITY);
        Self {
            inner: Mutex::new(Inner {
                state: StateDto {
                    app,
                    ..StateDto::default()
                },
                told: (TransportDto::default(), Instant::now()),
            }),
            sender,
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The whole state now.
    #[must_use]
    pub fn state(&self) -> StateDto {
        self.lock().state.clone()
    }

    /// The app's name, version, language, id and device: the state's `app`, alone.
    #[must_use]
    pub fn app(&self) -> AppDto {
        self.lock().state.app.clone()
    }

    /// The version of the last change: what a command's reply carries in [`VERSION_HEADER`],
    /// read once the app has applied the command.
    #[must_use]
    pub fn version(&self) -> u64 {
        self.lock().state.version
    }

    /// Panel `id` as last described.
    #[must_use]
    pub fn panel(&self, id: &str) -> Option<PanelDto> {
        self.lock()
            .state
            .panels
            .iter()
            .find(|p| p.id == id)
            .cloned()
    }

    /// The state now, and the events from it on, taken together so none falls between.
    #[must_use]
    pub fn subscribe(&self) -> (StateDto, broadcast::Receiver<Arc<Published>>) {
        let inner = self.lock();
        (inner.state.clone(), self.sender.subscribe())
    }

    /// How many clients follow the channel.
    #[must_use]
    pub fn followers(&self) -> usize {
        self.sender.receiver_count()
    }

    /// Takes what the app shows at `now` and sends an event for each thing that changed. Returns
    /// how many it sent.
    ///
    /// The panels are taken as a client may see them ([`PanelDto::for_clients`]), so no state
    /// or event ever carries a control only the app's own screen may press.
    pub fn publish(&self, mut next: Snapshot, now: Instant) -> usize {
        next.panels = (std::mem::take(&mut next.panels).into_iter())
            .map(PanelDto::for_clients)
            .collect();
        let mut inner = self.lock();
        let mut sent = 0;
        if next.locale != inner.state.app.locale {
            inner.state.app.locale.clone_from(&next.locale);
            let app = inner.state.app.clone();
            self.send(&mut inner, "app", |v| Event::App {
                version: v,
                app: &app,
            });
            sent += 1;
        }
        if next.song != inner.state.song {
            inner.state.song.clone_from(&next.song);
            self.send(&mut inner, "song", |v| Event::Song {
                version: v,
                song: next.song.as_ref(),
            });
            sent += 1;
        }
        let moved = {
            let (told, at) = &inner.told;
            transport_moved(told, *at, &next.transport, now)
        };
        inner.state.transport = next.transport.clone();
        if moved {
            inner.told = (next.transport.clone(), now);
            self.send(&mut inner, "transport", |v| Event::Transport {
                version: v,
                transport: &next.transport,
            });
            sent += 1;
        }
        if next.setup != inner.state.setup {
            inner.state.setup.clone_from(&next.setup);
            self.send(&mut inner, "setup", |v| Event::Setup {
                version: v,
                setup: next.setup.as_ref(),
            });
            sent += 1;
        }
        if next.stage != inner.state.stage {
            inner.state.stage.clone_from(&next.stage);
            self.send(&mut inner, "stage", |v| Event::Stage {
                version: v,
                stage: next.stage.as_ref(),
            });
            sent += 1;
        }
        for panel in &next.panels {
            let same = inner.state.panels.iter().any(|p| p == panel);
            if same {
                continue;
            }
            match inner.state.panels.iter_mut().find(|p| p.id == panel.id) {
                Some(old) => old.clone_from(panel),
                None => inner.state.panels.push(panel.clone()),
            }
            self.send(&mut inner, "panel", |v| Event::Panel { version: v, panel });
            sent += 1;
        }
        if next.midi != inner.state.midi {
            inner.state.midi.clone_from(&next.midi);
            self.send(&mut inner, "midi", |v| Event::Midi {
                version: v,
                midi: next.midi.as_ref(),
            });
            sent += 1;
        }
        if next.sounding != inner.state.sounding {
            inner.state.sounding.clone_from(&next.sounding);
            self.send(&mut inner, "sounding", |v| Event::Sounding {
                version: v,
                sounding: &next.sounding,
            });
            sent += 1;
        }
        if next.library != inner.state.library {
            inner.state.library.clone_from(&next.library);
            self.send(&mut inner, "library", |v| Event::Library {
                version: v,
                library: &next.library,
            });
            sent += 1;
        }
        sent
    }

    /// Gives the next version to the event `event` makes of it, and sends it.
    fn send<'a>(
        &self,
        inner: &mut Inner,
        kind: &'static str,
        event: impl FnOnce(u64) -> Event<'a>,
    ) {
        inner.state.version += 1;
        let version = inner.state.version;
        let json = serde_json::to_string(&event(version)).unwrap_or_else(|e| {
            tracing::error!(kind, "an event does not serialize: {e}");
            String::from("{}")
        });
        // No one following is not a failure: the state keeps the change.
        let _ = self.sender.send(Arc::new(Published {
            version,
            kind,
            json,
        }));
    }
}

/// An event's JSON.
#[derive(Serialize)]
#[serde(untagged)]
enum Event<'a> {
    Song {
        version: u64,
        song: Option<&'a SongDto>,
    },
    Transport {
        version: u64,
        transport: &'a TransportDto,
    },
    Setup {
        version: u64,
        setup: Option<&'a serde_json::Value>,
    },
    Stage {
        version: u64,
        stage: Option<&'a StageDto>,
    },
    Panel {
        version: u64,
        panel: &'a PanelDto,
    },
    Library {
        version: u64,
        library: &'a LibraryDto,
    },
    Midi {
        version: u64,
        midi: Option<&'a MidiDto>,
    },
    App {
        version: u64,
        app: &'a AppDto,
    },
    Sounding {
        version: u64,
        sounding: &'a [usize],
    },
}

/// The state as a `state` event.
#[must_use]
pub fn state_event(state: &StateDto) -> Published {
    Published {
        version: state.version,
        kind: "state",
        json: serde_json::to_string(state).unwrap_or_else(|_| String::from("{}")),
    }
}

/// Whether `next` at `now` is news to a client told `told` at `at`: it started, stopped, changed
/// speed, length or loop, strayed more than [`JUMP`] from where the client's clock puts it, or has
/// played [`TRANSPORT_EVERY`] since.
fn transport_moved(told: &TransportDto, at: Instant, next: &TransportDto, now: Instant) -> bool {
    if (
        told.playing,
        told.speed,
        told.duration_ms,
        told.loop_start_ms,
        told.loop_end_ms,
    ) != (
        next.playing,
        next.speed,
        next.duration_ms,
        next.loop_start_ms,
        next.loop_end_ms,
    ) {
        return true;
    }
    let since = now.saturating_duration_since(at);
    let expected = if told.playing {
        let ms = since.as_millis() * u128::from(told.speed) / 100;
        told.position_ms
            .saturating_add(u64::try_from(ms).unwrap_or(u64::MAX))
    } else {
        told.position_ms
    };
    let jump = u64::try_from(JUMP.as_millis()).unwrap_or(u64::MAX);
    next.position_ms.abs_diff(expected) > jump || (next.playing && since >= TRANSPORT_EVERY)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::MidiTagDto;

    fn app() -> AppDto {
        AppDto {
            name: "PianoMachine".into(),
            version: "1.0.0".into(),
            locale: String::new(),
            id: String::new(),
            device: String::new(),
        }
    }

    fn song(title: &str) -> SongDto {
        SongDto {
            title: title.into(),
            ..SongDto::default()
        }
    }

    fn playing(position_ms: u64) -> TransportDto {
        TransportDto {
            playing: true,
            position_ms,
            duration_ms: 60_000,
            speed: 100,
            ..TransportDto::default()
        }
    }

    fn kinds(rx: &mut broadcast::Receiver<Arc<Published>>) -> Vec<(u64, &'static str)> {
        std::iter::from_fn(|| rx.try_recv().ok())
            .map(|p| (p.version, p.kind))
            .collect()
    }

    #[test]
    fn each_change_is_an_event_with_the_next_version_and_the_state_keeps_it() {
        let live = Live::new(app());
        let (first, mut rx) = live.subscribe();
        assert_eq!(first.version, 0);
        let now = Instant::now();
        let shown = Snapshot {
            song: Some(song("Ode")),
            transport: playing(0),
            ..Snapshot::default()
        };
        assert_eq!(live.publish(shown.clone(), now), 2);
        assert_eq!(kinds(&mut rx), vec![(1, "song"), (2, "transport")]);
        assert_eq!(live.publish(shown, now), 0, "nothing changed");
        let state = live.state();
        assert_eq!(state.version, 2);
        assert_eq!(state.song.expect("song").title, "Ode");
        assert_eq!(state.app.name, "PianoMachine");
    }

    #[test]
    fn a_playing_song_is_told_when_it_jumps_and_once_a_second_not_every_frame() {
        let live = Live::new(app());
        let (_, mut rx) = live.subscribe();
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let show = |position_ms: u64, ms: u64| {
            live.publish(
                Snapshot {
                    transport: playing(position_ms),
                    ..Snapshot::default()
                },
                at(ms),
            )
        };
        assert_eq!(show(0, 0), 1, "started");
        // A frame at a time, as the clock says: nothing to tell.
        for ms in (16..900).step_by(16) {
            assert_eq!(show(ms, ms), 0, "at {ms} ms");
        }
        assert_eq!(show(1000, 1000), 1, "a second on");
        assert_eq!(show(30_000, 1016), 1, "a seek");
        assert_eq!(live.state().transport.position_ms, 30_000);
        live.publish(Snapshot::default(), at(1032));
        let kinds: Vec<&str> = kinds(&mut rx).into_iter().map(|(_, k)| k).collect();
        assert_eq!(kinds, vec!["transport"; 4], "the last for the pause");
    }

    #[test]
    fn a_panel_changed_is_sent_alone() {
        let live = Live::new(app());
        let panel = |speed: &str| PanelDto {
            id: "practice".into(),
            title: speed.into(),
            groups: Vec::new(),
        };
        let view = PanelDto {
            id: "view".into(),
            ..PanelDto::default()
        };
        let now = Instant::now();
        live.publish(
            Snapshot {
                panels: vec![panel("100%"), view.clone()],
                ..Snapshot::default()
            },
            now,
        );
        let (_, mut rx) = live.subscribe();
        live.publish(
            Snapshot {
                panels: vec![panel("95%"), view],
                ..Snapshot::default()
            },
            now,
        );
        let sent: Vec<Arc<Published>> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].kind, "panel");
        assert_eq!(sent[0].version, 3);
        let json: serde_json::Value = serde_json::from_str(&sent[0].json).expect("json");
        assert_eq!(json["version"], 3);
        assert_eq!(json["panel"]["title"], "95%");
        assert_eq!(live.panel("practice").expect("practice").title, "95%");
    }

    #[test]
    fn the_midi_tags_are_told_when_a_port_or_its_words_change() {
        let live = Live::new(app());
        let (_, mut rx) = live.subscribe();
        let now = Instant::now();
        let tags = |text: &str, connected: bool| Snapshot {
            midi: Some(MidiDto {
                connected,
                tags: vec![MidiTagDto {
                    text: text.into(),
                    opens: Some("midi-out".into()),
                }],
            }),
            ..Snapshot::default()
        };
        assert_eq!(live.publish(tags("Out: built-in", false), now), 1);
        assert_eq!(live.publish(tags("Out: built-in", false), now), 0);
        assert_eq!(live.publish(tags("Out: Piano", true), now), 1);
        assert_eq!(kinds(&mut rx), vec![(1, "midi"), (2, "midi")]);
        let midi = live.state().midi.expect("midi");
        assert!(midi.connected);
        assert_eq!(midi.tags[0].text, "Out: Piano");
        live.publish(Snapshot::default(), now);
        assert_eq!(live.state().midi, None, "no MIDI, no tags");
    }

    #[test]
    fn the_parts_sounding_are_told_when_one_starts_or_stops() {
        let live = Live::new(app());
        let (_, mut rx) = live.subscribe();
        let now = Instant::now();
        let sounding = |parts: &[usize]| Snapshot {
            sounding: parts.to_vec(),
            ..Snapshot::default()
        };
        assert_eq!(live.publish(sounding(&[1]), now), 1);
        assert_eq!(live.publish(sounding(&[1]), now), 0, "still sounding");
        assert_eq!(live.publish(sounding(&[0, 1]), now), 1);
        assert_eq!(live.publish(sounding(&[]), now), 1);
        assert_eq!(
            kinds(&mut rx),
            vec![(1, "sounding"), (2, "sounding"), (3, "sounding")]
        );
        assert!(live.state().sounding.is_empty());
    }

    #[test]
    fn the_song_list_and_the_language_are_told_when_they_change() {
        let live = Live::new(app());
        let (_, mut rx) = live.subscribe();
        let now = Instant::now();
        let shown = Snapshot {
            library: LibraryDto {
                songs: 12,
                packages: 1,
                ..LibraryDto::default()
            },
            locale: "pt-BR".into(),
            ..Snapshot::default()
        };
        assert_eq!(live.publish(shown.clone(), now), 2);
        assert_eq!(kinds(&mut rx), vec![(1, "app"), (2, "library")]);
        assert_eq!(live.publish(shown, now), 0);
        let state = live.state();
        assert_eq!(state.app.locale, "pt-BR");
        assert_eq!(state.app.name, "PianoMachine", "the rest of the app kept");
        assert_eq!(state.library.songs, 12);
    }
}
