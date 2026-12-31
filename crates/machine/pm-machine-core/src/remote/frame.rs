//! The remote's song screen around the stage: the title row and the bottom bar, laid out by
//! `pm-display`'s own [`SongFrame`] from views filled from the copy, each hit sent as the route
//! that does what it does on the app; on a compact screen the folding menu in place of the title
//! row; and the card shown while there is no state yet ([`card`]).

use std::time::Instant;

use pm_api::dto::StateDto;
use pm_display::menu::{self, Item as MenuItem, MenuHit, MenuView};
use pm_display::ui::{self, Align, Layer, Size, Style, theme};
use pm_display::{FrameHit, FrameView, Notice, PanelId, Sheet, SongFrame, Transport};
use sdl3::keyboard::Keycode;
use sdl3::render::{FRect, WindowCanvas};
use serde_json::json;

use super::client::Request;
use super::{Look, Outcome, Remote};
use crate::words::{self, say};

/// How far Left and Right seek, in milliseconds, as the app's own arrows.
const ARROW_SEEK_MS: u64 = 5_000;

/// What the frame keeps between frames: the panel open and the menu, and the seek bar held.
#[derive(Debug, Default)]
pub(super) struct Frame {
    /// The panel open at the side, its tab lit. The remote's own: the other app's screen keeps
    /// its own panels.
    pub(super) panel: Option<PanelId>,
    /// Whether the compact screen's menu is unfolded.
    pub(super) menu_open: bool,
    /// Where the seek bar is held, in milliseconds, while it is.
    dragged: Option<u64>,
    /// Whether a seek is on its way: the next waits for its answer, the last asked winning.
    seek_flying: bool,
    /// The seek to send once the one on its way is answered.
    seek_wanted: Option<u64>,
}

/// What a press on a card hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CardHit {
    /// Stop controlling the other app.
    Leave,
    /// Look for it now, rather than at the end of the wait.
    Retry,
}

impl Remote {
    /// The title row and the bottom bar laid out for `look` at `now`, from the copy.
    pub(super) fn song_frame(&self, look: &Look, now: Instant) -> SongFrame {
        let state = self.copy.state();
        let song = self.copy.song();
        let midi: Vec<(String, bool)> = (state.and_then(|s| s.midi.as_ref()))
            .map(|m| (m.tags.iter()).map(|t| (t.text.clone(), t.opens.is_some())))
            .into_iter()
            .flatten()
            .collect();
        let notices: Vec<Notice> = (self.link_words().into_iter())
            .map(|(text, problem)| Notice {
                text,
                actions: Vec::new(),
                problem,
            })
            .collect();
        let t = self.copy.transport();
        let now_ms = self
            .frame
            .dragged
            .unwrap_or_else(|| self.copy.position_ms(now));
        let us = |ms: u64| ms.saturating_mul(1_000);
        let stage = self.copy.stage();
        let view = FrameView {
            title: song.map_or("", |s| s.title.as_str()),
            artist: song.and_then(|s| s.artist.as_deref()),
            // Starring is the song list's, with its folders.
            favorite: None,
            midi: &midi,
            midi_connected: state
                .and_then(|s| s.midi.as_ref())
                .is_some_and(|m| m.connected),
            panel: self.frame.panel,
            views: false,
            page: false,
            every: stage.is_some_and(|s| s.every),
            // All parts is the app's screen's alone: the remote's stage keeps its lanes.
            every_edge: false,
            band: stage.is_some_and(|s| s.band),
            transport: Transport {
                playing: t.playing,
                now_us: us(now_ms),
                duration_us: us(t.duration_ms),
                loop_a: t.loop_start_ms.map(us),
                loop_b: t.loop_end_ms.map(us),
                speed: t.speed,
            },
            notices: &notices,
            locale: words::locale(),
            scale: look.scale,
            // A compact screen's panels are sheets over the stage, not beside it.
            side: if look.compact {
                None
            } else {
                self.side_width(look)
            },
            battery: look.battery,
            seek_timeline: None,
            compact: look.compact.then_some(look.room),
            lyrics_foot: None,
            // The band's dashes are the song's notes, which the remote does not have.
            parts_band: None,
        };
        SongFrame::new(look.text, &view, look.size)
    }

    /// A press on the frame's `hit`, at `x` on the window, at `now`.
    pub(super) fn frame_hit(&mut self, hit: FrameHit, frame: &SongFrame, x: f32, now: Instant) {
        match hit {
            FrameHit::Back => self.set_browsing(true),
            FrameHit::Panel(id) => self.toggle_panel(id),
            FrameHit::Every(on) => self.set_every(on),
            FrameHit::Band => self.band(),
            // The ports listed, as the app's click lists them.
            FrameHit::Midi(index) => self.midi_tag(index),
            FrameHit::Restart => self.restart(now),
            FrameHit::PlayPause => self.play_pause(now),
            FrameHit::Seek => {
                let at = frame.seek_at(x) / 1_000;
                self.frame.dragged = Some(at);
                self.seek(at, now);
            }
            FrameHit::Loop => self.loop_button(now),
            FrameHit::Speed => self.frame.panel = Some(PanelId::Practice),
            // Not on the remote's frame: no views button, no address card, no star, no notice
            // with a button.
            FrameHit::Views | FrameHit::Page | FrameHit::Favorite | FrameHit::Notice(..) => {}
        }
    }

    /// A key on the song screen; whether it was taken. Space plays or pauses, Home restarts, the
    /// arrows seek five seconds, F1 and F2 are All parts and the parts band: the app's own keys.
    pub(super) fn frame_key(&mut self, key: Keycode) -> bool {
        let now = Instant::now();
        match key {
            Keycode::Space => self.play_pause(now),
            Keycode::Home => self.restart(now),
            Keycode::Left | Keycode::Right => {
                let at = self.copy.position_ms(now);
                let at = if key == Keycode::Left {
                    at.saturating_sub(ARROW_SEEK_MS)
                } else {
                    (at + ARROW_SEEK_MS).min(self.copy.transport().duration_ms)
                };
                self.seek(at, now);
            }
            Keycode::F1 => {
                let every = self.copy.stage().is_some_and(|s| s.every);
                self.set_every(!every);
            }
            Keycode::F2 => self.band(),
            _ => return false,
        }
        true
    }

    /// Opens panel `id`, or closes it when it is open.
    fn toggle_panel(&mut self, id: PanelId) {
        self.frame.panel = (self.frame.panel != Some(id)).then_some(id);
    }

    /// A right-click on panel `id`'s tab: opened here, or closed, as a click does, and the app's
    /// own screen made to show the same (`PUT /song/panel`).
    pub(super) fn mirror_panel(&mut self, id: PanelId) {
        self.toggle_panel(id);
        let value = self.frame.panel.map(PanelId::key);
        self.channel
            .send(Request::put("/song/panel", json!({ "value": value })));
    }

    /// The other app's song list over its song (`true`, its ‹ Songs), or back to the song.
    pub(super) fn set_browsing(&mut self, browsing: bool) {
        self.press(
            Request::put("/song/browsing", json!({ "value": browsing })),
            move |state| {
                if let Some(song) = &mut state.song {
                    song.browsing = browsing;
                }
            },
        );
    }

    /// All parts on, or the Stage.
    fn set_every(&mut self, every: bool) {
        self.press(
            Request::put("/stage/every", json!({ "value": every })),
            move |state| with_stage(state, |s| s.every = every),
        );
    }

    /// The parts band's button: shown or hidden over the Stage; from All parts, the Stage with
    /// the band over it, as the app's button does.
    fn band(&mut self) {
        let Some((every, band)) = self.copy.stage().map(|s| (s.every, s.band)) else {
            return;
        };
        if every {
            self.set_every(false);
        }
        let band = every || !band;
        self.press(
            Request::put("/stage/band", json!({ "value": band })),
            move |state| with_stage(state, |s| s.band = band),
        );
    }

    fn play_pause(&mut self, now: Instant) {
        let playing = self.copy.transport().playing;
        let path = if playing {
            "/transport/pause"
        } else {
            "/transport/play"
        };
        self.press_transport(Request::post(path, None), now, move |t| {
            t.playing = !playing;
        });
    }

    fn restart(&mut self, now: Instant) {
        self.press_transport(Request::post("/transport/restart", None), now, |t| {
            t.position_ms = t.loop_start_ms.unwrap_or(0);
        });
    }

    /// Seeks to `at` milliseconds: shown at once, and sent one at a time, the last asked winning,
    /// so a drag along the bar does not queue a seek for every pixel.
    fn seek(&mut self, at: u64, now: Instant) {
        if self.frame.seek_flying {
            self.frame.seek_wanted = Some(at);
            return;
        }
        self.frame.seek_flying = true;
        self.press_transport(
            Request::post("/transport/seek", Some(json!({ "position_ms": at }))),
            now,
            move |t| t.position_ms = at,
        );
    }

    /// The pointer held on the seek bar moved to `x`: whether the bar is held.
    pub(super) fn drag_seek(&mut self, frame: &SongFrame, x: f32, now: Instant) -> bool {
        if self.frame.dragged.is_none() {
            return false;
        }
        let at = frame.seek_at(x) / 1_000;
        self.frame.dragged = Some(at);
        self.seek(at, now);
        true
    }

    /// The seek bar let go.
    pub(super) fn end_seek(&mut self) {
        self.frame.dragged = None;
    }

    /// `request` was answered: the seek waiting, if any, goes now.
    pub(super) fn frame_answered(&mut self, request: &Request, now: Instant) {
        if request.path != "/transport/seek" {
            return;
        }
        self.frame.seek_flying = false;
        if let Some(at) = self.frame.seek_wanted.take() {
            self.seek(at, now);
        }
    }

    /// The loop button: with no loop, it starts one here; with its start set, it ends it here;
    /// with a loop, it takes it away. Practice's `loop` control, as the app's button presses it.
    fn loop_button(&mut self, now: Instant) {
        let t = self.copy.transport();
        let at = self.copy.position_ms(now);
        let option = match (t.loop_start_ms, t.loop_end_ms) {
            (None, _) => "start",
            (Some(_), None) => "end",
            (Some(_), Some(_)) => "clear",
        };
        let request = Request::post(
            "/panels/practice/controls/loop",
            Some(json!({ "value": option })),
        );
        self.press_transport(request, now, move |t| match option {
            "start" => t.loop_start_ms = Some(at),
            "end" => t.loop_end_ms = Some(at),
            _ => (t.loop_start_ms, t.loop_end_ms) = (None, None),
        });
    }

    // -- The compact screen's menu -------------------------------------------------------------

    fn menu_layer(&self, look: &Look, frame: &SongFrame) -> Option<Layer<MenuHit>> {
        let button = frame.menu_button?;
        let song = self.copy.song();
        let every = self.copy.stage().is_some_and(|s| s.every);
        let panel = self.frame.panel.map(|id| match id {
            PanelId::Lanes | PanelId::Parts => MenuItem::Lanes,
            PanelId::Practice | PanelId::View | PanelId::Settings => {
                MenuItem::Sheet(self.shown_sheet().unwrap_or(Sheet::View))
            }
        });
        let room = look.room;
        let view = MenuView {
            open: self.frame.menu_open,
            current: [
                Some(if every {
                    MenuItem::All
                } else {
                    MenuItem::Stage
                }),
                panel,
            ],
            title: song.map_or("", |s| s.title.as_str()),
            artist: song.and_then(|s| s.artist.as_deref()),
            button,
            window: look.size,
            safe: (room.x, room.y, look.size.1 - room.y - room.h),
            scale: look.scale,
            locale: words::locale(),
            page: false,
            // The controlled app's: its own description of the panel says whether it looks.
            updates: true,
            about: false,
        };
        Some(menu::lay_out(look.text, &view))
    }

    /// Draws the compact screen's menu, folded or not.
    pub(super) fn draw_menu(
        &self,
        canvas: &mut WindowCanvas,
        look: &Look,
        frame: &SongFrame,
    ) -> Result<(), sdl3::Error> {
        match self.menu_layer(look, frame) {
            Some(layer) => menu::draw(
                canvas,
                look.text,
                (&layer, self.frame.menu_open, look.size),
                look.pointer,
            ),
            None => Ok(()),
        }
    }

    /// A press at `at` on the compact screen's menu: whether it took it.
    pub(super) fn press_menu(
        &mut self,
        look: &Look,
        frame: &SongFrame,
        at: (f32, f32),
        _now: Instant,
    ) -> bool {
        let Some(layer) = self.menu_layer(look, frame) else {
            return false;
        };
        let Some(hit) = layer.hit(at.0, at.1) else {
            return self.frame.menu_open;
        };
        match hit {
            MenuHit::Toggle => self.frame.menu_open = !self.frame.menu_open,
            MenuHit::Beside => self.frame.menu_open = false,
            MenuHit::Inside => {}
            MenuHit::Item(item) => {
                self.frame.menu_open = false;
                match item {
                    MenuItem::Songs => self.set_browsing(true),
                    MenuItem::All => self.set_every(true),
                    MenuItem::Stage => self.set_every(false),
                    MenuItem::Lanes => self.toggle_panel(PanelId::Lanes),
                    MenuItem::Sheet(sheet) => self.menu_sheet(sheet),
                    MenuItem::Page => {}
                }
            }
        }
        true
    }

    // -- Before any state ----------------------------------------------------------------------

    fn waiting_card(&self, look: &Look) -> Layer<CardHit> {
        let lines: Vec<String> = self.link_words().into_iter().map(|(w, _)| w).collect();
        let mut buttons = Vec::new();
        if !matches!(self.link, super::Link::Connecting) {
            buttons.push((say("remote-retry"), CardHit::Retry));
        }
        buttons.push((say("remote-leave"), CardHit::Leave));
        card(look, &lines, &buttons)
    }

    /// Draws the card saying the remote is connecting, or why it cannot.
    pub(super) fn draw_waiting(
        &self,
        canvas: &mut WindowCanvas,
        look: &Look,
    ) -> Result<(), sdl3::Error> {
        self.waiting_card(look)
            .draw(canvas, look.text, look.pointer)
    }

    /// A press at `at` while there is no state yet.
    pub(super) fn press_waiting(&mut self, look: &Look, at: (f32, f32)) -> Outcome {
        let hit = self.waiting_card(look).hit(at.0, at.1);
        self.card_hit(hit)
    }

    /// What a press on a card's `hit` does.
    pub(super) fn card_hit(&mut self, hit: Option<CardHit>) -> Outcome {
        match hit {
            Some(CardHit::Leave) => return Outcome::Leave,
            Some(CardHit::Retry) => self.channel.wake(),
            None => {}
        }
        Outcome::Stay
    }
}

/// Changes the Stage of `state`, when it has one.
fn with_stage(state: &mut StateDto, change: impl FnOnce(&mut pm_api::dto::StageDto)) {
    if let Some(stage) = &mut state.stage {
        change(stage);
    }
}

/// A card in the middle of the room: `lines` (the first larger), and `buttons` in a row under
/// them, the first the main one.
pub(super) fn card(look: &Look, lines: &[String], buttons: &[(String, CardHit)]) -> Layer<CardHit> {
    let s = look.scale;
    let text = look.text;
    let small = text.small();
    let room = look.room;
    let pad = s.pt(16.0);
    let width = (room.w - 2.0 * pad).clamp(0.0, s.pt(560.0));
    let mut layer = Layer::new(s, ui::THEME);
    let wrapped: Vec<(String, bool)> = (lines.iter().enumerate())
        .flat_map(|(at, line)| {
            let font = if at == 0 { text } else { small };
            ui::wrap(font, line, width)
                .into_iter()
                .map(move |l| (l, at == 0))
        })
        .collect();
    let line_h = |large: bool| {
        let font = if large { text } else { small };
        font.line_height() + s.pt(4.0)
    };
    let words_h: f32 = wrapped.iter().map(|(_, large)| line_h(*large)).sum();
    let height = words_h + pad + s.target();
    let mut y = room.y + (room.h - height) / 2.0;
    let x = room.x + (room.w - width) / 2.0;
    for (line, large) in &wrapped {
        let (size, color) = if *large {
            (Size::Large, theme::INK)
        } else {
            (Size::Small, theme::DIM)
        };
        layer.label(
            FRect::new(x, y, width, line_h(*large)),
            line,
            size,
            color,
            Align::Center,
        );
        y += line_h(*large);
    }
    y += pad;
    let gap = s.pt(12.0);
    let widths: Vec<f32> = (buttons.iter())
        .map(|(label, _)| ui::button_width(text, s, label, None))
        .collect();
    let total = widths.iter().sum::<f32>() + gap * widths.len().saturating_sub(1) as f32;
    let mut bx = room.x + (room.w - total) / 2.0;
    for (at, ((label, hit), w)) in buttons.iter().zip(widths).enumerate() {
        let style = if at == 0 { Style::Primary } else { Style::Chip };
        layer.button(
            FRect::new(bx, y, w, s.target()),
            (label, None),
            style,
            false,
            *hit,
        );
        bx += w + gap;
    }
    layer
}
