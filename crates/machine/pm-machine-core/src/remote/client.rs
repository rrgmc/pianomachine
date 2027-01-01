//! Talking to another PianoMachine: its API's routes, and its live channel.
//!
//! After KaraokeMachine's `km-remote-core` `client.rs`, in two halves. [`Api`] is plain
//! request and answer over HTTP to one app, with its six-digit code. [`Client`] runs it on threads
//! of its own: one sends the requests the screen queues, one at a time, and one holds `GET
//! /events` open, reads the server-sent events and reconnects with a backoff. **Nothing on the
//! frame's thread waits on the network**: requests go out over a channel, and what comes back
//! (an answer, an event, the channel lost or found) waits on another, drained once a frame
//! ([`Client::heard`]). The screen sees only that seam, [`Channel`]: requests out, answers and
//! events in, so another transport (a WebSocket) could take the threads' place.
//!
//! **The app being away is the normal case, not a fault.** A television is switched off, a tablet
//! asleep, a computer off the network. So the live channel tries again on its own, the screen
//! says so, and a command sent while it is away fails at once with words to show
//! ([`Failure::words`]) rather than hanging until a timeout.
//!
//! The routes and the answers are `pm-api`'s own types (`pm_api::dto`), so both ends agree; only
//! the live channel's events are read here ([`Event`]), since `pm-api` only ever writes them.

use std::io::{BufRead, BufReader};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use pm_api::dto::{
    AppDto, ErrorDto, LibraryDto, MidiDto, PanelDto, SongDto, StageDto, StateDto, TransportDto,
};
use serde::de::DeserializeOwned;
use sm_locale::FluentValue;

use crate::words::{say, say_with};

/// How long a command waits for its answer: long enough for an app busy opening a song, short
/// enough that a press never seems lost. As KaraokeMachine's remote.
pub const COMMAND_TIMEOUT: Duration = Duration::from_secs(3);

/// How long reaching the app may take before it counts as away: a firewall that drops a
/// connection says nothing, and the system would wait far longer.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);

/// How long the live channel may say nothing before it counts as gone: three of the server's
/// keep-alives (axum's, every 15 seconds). An app switched off at the wall closes nothing, so
/// without it a read would wait for ever.
pub const STREAM_IDLE_TIMEOUT: Duration = Duration::from_secs(45);

/// How long the first wait between two attempts to reach an app is.
pub const BACKOFF_START: Duration = Duration::from_secs(1);
/// And where the waits stop growing.
pub const BACKOFF_MAX: Duration = Duration::from_secs(30);

/// Why a request got no answer to use, each with words to show ([`Failure::words`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// Nothing answered: the app is switched off, asleep, off the network or not listening.
    Away,
    /// It answered too late: the command most likely arrived, and the next event says so.
    Late,
    /// The code was asked for and not given, or not the app's.
    Code,
    /// Too many wrong codes from here in a minute: every code is refused until it passes.
    TooManyTries,
    /// The app refused it: the API's code (`no_song`, `rejected`, …) and its sentence.
    Refused {
        /// The API's code, as `pm_api::error::ApiError::CODES` lists them.
        code: String,
        /// Its sentence: the app's own, in its language, for `rejected`.
        message: String,
    },
}

impl Failure {
    /// What to tell the person, about the app at `address`.
    #[must_use]
    pub fn words(&self, address: &str) -> String {
        let at = [("address", FluentValue::from(address))];
        match self {
            Self::Away => say_with("remote-away", &at),
            Self::Late => say_with("remote-late", &at),
            Self::Code => say_with("remote-wrong-code", &at),
            Self::TooManyTries => say("remote-too-many-tries"),
            Self::Refused { code, message } => match code.as_str() {
                // The app's own sentence, in its language.
                "rejected" => message.clone(),
                "no_song" => say("remote-no-song"),
                "local_only" => say("remote-local-only"),
                _ => say_with(
                    "remote-refused",
                    &[("code", FluentValue::from(code.as_str()))],
                ),
            },
        }
    }

    /// The failure an answer of `status` with `body` is.
    fn of(status: u16, body: &str) -> Self {
        let parsed: Option<ErrorDto> = serde_json::from_str(body).ok();
        let code = parsed.as_ref().map_or("", |e| e.error.as_str());
        match (status, code) {
            (401, _) => Self::Code,
            (429, _) | (_, "too_many_tries") => Self::TooManyTries,
            _ => Self::Refused {
                code: code.to_owned(),
                message: parsed.map(|e| e.message).unwrap_or_default(),
            },
        }
    }

    /// The failure a request that got no answer is: late, or away.
    fn of_transport(error: &reqwest::Error) -> Self {
        if error.is_timeout() && !error.is_connect() {
            Self::Late
        } else {
            Self::Away
        }
    }
}

/// How a request is sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// `GET`.
    Get,
    /// `POST`.
    Post,
    /// `PUT`.
    Put,
    /// `DELETE`.
    Delete,
}

/// What a request's answer is read as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reply {
    /// Nothing worth reading: a 204, or an answer the next event carries anyway.
    Nothing,
    /// `StateDto`: `GET /state`.
    State,
    /// `StageDto`: the Stage's, the lanes' and the parts' routes.
    Stage,
    /// `PanelDto`: a control set.
    Panel,
    /// Kept as JSON, for whoever asked to read: the song list's pages, its languages.
    Json,
}

/// One route to call: what the screen queues, and what comes back with its answer.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    /// How.
    pub method: Method,
    /// The path under `/api/v1`, such as `/transport/play`.
    pub path: String,
    /// The JSON body, if any.
    pub body: Option<serde_json::Value>,
    /// What its answer is read as.
    pub reply: Reply,
    /// Whoever sent it, to know its answer by: the press it carries (`super::copy::Press`); 0 for
    /// none.
    pub tag: u64,
}

impl Request {
    /// `GET path`, its answer read as `reply`.
    #[must_use]
    pub fn get(path: impl Into<String>, reply: Reply) -> Self {
        Self {
            method: Method::Get,
            path: path.into(),
            body: None,
            reply,
            tag: 0,
        }
    }

    /// `POST path` with `body`, if any; its answer not read.
    #[must_use]
    pub fn post(path: impl Into<String>, body: Option<serde_json::Value>) -> Self {
        Self {
            method: Method::Post,
            path: path.into(),
            body,
            reply: Reply::Nothing,
            tag: 0,
        }
    }

    /// `PUT path` with `body`; its answer not read.
    #[must_use]
    pub fn put(path: impl Into<String>, body: serde_json::Value) -> Self {
        Self {
            method: Method::Put,
            path: path.into(),
            body: Some(body),
            reply: Reply::Nothing,
            tag: 0,
        }
    }

    /// `DELETE path`; its answer not read.
    #[must_use]
    pub fn delete(path: impl Into<String>) -> Self {
        Self {
            method: Method::Delete,
            path: path.into(),
            body: None,
            reply: Reply::Nothing,
            tag: 0,
        }
    }

    /// The same request, its answer read as `reply`.
    #[must_use]
    pub fn reading(self, reply: Reply) -> Self {
        Self { reply, ..self }
    }
}

/// A request's answer, and the version of the app's state its change is in by: the API's
/// `pm-version` header (`pm_api::VERSION_HEADER`), `None` from an app too old to send it.
#[derive(Debug, Clone, PartialEq)]
pub struct Answered {
    /// The version.
    pub version: Option<u64>,
    /// The answer.
    pub answer: Answer,
}

/// A request's answer, read as its [`Reply`] asked.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// Done; nothing read.
    Done,
    /// The whole state.
    State(Box<StateDto>),
    /// The Stage as it is now.
    Stage(Box<StageDto>),
    /// A panel as it is now.
    Panel(Box<PanelDto>),
    /// The answer as JSON.
    Json(serde_json::Value),
}

/// Plain HTTP to one app: its address and its code.
#[derive(Debug, Clone)]
pub struct Api {
    http: reqwest::blocking::Client,
    base: String,
    code: String,
}

impl Api {
    /// A client for the app at `base` (`http://192.168.1.5:7370`), sending `code` with every
    /// request; an empty code sends none, as this device needs none.
    #[must_use]
    pub fn new(base: impl Into<String>, code: impl Into<String>) -> Self {
        Self {
            http: reqwest::blocking::Client::builder()
                .connect_timeout(CONNECT_TIMEOUT)
                .timeout(COMMAND_TIMEOUT)
                .build()
                .unwrap_or_default(),
            base: base.into().trim_end_matches('/').to_owned(),
            code: code.into(),
        }
    }

    /// Where it points.
    #[must_use]
    pub fn base(&self) -> &str {
        &self.base
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}{path}", self.base, pm_api::connect::API_PATH)
    }

    /// The request for `method` at `path`, with the code.
    fn request(&self, method: Method, path: &str) -> reqwest::blocking::RequestBuilder {
        let url = self.url(path);
        let request = match method {
            Method::Get => self.http.get(url),
            Method::Post => self.http.post(url),
            Method::Put => self.http.put(url),
            Method::Delete => self.http.delete(url),
        };
        if self.code.is_empty() {
            request
        } else {
            request.header(pm_api::auth::HEADER, &self.code)
        }
    }

    /// Sends `request` and waits for its answer, at most [`COMMAND_TIMEOUT`].
    ///
    /// # Errors
    ///
    /// The [`Failure`] it met.
    pub fn send(&self, request: &Request) -> Result<Answered, Failure> {
        let mut builder = self.request(request.method, &request.path);
        if let Some(body) = &request.body {
            builder = builder.json(body);
        }
        let response = builder
            .send()
            .map_err(|error| Failure::of_transport(&error))?;
        let status = response.status();
        let version = (response.headers().get(pm_api::VERSION_HEADER))
            .and_then(|v| v.to_str().ok()?.parse().ok());
        let body = response
            .text()
            .map_err(|error| Failure::of_transport(&error))?;
        if !status.is_success() {
            return Err(Failure::of(status.as_u16(), &body));
        }
        fn read<T: DeserializeOwned>(body: &str) -> Result<T, Failure> {
            serde_json::from_str(body).map_err(|error| Failure::Refused {
                code: String::from("unreadable"),
                message: error.to_string(),
            })
        }
        let answer = match request.reply {
            Reply::Nothing => Answer::Done,
            Reply::State => Answer::State(Box::new(read(&body)?)),
            Reply::Stage => Answer::Stage(Box::new(read(&body)?)),
            Reply::Panel => Answer::Panel(Box::new(read(&body)?)),
            Reply::Json => Answer::Json(read(&body)?),
        };
        Ok(Answered { version, answer })
    }

    /// `GET /state`.
    ///
    /// # Errors
    ///
    /// The [`Failure`] it met.
    pub fn state(&self) -> Result<StateDto, Failure> {
        match self.send(&Request::get("/state", Reply::State))?.answer {
            Answer::State(state) => Ok(*state),
            _ => unreachable!("a state asked for is read as one"),
        }
    }

    /// `GET /events`, open: each read waits at most [`STREAM_IDLE_TIMEOUT`].
    fn events(&self) -> Result<reqwest::blocking::Response, Failure> {
        let response = self
            .request(Method::Get, "/events")
            .timeout(STREAM_IDLE_TIMEOUT)
            .send()
            .map_err(|error| Failure::of_transport(&error))?;
        if response.status().is_success() {
            return Ok(response);
        }
        let status = response.status().as_u16();
        Err(Failure::of(status, &response.text().unwrap_or_default()))
    }
}

/// An event of the live channel, read: its kind, and what it carries (see
/// `docs/architecture/api.md#the-live-channel`).
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// The whole state: first, on connecting, and again after falling behind.
    State(Box<StateDto>),
    /// The song open, or none.
    Song {
        /// Its version.
        version: u64,
        /// The song.
        song: Option<SongDto>,
    },
    /// Playing or paused, where, and how fast.
    Transport {
        /// Its version.
        version: u64,
        /// The transport.
        transport: TransportDto,
    },
    /// The song's lanes and parts, as a view keeps them.
    Setup {
        /// Its version.
        version: u64,
        /// The setup.
        setup: Option<serde_json::Value>,
    },
    /// The Stage, the lanes and the parts.
    Stage {
        /// Its version.
        version: u64,
        /// The Stage, none with no song.
        stage: Option<Box<StageDto>>,
    },
    /// One panel described.
    Panel {
        /// Its version.
        version: u64,
        /// The panel.
        panel: Box<PanelDto>,
    },
    /// The song list as a whole.
    Library {
        /// Its version.
        version: u64,
        /// The library.
        library: LibraryDto,
    },
    /// The MIDI ports' tags.
    Midi {
        /// Its version.
        version: u64,
        /// The tags, none without MIDI.
        midi: Option<MidiDto>,
    },
    /// The parts sounding now.
    Sounding {
        /// Its version.
        version: u64,
        /// The parts, by number.
        sounding: Vec<usize>,
    },
    /// The app's language changed.
    App {
        /// Its version.
        version: u64,
        /// The app.
        app: AppDto,
    },
    /// A kind this build does not know, from a newer app: its version counts, and nothing else.
    Other {
        /// Its version.
        version: u64,
    },
}

impl Event {
    /// The event of `kind` whose `data` is this JSON; `None` for data that does not read, which
    /// then shows as a gap in the versions.
    #[must_use]
    pub fn parse(kind: &str, data: &str) -> Option<Self> {
        if kind == "state" {
            return serde_json::from_str(data).ok().map(Self::State);
        }
        let mut value: serde_json::Value = serde_json::from_str(data).ok()?;
        let version = value.get("version")?.as_u64()?;
        let mut take = |field: &str| value.get_mut(field).map(serde_json::Value::take);
        fn read<T: DeserializeOwned>(value: Option<serde_json::Value>) -> Option<T> {
            serde_json::from_value(value.unwrap_or(serde_json::Value::Null)).ok()
        }
        Some(match kind {
            "song" => Self::Song {
                version,
                song: read(take("song"))?,
            },
            "transport" => Self::Transport {
                version,
                transport: read(take("transport"))?,
            },
            "setup" => Self::Setup {
                version,
                setup: read(take("setup"))?,
            },
            "stage" => Self::Stage {
                version,
                stage: read(take("stage"))?,
            },
            "panel" => Self::Panel {
                version,
                panel: read(take("panel"))?,
            },
            "library" => Self::Library {
                version,
                library: read(take("library"))?,
            },
            "midi" => Self::Midi {
                version,
                midi: read(take("midi"))?,
            },
            "sounding" => Self::Sounding {
                version,
                sounding: read(take("sounding"))?,
            },
            "app" => Self::App {
                version,
                app: read(take("app"))?,
            },
            _ => Self::Other { version },
        })
    }

    /// Its version.
    #[must_use]
    pub fn version(&self) -> u64 {
        match self {
            Self::State(state) => state.version,
            Self::Song { version, .. }
            | Self::Transport { version, .. }
            | Self::Setup { version, .. }
            | Self::Stage { version, .. }
            | Self::Panel { version, .. }
            | Self::Library { version, .. }
            | Self::Midi { version, .. }
            | Self::Sounding { version, .. }
            | Self::App { version, .. }
            | Self::Other { version } => *version,
        }
    }
}

/// Server-sent events read a line at a time: `event:` and `data:` gathered until a blank line
/// ends the event; a comment (`:`, the keep-alive) and `id:` are skipped.
#[derive(Debug, Default)]
pub struct SseLines {
    kind: String,
    data: String,
}

impl SseLines {
    /// Takes one `line`; returns the event's kind and data when the line ends one.
    pub fn line(&mut self, line: &str) -> Option<(String, String)> {
        if line.is_empty() {
            if self.data.is_empty() {
                self.kind.clear();
                return None;
            }
            let kind = match std::mem::take(&mut self.kind) {
                kind if kind.is_empty() => String::from("message"),
                kind => kind,
            };
            return Some((kind, std::mem::take(&mut self.data)));
        }
        let (field, value) = line.split_once(':').unwrap_or((line, ""));
        let value = value.strip_prefix(' ').unwrap_or(value);
        match field {
            "event" => value.clone_into(&mut self.kind),
            "data" => {
                if !self.data.is_empty() {
                    self.data.push('\n');
                }
                self.data.push_str(value);
            }
            _ => {}
        }
        None
    }
}

/// What comes back from the client's threads, drained once a frame.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    /// The live channel is open: the app answers.
    Linked,
    /// The live channel closed, or could not be opened: why. It is tried again by itself.
    Lost(Failure),
    /// An event of the live channel.
    Event(Event),
    /// A request's answer, or why it has none.
    Answer {
        /// The request, as it was sent.
        request: Request,
        /// Its answer.
        result: Result<Answered, Failure>,
    },
}

/// The seam between the screen and the network: requests out, answers and events in. [`Client`]
/// is plain HTTP and server-sent events on threads; whatever takes its place keeps this.
pub trait Channel: Send {
    /// Queues `request`; its answer comes back as [`Heard::Answer`].
    fn send(&self, request: Request);
    /// What has come back since last asked, oldest first; never waits.
    fn heard(&self) -> Vec<Heard>;
    /// Asks for the app now, rather than at the end of a wait between two attempts.
    fn wake(&self);
}

impl Channel for Client {
    fn send(&self, request: Request) {
        // The thread ends only with the client.
        let _ = self.requests.send(request);
    }

    fn heard(&self) -> Vec<Heard> {
        self.heard.try_iter().collect()
    }

    fn wake(&self) {
        let _ = self.wake.send(());
    }
}

/// What the client's threads share.
#[derive(Debug, Default)]
struct Shared {
    /// Whether the live channel is open: a command sent while it is not fails at once.
    online: AtomicBool,
    /// Whether the client is gone: the threads end.
    stopped: AtomicBool,
}

/// An app followed and commanded, on threads of its own (see the module's documentation).
/// Dropping it ends them: the command thread at once, the live channel at its next read.
#[derive(Debug)]
pub struct Client {
    api: Api,
    requests: Sender<Request>,
    heard: Receiver<Heard>,
    wake: Sender<()>,
    shared: Arc<Shared>,
}

impl Client {
    /// Starts following and commanding the app `api` reaches.
    #[must_use]
    pub fn start(api: Api) -> Self {
        let (requests, asked) = mpsc::channel::<Request>();
        let (tell, heard) = mpsc::channel::<Heard>();
        let (wake, woken) = mpsc::channel::<()>();
        let shared = Arc::new(Shared::default());
        {
            let (api, tell, wake, shared) =
                (api.clone(), tell.clone(), wake.clone(), Arc::clone(&shared));
            let spawned = std::thread::Builder::new()
                .name("pm-remote-commands".into())
                .spawn(move || send_requests(&api, &asked, &tell, &wake, &shared));
            if let Err(error) = spawned {
                tracing::error!(%error, "the remote's command thread did not start");
            }
        }
        {
            let (api, shared) = (api.clone(), Arc::clone(&shared));
            let spawned = std::thread::Builder::new()
                .name("pm-remote-events".into())
                .spawn(move || follow_events(&api, &tell, &woken, &shared));
            if let Err(error) = spawned {
                tracing::error!(%error, "the remote's live channel did not start");
            }
        }
        Self {
            api,
            requests,
            heard,
            wake,
            shared,
        }
    }

    /// The app it talks to.
    #[must_use]
    pub fn api(&self) -> &Api {
        &self.api
    }

    /// Whether the live channel is open now.
    #[must_use]
    pub fn online(&self) -> bool {
        self.shared.online.load(Ordering::Relaxed)
    }

    /// The next thing to come back, waiting at most `timeout`: for tests.
    #[must_use]
    pub fn wait_heard(&self, timeout: Duration) -> Option<Heard> {
        self.heard.recv_timeout(timeout).ok()
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.shared.stopped.store(true, Ordering::Relaxed);
        // Ends a live channel waiting to try again.
        let _ = self.wake.send(());
    }
}

/// The command thread: each request in turn, failed at once while the app is away, and the live
/// channel then woken to look for it. The answer goes first, so that it is heard before whatever
/// the new attempt finds.
fn send_requests(
    api: &Api,
    asked: &Receiver<Request>,
    tell: &Sender<Heard>,
    wake: &Sender<()>,
    shared: &Shared,
) {
    for request in asked {
        if shared.stopped.load(Ordering::Relaxed) {
            return;
        }
        let online = shared.online.load(Ordering::Relaxed);
        let result = if online {
            api.send(&request)
        } else {
            Err(Failure::Away)
        };
        if tell.send(Heard::Answer { request, result }).is_err() {
            return;
        }
        if !online {
            let _ = wake.send(());
        }
    }
}

/// The live channel's thread: follows the app, and when it is lost waits a backoff (or less, when
/// woken) and follows it again, until the client is dropped.
fn follow_events(api: &Api, tell: &Sender<Heard>, woken: &Receiver<()>, shared: &Shared) {
    let mut backoff = BACKOFF_START;
    loop {
        if shared.stopped.load(Ordering::Relaxed) {
            return;
        }
        let failure = match follow(api, tell, shared) {
            Followed::Gone => return,
            Followed::Lost(failure) => failure,
        };
        let had_connected = shared.online.swap(false, Ordering::Relaxed);
        tracing::debug!(
            app = api.base(),
            ?failure,
            had_connected,
            "the live channel is down"
        );
        if tell.send(Heard::Lost(failure)).is_err() {
            return;
        }
        backoff = next_backoff(backoff, had_connected);
        match woken.recv_timeout(backoff) {
            Ok(()) => backoff = BACKOFF_START,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        // Wakes asked while waiting are all answered by this attempt.
        while woken.try_recv().is_ok() {}
    }
}

/// How long to wait before trying the app again: from the start when the channel had been open,
/// as a blink is not an app away; twice as long as last time, up to [`BACKOFF_MAX`], when it
/// could not be opened, so an address nothing answers at is asked less and less often.
#[must_use]
pub fn next_backoff(current: Duration, had_connected: bool) -> Duration {
    if had_connected {
        BACKOFF_START
    } else {
        (current * 2).min(BACKOFF_MAX)
    }
}

/// How one connection's following ended.
enum Followed {
    /// The client is gone: nothing more to do.
    Gone,
    /// The channel closed or could not be opened.
    Lost(Failure),
}

/// One connection's worth of following, until it drops.
fn follow(api: &Api, tell: &Sender<Heard>, shared: &Shared) -> Followed {
    let response = match api.events() {
        Ok(response) => response,
        Err(failure) => return Followed::Lost(failure),
    };
    shared.online.store(true, Ordering::Relaxed);
    tracing::info!(app = api.base(), "following the app");
    if tell.send(Heard::Linked).is_err() {
        return Followed::Gone;
    }
    let mut lines = SseLines::default();
    for line in BufReader::new(response).lines() {
        if shared.stopped.load(Ordering::Relaxed) {
            return Followed::Gone;
        }
        let Ok(line) = line else {
            return Followed::Lost(Failure::Away);
        };
        let Some((kind, data)) = lines.line(&line) else {
            continue;
        };
        match Event::parse(&kind, &data) {
            Some(event) => {
                if tell.send(Heard::Event(event)).is_err() {
                    return Followed::Gone;
                }
            }
            None => tracing::debug!(kind, "an event that does not read"),
        }
    }
    // The app closed the channel: it is stopping.
    Followed::Lost(Failure::Away)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_sent_lines_make_events_and_skip_the_keep_alive() {
        let mut lines = SseLines::default();
        assert_eq!(lines.line(": keep-alive"), None);
        assert_eq!(lines.line(""), None, "a comment alone is no event");
        assert_eq!(lines.line("event: transport"), None);
        assert_eq!(lines.line("id: 7"), None);
        assert_eq!(lines.line("data: {\"version\":7,"), None);
        assert_eq!(lines.line("data:\"x\":1}"), None);
        assert_eq!(
            lines.line(""),
            Some(("transport".into(), "{\"version\":7,\n\"x\":1}".into()))
        );
        assert_eq!(lines.line(""), None, "nothing left over");
    }

    #[test]
    fn an_event_reads_its_kind_and_one_this_build_does_not_know_keeps_its_version() {
        let transport = r#"{"version":4,"transport":{"playing":true,"position_ms":1500,"duration_ms":9000,"speed":80}}"#;
        let Some(Event::Transport { version, transport }) = Event::parse("transport", transport)
        else {
            panic!("a transport event");
        };
        assert_eq!(version, 4);
        assert!(transport.playing && transport.speed == 80);
        assert_eq!(
            Event::parse("song", r#"{"version":5,"song":null}"#),
            Some(Event::Song {
                version: 5,
                song: None
            })
        );
        assert_eq!(
            Event::parse("lights", r#"{"version":6,"lights":[1]}"#),
            Some(Event::Other { version: 6 })
        );
        assert_eq!(Event::parse("transport", r#"{"version":7}"#), None);
        assert_eq!(Event::parse("song", "not json"), None);
    }

    #[test]
    fn the_wait_grows_while_nothing_answers_and_starts_over_after_a_connection() {
        assert_eq!(next_backoff(BACKOFF_START, false), BACKOFF_START * 2);
        assert_eq!(next_backoff(Duration::from_secs(20), false), BACKOFF_MAX);
        assert_eq!(next_backoff(BACKOFF_MAX, true), BACKOFF_START);
    }

    #[test]
    fn a_failure_is_said_in_words_and_the_apps_own_sentence_is_kept() {
        assert_eq!(
            Failure::of(401, r#"{"error":"wrong_code","message":"x"}"#),
            Failure::Code
        );
        assert_eq!(Failure::of(429, ""), Failure::TooManyTries);
        let refused = Failure::of(422, r#"{"error":"rejected","message":"No room"}"#);
        assert_eq!(refused.words("a"), "No room");
        assert!(
            Failure::Away
                .words("192.168.1.5:7370")
                .contains("192.168.1.5:7370")
        );
    }
}
