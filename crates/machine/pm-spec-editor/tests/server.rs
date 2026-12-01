//! The Builder's API, driven through the router with no audio device: a spec is made from synthetic
//! songs, its parts edited, its problems and score reported, saved, built and opened again.

use std::path::{Path, PathBuf};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use midly::num::{u4, u7, u15, u28};
use midly::{Format, Header, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
use pm_spec_editor::dialog::{self, Ask, Dialogs};
use pm_spec_editor::{Player, State, router};
use serde_json::{Value, json};
use tower::ServiceExt;

fn midi(channel: u8, delta: u32, message: MidiMessage) -> TrackEvent<'static> {
    TrackEvent {
        delta: u28::new(delta),
        kind: TrackEventKind::Midi {
            channel: u4::new(channel),
            message,
        },
    }
}

fn program(channel: u8, delta: u32, program: u8) -> TrackEvent<'static> {
    midi(
        channel,
        delta,
        MidiMessage::ProgramChange {
            program: u7::new(program),
        },
    )
}

fn note(channel: u8, delta: u32, key: u8, on: bool) -> TrackEvent<'static> {
    let (key, vel) = (u7::new(key), u7::new(if on { 100 } else { 0 }));
    midi(
        channel,
        delta,
        if on {
            MidiMessage::NoteOn { key, vel }
        } else {
            MidiMessage::NoteOff { key, vel }
        },
    )
}

/// 120 bpm, 480 ticks a beat (half a second). Channel 0 is a piano on two tracks: track 0 plays
/// keys 48 and 72, track 2 plays key 76. Channel 1 is strings on track 1.
fn song_bytes() -> Vec<u8> {
    let smf = Smf {
        header: Header::new(Format::Parallel, Timing::Metrical(u15::new(480))),
        tracks: vec![
            vec![
                program(0, 0, 0),
                note(0, 0, 48, true),
                note(0, 480, 48, false),
                note(0, 0, 72, true),
                note(0, 480, 72, false),
            ],
            vec![
                program(1, 0, 48),
                note(1, 0, 60, true),
                note(1, 2400, 60, false),
            ],
            vec![note(0, 1920, 76, true), note(0, 480, 76, false)],
        ],
    };
    let mut out = Vec::new();
    smf.write_std(&mut out).expect("write");
    out
}

/// A scratch folder with two songs, one in a subfolder, and a file that is not a song.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pm-spec-editor-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("more")).unwrap();
    std::fs::write(dir.join("first.mid"), song_bytes()).unwrap();
    std::fs::write(dir.join("more").join("second.KAR"), song_bytes()).unwrap();
    std::fs::write(dir.join("notes.txt"), "not a song").unwrap();
    dir
}

fn app() -> Router {
    router(State::new(Player::none("no audio in tests")))
}

async fn call(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(match body {
            Some(body) => Body::from(body.to_string()),
            None => Body::empty(),
        })
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value)
}

async fn ok(app: &Router, method: &str, uri: &str, body: Option<Value>) -> Value {
    let (status, value) = call(app, method, uri, body).await;
    assert_eq!(status, StatusCode::OK, "{method} {uri}: {value}");
    value
}

/// A new spec at `dir/songs.json` for both songs, made through the API.
async fn new_spec(app: &Router, dir: &Path) -> PathBuf {
    let listing = ok(app, "POST", "/api/folder", Some(json!({ "path": dir }))).await;
    let files = listing["files"].as_array().unwrap().clone();
    assert_eq!(files.len(), 2, "{listing}");
    let spec = dir.join("songs.json");
    let created = ok(
        app,
        "POST",
        "/api/new",
        Some(json!({ "spec": spec, "files": files })),
    )
    .await;
    assert_eq!(created["songs"], 2);
    spec
}

fn names(view: &Value) -> Vec<String> {
    view["song"]["parts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn a_new_spec_lists_its_songs_with_suggested_parts_and_scores() {
    let dir = scratch("new");
    let app = app();
    let state = ok(&app, "GET", "/api/state", None).await;
    assert!(state["spec_path"].is_null());
    assert_eq!(state["audio_problem"], "no audio in tests");
    assert_eq!(state["programs"][0], "Acoustic Grand Piano");

    let spec = new_spec(&app, &dir).await;
    assert!(spec.exists(), "a new spec is saved at once");
    let state = ok(&app, "GET", "/api/state", None).await;
    assert_eq!(state["dirty"], false);
    let songs = state["songs"].as_array().unwrap();
    assert_eq!(songs.len(), 2);
    assert_eq!(songs[0]["number"], 1);
    assert_eq!(songs[0]["title"], "first");
    assert_eq!(songs[0]["parts"], 2);
    assert!(songs[0]["value"].as_u64().is_some());
    assert_eq!(songs[0]["problems"], json!([]));
    assert!(
        state["default_out"]
            .as_str()
            .unwrap()
            .ends_with("songs.pmpkg")
    );

    let view = ok(&app, "GET", "/api/songs/1", None).await;
    assert_eq!(names(&view), ["Acoustic Grand Piano", "String Ensemble 1"]);
    assert_eq!(view["parts"][0]["notes"], 3);
    assert_eq!(view["parts"][0]["tracks"], json!([0, 2]));
    assert_eq!(view["unassigned"], 0);
    let channels = view["channels"].as_array().unwrap();
    assert_eq!(channels.len(), 3, "channel 0 on two tracks, channel 1");
    assert_eq!(channels[0]["keys"], json!([48, 72]));
    assert_eq!(channels[0]["programs"][0]["program"], 0);
    assert_eq!(channels[2]["polyphony"], 1);
    assert!(view["suitability"]["value"].as_u64().is_some());

    // Creating over an existing spec is refused.
    let (status, error) = call(
        &app,
        "POST",
        "/api/new",
        Some(json!({ "spec": spec, "files": [dir.join("first.mid")] })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(error["error"].as_str().unwrap().contains("already exists"));
}

#[tokio::test]
async fn parts_are_split_merged_and_resuggested_with_problems_reported() {
    let dir = scratch("parts");
    let app = app();
    new_spec(&app, &dir).await;
    let op = |body: Value| ok(&app, "POST", "/api/songs/1/parts", Some(body));

    // Split the piano at middle C: below it key 48, from it 72 and 76.
    let view = op(json!({ "op": "split_key", "part": 0, "key": 60 })).await;
    assert_eq!(
        names(&view),
        [
            "Acoustic Grand Piano low",
            "Acoustic Grand Piano high",
            "String Ensemble 1"
        ]
    );
    assert_eq!(view["parts"][0]["notes"], 1);
    assert_eq!(view["parts"][1]["notes"], 2);
    assert_eq!(
        view["song"]["parts"][1]["selectors"][0]["keys"],
        json!([60, 127])
    );
    assert_eq!(view["problems"], json!([]));

    // Merge them back, then split by track.
    let view = op(json!({ "op": "merge", "into": 0, "from": 1 })).await;
    assert_eq!(view["parts"][0]["notes"], 3);
    let view = op(json!({ "op": "split_track", "part": 0 })).await;
    assert_eq!(view["parts"][0]["notes"], 2);
    assert_eq!(view["parts"][1]["notes"], 1);
    assert_eq!(view["song"]["parts"][1]["selectors"][0]["track"], 2);

    // Split the strings at 0:01: their one note starts before, so the second half selects none.
    let (status, error) = call(
        &app,
        "POST",
        "/api/songs/1/parts",
        Some(json!({ "op": "split_time", "part": 2, "ms": 1000 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{error}");
    assert_eq!(names(&error)[2], "String Ensemble 1 to 0:01");
    assert!(
        error["problems"][0]
            .as_str()
            .unwrap()
            .contains("selects no notes"),
        "{error}"
    );

    // A part over a whole channel already taken overlaps, and the problem names the notes.
    let view = op(json!({ "op": "add", "channel": 0 })).await;
    assert!(
        view["problems"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p.as_str().unwrap().contains("both select")),
        "{view}"
    );
    let state = ok(&app, "GET", "/api/state", None).await;
    assert_eq!(state["dirty"], true);
    assert!(!state["songs"][0]["problems"].as_array().unwrap().is_empty());

    // Re-suggesting puts the suggestion back.
    let view = op(json!({ "op": "resuggest" })).await;
    assert_eq!(names(&view), ["Acoustic Grand Piano", "String Ensemble 1"]);
    assert_eq!(view["problems"], json!([]));

    // Deleting the strings leaves their note in no part.
    let view = op(json!({ "op": "delete", "part": 1 })).await;
    assert_eq!(view["unassigned"], 1);

    let (status, _) = call(
        &app,
        "POST",
        "/api/songs/1/parts",
        Some(json!({ "op": "delete", "part": 7 })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_song_is_edited_saved_built_and_opened_again() {
    let dir = scratch("build");
    let app = app();
    let spec = new_spec(&app, &dir).await;

    // Edit the song as the page does: the whole song back, changed.
    let mut song = ok(&app, "GET", "/api/songs/2", None).await["song"].clone();
    song["title"] = json!("Second song");
    song["artist"] = json!("Someone");
    song["default_transpose"] = json!(-2);
    song["suitability"] = json!({ "rating": 10 });
    song["fixes"] = json!([{ "fix": "force_program", "channel": 1, "program": 49 }]);
    song["parts"][1]["name"] = json!("Strings");
    let view = ok(&app, "PUT", "/api/songs/2", Some(song.clone())).await;
    assert_eq!(view["suitability"]["rating"], 10);
    assert_eq!(view["suitability"]["breakdown"]["curator"], 2);
    assert_eq!(view["channels"][2]["programs"][0]["program"], 49);

    // A fix on channel 16 is refused with the reason.
    let mut bad = song.clone();
    bad["fixes"] = json!([{ "fix": "mute_channel", "channel": 16 }]);
    let (status, error) = call(&app, "PUT", "/api/songs/2", Some(bad)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(error["error"].as_str().unwrap().contains("0-15"), "{error}");

    // Renumbering onto another song is refused.
    let mut clash = song.clone();
    clash["number"] = json!(1);
    let (status, _) = call(&app, "PUT", "/api/songs/2", Some(clash)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    ok(
        &app,
        "PUT",
        "/api/package",
        Some(json!({ "id": "test-book", "name": "Test book", "version": "2", "publisher": "Me" })),
    )
    .await;
    ok(&app, "POST", "/api/save", None).await;
    assert_eq!(ok(&app, "GET", "/api/state", None).await["dirty"], false);
    let saved = pm_pkg::spec::Spec::load(&spec).unwrap();
    assert_eq!(saved.package.id, "test-book");
    assert_eq!(saved.songs[1].entry.title, "Second song");
    assert_eq!(pm_pkg::spec::rating(&saved.songs[1].entry), Some(10));

    // Opened again from disk, it reads the same.
    let other = self::app();
    ok(&other, "POST", "/api/open", Some(json!({ "path": spec }))).await;
    let state = ok(&other, "GET", "/api/state", None).await;
    assert_eq!(state["package"]["name"], "Test book");
    assert_eq!(state["songs"][1]["artist"], "Someone");

    // Built where it is asked, then opened as PianoMachine opens it.
    let out = dir.join("out.pmpkg");
    let built = ok(&app, "POST", "/api/build", Some(json!({ "out": out }))).await;
    assert_eq!(built["songs"], 2);
    let package = pm_pkg::Package::open(&out).unwrap();
    assert_eq!(package.manifest.package.id, "test-book");
    let entry = &package.manifest.songs[1];
    assert_eq!(entry.title, "Second song");
    assert_eq!(entry.default_transpose, -2);
    assert!(entry.suitability.is_some());
    let loaded = package.load(2).unwrap();
    assert_eq!(loaded.parts.parts[1].name, "Strings");

    // Without an output path, it goes beside the spec, named by the package id.
    let built = ok(&app, "POST", "/api/build", Some(json!({}))).await;
    assert!(built["path"].as_str().unwrap().ends_with("test-book.pmpkg"));

    // Refused, with every reason, when parts overlap.
    ok(
        &app,
        "POST",
        "/api/songs/1/parts",
        Some(json!({ "op": "add", "channel": 1 })),
    )
    .await;
    let (status, refused) = call(&app, "POST", "/api/build", Some(json!({ "out": out }))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        refused["reasons"][0]
            .as_str()
            .unwrap()
            .contains("both select"),
        "{refused}"
    );
}

#[tokio::test]
async fn songs_are_added_and_removed_and_a_missing_file_is_a_problem() {
    let dir = scratch("add");
    let app = app();
    new_spec(&app, &dir).await;
    let added = ok(
        &app,
        "POST",
        "/api/songs",
        Some(json!({ "paths": [dir.join("first.mid"), dir.join("notes.txt")] })),
    )
    .await;
    assert_eq!(added["songs"], 1);
    assert_eq!(added["skipped"].as_array().unwrap().len(), 1);
    let state = ok(&app, "GET", "/api/state", None).await;
    assert_eq!(state["songs"][2]["number"], 3);

    ok(&app, "DELETE", "/api/songs/1", None).await;
    let state = ok(&app, "GET", "/api/state", None).await;
    assert_eq!(state["songs"].as_array().unwrap().len(), 2);

    std::fs::remove_file(dir.join("more").join("second.KAR")).unwrap();
    let state = ok(&app, "GET", "/api/state", None).await;
    let problems = state["songs"][0]["problems"].as_array().unwrap();
    assert!(
        problems[0].as_str().unwrap().contains("cannot read"),
        "{problems:?}"
    );
    let view = ok(&app, "GET", "/api/songs/2", None).await;
    assert!(view["suitability"].is_null());
}

fn numbers(state: &Value) -> Vec<u64> {
    state["songs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["number"].as_u64().unwrap())
        .collect()
}

#[tokio::test]
async fn songs_are_moved_and_renumbered_in_list_order() {
    let dir = scratch("order");
    let app = app();
    let spec = new_spec(&app, &dir).await;
    ok(
        &app,
        "POST",
        "/api/songs",
        Some(json!({ "paths": [dir.join("first.mid")] })),
    )
    .await;
    ok(&app, "POST", "/api/save", None).await;

    // Down one, keeping its number; and an edge stops the move rather than failing it.
    ok(&app, "POST", "/api/songs/1/move", Some(json!({ "by": 1 }))).await;
    let state = ok(&app, "GET", "/api/state", None).await;
    assert_eq!(numbers(&state), [2, 1, 3]);
    assert_eq!(state["dirty"], true);
    ok(
        &app,
        "POST",
        "/api/songs/3/move",
        Some(json!({ "by": -10 })),
    )
    .await;
    ok(&app, "POST", "/api/songs/2/move", Some(json!({ "by": -1 }))).await;
    assert_eq!(
        numbers(&ok(&app, "GET", "/api/state", None).await),
        [2, 3, 1]
    );
    let (status, _) = call(&app, "POST", "/api/songs/9/move", Some(json!({ "by": 1 }))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Renumbering follows the list, says which number became which, and the order is saved.
    let done = ok(&app, "POST", "/api/renumber", None).await;
    assert_eq!(done["numbers"], json!([[2, 1], [3, 2], [1, 3]]));
    assert_eq!(
        numbers(&ok(&app, "GET", "/api/state", None).await),
        [1, 2, 3]
    );
    let view = ok(&app, "GET", "/api/songs/1", None).await;
    assert!(
        view["midi_path"].as_str().unwrap().contains("second"),
        "{view}"
    );
    ok(&app, "POST", "/api/save", None).await;
    let again = self::app();
    ok(&again, "POST", "/api/open", Some(json!({ "path": spec }))).await;
    let state = ok(&again, "GET", "/api/state", None).await;
    assert_eq!(numbers(&state), [1, 2, 3]);
    assert!(state["problems"].as_array().unwrap().is_empty(), "{state}");
}

#[tokio::test]
async fn play_without_audio_says_why_and_other_hosts_are_refused() {
    let dir = scratch("play");
    let app = app();
    new_spec(&app, &dir).await;
    let (status, error) = call(
        &app,
        "POST",
        "/api/play",
        Some(json!({ "action": "play", "number": 1 })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(error["error"], "no audio in tests");
    let status = ok(&app, "GET", "/api/play", None).await;
    assert_eq!(status["error"], "no audio in tests");

    let request = Request::builder()
        .uri("/api/state")
        .header("host", "evil.example:80")
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let request = Request::builder()
        .uri("/")
        .header("host", "127.0.0.1:8000")
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

/// The dialogs asked for, with where each started.
type Asked = std::sync::Arc<std::sync::Mutex<Vec<(Ask, Option<PathBuf>)>>>;

/// Answers every dialog with the paths it was made with, and remembers what was asked.
struct FakeDialogs {
    answer: Vec<PathBuf>,
    asked: Asked,
}

impl Dialogs for FakeDialogs {
    fn show(&self, request: dialog::Request) -> tokio::sync::oneshot::Receiver<Vec<PathBuf>> {
        self.asked
            .lock()
            .unwrap()
            .push((request.ask, request.start.clone()));
        let (send, receive) = tokio::sync::oneshot::channel();
        let answer = self.answer.clone();
        // Answered later, from elsewhere, as a real dialog is.
        tokio::spawn(async move {
            tokio::task::yield_now().await;
            let _ = send.send(answer);
        });
        receive
    }
}

#[tokio::test]
async fn dialogs_are_shown_by_the_window_and_refused_in_a_browser() {
    let app = app();
    let state = ok(&app, "GET", "/api/state", None).await;
    assert_eq!(state["dialogs"], false);
    let (status, error) = call(
        &app,
        "POST",
        "/api/dialog",
        Some(json!({ "ask": "open_spec" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_IMPLEMENTED);
    assert!(error["error"].as_str().unwrap().contains("type the path"));

    let asked = Asked::default();
    let state = State::new(Player::none("no audio in tests"));
    state.set_dialogs(Box::new(FakeDialogs {
        answer: vec![PathBuf::from("a.mid"), PathBuf::from("b.kar")],
        asked: std::sync::Arc::clone(&asked),
    }));
    let app = router(state);
    assert_eq!(ok(&app, "GET", "/api/state", None).await["dialogs"], true);
    let picked = ok(
        &app,
        "POST",
        "/api/dialog",
        Some(json!({ "ask": "songs", "start": "songs" })),
    )
    .await;
    assert_eq!(picked["paths"], json!(["a.mid", "b.kar"]));
    ok(
        &app,
        "POST",
        "/api/dialog",
        Some(json!({ "ask": "save_package" })),
    )
    .await;
    assert_eq!(
        *asked.lock().unwrap(),
        [
            (Ask::Songs, Some(PathBuf::from("songs"))),
            (Ask::SavePackage, None)
        ]
    );
    let (status, _) = call(&app, "POST", "/api/dialog", Some(json!({ "ask": "x" }))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}
