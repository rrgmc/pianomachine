//! The app as another app's remote: the song list's Remote asks where that app is
//! ([`ConnectForm`]), and while [`App::controlling`] holds a [`Remote`] the window's input and
//! drawing are the remote's ([`App::remote_event`], [`App::draw_remote`]), and this app plays
//! nothing. Esc, or a device's BACK, with nothing open over the remote, leaves it.
//!
//! The remote itself is `pm_machine_core::remote`; the television's highlight, which a remote's
//! keys move, is this crate's `remote`, a different thing.

use std::time::{Duration, Instant};

use pm_display::ChoiceHit;
use pm_machine_core::remote::connect::Asked;
use pm_machine_core::remote::{ConnectForm, Look, Outcome, Remote, RemoteTarget};
use sdl3::event::Event;
use sdl3::keyboard::{Keycode, Mod};
use sdl3::mouse::MouseButton;
use sdl3::render::{FRect, WindowCanvas};

use crate::App;

/// How long a screenshot waits for the app controlled.
const SETTLE: Duration = Duration::from_secs(5);

impl App {
    /// Starts controlling the app at `target`: the form closes, this app's song pauses, and the
    /// target is remembered, offered next time. The QR code's link comes here too.
    pub fn open_remote(&mut self, target: RemoteTarget) {
        let kept = target.clone();
        self.remember(move |s| s.remote = Some(kept));
        self.start_remote(target);
    }

    /// Starts controlling the app at `target` without remembering it: `--remote`'s, for its run.
    pub(crate) fn start_remote(&mut self, target: RemoteTarget) {
        self.remote_form = None;
        self.remote_known = None;
        self.api_card = None;
        self.pause();
        tracing::info!(address = %target.address(), "controlling another app");
        self.controlling = Some(Remote::open(target));
    }

    /// Waits, a few seconds at most, for the app controlled to send its state (and on its song
    /// list, the songs), or to be found away: a screenshot's, drawn once.
    pub(crate) fn settle_remote(&mut self) {
        let start = Instant::now();
        while let Some(remote) = &mut self.controlling
            && start.elapsed() < SETTLE
        {
            remote.poll(Instant::now());
            if remote.settled() {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Waits, a few seconds at most, for the form to find an app on the home network: a
    /// screenshot's, drawn once.
    pub(crate) fn settle_remote_form(&mut self) {
        let start = Instant::now();
        while let Some(form) = &mut self.remote_form
            && start.elapsed() < SETTLE
        {
            form.poll();
            if form.found_any() {
                // The others answering at about the same moment.
                std::thread::sleep(Duration::from_millis(300));
                form.poll();
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Stops controlling the other app: this app's own screens again.
    pub fn leave_remote(&mut self) {
        if let Some(remote) = self.controlling.take() {
            tracing::info!(address = %remote.target().address(), "left the other app");
        }
    }

    /// The song list's Remote: the form asking where the other app is, filled in with the last,
    /// and looking for the apps on the home network while it is open.
    pub(crate) fn open_remote_form(&mut self) {
        let form = ConnectForm::new(
            self.settings.remote.as_ref(),
            self.settings.remote_codes.clone(),
        );
        self.remote_form = Some(form.looking(&self.api_id, self.api_port));
    }

    /// Draws the remote's screen over the whole window.
    ///
    /// # Errors
    ///
    /// When SDL fails to draw.
    pub(crate) fn draw_remote(&self, canvas: &mut WindowCanvas) -> Result<(), sdl3::Error> {
        let Some(remote) = &self.controlling else {
            return Ok(());
        };
        let (room, size, compact) = (self.room(), self.frame_size, self.compact());
        let look = Look {
            text: &self.text,
            scale: self.scale,
            size,
            room,
            compact,
            pointer: self.pointer.at(),
            battery: self.battery.0,
        };
        remote.draw(canvas, &look)
    }

    /// Which way the divider of the remote's Stage under the pointer at `at`, in the window's
    /// pixels, splits: the pointer's resize arrow, as over this app's own Stage.
    pub(crate) fn remote_divider(&self, at: (f32, f32)) -> Option<pm_display::Split> {
        let remote = self.controlling.as_ref()?;
        let look = Look {
            text: &self.text,
            scale: self.scale,
            size: self.frame_size,
            room: self.room(),
            compact: self.compact(),
            pointer: Some(at),
            battery: self.battery.0,
        };
        remote.divider_split(&look, at)
    }

    /// Takes what came from the other app since the last frame; whether the screen is to be
    /// drawn again. This app's song stays paused meanwhile, whatever asks it to play.
    pub(crate) fn poll_remote(&mut self) -> bool {
        let found = self.remote_form.as_mut().is_some_and(ConnectForm::poll);
        self.know_remote();
        self.forget_refused_code();
        let Some(remote) = &mut self.controlling else {
            return found;
        };
        let changed = remote.poll(Instant::now());
        let moving = remote.moving();
        if self.position().1 {
            self.pause();
        }
        changed || moving
    }

    /// Keeps the code of the app controlled by its id, once its state says the id, so the app is
    /// connected to at once when found on the home network, at whatever address. Once a
    /// connection; a code refused is never kept, as the app sends no state for it.
    fn know_remote(&mut self) {
        let Some(remote) = &self.controlling else {
            return;
        };
        let Some(id) = remote.app_id() else {
            return;
        };
        if self.remote_known.as_deref() == Some(id) {
            return;
        }
        let (id, code) = (id.to_owned(), remote.target().code.clone());
        self.remote_known = Some(id.clone());
        if code.is_empty() || self.settings.remote_codes.get(&id) == Some(&code) {
            return;
        }
        self.remember(move |s| {
            s.remote_codes.insert(id, code);
        });
    }

    /// Forgets the code the app controlled refused, by its id and as the last app's, so the form
    /// asks for it again: the other app made a new code, or its page chose a password. Nothing is
    /// written for a code not remembered.
    fn forget_refused_code(&mut self) {
        let Some(remote) = &self.controlling else {
            return;
        };
        let target = remote.target();
        if !remote.code_refused() || target.code.is_empty() {
            return;
        }
        let code = target.code.clone();
        let last = self.settings.remote.as_ref().is_some_and(|last| {
            last.host == target.host && last.port == target.port && last.code == code
        });
        if !last
            && !self
                .settings
                .remote_codes
                .values()
                .any(|known| *known == code)
        {
            return;
        }
        tracing::info!(address = %target.address(), "the code was refused: forgotten");
        self.remember(move |s| {
            s.remote_codes.retain(|_, known| *known != code);
            if let Some(last) = s.remote.as_mut().filter(|_| last) {
                last.code.clear();
            }
        });
    }

    /// An event while the remote shows: whether the remote took it. The window's own events (its
    /// size, its focus, quitting) are left to the loop.
    pub(crate) fn remote_event(&mut self, canvas: &WindowCanvas, event: &Event) -> bool {
        if self.controlling.is_none() {
            return false;
        }
        let (room, size, compact) = (self.room(), self.frame_size, self.compact());
        // Mouse positions are in window points; the screens lay out in pixels.
        let (points_w, _) = canvas.window().size();
        let scale = size.0 / points_w.max(1) as f32;
        let look = Look {
            text: &self.text,
            scale: self.scale,
            size,
            room,
            compact,
            pointer: self.pointer.at(),
            battery: self.battery.0,
        };
        let Some(remote) = &mut self.controlling else {
            return false;
        };
        let outcome = match event {
            Event::KeyDown {
                keycode: Some(key),
                keymod,
                ..
            } => remote.key(pm_machine_core::phone::back_as_escape(*key), *keymod),
            Event::TextInput { text, .. } => {
                remote.type_text(text);
                Outcome::Stay
            }
            Event::MouseButtonDown {
                mouse_btn: MouseButton::Left,
                x,
                y,
                ..
            } => remote.press_at(&look, (x * scale, y * scale)),
            Event::MouseButtonDown {
                mouse_btn: MouseButton::Right,
                x,
                y,
                ..
            } => {
                remote.press_right(&look, (x * scale, y * scale));
                remote.press_alt_at(&look, (x * scale, y * scale));
                Outcome::Stay
            }
            Event::MouseMotion {
                x, y, mousestate, ..
            } => {
                self.pointer.moved((x * scale, y * scale));
                if mousestate.left() {
                    remote.drag_to(&look, (x * scale, y * scale));
                }
                Outcome::Stay
            }
            Event::MouseButtonUp {
                mouse_btn: MouseButton::Left,
                which,
                ..
            } => {
                self.pointer.lifted(*which);
                remote.release(&look);
                Outcome::Stay
            }
            Event::MouseWheel {
                y,
                mouse_x,
                mouse_y,
                ..
            } => {
                let at = (mouse_x * scale, mouse_y * scale);
                remote.wheel(&look, at, y.round() as isize);
                Outcome::Stay
            }
            _ => return false,
        };
        if outcome == Outcome::Leave {
            self.leave_remote();
        }
        true
    }

    /// Whether the remote, or the form asking where it goes, takes typed text now.
    pub(crate) fn remote_wants_text(&self) -> bool {
        self.remote_form.as_ref().is_some_and(ConnectForm::typing)
            || self.controlling.as_ref().is_some_and(Remote::wants_text)
    }

    /// A key while the form may be open: whether the form took it (it takes every key).
    pub(crate) fn remote_form_key(&mut self, key: Keycode, keymod: Mod) -> bool {
        let Some(form) = &mut self.remote_form else {
            return false;
        };
        let asked = form.key(key, keymod);
        self.remote_form_asked(asked);
        true
    }

    /// Text typed into the form, while it is open: whether it took it.
    pub(crate) fn remote_form_text(&mut self, text: &str) -> bool {
        let Some(form) = &mut self.remote_form else {
            return false;
        };
        form.type_text(text);
        true
    }

    /// A left click while the form may be open, at `(x, y)` in the window's pixels, with `room`
    /// the song list's: a line picked, or outside closing it. Whether the form took it.
    pub(crate) fn remote_form_click(&mut self, room: FRect, x: f32, y: f32) -> bool {
        let Some(form) = &self.remote_form else {
            return false;
        };
        let view = form.view();
        let asked = match self.choice_hit(&view, room, x, y) {
            ChoiceHit::Item(line) => {
                (self.remote_form.as_mut()).map_or(Asked::Nothing, |f| f.pick(line))
            }
            ChoiceHit::Outside => Asked::Close,
            _ => Asked::Nothing,
        };
        self.remote_form_asked(asked);
        true
    }

    fn remote_form_asked(&mut self, asked: Asked) {
        match asked {
            Asked::Nothing => {}
            Asked::Close => self.remote_form = None,
            Asked::Connect(target) => self.open_remote(target),
        }
    }
}
