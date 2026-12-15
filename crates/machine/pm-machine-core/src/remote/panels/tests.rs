//! The remote's panels and views: a description laid out, a press sent as its request and shown
//! at once, the app's word winning, the folding and the scroll kept here, a long choice listed
//! here, and the views' routes against `pm-api`'s in-memory app.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use pm_api::dto::{ControlDto, GroupDto, OptionDto, PanelDto, RowDto, SectionDto, StateDto};
use pm_api::testing::TestMachine;
use pm_display::controls::ControlHit;
use pm_display::text::Text;
use pm_display::ui::Scale;
use pm_display::{Controls, PanelState};
use sdl3::keyboard::{Keycode, Mod};
use sdl3::render::FRect;
use serde_json::json;

use super::super::client::{self, Answer, Event, Heard, Request};
use super::super::{Channel, Look, Remote, RemoteTarget};
use super::*;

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

/// A window `size` pixels, by mouse or by finger, laid out compact or not.
fn look(text: &Text, size: (f32, f32), touch: bool, compact: bool) -> Look<'_> {
    Look {
        text,
        scale: if touch {
            Scale::touch(1.0)
        } else {
            Scale::mouse(1.0)
        },
        size,
        room: FRect::new(0.0, 0.0, size.0, size.1),
        compact,
        pointer: None,
        battery: None,
    }
}

/// The Practice panel as the app describes it, with its speed at `speed` and every row.
fn practice(speed: u16, metronome: bool) -> PanelDto {
    let state = PanelState {
        controls: Controls {
            speed,
            metronome,
            midi: true,
            wait_input: true,
            ..Controls::default()
        },
        click_volume: 80,
        ..PanelState::default()
    };
    let described =
        SidePanelLayout::describe(sm_locale::Locale::English, PanelId::Practice, &state);
    PanelDto::from_description(&described, |control| {
        (control == "speed").then_some(pm_api::dto::NumberDto {
            value: i64::from(speed),
            min: 25,
            max: 150,
            step: 5,
        })
    })
}

/// A Settings panel with a section of `rows` rows of switches, and the language offered as a
/// choice of its list's lines, as the app offers it.
fn settings(rows: usize, language: usize) -> PanelDto {
    let option = |id: &str, label: &str| OptionDto {
        id: Some(id.into()),
        label: label.into(),
    };
    PanelDto {
        id: "settings".into(),
        title: "Settings".into(),
        groups: vec![
            GroupDto {
                section: Some(SectionDto {
                    id: "language".into(),
                    title: "Language".into(),
                    hint: "The app's words".into(),
                }),
                rows: vec![RowDto {
                    id: Some("language".into()),
                    label: "Language".into(),
                    hint: Some("English".into()),
                    control: ControlDto::Choice {
                        options: vec![
                            option("system", "System"),
                            option("en", "English"),
                            option("pt-BR", "Português (Brasil)"),
                        ],
                        chosen: Some(language),
                    },
                }],
            },
            GroupDto {
                section: Some(SectionDto {
                    id: "midi-out".into(),
                    title: "MIDI out".into(),
                    hint: "The keyboard".into(),
                }),
                rows: (0..rows)
                    .map(|_| RowDto {
                        id: Some("thin".into()),
                        label: "Thin out".into(),
                        hint: None,
                        control: ControlDto::Switch { on: false },
                    })
                    .collect(),
            },
        ],
    }
}

/// A remote over a channel the test feeds, the app's state `state` taken.
fn fed_remote(state: StateDto) -> (Remote, Fed) {
    let fed = Fed::default();
    let mut remote = Remote::over(RemoteTarget::default(), Box::new(fed.clone()));
    fed.hear(Heard::Linked);
    fed.hear(Heard::Event(Event::State(Box::new(state))));
    remote.poll(Instant::now());
    (remote, fed)
}

fn state(version: u64, panels: Vec<PanelDto>) -> StateDto {
    StateDto {
        version,
        song: Some(pm_api::dto::SongDto {
            title: "Ode to Joy".into(),
            views: vec!["Hands".into(), "Bass".into()],
            view: Some(0),
            ..pm_api::dto::SongDto::default()
        }),
        panels,
        ..StateDto::default()
    }
}

/// The middle of the panel's widget that answers `hit`, as `remote` lays it out in `look`.
fn on(remote: &Remote, look: &Look, hit: SideHit) -> (f32, f32) {
    let frame = remote.song_frame(look, Instant::now());
    let (layout, _) = remote.panel_layout(look, &frame).expect("a panel open");
    let widget = (layout.rows.widgets.iter().chain(&layout.chrome.widgets))
        .find(|w| w.hit == Some(hit))
        .unwrap_or_else(|| panic!("no {hit:?} on the panel"));
    let r = widget.rect;
    (r.x + r.w / 2.0, r.y + r.h / 2.0)
}

fn row<'a>(remote: &'a Remote, panel: &str, control: &str) -> &'a ControlDto {
    let panel = remote.copy().panel(panel).expect("the panel");
    &(panel.groups.iter().flat_map(|g| &g.rows))
        .find(|r| r.id.as_deref() == Some(control))
        .expect("the row")
        .control
}

fn answer(fed: &Fed, request: Request, version: u64) {
    fed.hear(Heard::Answer {
        request,
        result: Ok(client::Answered {
            version: Some(version),
            answer: Answer::Done,
        }),
    });
}

#[test]
fn a_press_on_a_panel_is_its_request_shown_at_once_until_the_apps_word() {
    let text = pm_display::text::debug();
    let look = look(&text, (1280.0, 720.0), false, false);
    let (mut remote, fed) = fed_remote(state(1, vec![practice(100, false)]));
    remote.show_panel(Some(PanelId::Practice), None);

    // The metronome's switch: sent as the state it is to take, and shown so at once.
    let at = on(&remote, &look, SideHit::Control(ControlHit::Metronome));
    remote.press_at(&look, at);
    let sent = fed.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].path, "/panels/practice/controls/metronome");
    assert_eq!(sent[0].body, Some(json!({ "value": true })));
    assert_eq!(
        row(&remote, "practice", "metronome"),
        &ControlDto::Switch { on: true }
    );

    // The reply says the change is in by version 2, and the app's panel at 2 has it off (another
    // hand turned it back): the app's word wins.
    answer(&fed, sent[0].clone(), 2);
    remote.poll(Instant::now());
    assert_eq!(remote.copy().pending(), 1, "still shown until version 2");
    fed.hear(Heard::Event(Event::Panel {
        version: 2,
        panel: Box::new(practice(100, false)),
    }));
    remote.poll(Instant::now());
    assert_eq!(remote.copy().pending(), 0);
    assert_eq!(
        row(&remote, "practice", "metronome"),
        &ControlDto::Switch { on: false }
    );

    // The speed's stepper: "up" sent, the number stepped and worded at once.
    let at = on(&remote, &look, SideHit::Control(ControlHit::Faster));
    remote.press_at(&look, at);
    let sent = fed.sent();
    assert_eq!(sent[0].path, "/panels/practice/controls/speed");
    assert_eq!(sent[0].body, Some(json!({ "value": "up" })));
    let ControlDto::Stepper { value, number } = row(&remote, "practice", "speed") else {
        panic!("a stepper");
    };
    assert_eq!(value, "105%");
    assert_eq!(number.map(|n| n.value), Some(105));
    // Refused: the app's value shows again.
    fed.hear(Heard::Answer {
        request: sent[0].clone(),
        result: Err(client::Failure::Away),
    });
    remote.poll(Instant::now());
    let ControlDto::Stepper { value, .. } = row(&remote, "practice", "speed") else {
        panic!("a stepper");
    };
    assert_eq!(value, "100%");
}

#[test]
fn folding_and_the_scroll_are_the_remotes_own() {
    let text = pm_display::text::debug();
    // A short window, so the rows scroll.
    let look = look(&text, (1280.0, 360.0), false, false);
    let (mut remote, fed) = fed_remote(state(1, vec![settings(12, 1)]));
    remote.show_panel(Some(PanelId::Settings), None);
    let frame = remote.song_frame(&look, Instant::now());
    let most = remote
        .panel_layout(&look, &frame)
        .expect("laid out")
        .0
        .max_scroll();
    assert!(most > 0.0, "the rows are taller than the panel");

    // The wheel scrolls, held to the rows, and a new panel from the app keeps the scroll.
    let middle = on(&remote, &look, SideHit::Fold(PanelSection::Language));
    assert!(remote.wheel_panel(&look, &frame, middle, -100));
    assert_eq!(remote.panels.scroll.0, most);
    fed.hear(Heard::Event(Event::Panel {
        version: 2,
        panel: Box::new(settings(12, 2)),
    }));
    remote.poll(Instant::now());
    assert_eq!(remote.panels.scroll.0, most);

    // A drag from a place no control takes scrolls with the finger.
    let (layout, _) = remote.panel_layout(&look, &frame).expect("laid out");
    let at = (layout.body.x + 4.0, layout.body.y + layout.body.h / 2.0);
    assert!(remote.press_panel(&look, &frame, at));
    assert!(remote.drag_panel(&look, &frame, (at.0, at.1 + 30.0)));
    assert_eq!(remote.panels.scroll.0, most - 30.0);
    remote.release_panel();
    assert!(!remote.drag_panel(&look, &frame, (at.0, at.1 + 60.0)));

    // A heading folds its section here, and sends nothing.
    remote.panels.scroll.0 = 0.0;
    let at = on(&remote, &look, SideHit::Fold(PanelSection::MidiOut));
    remote.press_at(&look, at);
    assert_eq!(remote.panels.folded, [PanelSection::MidiOut]);
    let frame = remote.song_frame(&look, Instant::now());
    assert_eq!(
        remote
            .panel_layout(&look, &frame)
            .expect("laid out")
            .0
            .max_scroll(),
        0.0
    );
    // Expand all, then Collapse all.
    let at = on(&remote, &look, SideHit::FoldAll(false));
    remote.press_at(&look, at);
    assert!(remote.panels.folded.is_empty());
    let at = on(&remote, &look, SideHit::FoldAll(true));
    remote.press_at(&look, at);
    assert!(remote.panels.folded.contains(&PanelSection::Language));
    assert!(fed.sent().is_empty(), "the panel's own buttons");

    // Close.
    let at = on(&remote, &look, SideHit::Close);
    remote.press_at(&look, at);
    assert_eq!(remote.frame.panel, None);
}

#[test]
fn a_choice_the_app_lists_opens_a_list_here_and_sets_it_by_its_line() {
    let text = pm_display::text::debug();
    let look = look(&text, (1280.0, 720.0), true, false);
    let (mut remote, fed) = fed_remote(state(1, vec![settings(1, 1)]));
    remote.show_panel(Some(PanelId::Settings), None);

    // Drawn as the app draws it: the row's Change, not the lines.
    let at = on(&remote, &look, SideHit::Language);
    remote.press_at(&look, at);
    assert!(fed.sent().is_empty(), "nothing opens on the app's screen");
    let list = remote.list_view().expect("a list here");
    assert_eq!(list.title, say("language-title"), "the app's own list's");
    assert_eq!(list.items[2], "Português (Brasil)");
    assert_eq!((list.selected, list.current), (1, Some(1)));

    // Down and Enter pick the next line: set by its name.
    assert!(remote.panels_key(Keycode::Down, Mod::NOMOD));
    assert!(remote.panels_key(Keycode::Return, Mod::NOMOD));
    assert!(remote.list_view().is_none(), "closed");
    let sent = fed.sent();
    assert_eq!(sent[0].path, "/panels/settings/controls/language");
    assert_eq!(sent[0].body, Some(json!({ "value": "pt-BR" })));
    let ControlDto::Choice { chosen, .. } = row(&remote, "settings", "language") else {
        panic!("a choice");
    };
    assert_eq!(*chosen, Some(2), "shown at once");

    // A press outside closes it, sending nothing.
    let at = on(&remote, &look, SideHit::Language);
    remote.press_at(&look, at);
    assert!(remote.list_view().is_some());
    remote.press_at(&look, (2.0, 2.0));
    assert!(remote.list_view().is_none());
    assert!(fed.sent().is_empty());
}

#[test]
fn a_compact_screen_shows_the_sheet_its_menu_chose() {
    let text = pm_display::text::debug();
    let look = look(&text, (390.0, 844.0), true, true);
    let (mut remote, _fed) = fed_remote(state(1, vec![practice(100, false)]));
    remote.menu_sheet(Sheet::Metronome);
    assert_eq!(remote.frame.panel, Some(PanelId::Practice));
    let frame = remote.song_frame(&look, Instant::now());
    let (layout, piece) = remote.panel_layout(&look, &frame).expect("a sheet");
    let hits: Vec<SideHit> = layout.rows.widgets.iter().filter_map(|w| w.hit).collect();
    assert!(hits.contains(&SideHit::Control(ControlHit::Metronome)));
    assert!(
        !hits.contains(&SideHit::Control(ControlHit::Faster)),
        "{hits:?}"
    );
    assert_eq!(piece.title, "Metronome and count-in");
    // The bar's speed opens Practice's first sheet; the menu's sheet again closes it.
    remote.frame.panel = None;
    remote.frame.panel = Some(PanelId::Practice);
    remote.panels.sheet = None;
    assert_eq!(remote.shown_sheet(), Some(Sheet::SpeedLoop));
    remote.menu_sheet(Sheet::SpeedLoop);
    assert_eq!(remote.frame.panel, None);
}

/// How long a test waits for the app at most.
const PATIENCE: Duration = Duration::from_secs(10);

/// Polls `remote` until `done` holds of it.
fn until(remote: &mut Remote, what: &str, done: impl Fn(&Remote) -> bool) {
    let start = Instant::now();
    while !done(remote) {
        assert!(start.elapsed() < PATIENCE, "never: {what}");
        remote.poll(Instant::now());
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn views_of(remote: &Remote) -> Vec<String> {
    remote
        .copy()
        .song()
        .map(|s| s.views.clone())
        .unwrap_or_default()
}

#[test]
fn the_views_are_saved_put_back_renamed_and_deleted_by_their_routes() {
    let machine = Arc::new(TestMachine::default());
    machine.open_song("Ode to Joy", "{}");
    let server = pm_api::testing::serve(&machine).expect("served");
    let mut remote = Remote::open(RemoteTarget {
        host: "127.0.0.1".into(),
        port: server.port(),
        code: String::new(),
    });
    until(&mut remote, "the state", |r| r.copy().song().is_some());
    let held = |machine: &TestMachine| {
        let held = machine.held.lock().unwrap_or_else(PoisonError::into_inner);
        (held.view_names.clone(), held.view)
    };

    // V opens the list; with no views, its one line saves a new one.
    assert!(remote.panels_key(Keycode::V, Mod::NOMOD));
    assert_eq!(
        remote.list_view().expect("open").items,
        ["Save as new view"]
    );
    remote.panels_key(Keycode::Return, Mod::NOMOD);
    until(&mut remote, "saved", |r| views_of(r).len() == 1);
    assert_eq!(held(&machine), (vec!["View 1".into()], Some(0)));

    // F2 types a name for it; Enter keeps it, shown before the app has it.
    remote.panels_key(Keycode::Up, Mod::NOMOD);
    remote.panels_key(Keycode::F2, Mod::NOMOD);
    assert!(remote.wants_text());
    remote.panels_key(Keycode::Backspace, Mod::LCTRLMOD);
    assert!(remote.type_view_name("Hands"));
    assert!(remote.list_view().expect("open").items[0].starts_with("1  Hands"));
    remote.panels_key(Keycode::Return, Mod::NOMOD);
    assert!(!remote.wants_text());
    assert_eq!(views_of(&remote), ["Hands"], "at once");
    until(&mut remote, "renamed", |r| r.copy().pending() == 0);
    assert_eq!(held(&machine).0, ["Hands"]);

    // A second, then 1 puts the first back and closes the list.
    remote.panels_key(Keycode::End, Mod::NOMOD);
    remote.panels_key(Keycode::Return, Mod::NOMOD);
    until(&mut remote, "saved", |r| views_of(r).len() == 2);
    remote.panels_key(Keycode::_1, Mod::NOMOD);
    assert!(remote.list_view().is_none());
    assert_eq!(remote.copy().song().and_then(|s| s.view), Some(0));
    until(&mut remote, "put back", |r| r.copy().pending() == 0);
    assert_eq!(held(&machine).1, Some(0));

    // Delete asks first, and only a second Delete deletes.
    remote.open_views();
    remote.panels_key(Keycode::Down, Mod::NOMOD);
    remote.panels_key(Keycode::Delete, Mod::NOMOD);
    assert_eq!(remote.delete_armed(), Some(1));
    assert!(remote.list_view().expect("open").hint.contains("View 2"));
    assert_eq!(remote.copy().pending(), 0, "nothing sent on the first");
    remote.panels_key(Keycode::Delete, Mod::NOMOD);
    assert_eq!(views_of(&remote), ["Hands"], "at once");
    until(&mut remote, "deleted", |r| r.copy().pending() == 0);
    assert_eq!(held(&machine).0, ["Hands"]);

    // Esc closes the list, and the key is not the remote's leaving.
    assert_eq!(
        remote.key(Keycode::Escape, Mod::NOMOD),
        super::super::Outcome::Stay
    );
    assert!(remote.list_view().is_none());
}
