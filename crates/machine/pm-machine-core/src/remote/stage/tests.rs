//! The remote's Stage and its panels against a channel the test feeds: each press's route, a
//! divider's one request on its way, a lane moved and kept until the app's state has it.

use std::sync::{Arc, Mutex, PoisonError};

use pm_api::dto::{SongDto, StateDto};
use pm_api::testing::first_stage;
use pm_display::layout::Drop as LaneDrop;
use pm_display::{Edge, LaneSetting, LanesHit, NewLaneOf, PartsHit, PutOn};
use serde_json::{Value, json};

use super::super::client::{self, Answer, Channel, Heard, Request};
use super::super::{Remote, RemoteTarget};
use super::*;

/// A channel the test feeds, keeping what is sent on it.
#[derive(Default, Clone)]
struct Fed {
    sent: Arc<Mutex<Vec<Request>>>,
    heard: Arc<Mutex<Vec<Heard>>>,
}

impl Fed {
    fn hear(&self, heard: Heard) {
        (self.heard.lock().unwrap_or_else(PoisonError::into_inner)).push(heard);
    }

    /// What was sent since last asked, songs' requests left out: the song list's own.
    fn sent(&self) -> Vec<Request> {
        let sent = std::mem::take(&mut *self.sent.lock().unwrap_or_else(PoisonError::into_inner));
        sent.into_iter()
            .filter(|r| !r.path.starts_with("/songs") && !r.path.starts_with("/packages"))
            .collect()
    }
}

impl Channel for Fed {
    fn send(&self, request: Request) {
        (self.sent.lock().unwrap_or_else(PoisonError::into_inner)).push(request);
    }

    fn heard(&self) -> Vec<Heard> {
        std::mem::take(&mut *self.heard.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn wake(&self) {}
}

/// The app's state at `version`, a song open and `pm-api`'s first Stage on it: Piano on lane A,
/// Bass on B, Voice on none, A and B side by side.
fn state(version: u64) -> StateDto {
    StateDto {
        version,
        song: Some(SongDto {
            title: "Ode to Joy".into(),
            ..SongDto::default()
        }),
        stage: Some(first_stage()),
        ..StateDto::default()
    }
}

/// A remote following the app over `fed`, its state in.
fn remote(fed: &Fed) -> Remote {
    let mut remote = Remote::over(RemoteTarget::default(), Box::new(fed.clone()));
    fed.hear(Heard::Linked);
    fed.hear(Heard::Event(client::Event::State(Box::new(state(1)))));
    remote.poll(Instant::now());
    fed.sent();
    remote
}

/// The one request sent: its method, path and body.
fn one(fed: &Fed) -> (Method, String, Option<Value>) {
    let sent = fed.sent();
    assert_eq!(sent.len(), 1, "one request: {sent:?}");
    let request = sent.into_iter().next().expect("one");
    (request.method, request.path, request.body)
}

/// The app answers `request` as done, at `version`.
fn done(fed: &Fed, request: Request, version: u64) {
    fed.hear(Heard::Answer {
        request,
        result: Ok(client::Answered {
            version: Some(version),
            answer: Answer::Done,
        }),
    });
}

fn model(remote: &Remote) -> Model {
    remote.model().expect("a Stage")
}

fn letter(text: &str) -> Letter {
    Letter::parse(text).expect("a letter")
}

#[test]
fn each_press_on_the_lanes_panel_is_sent_as_its_route() {
    let fed = Fed::default();
    let mut remote = remote(&fed);
    let (a, b) = (letter("A"), letter("B"));
    let cases: Vec<(LanesHit, Method, &str, Option<Value>)> = vec![
        (
            LanesHit::IPlay(a),
            Method::Put,
            "/lanes/A/settings/i-play",
            Some(json!({ "value": true })),
        ),
        (
            LanesHit::Solo(b),
            Method::Put,
            "/lanes/B/settings/solo",
            Some(json!({ "value": true })),
        ),
        (
            LanesHit::Hide(a),
            Method::Put,
            "/lanes/A/settings/hide",
            Some(json!({ "value": true })),
        ),
        (
            LanesHit::Drawn(a, LaneInstrument::Staff),
            Method::Put,
            "/lanes/A/settings/drawn",
            Some(json!({ "value": "staff" })),
        ),
        (
            LanesHit::Shows(b, LaneShows::Chords),
            Method::Put,
            "/lanes/B/settings/shows",
            Some(json!({ "value": "chords" })),
        ),
        (
            LanesHit::Wait(b),
            Method::Put,
            "/lanes/B/settings/wait",
            Some(json!({ "value": true })),
        ),
        (
            LanesHit::SwapLetters(a, b),
            Method::Put,
            "/lanes/A/letter",
            Some(json!({ "value": "B" })),
        ),
        (
            LanesHit::NewLaneWith(NewLaneOf::Part(2)),
            Method::Post,
            "/lanes",
            Some(json!({ "part": 2 })),
        ),
        (
            LanesHit::NewLaneWith(NewLaneOf::Lyrics),
            Method::Post,
            "/lanes",
            Some(json!({ "shows": "lyrics" })),
        ),
        (
            LanesHit::PutPart {
                part: 2,
                on: PutOn::Lane(b),
            },
            Method::Put,
            "/parts/2/settings/lane",
            Some(json!({ "value": "B" })),
        ),
        (
            LanesHit::PutPart {
                part: 0,
                on: PutOn::None,
            },
            Method::Put,
            "/parts/0/settings/lane",
            Some(json!({ "value": "none" })),
        ),
        (
            LanesHit::ChordPart(Some(1)),
            Method::Put,
            "/parts/chord-part",
            Some(json!({ "value": 1 })),
        ),
        (
            LanesHit::ChordPart(None),
            Method::Put,
            "/parts/chord-part",
            Some(json!({ "value": "auto" })),
        ),
        (
            LanesHit::PartNumber(1),
            Method::Post,
            "/parts/1/spotlight",
            None,
        ),
    ];
    for (hit, method, path, body) in cases {
        let model = model(&remote);
        remote.lanes_hit(hit, false, &model);
        assert_eq!(one(&fed), (method, path.to_owned(), body), "{hit:?}");
    }

    // What is only this screen's sends nothing; a lane unfolded and a part picked are the app's
    // too (below).
    for hit in [
        LanesHit::Slim,
        LanesHit::Edit,
        LanesHit::Settings(a),
        LanesHit::Setting(a, LaneSetting::Drawn),
        LanesHit::NewLane,
    ] {
        let model = model(&remote);
        remote.lanes_hit(hit, false, &model);
        assert!(fed.sent().is_empty(), "{hit:?} sent nothing");
    }
}

#[test]
fn a_lane_switch_shows_at_once_and_its_list_opens_here() {
    let fed = Fed::default();
    let mut remote = remote(&fed);
    let a = letter("A");
    let before = model(&remote);
    remote.lanes_hit(LanesHit::IPlay(a), false, &before);
    assert!(
        model(&remote).lane(a).expect("lane A").i_play,
        "shown at once"
    );

    let before = model(&remote);
    remote.lanes_hit(LanesHit::Settings(a), false, &before);
    assert_eq!(remote.stage.lanes_list, Some(LanesList::Settings(a)));
    let before = model(&remote);
    remote.lanes_hit(LanesHit::Settings(a), false, &before);
    assert_eq!(remote.stage.lanes_list, None, "pressed again, it closes");
}

#[test]
fn remove_lane_and_reset_ask_twice() {
    let fed = Fed::default();
    let mut remote = remote(&fed);
    let a = letter("A");
    let before = model(&remote);
    remote.lanes_hit(LanesHit::Remove(a), false, &before);
    assert!(fed.sent().is_empty(), "asked once");
    assert_eq!(remote.remove_armed(), Some(a));
    assert!(remote.hint.is_some(), "the second press is asked for");
    let before = model(&remote);
    remote.lanes_hit(LanesHit::Remove(a), false, &before);
    assert_eq!(one(&fed), (Method::Delete, "/lanes/A".to_owned(), None));
    let shown = model(&remote);
    assert!(shown.lane(a).is_none(), "gone at once");
    assert!(!shown.parts[0].played, "its part on no lane");
    assert_eq!(shown.layout.to_text(), "B");

    remote.parts_hit(PartsHit::Reset);
    assert!(fed.sent().is_empty(), "asked once");
    remote.parts_hit(PartsHit::Reset);
    assert_eq!(one(&fed), (Method::Post, "/parts/reset".to_owned(), None));
}

#[test]
fn each_press_on_the_parts_panel_is_sent_as_its_route() {
    let fed = Fed::default();
    let mut remote = remote(&fed);
    remote.parts_hit(PartsHit::Mute(1));
    assert_eq!(
        one(&fed),
        (
            Method::Put,
            "/parts/1/settings/mute".to_owned(),
            Some(json!({ "value": true }))
        )
    );
    assert!(model(&remote).parts[1].muted, "shown at once");
    remote.parts_hit(PartsHit::Solo(0));
    assert_eq!(
        one(&fed),
        (
            Method::Put,
            "/parts/0/settings/solo".to_owned(),
            Some(json!({ "value": true }))
        )
    );
    remote.parts_hit(PartsHit::PutPart {
        part: 2,
        on: PutOn::New,
    });
    assert_eq!(
        one(&fed),
        (
            Method::Put,
            "/parts/2/settings/lane".to_owned(),
            Some(json!({ "value": "new" }))
        )
    );
    remote.parts_hit(PartsHit::ColorPick {
        part: 0,
        color: Some((255, 0, 16)),
    });
    assert_eq!(
        one(&fed),
        (
            Method::Put,
            "/parts/0/settings/color".to_owned(),
            Some(json!({ "value": "#ff0010" }))
        )
    );
    assert_eq!(model(&remote).parts[0].icon_color, (255, 0, 16));
    // The color's request answered, the next goes.
    remote.stage_answered(&Request::put("/parts/0/settings/color", json!(null)));
    remote.parts_hit(PartsHit::ColorPick {
        part: 0,
        color: None,
    });
    assert_eq!(
        one(&fed),
        (Method::Put, "/parts/0/settings/color".to_owned(), None),
        "its own color again: no body"
    );
    remote.parts_hit(PartsHit::Scheme(Scheme::Octave));
    assert_eq!(
        one(&fed),
        (
            Method::Post,
            "/panels/view/controls/colors".to_owned(),
            Some(json!({ "value": "octave" }))
        )
    );
}

#[test]
fn a_lane_is_named_by_typing_here_and_sent_once_kept() {
    let fed = Fed::default();
    let mut remote = remote(&fed);
    let a = letter("A");
    let before = model(&remote);
    remote.lanes_hit(LanesHit::Rename(a), false, &before);
    assert!(remote.stage_typing());
    remote.type_stage("Right hand");
    assert_eq!(model(&remote).lane(a).expect("lane A").name, "Right hand");
    assert!(fed.sent().is_empty(), "nothing sent while typing");
    assert!(remote.stage_key(Keycode::Return));
    assert_eq!(
        one(&fed),
        (
            Method::Put,
            "/lanes/A/name".to_owned(),
            Some(json!({ "name": "Right hand" }))
        )
    );
    assert!(!remote.stage_typing());

    let before = model(&remote);
    remote.lanes_hit(LanesHit::Rename(a), false, &before);
    remote.type_stage(&"x".repeat(100));
    assert_eq!(
        remote.stage.naming.as_ref().map(|(_, t)| t.chars().count()),
        Some(LANE_NAME_MAX)
    );
    assert!(remote.stage_key(Keycode::Escape));
    assert!(fed.sent().is_empty(), "Esc drops it");
}

#[test]
fn a_divider_sends_one_request_at_a_time_the_last_asked_winning() {
    let fed = Fed::default();
    let mut remote = remote(&fed);
    let divider = |percent: u8| Steady::Divider {
        id: 0,
        percent,
        layout: format!("A:{percent}|B"),
    };
    remote.steady(divider(30));
    remote.steady(divider(35));
    remote.steady(divider(40));
    let sent = fed.sent();
    assert_eq!(sent.len(), 1, "one on its way");
    assert_eq!(sent[0].path, "/stage/dividers/0");
    assert_eq!(sent[0].body, Some(json!({ "value": 30 })));
    assert_eq!(model(&remote).layout.to_text(), "A:30|B", "shown at once");

    done(&fed, sent[0].clone(), 2);
    remote.poll(Instant::now());
    let sent = fed.sent();
    assert_eq!(sent.len(), 1, "the last asked, alone");
    assert_eq!(sent[0].body, Some(json!({ "value": 40 })));
    done(&fed, sent[0].clone(), 3);
    remote.poll(Instant::now());
    assert!(fed.sent().is_empty(), "nothing more");
}

#[test]
fn a_divider_dragged_is_its_split_in_percent() {
    let layout = Layout::parse("A:30|B").expect("a layout");
    let mut shown = [false; Letter::COUNT];
    shown[0] = true;
    shown[1] = true;
    let area = FRect::new(0.0, 0.0, 1000.0, 500.0);
    assert_eq!(divider_percent(&layout, area, &shown, 0), 30);
}

#[test]
fn a_lane_moved_shows_at_once_and_stays_until_the_apps_state_has_it() {
    let fed = Fed::default();
    let mut remote = remote(&fed);
    let (a, b) = (letter("A"), letter("B"));
    remote.move_lane(a, b, LaneDrop::Edge(Edge::Right));
    let sent = fed.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].method, Method::Post);
    assert_eq!(sent[0].path, "/stage/lanes/A/move");
    assert_eq!(sent[0].body, Some(json!({ "onto": "B", "to": "right" })));
    assert_eq!(model(&remote).layout.to_text(), "B|A", "shown at once");

    // Answered at version 2, but the app's state at 2 is not in yet: still shown moved.
    done(&fed, sent[0].clone(), 2);
    remote.poll(Instant::now());
    assert_eq!(model(&remote).layout.to_text(), "B|A");

    // The app's state at 2 has it its own way: the app's wins.
    let mut moved = state(2);
    if let Some(stage) = &mut moved.stage {
        stage.layout = "(B/A)".into();
    }
    fed.hear(Heard::Event(client::Event::State(Box::new(moved))));
    remote.poll(Instant::now());
    assert_eq!(model(&remote).layout.to_text(), "B/A");

    // A move the app refuses is taken back at once.
    remote.move_lane(a, b, LaneDrop::Middle);
    assert_eq!(model(&remote).layout.to_text(), "A/B");
    let sent = fed.sent();
    fed.hear(Heard::Answer {
        request: sent[0].clone(),
        result: Err(client::Failure::Refused {
            code: "no_lane".into(),
            message: String::new(),
        }),
    });
    remote.poll(Instant::now());
    assert_eq!(model(&remote).layout.to_text(), "B/A");
}

#[test]
fn arrange_needs_two_lanes_shown_and_a_compact_screen_opens_the_shapes() {
    let fed = Fed::default();
    let mut remote = remote(&fed);
    let before = model(&remote);
    remote.lanes_hit(LanesHit::Arrange, false, &before);
    assert!(remote.stage.arranging);
    let before = model(&remote);
    remote.lanes_hit(LanesHit::Arrange, false, &before);
    assert!(!remote.stage.arranging);

    let before = model(&remote);
    remote.lanes_hit(LanesHit::Hide(letter("B")), false, &before);
    fed.sent();
    let before = model(&remote);
    remote.lanes_hit(LanesHit::Arrange, false, &before);
    assert!(
        !remote.stage.arranging,
        "one lane shown: nothing to arrange"
    );
    assert!(remote.hint.is_some());

    let before = model(&remote);
    remote.lanes_hit(LanesHit::Arrange, true, &before);
    assert!(remote.stage.shapes_open, "compact: the sheet's Shape");
    assert!(remote.stage_key(Keycode::Escape));
    assert!(!remote.stage.shapes_open);
}

#[test]
fn a_shape_picked_is_put_as_the_layout() {
    let fed = Fed::default();
    let mut remote = remote(&fed);
    remote.set_layout("(A/B)".into());
    assert_eq!(
        one(&fed),
        (
            Method::Put,
            "/stage/layout".to_owned(),
            Some(json!({ "value": "(A/B)" }))
        )
    );
    assert_eq!(model(&remote).layout.to_text(), "A/B");
}

#[test]
fn the_panels_read_the_stage_back() {
    let fed = Fed::default();
    let remote = remote(&fed);
    let model = model(&remote);
    assert_eq!(model.parts.len(), 3);
    assert_eq!(model.parts[1].kind, PartKind::Bass);
    assert!(model.parts[2].sings);
    assert!(!model.parts[2].played, "Voice on no lane");
    assert_eq!(model.lanes.len(), 2);
    assert_eq!(model.free, Some(letter("C")));
    assert_eq!(model.shown_count(), 2);
    assert_eq!(model.pictured(letter("B")), vec![1]);
}

#[test]
fn a_part_picked_or_a_lane_unfolded_here_is_so_on_the_app_too() {
    let fed = Fed::default();
    let mut remote = remote(&fed);
    let model = model(&remote);
    remote.lanes_hit(LanesHit::PartSelect(1), false, &model);
    assert_eq!(one(&fed), (Method::Post, "/parts/1/pick".into(), None));
    assert_eq!(remote.stage.cursor, Some(1));
    remote.parts_hit(PartsHit::Select(0));
    assert_eq!(one(&fed), (Method::Post, "/parts/0/pick".into(), None));
    let b = letter("B");
    remote.lanes_hit(LanesHit::ToggleOpen(b), false, &model);
    assert_eq!(
        one(&fed),
        (
            Method::Put,
            "/lanes/B/open".into(),
            Some(json!({ "value": true }))
        )
    );
    remote.lanes_hit(LanesHit::ToggleOpen(b), false, &model);
    assert_eq!(
        one(&fed),
        (
            Method::Put,
            "/lanes/B/open".into(),
            Some(json!({ "value": false }))
        )
    );
}

#[test]
fn a_right_click_on_a_tab_opens_or_closes_the_panel_on_the_app_too() {
    let fed = Fed::default();
    let mut remote = remote(&fed);
    remote.mirror_panel(PanelId::Lanes);
    assert_eq!(remote.frame.panel, Some(PanelId::Lanes));
    assert_eq!(
        one(&fed),
        (
            Method::Put,
            "/song/panel".into(),
            Some(json!({ "value": "lanes" }))
        )
    );
    remote.mirror_panel(PanelId::Lanes);
    assert_eq!(remote.frame.panel, None);
    assert_eq!(
        one(&fed),
        (
            Method::Put,
            "/song/panel".into(),
            Some(json!({ "value": null }))
        )
    );
}

#[test]
fn all_parts_on_the_app_leaves_the_remote_s_stage_arrangeable() {
    let fed = Fed::default();
    let remote = remote(&fed);
    let mut model = model(&remote);
    model.every = true;
    let text = pm_display::text::Text::debug();
    let look = Look {
        text: &text,
        scale: pm_display::ui::Scale::mouse(1.0),
        size: (1200.0, 800.0),
        room: FRect::new(0.0, 0.0, 1200.0, 800.0),
        compact: false,
        pointer: None,
        battery: None,
    };
    // All parts is the app's alone: the remote's boxes stand, and move.
    assert!(Remote::arrangeable(&look, &model));
    assert_eq!(model.shown_count(), 2);
}
