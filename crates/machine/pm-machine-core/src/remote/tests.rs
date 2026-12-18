//! The remote against `pm-api`'s in-memory app, served on this device or seen from the home
//! network, and against a channel the test feeds.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use pm_api::dto::{SongDto, StateDto, TransportCommand, TransportDto};
use pm_api::testing::{Peer, TestMachine};
use pm_api::{Controller, Server};
use sdl3::keyboard::{Keycode, Mod};

use super::client::{Api, Event, Failure, Heard, Reply, Request};
use super::*;

/// How long a test waits for the app at most.
const PATIENCE: Duration = Duration::from_secs(10);

/// The in-memory app with a song open, served on this device.
fn served() -> (Arc<TestMachine>, Server) {
    let machine = Arc::new(TestMachine::default());
    machine.open_song("Ode to Joy", "{}");
    let server = pm_api::testing::serve(&machine).expect("served");
    (machine, server)
}

fn here(server: &Server) -> RemoteTarget {
    RemoteTarget {
        host: "127.0.0.1".into(),
        port: server.port(),
        code: String::new(),
    }
}

/// Polls `remote` until `done` holds of it.
fn until(remote: &mut Remote, what: &str, done: impl Fn(&Remote) -> bool) {
    let start = Instant::now();
    while !done(remote) {
        assert!(start.elapsed() < PATIENCE, "never: {what}");
        remote.poll(Instant::now());
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn the_state_is_fetched_and_an_event_of_the_app_is_taken() {
    let (machine, server) = served();
    let mut remote = Remote::open(here(&server));
    until(&mut remote, "the state", |r| r.copy().state().is_some());
    assert!(remote.linked());
    assert_eq!(remote.copy().song().expect("a song").title, "Ode to Joy");
    assert!(remote.copy().on_song());

    // The app plays, by its own screen: the remote follows.
    machine.transport(TransportCommand::Play).expect("played");
    until(&mut remote, "playing", |r| r.copy().transport().playing);
    assert_eq!(remote.copy().version(), machine.live.state().version);
}

#[test]
fn a_press_is_shown_at_once_sent_and_kept_until_the_app_has_it() {
    let (machine, server) = served();
    let mut remote = Remote::open(here(&server));
    until(&mut remote, "the state", |r| r.copy().state().is_some());

    assert!(remote.frame_key(Keycode::Space));
    assert!(remote.copy().transport().playing, "shown before any answer");
    assert_eq!(remote.copy().pending(), 1);
    until(&mut remote, "the app has it", |r| r.copy().pending() == 0);
    assert!(remote.copy().transport().playing);
    let held = machine.held.lock().unwrap_or_else(PoisonError::into_inner);
    assert_eq!(held.transport, vec![TransportCommand::Play]);
    drop(held);

    // A route with a body: the song list over the song.
    remote.set_browsing(true);
    assert!(!remote.copy().on_song());
    until(&mut remote, "the app has it", |r| r.copy().pending() == 0);
    assert!(machine.live.state().song.expect("a song").browsing);
    assert!(!remote.copy().on_song());
}

#[test]
fn the_code_is_sent_from_the_home_network_and_a_wrong_one_is_said() {
    let machine = Arc::new(TestMachine::default());
    let peer = Peer::new([192, 168, 1, 23]);
    let server = Server::start_seen_from(
        &peer,
        "482913",
        Arc::clone(&machine) as Arc<dyn Controller>,
        Arc::clone(&machine.live),
    )
    .expect("served");
    let target = |code: &str| RemoteTarget {
        code: code.into(),
        ..here(&server)
    };
    let mut remote = Remote::open(target("482913"));
    until(&mut remote, "the state", |r| r.copy().state().is_some());

    let wrong = Client::start(Api::new(target("111111").base(), "111111"));
    let heard = wrong.wait_heard(PATIENCE).expect("heard");
    assert_eq!(heard, Heard::Lost(Failure::Code));
    assert!(!remote.code_refused());

    // A password chosen on the app's page: the remote's code is refused, and it knows it.
    server.set_code("Fur;Elise", true);
    let mut remote = Remote::open(target("482913"));
    until(&mut remote, "the code refused", Remote::code_refused);
    let mut remote = Remote::open(target("Fur;Elise"));
    until(&mut remote, "the state", |r| r.copy().state().is_some());
    assert!(!remote.code_refused());
}

#[test]
fn an_app_away_fails_a_command_at_once_and_is_said_so() {
    // A port nothing listens on.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .expect("a port")
        .port();
    let target = RemoteTarget {
        host: "127.0.0.1".into(),
        port,
        code: String::new(),
    };
    let client = Client::start(Api::new(target.base(), ""));
    let lost = client.wait_heard(PATIENCE).expect("heard");
    assert_eq!(lost, Heard::Lost(Failure::Away));
    let asked = Instant::now();
    client.send(Request::post("/transport/play", None));
    let Some(Heard::Answer { result, .. }) = client.wait_heard(PATIENCE) else {
        panic!("an answer");
    };
    assert_eq!(result, Err(Failure::Away));
    assert!(asked.elapsed() < Duration::from_secs(1), "at once");

    let mut remote = Remote::open(target);
    until(&mut remote, "said away", |r| {
        matches!(r.link, Link::Away(_))
    });
    assert!(remote.copy().state().is_none());
}

/// A channel the test feeds, keeping what is sent on it.
#[derive(Default, Clone)]
struct Fed {
    sent: Arc<Mutex<Vec<Request>>>,
    heard: Arc<Mutex<Vec<Heard>>>,
}

impl Fed {
    fn hear(&self, heard: Heard) {
        self.heard
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(heard);
    }

    fn sent(&self) -> Vec<Request> {
        std::mem::take(&mut *self.sent.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

impl Channel for Fed {
    fn send(&self, request: Request) {
        self.sent
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(request);
    }

    fn heard(&self) -> Vec<Heard> {
        std::mem::take(&mut *self.heard.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn wake(&self) {}
}

fn transport_event(version: u64, playing: bool) -> Heard {
    Heard::Event(Event::Transport {
        version,
        transport: TransportDto {
            playing,
            speed: 100,
            duration_ms: 60_000,
            ..TransportDto::default()
        },
    })
}

#[test]
fn a_gap_in_the_versions_fetches_the_state_again_once() {
    let fed = Fed::default();
    let mut remote = Remote::over(RemoteTarget::default(), Box::new(fed.clone()));
    let now = Instant::now();
    fed.hear(Heard::Linked);
    fed.hear(Heard::Event(Event::State(Box::new(StateDto {
        version: 3,
        song: Some(SongDto::default()),
        ..StateDto::default()
    }))));
    fed.hear(transport_event(4, true));
    remote.poll(now);
    assert!(fed.sent().is_empty());
    assert!(remote.copy().transport().playing);

    fed.hear(transport_event(6, false));
    fed.hear(transport_event(7, false));
    remote.poll(now);
    let sent = fed.sent();
    assert_eq!(
        sent,
        vec![Request::get("/state", Reply::State)],
        "asked once"
    );
    assert!(
        remote.copy().transport().playing,
        "nothing taken past the gap"
    );
    fed.hear(Heard::Answer {
        request: sent[0].clone(),
        result: Ok(client::Answered {
            version: Some(7),
            answer: Answer::State(Box::new(StateDto {
                version: 7,
                ..StateDto::default()
            })),
        }),
    });
    remote.poll(now);
    assert_eq!(remote.copy().version(), 7);
    assert!(!remote.copy().transport().playing);
}

#[test]
fn a_press_refused_is_said_and_the_apps_state_shows_again() {
    let fed = Fed::default();
    let mut remote = Remote::over(RemoteTarget::default(), Box::new(fed.clone()));
    let now = Instant::now();
    fed.hear(transport_event(1, false));
    fed.hear(Heard::Event(Event::State(Box::new(StateDto {
        version: 1,
        song: Some(SongDto::default()),
        ..StateDto::default()
    }))));
    remote.poll(now);
    assert!(remote.frame_key(Keycode::Space));
    assert!(remote.copy().transport().playing);
    let sent = fed.sent();
    assert_eq!(sent[0].path, "/transport/play");
    fed.hear(Heard::Answer {
        request: sent[0].clone(),
        result: Err(Failure::Refused {
            code: "no_song".into(),
            message: String::new(),
        }),
    });
    remote.poll(now);
    assert!(!remote.copy().transport().playing);
    assert!(remote.said.is_some());
    assert_eq!(remote.key(Keycode::Escape, Mod::NOMOD), Outcome::Leave);
}

#[test]
fn the_remote_speaks_the_apps_language_and_its_own_again_on_leaving() {
    use pm_api::dto::AppDto;
    use sm_locale::Locale;

    let app = |locale: &str| AppDto {
        locale: locale.into(),
        ..AppDto::default()
    };
    // The remote's own language, as its settings chose it.
    crate::words::set_locale(Locale::English);
    let fed = Fed::default();
    let mut remote = Remote::over(RemoteTarget::default(), Box::new(fed.clone()));
    remote.poll(Instant::now());
    assert_eq!(crate::words::say("remote-leave"), "Leave", "no state yet");

    fed.hear(Heard::Event(Event::State(Box::new(StateDto {
        version: 1,
        song: Some(SongDto::default()),
        app: app("pt-BR"),
        ..StateDto::default()
    }))));
    assert!(remote.poll(Instant::now()));
    assert_eq!(crate::words::say("remote-leave"), "Sair");
    let every = || pm_display::words::messages(crate::words::locale()).msg("screen-every-lane");
    assert_eq!(every(), "Todas as partes", "pm-display's words too");

    fed.hear(Heard::Event(Event::App {
        version: 2,
        app: app("en"),
    }));
    remote.poll(Instant::now());
    assert_eq!(crate::words::say("remote-leave"), "Leave");

    fed.hear(Heard::Event(Event::App {
        version: 3,
        app: app("pt-BR"),
    }));
    remote.poll(Instant::now());
    assert_eq!(crate::words::locale(), Locale::BrazilianPortuguese);
    drop(remote);
    assert_eq!(crate::words::locale(), Locale::English, "its own again");
}
