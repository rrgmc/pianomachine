//! The app as another app's remote: that app's song screen and song list, drawn with this app's
//! own widgets from what its API says, each press a route of it, and an empty box where the notes
//! fall ([the decision](../../../../docs/decisions/interface.md#the-app-is-its-own-remote-the-same-screen-with-no-notes)).
//!
//! The app holds a [`Remote`] while it controls another, and hands it its input and its drawing in
//! place of its own screens ([`Remote::press`], [`Remote::draw`], …); it plays nothing meanwhile.
//! [`Remote::open`] starts it for a [`RemoteTarget`], typed in [`ConnectForm`] or read off a QR
//! code.
//!
//! The pieces, a file each, so the milestones after the first each own one:
//!
//! - [`client`]: the API's routes on a thread, the live channel on another, behind [`Channel`].
//! - [`copy`]: the copy of the app's state, its versions, the presses shown before the app has
//!   them, and the time.
//! - `frame`: the song screen's title row and bottom bar (pm-display's `SongFrame`), the compact
//!   screen's menu, and the card shown while connecting.
//! - `stage`: the Stage's boxes and the Lanes and Parts panels, from `StageDto`.
//! - `panels`: Practice, View, Settings and Views, drawn from the app's descriptions.
//! - `songs`: the song list, paged from `GET /songs`.
//! - [`connect`]: the address and the code, typed.
//!
//! **While it controls another app, the remote speaks that app's language** (its `locale`, which
//! the `app` event keeps current), for every word on its screen, so one screen is in one language
//! when the panels it draws from the app's descriptions are in the app's words. It switches the
//! language the app speaks, as Ctrl+L does, and puts its own back when it is dropped; the
//! settings are never written for it.
//!
//! The dispatch here is small on purpose: which screen shows ([`Shown`]), and in what order a
//! press is offered to what lies on it.

pub mod client;
pub mod connect;
pub mod copy;
mod frame;
mod panels;
mod songs;
mod stage;

use std::time::{Duration, Instant};

use pm_display::PanelId;
use pm_display::battery::Battery;
use pm_display::text::Text;
use pm_display::ui::Scale;
use sdl3::keyboard::{Keycode, Mod};
use sdl3::render::{FRect, WindowCanvas};
use serde::{Deserialize, Serialize};
use sm_locale::FluentValue;

pub use client::{Answer, Channel, Client, Failure, Heard, Request};
pub use connect::ConnectForm;
pub use copy::StateCopy;

use crate::words::{self, say_with};
use copy::{Applied, Press};

/// How long a failure stays said over the screen.
const SAID_FOR: Duration = Duration::from_secs(4);

/// Another app to control: where it listens, and its code.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteTarget {
    /// Its address on the home network, `192.168.1.5`, or a name.
    pub host: String,
    /// The port its API listens on, 7370 unless moved.
    pub port: u16,
    /// The six digits its address card shows; empty for this device, which needs none.
    pub code: String,
}

impl RemoteTarget {
    /// The base of its API's URLs: `http://192.168.1.5:7370`.
    #[must_use]
    pub fn base(&self) -> String {
        format!("http://{}", self.address())
    }

    /// Its address as typed and shown: `192.168.1.5:7370`.
    #[must_use]
    pub fn address(&self) -> String {
        if self.host.contains(':') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }
}

/// What a press or a key on the remote leaves the app to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing: the remote goes on.
    Stay,
    /// Stop controlling the other app: the app's own screens again.
    Leave,
}

/// How the window is this frame, as the app lays its own screens out.
#[derive(Clone, Copy)]
pub struct Look<'a> {
    /// The text to draw with.
    pub text: &'a Text,
    /// Points to pixels, and whether the screen is touched.
    pub scale: Scale,
    /// The window's size, in pixels.
    pub size: (f32, f32),
    /// The window less its safe area, in pixels.
    pub room: FRect,
    /// Whether the app is laid out compact: the bar at the foot with the folding menu, no title
    /// row.
    pub compact: bool,
    /// Where the pointer is, lighting the button under it.
    pub pointer: Option<(f32, f32)>,
    /// The device's battery, at the bar's right end; `None` on a computer.
    pub battery: Option<Battery>,
}

/// Whether the other app is answering.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Link {
    /// Not yet: the first attempt is under way.
    Connecting,
    /// The live channel is open.
    Linked,
    /// It closed, or never opened: why, in words. It is tried again by itself.
    Away(String),
}

/// Which screen the remote shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shown {
    /// No state yet: the card saying it is connecting, or why it cannot.
    Waiting,
    /// The other app's song screen.
    Song,
    /// The other app's song list: with no song open, or its list over the song.
    Songs,
}

/// The remote: another app followed and commanded, and what this screen keeps of it (see the
/// module's documentation).
pub struct Remote {
    target: RemoteTarget,
    channel: Box<dyn Channel>,
    copy: StateCopy,
    link: Link,
    /// A failure to say over the screen, and since when.
    said: Option<(String, Instant)>,
    /// Words to say over the screen that are no failure (press again to confirm, a name typed),
    /// and since when.
    hint: Option<(String, Instant)>,
    /// Whether a `GET /state` is on its way, for a gap in the versions.
    fetching: bool,
    frame: frame::Frame,
    stage: stage::Stage,
    panels: panels::Panels,
    songs: songs::Songs,
    /// The language this app spoke before following the other's, put back on leaving.
    own: sm_locale::Locale,
    /// The other app's language tag the remote speaks now, once its state said one.
    following: Option<String>,
    /// Whether the other app refused the code: a new code made there, or a password chosen.
    code_refused: bool,
}

impl Drop for Remote {
    fn drop(&mut self) {
        if self.following.is_some() {
            words::set_locale(self.own);
        }
    }
}

impl std::fmt::Debug for Remote {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Remote")
            .field("target", &self.target.address())
            .field("link", &self.link)
            .field("copy", &self.copy)
            .finish_non_exhaustive()
    }
}

impl Remote {
    /// Starts controlling the app at `target`: following it, and ready to command it.
    #[must_use]
    pub fn open(target: RemoteTarget) -> Self {
        let api = client::Api::new(target.base(), target.code.clone());
        Self::over(target, Box::new(Client::start(api)))
    }

    /// The remote of `target` over `channel`: [`Remote::open`]'s, or a test's.
    #[must_use]
    pub fn over(target: RemoteTarget, channel: Box<dyn Channel>) -> Self {
        Self {
            target,
            channel,
            copy: StateCopy::default(),
            link: Link::Connecting,
            said: None,
            hint: None,
            fetching: false,
            frame: frame::Frame::default(),
            stage: stage::Stage::default(),
            panels: panels::Panels::default(),
            songs: songs::Songs::default(),
            own: words::locale(),
            following: None,
            code_refused: false,
        }
    }

    /// Whether the other app refused the code given: one remembered for it is out of date, so the
    /// form asks for it again rather than connecting with it.
    #[must_use]
    pub fn code_refused(&self) -> bool {
        self.code_refused
    }

    /// The app it controls.
    #[must_use]
    pub fn target(&self) -> &RemoteTarget {
        &self.target
    }

    /// The copy of that app's state.
    #[must_use]
    pub fn copy(&self) -> &StateCopy {
        &self.copy
    }

    /// Whether the app answers now.
    #[must_use]
    pub fn linked(&self) -> bool {
        self.link == Link::Linked
    }

    /// Takes what came back since the last frame, at `now`: the events into the copy, the
    /// answers, the channel lost or found. Returns whether anything did, to draw again.
    pub fn poll(&mut self, now: Instant) -> bool {
        let heard = self.channel.heard();
        let mut changed = !heard.is_empty();
        for heard in heard {
            self.hear(heard, now);
        }
        changed |= self.songs_poll(now);
        if self
            .said
            .as_ref()
            .is_some_and(|(_, at)| now - *at >= SAID_FOR)
        {
            self.said = None;
            changed = true;
        }
        if (self.hint.as_ref()).is_some_and(|(_, at)| now - *at >= SAID_FOR) {
            self.hint = None;
            changed = true;
        }
        changed | self.follow_language()
    }

    /// Speaks the other app's language from now on, when its state says a new one: its tag's
    /// nearest catalog, else the system's, else English, as a `locale` setting reads. An app that
    /// says none (one older than the `locale`) leaves the language as it is. Whether it changed.
    fn follow_language(&mut self) -> bool {
        let Some(tag) = (self.copy.state()).map(|s| s.app.locale.as_str()) else {
            return false;
        };
        if tag.is_empty() || self.following.as_deref() == Some(tag) {
            return false;
        }
        let before = words::locale();
        words::set_locale(words::chosen_or_system(Some(tag)));
        self.following = Some(tag.to_owned());
        words::locale() != before
    }

    /// The id of the app controlled, once its state has come and when it says one (an app older
    /// than the field does not): what its code is kept by, so it is known again when found on the
    /// home network at another address.
    #[must_use]
    pub fn app_id(&self) -> Option<&str> {
        let id = self.copy.state()?.app.id.as_str();
        pm_api::discover::is_id(id).then_some(id)
    }

    /// Whether the screen moves on by itself: the song playing, a failure said.
    #[must_use]
    pub fn moving(&self) -> bool {
        self.copy.transport().playing || self.said.is_some() || self.hint.is_some()
    }

    fn hear(&mut self, heard: Heard, now: Instant) {
        match heard {
            Heard::Linked => self.link = Link::Linked,
            Heard::Lost(failure) => {
                self.code_refused |= failure == Failure::Code;
                self.link = Link::Away(failure.words(&self.target.address()));
            }
            Heard::Event(event) => {
                if self.copy.apply(event, now) == Applied::Gap && !self.fetching {
                    self.fetching = true;
                    self.channel
                        .send(Request::get("/state", client::Reply::State));
                }
            }
            Heard::Answer { request, result } => self.answered(&request, result, now),
        }
    }

    fn answered(
        &mut self,
        request: &Request,
        result: Result<client::Answered, Failure>,
        now: Instant,
    ) {
        if request.path == "/state" {
            self.fetching = false;
        }
        self.songs_answered(request, &result, now);
        let press = (request.tag != 0).then_some(Press(request.tag));
        match result {
            Ok(answered) => {
                // A command's own answer (the Stage, a panel) may be older than the events
                // already taken: the copy takes the app's state from the live channel, and
                // only the version from the reply.
                if let Answer::State(state) = answered.answer {
                    self.copy.take(*state, now);
                }
                if let Some(press) = press {
                    self.copy.answered(press, answered.version);
                }
            }
            Err(failure) => {
                if let Some(press) = press {
                    self.copy.refused(press);
                }
                self.said = Some((failure.words(&self.target.address()), now));
            }
        }
        self.frame_answered(request, now);
        self.stage_answered(request);
    }

    /// Says `words` over the screen for a while: no failure, a word on what a press does.
    fn hint(&mut self, words: String) {
        self.hint = Some((words, Instant::now()));
    }

    /// Opens panel `panel` at the side, or closes the one open: `--panel`'s, for a screenshot.
    pub fn open_panel(&mut self, panel: Option<PanelId>) {
        self.frame.panel = panel;
    }

    /// Shows `change` at once and sends `request` for it: the change stays shown until the app's
    /// state has it, or goes if the app refuses it.
    fn press(
        &mut self,
        request: Request,
        change: impl Fn(&mut pm_api::dto::StateDto) + Send + 'static,
    ) {
        let press = self.copy.press(change);
        self.channel.send(Request {
            tag: press.0,
            ..request
        });
    }

    /// [`Remote::press`] for a change of the transport, carried forward from `now`.
    fn press_transport(
        &mut self,
        request: Request,
        now: Instant,
        change: impl Fn(&mut pm_api::dto::TransportDto) + Send + 'static,
    ) {
        let press = self.copy.press_transport(now, change);
        self.channel.send(Request {
            tag: press.0,
            ..request
        });
    }

    fn shown(&self) -> Shown {
        match self.copy.state() {
            None => Shown::Waiting,
            Some(_) if self.copy.on_song() => Shown::Song,
            Some(_) => Shown::Songs,
        }
    }

    /// The side panel's width, when one is open: the Lanes and Parts panels are the Stage's,
    /// the others are drawn from their descriptions.
    fn side_width(&self, look: &Look) -> Option<f32> {
        match self.frame.panel? {
            PanelId::Lanes | PanelId::Parts => self.stage_panel_width(look),
            PanelId::Practice | PanelId::View | PanelId::Settings => self.panel_width(look),
        }
    }

    /// Draws the remote's screen.
    ///
    /// # Errors
    ///
    /// When SDL fails to draw.
    pub fn draw(&self, canvas: &mut WindowCanvas, look: &Look) -> Result<(), sdl3::Error> {
        let (r, g, b) = pm_display::ui::theme::STAGE;
        canvas.set_draw_color(sdl3::pixels::Color::RGB(r, g, b));
        canvas.clear();
        let now = Instant::now();
        match self.shown() {
            Shown::Waiting => self.draw_waiting(canvas, look),
            Shown::Songs => self.draw_songs(canvas, look),
            Shown::Song => {
                let frame = self.song_frame(look, now);
                self.draw_stage(canvas, look, &frame)?;
                frame.draw(canvas, look.text, look.pointer)?;
                frame.draw_notices(canvas, look.text, look.pointer)?;
                self.draw_panel(canvas, look, &frame)?;
                self.draw_stage_panel(canvas, look, &frame)?;
                self.draw_menu(canvas, look, &frame)?;
                self.draw_list(canvas, look)
            }
        }
    }

    /// A left click or a tap at `at`, in the window's pixels.
    pub fn press_at(&mut self, look: &Look, at: (f32, f32)) -> Outcome {
        let now = Instant::now();
        match self.shown() {
            Shown::Waiting => self.press_waiting(look, at),
            Shown::Songs => self.press_songs(look, at),
            Shown::Song => {
                let frame = self.song_frame(look, now);
                if self.press_list(look, at)
                    || self.press_menu(look, &frame, at, now)
                    || self.press_panel(look, &frame, at)
                    || self.press_stage_panel(look, &frame, at)
                {
                    return Outcome::Stay;
                }
                if let Some(hit) = frame.hit(at.0, at.1) {
                    self.frame_hit(hit, &frame, at.0, now);
                } else {
                    self.press_stage(look, &frame, at);
                }
                Outcome::Stay
            }
        }
    }

    /// A right-click at `at`, in the window's pixels: on a panel's tab, the panel opened or
    /// closed here and on the app's own screen too; elsewhere what a long press does on the
    /// app's panels.
    pub fn press_alt_at(&mut self, look: &Look, at: (f32, f32)) {
        if self.shown() != Shown::Song {
            return;
        }
        let frame = self.song_frame(look, Instant::now());
        let open = self.panels_list_open() || self.frame.menu_open;
        if !open && let Some(pm_display::FrameHit::Panel(id)) = frame.hit(at.0, at.1) {
            return self.mirror_panel(id);
        }
        self.press_alt_stage_panel(look, &frame, at);
    }

    /// Which way the divider under the pointer at `at` splits, for the pointer's look: a resize
    /// arrow over a divider a press would drag, or one dragged, as over the app's own Stage.
    #[must_use]
    pub fn divider_split(&self, look: &Look, at: (f32, f32)) -> Option<pm_display::Split> {
        if self.shown() != Shown::Song {
            return None;
        }
        let frame = self.song_frame(look, Instant::now());
        let covered = self.panels_list_open() || self.frame.menu_open;
        self.divider_split_at(look, &frame, at, covered)
    }

    /// The pointer moved to `at` with the button held.
    pub fn drag_to(&mut self, look: &Look, at: (f32, f32)) {
        match self.shown() {
            Shown::Song => {}
            Shown::Songs => return self.drag_songs(look, at),
            Shown::Waiting => return,
        }
        let now = Instant::now();
        let frame = self.song_frame(look, now);
        if !self.drag_seek(&frame, at.0, now) && !self.drag_panel(look, &frame, at) {
            self.drag_stage(look, &frame, at);
        }
    }

    /// The button let go.
    pub fn release(&mut self, look: &Look) {
        self.end_seek();
        self.release_panel();
        self.release_stage(look);
        self.release_songs(look);
    }

    /// The wheel turned `steps` (up is positive) over `at`.
    pub fn wheel(&mut self, look: &Look, at: (f32, f32), steps: isize) {
        match self.shown() {
            Shown::Song => {
                let frame = self.song_frame(look, Instant::now());
                if !self.wheel_panel(look, &frame, at, steps) {
                    self.wheel_stage_panel(look, &frame, at, steps);
                }
            }
            Shown::Songs => self.wheel_songs(look, at, steps),
            Shown::Waiting => {}
        }
    }

    /// A key pressed: Esc (a device's BACK) closes what is open, and with nothing open leaves.
    pub fn key(&mut self, key: Keycode, keymod: Mod) -> Outcome {
        let taken = match self.shown() {
            Shown::Songs => self.songs_key(key, keymod),
            Shown::Song => {
                self.stage_key(key) || self.panels_key(key, keymod) || self.frame_key(key)
            }
            Shown::Waiting => false,
        };
        if taken || key != Keycode::Escape {
            return Outcome::Stay;
        }
        if self.frame.menu_open {
            self.frame.menu_open = false;
        } else if self.frame.panel.is_some() {
            self.frame.panel = None;
        } else {
            return Outcome::Leave;
        }
        Outcome::Stay
    }

    /// Text typed, while [`Remote::wants_text`] says so.
    pub fn type_text(&mut self, text: &str) {
        match self.shown() {
            Shown::Songs => self.type_songs(text),
            Shown::Song => {
                if !self.type_view_name(text) {
                    self.type_stage(text);
                }
            }
            Shown::Waiting => {}
        }
    }

    /// Whether the remote takes typed text now: the system's keyboard shows on a touch screen.
    #[must_use]
    pub fn wants_text(&self) -> bool {
        match self.shown() {
            Shown::Song => self.naming_view() || self.stage_typing(),
            Shown::Songs => self.songs_typing(),
            Shown::Waiting => false,
        }
    }

    /// The words of the link's state and of a failure said, for the screen's notices.
    fn link_words(&self) -> Vec<(String, bool)> {
        let address = self.target.address();
        let mut words = Vec::new();
        match &self.link {
            Link::Connecting => words.push((
                say_with(
                    "remote-connecting",
                    &[("address", FluentValue::from(address.as_str()))],
                ),
                false,
            )),
            Link::Away(why) => words.push((
                say_with(
                    "remote-trying-again",
                    &[("why", FluentValue::from(why.as_str()))],
                ),
                true,
            )),
            Link::Linked => {}
        }
        if let Some((said, _)) = &self.said {
            words.push((said.clone(), true));
        }
        if let Some((hint, _)) = &self.hint {
            words.push((hint.clone(), false));
        }
        words
    }
}

#[cfg(test)]
mod tests;
