//! The HTTP surface, driven through the router with the in-memory machine.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode, header};
use futures_util::StreamExt;
use pm_api::ApiState;
use pm_api::dto::{
    ControlDto, ErrorDto, FolderDto, LanguageDto, NowPlayingDto, PanelDto, PlayedDto, ReportDto,
    SongPageDto, StageDto, StateDto, TransportCommand,
};
use pm_api::handlers::{ENTRY_FIELD, FILE_FIELD, FOLDER_FIELD};
use pm_api::machine::ControlError;
use pm_api::routes::{ROUTES, router};
use pm_api::testing::TestMachine;
use tower::ServiceExt;

const BOUNDARY: &str = "pm-api-test-boundary";

/// The code the network gives.
const CODE: &str = "482913";

const ENTRY: &str = r#"{"number":1,"title":"Für Elise","artist":"Beethoven","default_transpose":-2,
    "fixes":[{"fix":"mute_channel","channel":3}],
    "parts":[{"name":"Piano, right hand","program":0,"selectors":[{"channel":0}]},
             {"name":"Piano, left hand","program":0,"selectors":[{"channel":1}]}]}"#;

fn state(machine: &Arc<TestMachine>) -> ApiState {
    // The server's stop never comes: a test drops the stream it reads.
    let (stopping, seen) = tokio::sync::watch::channel(false);
    std::mem::forget(stopping);
    ApiState::new(
        Arc::clone(machine) as Arc<dyn pm_api::Controller>,
        Arc::clone(&machine.live),
        Arc::new(pm_api::server::Secret::new(CODE, false)),
        seen,
    )
}

/// Who sends a request.
#[derive(Clone, Copy)]
enum From {
    /// This device: the loopback address.
    Here,
    /// Another device on the network, with or without a code.
    Network(Option<&'static str>),
}

/// A request from `from`.
fn request(method: &str, path: &str, from: From) -> axum::http::request::Builder {
    let (peer, host) = match from {
        From::Here => ("127.0.0.1:50000", "127.0.0.1:7370"),
        From::Network(_) => ("192.168.1.9:50000", "192.168.1.40:7370"),
    };
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header(header::HOST, host)
        .extension(ConnectInfo(peer.parse::<SocketAddr>().expect("peer")));
    if let From::Network(Some(code)) = from {
        builder = builder.header("x-pm-code", code);
    }
    builder
}

fn empty(method: &str, path: &str, from: From) -> Request<Body> {
    request(method, path, from)
        .body(Body::empty())
        .expect("request")
}

fn json_body(method: &str, path: &str, from: From, body: &str) -> Request<Body> {
    request(method, path, from)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_owned()))
        .expect("request")
}

/// A multipart body of `(name, filename, value)` parts; a part with a file name is a file.
fn form(parts: &[(&str, Option<&str>, &[u8])]) -> Vec<u8> {
    let mut body = Vec::new();
    for (name, filename, value) in parts {
        body.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
        match filename {
            Some(filename) => body.extend_from_slice(
                format!(
                    "Content-Disposition: form-data; name=\"{name}\"; filename=\"{filename}\"\r\n\
                     Content-Type: application/octet-stream\r\n\r\n"
                )
                .as_bytes(),
            ),
            None => body.extend_from_slice(
                format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes(),
            ),
        }
        body.extend_from_slice(value);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{BOUNDARY}--\r\n").as_bytes());
    body
}

fn multipart(path: &str, from: From, body: Vec<u8>) -> Request<Body> {
    request("POST", path, from)
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={BOUNDARY}"),
        )
        .body(Body::from(body))
        .expect("request")
}

async fn send(machine: &Arc<TestMachine>, request: Request<Body>) -> axum::response::Response {
    router(state(machine))
        .oneshot(request)
        .await
        .expect("response")
}

async fn json<T: serde::de::DeserializeOwned>(response: axum::response::Response) -> T {
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    serde_json::from_slice(&bytes).expect("json")
}

async fn error_code(response: axum::response::Response) -> String {
    json::<ErrorDto>(response).await.error
}

// -- The routes ------------------------------------------------------------------------------

#[tokio::test]
async fn every_route_is_served() {
    let machine = Arc::new(TestMachine::default());
    machine.open_song("Für Elise", r#"{"views":[]}"#);
    for (method, path) in ROUTES {
        // The live channel never ends: its head is enough.
        let path = path
            .replace("{panel}", "practice")
            .replace("{control}", "metronome")
            .replace("{folder}", "1")
            .replace("{view}", "0")
            .replace("{divider}", "0")
            .replace("{lane}", "A")
            .replace("{part}", "0")
            .replace("{setting}", "solo");
        let response = send(
            &machine,
            empty(method, &format!("/api/v1{path}"), From::Here),
        )
        .await;
        let status = response.status();
        assert_ne!(status, StatusCode::METHOD_NOT_ALLOWED, "{method} {path}");
        if status == StatusCode::NOT_FOUND {
            assert_ne!(error_code(response).await, "not_found", "{method} {path}");
        }
    }
}

#[tokio::test]
async fn a_song_sent_is_played_with_its_entry() {
    let machine = Arc::new(TestMachine::default());
    let body = form(&[
        (ENTRY_FIELD, None, ENTRY.as_bytes()),
        (FILE_FIELD, Some("song.mid"), b"MThd-not-really"),
    ]);
    let response = send(
        &machine,
        multipart("/api/v1/debug/play-upload", From::Here, body),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let said: PlayedDto = json(response).await;
    let now = said.now_playing.expect("now playing");
    assert_eq!(now.title, "Für Elise");
    assert_eq!(now.artist.as_deref(), Some("Beethoven"));
    assert_eq!(now.parts, 2);

    let played = machine.played.lock().expect("lock");
    assert_eq!(played.len(), 1);
    let (bytes, entry) = &played[0];
    assert_eq!(bytes, b"MThd-not-really");
    assert_eq!(entry.default_transpose, -2);
    assert_eq!(entry.fixes.len(), 1);
    assert_eq!(entry.parts[1].name, "Piano, left hand");
}

#[tokio::test]
async fn a_play_without_its_file_or_entry_is_a_bad_request() {
    let machine = Arc::new(TestMachine::default());
    for body in [
        form(&[(ENTRY_FIELD, None, ENTRY.as_bytes())]),
        form(&[(FILE_FIELD, Some("song.mid"), b"MThd")]),
        form(&[
            (ENTRY_FIELD, None, b"{not json"),
            (FILE_FIELD, Some("song.mid"), b"MThd"),
        ]),
        form(&[
            (ENTRY_FIELD, None, ENTRY.as_bytes()),
            (FILE_FIELD, Some("song.mid"), b""),
        ]),
    ] {
        let response = send(
            &machine,
            multipart("/api/v1/debug/play-upload", From::Here, body),
        )
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(error_code(response).await, "bad_request");
    }
    assert!(machine.played.lock().expect("lock").is_empty());
}

#[tokio::test]
async fn the_apps_refusal_reaches_the_client_in_its_words() {
    let machine = Arc::new(TestMachine {
        refuse: Some(ControlError::Rejected("not a MIDI file".to_owned())),
        ..TestMachine::default()
    });
    let body = form(&[
        (ENTRY_FIELD, None, ENTRY.as_bytes()),
        (FILE_FIELD, Some("song.mid"), b"junk"),
    ]);
    let response = send(
        &machine,
        multipart("/api/v1/debug/play-upload", From::Here, body),
    )
    .await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let said: ErrorDto = json(response).await;
    assert_eq!(said.error, "rejected");
    assert_eq!(said.message, "not a MIDI file");
}

#[tokio::test]
async fn the_state_says_what_the_app_is_and_shows() {
    let machine = Arc::new(TestMachine::default());
    machine.open_song("Für Elise", "{}");
    let state: StateDto =
        json(send(&machine, empty("GET", "/api/v1/state", From::Here)).await).await;
    assert_eq!(state.app.name, "PianoMachine");
    assert_eq!(state.song.expect("song").title, "Für Elise");
    assert_eq!(state.panels[0].id, "practice");
    assert!(state.version >= 2, "the panel, then the song");
}

#[tokio::test]
async fn packages_and_song_files_are_sent_in_and_anything_else_is_not_taken() {
    let machine = Arc::new(TestMachine::default());
    let body = form(&[
        (FILE_FIELD, Some("Classics.pmpkg"), b"PK-package"),
        (FILE_FIELD, Some("C:\\songs\\Ode.kar"), b"MThd-kar"),
    ]);
    let response = send(
        &machine,
        multipart("/api/v1/admin/packages/upload", From::Here, body),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let report: ReportDto = json(response).await;
    assert_eq!(report.report, "Classics.pmpkg added\nOde.kar added");
    let files = machine.held.lock().expect("lock").files.clone();
    assert_eq!(
        files[0],
        ("Classics.pmpkg".to_owned(), b"PK-package".to_vec())
    );
    assert_eq!(files[1].0, "Ode.kar");

    let body = form(&[(FILE_FIELD, Some("song.mp3"), b"ID3")]);
    let response = send(
        &machine,
        multipart("/api/v1/admin/packages/upload", From::Here, body),
    )
    .await;
    assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(error_code(response).await, "not_taken");
}

#[tokio::test]
async fn favorites_go_out_as_a_file_and_come_in_into_a_folder() {
    let machine = Arc::new(TestMachine::default());
    let response = send(&machine, empty("GET", "/api/v1/favorites", From::Here)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let saved = response
        .headers()
        .get(header::CONTENT_DISPOSITION)
        .expect("a file")
        .to_str()
        .expect("text")
        .to_owned();
    assert!(saved.starts_with("attachment;"), "{saved}");

    let folders: Vec<FolderDto> = json(
        send(
            &machine,
            empty("GET", "/api/v1/favorites/folders", From::Here),
        )
        .await,
    )
    .await;
    assert_eq!(folders[1].name, "Recital");

    let body = form(&[
        (
            FILE_FIELD,
            Some("favorites.json"),
            br#"{"kind":"pm-favorites"}"#,
        ),
        (FOLDER_FIELD, None, b"1"),
    ]);
    let response = send(&machine, multipart("/api/v1/favorites", From::Here, body)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = form(&[(FILE_FIELD, Some("favorites.json"), b"{}")]);
    let response = send(&machine, multipart("/api/v1/favorites", From::Here, body)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let added = machine.held.lock().expect("lock").favorites.clone();
    assert_eq!(added[0].1, Some(1), "into the folder chosen");
    assert_eq!(added[1].1, None, "as the file has them");

    let body = form(&[
        (FILE_FIELD, Some("f.json"), b"{}"),
        (FOLDER_FIELD, None, b"two"),
    ]);
    let response = send(&machine, multipart("/api/v1/favorites", From::Here, body)).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn the_open_songs_views_go_out_and_come_in_and_need_a_song() {
    let machine = Arc::new(TestMachine::default());
    let response = send(&machine, empty("GET", "/api/v1/song/views", From::Here)).await;
    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert_eq!(error_code(response).await, "no_song");

    machine.open_song("Für Elise", r#"{"views":[{"name":"Left hand"}]}"#);
    let response = send(&machine, empty("GET", "/api/v1/song/views", From::Here)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    assert!(body.starts_with(br#"{"views""#));

    let body = form(&[(FILE_FIELD, Some("views.json"), br#"{"views":[]}"#)]);
    let response = send(&machine, multipart("/api/v1/song/views", From::Here, body)).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        machine.held.lock().expect("lock").views.as_deref(),
        Some(r#"{"views":[]}"#)
    );
}

#[tokio::test]
async fn the_transport_routes_reach_the_app() {
    let machine = Arc::new(TestMachine::default());
    for path in ["play", "pause", "restart"] {
        let response = send(
            &machine,
            empty("POST", &format!("/api/v1/transport/{path}"), From::Here),
        )
        .await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT, "{path}");
    }
    let response = send(
        &machine,
        json_body(
            "POST",
            "/api/v1/transport/seek",
            From::Here,
            r#"{"position_ms":30000}"#,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(
        machine.held.lock().expect("lock").transport,
        vec![
            TransportCommand::Play,
            TransportCommand::Pause,
            TransportCommand::Restart,
            TransportCommand::Seek(30_000),
        ]
    );
    let response = send(
        &machine,
        json_body("POST", "/api/v1/transport/seek", From::Here, "{}"),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

// -- The song list ---------------------------------------------------------------------------

/// The keys of the songs `GET path` lists.
async fn listed(machine: &Arc<TestMachine>, path: &str) -> Vec<String> {
    let response = send(machine, empty("GET", path, From::Here)).await;
    assert_eq!(response.status(), StatusCode::OK, "{path}");
    let page: SongPageDto = json(response).await;
    assert!(page.total >= page.songs.len());
    page.songs.into_iter().map(|s| s.key).collect()
}

#[tokio::test]
async fn the_song_list_is_searched_and_filtered_a_page_at_a_time() {
    let machine = Arc::new(TestMachine::default());
    assert_eq!(listed(&machine, "/api/v1/songs").await.len(), 3);
    assert_eq!(
        listed(&machine, "/api/v1/songs?q=beethoven").await,
        ["sha256:aa", "sha256:cc"]
    );
    assert_eq!(
        listed(&machine, "/api/v1/songs?filter=favorites&folder=0").await,
        ["sha256:aa"]
    );
    assert_eq!(
        listed(&machine, "/api/v1/songs?language=fr").await,
        ["sha256:bb"]
    );
    let page: SongPageDto = json(
        send(
            &machine,
            empty("GET", "/api/v1/songs?offset=1&limit=1", From::Here),
        )
        .await,
    )
    .await;
    assert_eq!((page.total, page.offset, page.songs.len()), (3, 1, 1));
    assert_eq!(page.songs[0].key, "sha256:bb");
    let first: SongPageDto =
        json(send(&machine, empty("GET", "/api/v1/songs", From::Here)).await).await;
    assert_eq!(first.songs[0].folders, [0], "starred in the first folder");

    for wrong in [
        "/api/v1/songs?filter=favorites",
        "/api/v1/songs?filter=package",
        "/api/v1/songs?filter=nothing",
        "/api/v1/songs?limit=many",
    ] {
        let response = send(&machine, empty("GET", wrong, From::Here)).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{wrong}");
    }
    let languages: Vec<LanguageDto> = json(
        send(
            &machine,
            empty("GET", "/api/v1/songs/languages", From::Here),
        )
        .await,
    )
    .await;
    assert_eq!(languages[0].tag, "de");
}

#[tokio::test]
async fn a_song_of_the_list_is_opened_on_the_app_by_its_key() {
    let machine = Arc::new(TestMachine::default());
    let response = send(
        &machine,
        json_body(
            "POST",
            "/api/v1/songs/open",
            From::Here,
            r#"{"key":"sha256:bb"}"#,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let now: NowPlayingDto = json(response).await;
    assert_eq!(now.title, "Gymnopédie No. 1");
    let state: StateDto =
        json(send(&machine, empty("GET", "/api/v1/state", From::Here)).await).await;
    assert_eq!(state.song.expect("open").key.as_deref(), Some("sha256:bb"));
    assert_eq!(state.library.recent, ["sha256:bb"]);
    assert_eq!(
        listed(&machine, "/api/v1/songs?filter=recent").await,
        ["sha256:bb"]
    );

    let response = send(
        &machine,
        json_body(
            "POST",
            "/api/v1/songs/open",
            From::Here,
            r#"{"key":"sha256:zz"}"#,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(error_code(response).await, "unknown");
    let response = send(
        &machine,
        json_body("POST", "/api/v1/songs/open", From::Here, "{}"),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn the_song_list_is_shown_over_the_song_and_the_song_again() {
    let machine = Arc::new(TestMachine::default());
    let browse = |value: &'static str| {
        let machine = Arc::clone(&machine);
        async move {
            let response = send(
                &machine,
                json_body("PUT", "/api/v1/song/browsing", From::Here, value),
            )
            .await;
            let status = response.status();
            let code = if status.is_success() {
                None
            } else {
                Some(error_code(response).await)
            };
            (status, code)
        }
    };
    let song = |machine: Arc<TestMachine>| async move {
        json::<StateDto>(send(&machine, empty("GET", "/api/v1/state", From::Here)).await)
            .await
            .song
    };
    assert_eq!(
        browse(r#"{"value":true}"#).await,
        (StatusCode::NO_CONTENT, None),
        "no song: the list is already there"
    );
    assert_eq!(
        browse(r#"{"value":false}"#).await,
        (StatusCode::CONFLICT, Some("no_song".to_owned()))
    );

    machine.open_song("Für Elise", "{}");
    assert!(!song(Arc::clone(&machine)).await.expect("open").browsing);
    assert_eq!(browse(r#"{"value":true}"#).await.0, StatusCode::NO_CONTENT);
    let open = song(Arc::clone(&machine)).await.expect("kept open");
    assert!(open.browsing, "the list over it");
    assert_eq!(open.title, "Für Elise");
    assert_eq!(browse(r#"{"value":false}"#).await.0, StatusCode::NO_CONTENT);
    assert!(!song(Arc::clone(&machine)).await.expect("open").browsing);
    assert_eq!(
        browse("{}").await,
        (StatusCode::BAD_REQUEST, Some("bad_request".to_owned()))
    );
}

#[tokio::test]
async fn favorites_folders_are_made_renamed_filled_and_deleted_but_never_the_last() {
    let machine = Arc::new(TestMachine::default());
    let report = |response: axum::response::Response| async move {
        assert_eq!(response.status(), StatusCode::OK);
        json::<ReportDto>(response).await.report
    };
    let made = send(
        &machine,
        json_body(
            "POST",
            "/api/v1/favorites/folders",
            From::Here,
            r#"{"name":"Recital 2"}"#,
        ),
    )
    .await;
    assert_eq!(report(made).await, "made Recital 2");
    let renamed = send(
        &machine,
        json_body(
            "PUT",
            "/api/v1/favorites/folders/2/name",
            From::Here,
            r#"{"name":" Exam "}"#,
        ),
    )
    .await;
    assert_eq!(report(renamed).await, "renamed Exam", "trimmed");
    let put = send(
        &machine,
        json_body(
            "POST",
            "/api/v1/favorites/folders/2/songs",
            From::Here,
            r#"{"key":"sha256:cc","put":true}"#,
        ),
    )
    .await;
    assert_eq!(report(put).await, "added");
    assert_eq!(
        listed(&machine, "/api/v1/songs?filter=favorites&folder=2").await,
        ["sha256:cc"]
    );
    let folders: Vec<FolderDto> = json(
        send(
            &machine,
            empty("GET", "/api/v1/favorites/folders", From::Here),
        )
        .await,
    )
    .await;
    assert_eq!(folders[2].name, "Exam");
    assert_eq!(folders[2].songs, 1);

    for (method, path, body, code) in [
        (
            "PUT",
            "/api/v1/favorites/folders/9/name",
            r#"{"name":"X"}"#,
            "unknown",
        ),
        (
            "PUT",
            "/api/v1/favorites/folders/x/name",
            r#"{"name":"X"}"#,
            "bad_request",
        ),
        (
            "POST",
            "/api/v1/favorites/folders",
            r#"{"name":"  "}"#,
            "bad_request",
        ),
        (
            "POST",
            "/api/v1/favorites/folders/0/songs",
            r#"{"key":"sha256:zz","put":true}"#,
            "unknown",
        ),
    ] {
        let response = send(&machine, json_body(method, path, From::Here, body)).await;
        assert_eq!(error_code(response).await, code, "{method} {path} {body}");
    }

    for _ in 0..2 {
        let response = send(
            &machine,
            empty("DELETE", "/api/v1/favorites/folders/1", From::Here),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
    }
    let response = send(
        &machine,
        empty("DELETE", "/api/v1/favorites/folders/0", From::Here),
    )
    .await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error_code(response).await, "rejected");
    let state: StateDto =
        json(send(&machine, empty("GET", "/api/v1/state", From::Here)).await).await;
    assert_eq!(state.library.folders.len(), 1, "the state follows");
}

#[tokio::test]
async fn the_open_songs_views_are_saved_put_back_renamed_and_deleted() {
    let machine = Arc::new(TestMachine::default());
    let response = send(
        &machine,
        empty("POST", "/api/v1/song/views/save", From::Here),
    )
    .await;
    assert_eq!(error_code(response).await, "no_song");

    machine.open_song("Für Elise", r#"{"views":[]}"#);
    let said = |response: axum::response::Response| async move {
        assert_eq!(response.status(), StatusCode::OK);
        json::<ReportDto>(response).await.report
    };
    let saved = send(
        &machine,
        empty("POST", "/api/v1/song/views/save", From::Here),
    )
    .await;
    assert_eq!(said(saved).await, "saved View 1");
    let saved = send(
        &machine,
        json_body(
            "POST",
            "/api/v1/song/views/save",
            From::Here,
            r#"{"name":"Left hand"}"#,
        ),
    )
    .await;
    assert_eq!(said(saved).await, "saved Left hand");
    let applied = send(
        &machine,
        empty("POST", "/api/v1/song/views/0/apply", From::Here),
    )
    .await;
    assert_eq!(said(applied).await, "put back View 1");
    let updated = send(
        &machine,
        empty("POST", "/api/v1/song/views/0/update", From::Here),
    )
    .await;
    assert_eq!(said(updated).await, "updated View 1");
    let renamed = send(
        &machine,
        json_body(
            "PUT",
            "/api/v1/song/views/0/name",
            From::Here,
            r#"{"name":"Both"}"#,
        ),
    )
    .await;
    assert_eq!(said(renamed).await, "renamed Both");
    let state: StateDto =
        json(send(&machine, empty("GET", "/api/v1/state", From::Here)).await).await;
    let song = state.song.expect("open");
    assert_eq!(song.views, ["Both", "Left hand"]);
    assert_eq!(song.view, Some(0));
    let deleted = send(
        &machine,
        empty("DELETE", "/api/v1/song/views/1", From::Here),
    )
    .await;
    assert_eq!(said(deleted).await, "deleted Left hand");
    let response = send(
        &machine,
        empty("POST", "/api/v1/song/views/5/apply", From::Here),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(error_code(response).await, "unknown");
}

// -- The admin page --------------------------------------------------------------------------

#[tokio::test]
async fn the_page_and_its_files_reach_the_network_without_the_code_and_nothing_else_does() {
    let machine = Arc::new(TestMachine::default());
    let response = send(&machine, empty("GET", "/admin/", From::Network(None))).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response.headers()[header::CONTENT_TYPE]
            .to_str()
            .expect("type")
            .starts_with("text/html")
    );
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let page = String::from_utf8(body.to_vec()).expect("text");
    assert!(page.contains("<html lang=\"en\">"), "the app's language");
    assert!(page.contains("/static/admin.js"));
    // The window's stylesheet is the whole of its look: sm-web-static's is not linked.
    assert!(page.contains("/static/admin.css"));
    assert!(!page.contains("/static/style.css"));
    for (path, kind) in [
        ("/static/admin.js", "text/javascript"),
        ("/static/admin.css", "text/css"),
        ("/static/ui.js", "text/javascript"),
    ] {
        let response = send(&machine, empty("GET", path, From::Network(None))).await;
        assert_eq!(response.status(), StatusCode::OK, "{path}");
        assert!(
            response.headers()[header::CONTENT_TYPE]
                .to_str()
                .expect("type")
                .starts_with(kind),
            "{path}"
        );
    }
    for path in ["/", "/admin"] {
        let response = send(&machine, empty("GET", path, From::Network(None))).await;
        assert!(response.status().is_redirection(), "{path}");
        assert_eq!(response.headers()[header::LOCATION], "/admin/");
    }
    // What the page asks for, it asks with the code.
    let response = send(&machine, empty("GET", "/api/v1/songs", From::Network(None))).await;
    assert_eq!(error_code(response).await, "code_needed");
}

#[tokio::test]
async fn the_page_speaks_the_language_the_app_does() {
    let machine = Arc::new(TestMachine::default());
    machine.live.publish(
        pm_api::Snapshot {
            locale: "pt-BR".into(),
            ..pm_api::Snapshot::default()
        },
        std::time::Instant::now(),
    );
    let body = to_bytes(
        send(&machine, empty("GET", "/admin/", From::Here))
            .await
            .into_body(),
        usize::MAX,
    )
    .await
    .expect("body");
    let page = String::from_utf8(body.to_vec()).expect("text");
    assert!(page.contains("<html lang=\"pt-BR\">"));
    assert!(page.contains("Restaurar"));
}

// -- The panels ------------------------------------------------------------------------------

#[tokio::test]
async fn a_described_control_is_set_by_a_command_and_described_again() {
    let machine = Arc::new(TestMachine::default());
    let panel: PanelDto = json(
        send(
            &machine,
            empty("GET", "/api/v1/panels/practice", From::Here),
        )
        .await,
    )
    .await;
    let speed = &panel.groups[0].rows[0];
    assert_eq!(speed.id.as_deref(), Some("speed"));
    let ControlDto::Stepper {
        number: Some(number),
        ..
    } = speed.control
    else {
        panic!("a stepper with a number: {speed:?}");
    };
    assert_eq!((number.value, number.min, number.max), (100, 25, 150));

    let response = send(
        &machine,
        json_body(
            "POST",
            "/api/v1/panels/practice/controls/speed",
            From::Here,
            r#"{"value":90}"#,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let after: PanelDto = json(response).await;
    assert!(matches!(
        after.groups[0].rows[0].control,
        ControlDto::Stepper { ref value, .. } if value == "90%"
    ));
    let again: PanelDto = json(
        send(
            &machine,
            empty("GET", "/api/v1/panels/practice", From::Here),
        )
        .await,
    )
    .await;
    assert_eq!(again, after, "the panel as the app shows it now");

    // A switch turned over with no body, and set with a value.
    send(
        &machine,
        empty(
            "POST",
            "/api/v1/panels/practice/controls/metronome",
            From::Here,
        ),
    )
    .await;
    assert!(machine.held.lock().expect("lock").metronome);
    send(
        &machine,
        json_body(
            "POST",
            "/api/v1/panels/practice/controls/metronome",
            From::Here,
            r#"{"value":false}"#,
        ),
    )
    .await;
    assert!(!machine.held.lock().expect("lock").metronome);
}

#[tokio::test]
async fn an_unknown_panel_or_control_or_a_wrong_value_is_said_so() {
    let machine = Arc::new(TestMachine::default());
    let response = send(&machine, empty("GET", "/api/v1/panels/stage", From::Here)).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(error_code(response).await, "unknown");
    let response = send(
        &machine,
        empty(
            "POST",
            "/api/v1/panels/practice/controls/volume",
            From::Here,
        ),
    )
    .await;
    assert_eq!(error_code(response).await, "unknown");
    let response = send(
        &machine,
        json_body(
            "POST",
            "/api/v1/panels/practice/controls/speed",
            From::Here,
            r#"{"value":true}"#,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let response = send(
        &machine,
        json_body(
            "POST",
            "/api/v1/panels/practice/controls/speed",
            From::Here,
            "{nope",
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn no_control_that_picks_a_path_who_listens_or_opens_on_the_apps_screen_is_offered() {
    use pm_api::dto::{LOCAL_ONLY_CONTROLS, SCREEN_ONLY_CONTROLS};
    let machine = Arc::new(TestMachine::default());
    let ids = |panel: &PanelDto| -> Vec<String> {
        (panel.groups.iter().flat_map(|g| &g.rows))
            .filter_map(|row| row.id.clone())
            .collect()
    };
    // The app describes them (a careless one); no client is shown them, by any route.
    let state: StateDto =
        json(send(&machine, empty("GET", "/api/v1/state", From::Here)).await).await;
    let settings: PanelDto = json(
        send(
            &machine,
            empty("GET", "/api/v1/panels/settings", From::Here),
        )
        .await,
    )
    .await;
    for panel in state.panels.iter().chain([&settings]) {
        for id in LOCAL_ONLY_CONTROLS.iter().chain(&SCREEN_ONLY_CONTROLS) {
            assert!(
                !ids(panel).iter().any(|seen| seen == id),
                "{id} in {panel:?}"
            );
        }
    }
    assert_eq!(
        ids(&settings),
        ["instrument-names"],
        "a client may still set these"
    );
    // Who listens is said as a value, the bank row with only Choose… and the folder go.
    let rows: Vec<_> = settings.groups.iter().flat_map(|g| &g.rows).collect();
    assert!(rows.iter().any(|row| row.label == "Playing from outside"
        && row.control
            == ControlDto::Value {
                value: "Home network".into()
            }));
    assert!(!rows.iter().any(|row| row.label == "Views folder"));
    // The card would open on the app's screen: its row says the address, and offers nothing.
    assert!(rows.iter().any(|row| row.label == "Address and code"
        && row.hint.as_deref() == Some("http://192.168.1.40:7370")
        && row.control == ControlDto::Info));
    assert_eq!(settings.groups.len(), 1, "the Sound group had only Choose…");

    // Sent by hand, from here or from the network with the code, each is refused before the app
    // is asked.
    for from in [From::Here, From::Network(Some(CODE))] {
        for (id, body) in [
            ("views-folder", ""),
            ("choose-bank", ""),
            ("listening", r#"{"value":"off"}"#),
            ("listening", r#"{"value":"home-network"}"#),
            ("api-card", ""),
            ("color-guide", ""),
            ("bluetooth", ""),
            ("check-updates", ""),
            ("licenses", ""),
            ("privacy-policy", ""),
            ("remove-samples", ""),
        ] {
            let path = format!("/api/v1/panels/settings/controls/{id}");
            let response = send(&machine, json_body("POST", &path, from, body)).await;
            assert_eq!(response.status(), StatusCode::FORBIDDEN, "{id}");
            assert_eq!(error_code(response).await, "local_only", "{id}");
        }
    }
    assert!(
        machine
            .held
            .lock()
            .expect("lock")
            .settings_pressed
            .is_empty()
    );

    // What a client may set still reaches the app, and is answered without them.
    let response = send(
        &machine,
        json_body(
            "POST",
            "/api/v1/panels/settings/controls/instrument-names",
            From::Here,
            r#"{"value":"original"}"#,
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let answered: PanelDto = json(response).await;
    assert_eq!(ids(&answered), ["instrument-names"]);
    assert_eq!(
        machine.held.lock().expect("lock").settings_pressed,
        ["instrument-names"]
    );
}

// -- The Stage, the lanes and the parts --------------------------------------------------------

/// Sends `body` (JSON, or none when empty) to `path` from this device, answering its status and
/// the Stage it answered, if it answered one.
async fn staged(
    machine: &Arc<TestMachine>,
    method: &str,
    path: &str,
    body: &str,
) -> (StatusCode, Option<StageDto>, Option<String>) {
    let path = format!("/api/v1{path}");
    let request = if body.is_empty() {
        empty(method, &path, From::Here)
    } else {
        json_body(method, &path, From::Here, body)
    };
    let response = send(machine, request).await;
    let status = response.status();
    if status == StatusCode::OK {
        (status, Some(json(response).await), None)
    } else {
        (status, None, Some(error_code(response).await))
    }
}

#[tokio::test]
async fn the_stage_needs_a_song_and_follows_what_the_app_shows() {
    let machine = Arc::new(TestMachine::default());
    let (status, _, code) = staged(&machine, "GET", "/stage", "").await;
    assert_eq!(
        (status, code.as_deref()),
        (StatusCode::CONFLICT, Some("no_song"))
    );
    let (status, _, code) = staged(&machine, "PUT", "/lanes/A/settings/solo", "").await;
    assert_eq!(
        (status, code.as_deref()),
        (StatusCode::CONFLICT, Some("no_song"))
    );

    machine.open_song("Für Elise", "{}");
    let (status, stage, _) = staged(&machine, "GET", "/stage", "").await;
    assert_eq!(status, StatusCode::OK);
    let stage = stage.expect("stage");
    let letters: Vec<&str> = stage.lanes.iter().map(|l| l.letter.as_str()).collect();
    assert_eq!(letters, ["A", "B"]);
    assert!(
        stage.lanes.iter().all(|l| l.rect.is_some()),
        "each in its box"
    );
    // What the app's remote draws the panels from: the parts' pictures, the letter a new lane
    // takes.
    let kinds: Vec<&str> = stage.parts.iter().map(|p| p.kind.as_str()).collect();
    assert_eq!(kinds, ["keys", "bass", "voice"]);
    assert!(stage.parts[2].sings);
    assert_eq!(stage.free.as_deref(), Some("C"));
    let state: StateDto =
        json(send(&machine, empty("GET", "/api/v1/state", From::Here)).await).await;
    assert_eq!(state.stage, Some(stage), "the state carries it");

    // A Stage from an app older than those fields reads them as absent.
    let old: StageDto = serde_json::from_value(serde_json::json!({
        "every": false, "band": true, "arrange": true, "aspect": 2.0, "layout": "A",
        "lanes": [], "dividers": [], "shapes": [], "parts": [], "new_lane": [],
    }))
    .expect("an older Stage");
    assert_eq!((old.free, old.has_chart), (None, false));
}

#[tokio::test]
async fn the_lanes_boxes_are_resized_moved_and_stood_in_a_shape() {
    let machine = Arc::new(TestMachine::default());
    machine.open_song("Für Elise", "{}");
    let (status, stage, _) = staged(&machine, "PUT", "/stage/dividers/0", r#"{"value":40}"#).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stage.expect("stage").dividers[0].percent, 40);
    let (status, _, code) = staged(&machine, "PUT", "/stage/dividers/7", r#"{"value":40}"#).await;
    assert_eq!(
        (status, code.as_deref()),
        (StatusCode::NOT_FOUND, Some("unknown"))
    );
    let (status, _, _) = staged(&machine, "PUT", "/stage/dividers/0", r#"{"value":"wide"}"#).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, stage, _) = staged(
        &machine,
        "POST",
        "/stage/lanes/B/move",
        r#"{"onto":"A","to":"left"}"#,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stage.expect("stage").layout, "A|B");
    let (status, _, code) = staged(
        &machine,
        "POST",
        "/stage/lanes/B/move",
        r#"{"onto":"A","to":"under"}"#,
    )
    .await;
    assert_eq!(
        (status, code.as_deref()),
        (StatusCode::UNPROCESSABLE_ENTITY, Some("rejected"))
    );
    let (status, _, code) = staged(
        &machine,
        "POST",
        "/stage/lanes/E/move",
        r#"{"onto":"A","to":"left"}"#,
    )
    .await;
    assert_eq!(
        (status, code.as_deref()),
        (StatusCode::NOT_FOUND, Some("unknown"))
    );

    let (_, stage, _) = staged(&machine, "PUT", "/stage/layout", r#"{"value":"A/B"}"#).await;
    assert_eq!(stage.expect("stage").layout, "A/B");
    let (_, stage, _) = staged(&machine, "PUT", "/stage/every", r#"{"value":true}"#).await;
    assert!(stage.expect("stage").every, "All parts");
    let (status, _, _) = staged(&machine, "PUT", "/stage/every", "").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "a value is needed");
    let (_, stage, _) = staged(&machine, "PUT", "/stage/band", r#"{"value":false}"#).await;
    assert!(!stage.expect("stage").band, "the parts band hidden");
    let (status, _, _) = staged(&machine, "PUT", "/stage/band", r#"{"value":3}"#).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "true or false");
}

#[tokio::test]
async fn lanes_are_made_named_switched_set_and_removed() {
    let machine = Arc::new(TestMachine::default());
    machine.open_song("Für Elise", "{}");
    let (status, stage, _) = staged(&machine, "POST", "/lanes", r#"{"part":2}"#).await;
    assert_eq!(status, StatusCode::OK);
    let stage = stage.expect("stage");
    assert_eq!(stage.lanes[2].letter, "C");
    assert_eq!(stage.parts[2].lane.as_deref(), Some("C"));
    let (status, _, _) = staged(&machine, "POST", "/lanes", r#"{"part":2,"shows":"chords"}"#).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "one or the other");

    let (_, stage, _) = staged(&machine, "PUT", "/lanes/c/name", r#"{"name":" Voice "}"#).await;
    assert_eq!(stage.expect("stage").lanes[2].name, "Voice");
    let (_, stage, _) = staged(&machine, "PUT", "/lanes/A/settings/i-play", "").await;
    assert!(
        stage.expect("stage").lanes[0].i_play,
        "no body turns it over"
    );
    let (_, stage, _) = staged(
        &machine,
        "PUT",
        "/lanes/A/settings/i-play",
        r#"{"value":false}"#,
    )
    .await;
    assert!(!stage.expect("stage").lanes[0].i_play);
    // Wait mode waits on one lane of notes: another is made it, never none.
    let (_, stage, _) = staged(&machine, "PUT", "/lanes/B/settings/wait", "").await;
    let stage = stage.expect("stage");
    assert!(stage.lanes[1].wait && !stage.lanes[0].wait, "B waited on");
    let (status, _, _) = staged(
        &machine,
        "PUT",
        "/lanes/B/settings/wait",
        r#"{"value":false}"#,
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "another lane is made it"
    );
    let (_, stage, _) = staged(
        &machine,
        "PUT",
        "/lanes/A/settings/shows",
        r#"{"value":"chords"}"#,
    )
    .await;
    assert_eq!(stage.expect("stage").lanes[0].shows, "chords");
    let (status, _, code) = staged(
        &machine,
        "PUT",
        "/lanes/A/settings/shows",
        r#"{"value":"poems"}"#,
    )
    .await;
    assert_eq!(
        (status, code.as_deref()),
        (StatusCode::UNPROCESSABLE_ENTITY, Some("rejected"))
    );
    let (status, _, code) = staged(&machine, "PUT", "/lanes/A/settings/volume", "").await;
    assert_eq!(
        (status, code.as_deref()),
        (StatusCode::NOT_FOUND, Some("unknown"))
    );

    let (_, stage, _) = staged(&machine, "PUT", "/lanes/A/letter", r#"{"value":"B"}"#).await;
    let stage = stage.expect("stage");
    assert_eq!(
        stage.parts[0].lane.as_deref(),
        Some("B"),
        "its parts go with it"
    );
    assert_eq!(stage.parts[1].lane.as_deref(), Some("A"));

    let (_, stage, _) = staged(&machine, "DELETE", "/lanes/C", "").await;
    let stage = stage.expect("stage");
    assert_eq!(stage.lanes.len(), 2);
    assert_eq!(stage.parts[2].lane, None, "its part on no lane");
    let (status, _, _) = staged(&machine, "DELETE", "/lanes/C", "").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn parts_are_put_on_lanes_muted_soloed_and_colored() {
    let machine = Arc::new(TestMachine::default());
    machine.open_song("Für Elise", "{}");
    let (_, stage, _) = staged(
        &machine,
        "PUT",
        "/parts/2/settings/lane",
        r#"{"value":"A"}"#,
    )
    .await;
    let stage = stage.expect("stage");
    assert_eq!(stage.lanes[0].parts, [0, 2]);
    let (_, stage, _) = staged(
        &machine,
        "PUT",
        "/parts/0/settings/lane",
        r#"{"value":"none"}"#,
    )
    .await;
    assert_eq!(stage.expect("stage").parts[0].lane, None);
    let (status, _, code) = staged(
        &machine,
        "PUT",
        "/parts/0/settings/lane",
        r#"{"value":"Q"}"#,
    )
    .await;
    assert_eq!(
        (status, code.as_deref()),
        (StatusCode::UNPROCESSABLE_ENTITY, Some("rejected"))
    );

    let (_, stage, _) = staged(&machine, "PUT", "/parts/1/settings/mute", "").await;
    assert!(stage.expect("stage").parts[1].muted);
    let (_, stage, _) = staged(
        &machine,
        "PUT",
        "/parts/1/settings/solo",
        r#"{"value":true}"#,
    )
    .await;
    assert!(stage.expect("stage").parts[1].solo);
    let (_, stage, _) = staged(
        &machine,
        "PUT",
        "/parts/1/settings/color",
        r##"{"value":"#ff8000"}"##,
    )
    .await;
    let part = &stage.expect("stage").parts[1];
    assert_eq!((part.color.as_str(), part.own_color), ("#ff8000", true));
    let (_, stage, _) = staged(&machine, "PUT", "/parts/1/settings/color", "").await;
    assert!(
        !stage.expect("stage").parts[1].own_color,
        "back to its kind's"
    );
    let (status, _, code) = staged(&machine, "PUT", "/parts/9/settings/mute", "").await;
    assert_eq!(
        (status, code.as_deref()),
        (StatusCode::NOT_FOUND, Some("unknown"))
    );
    let (status, _, _) = staged(&machine, "PUT", "/parts/one/settings/mute", "").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (_, stage, _) = staged(&machine, "PUT", "/parts/chord-part", r#"{"value":1}"#).await;
    assert!(stage.expect("stage").parts[1].chord_part);
    let (_, stage, _) = staged(&machine, "PUT", "/parts/chord-part", r#"{"value":"auto"}"#).await;
    assert!(stage.expect("stage").parts.iter().all(|p| !p.chord_part));
    let (status, _, _) = staged(&machine, "POST", "/parts/1/spotlight", "").await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, code) = staged(&machine, "POST", "/parts/9/spotlight", "").await;
    assert_eq!(
        (status, code.as_deref()),
        (StatusCode::NOT_FOUND, Some("unknown"))
    );
    let (status, _, _) = staged(&machine, "POST", "/lanes/a/spotlight", "").await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, code) = staged(&machine, "POST", "/lanes/Z/spotlight", "").await;
    assert_eq!(
        (status, code.as_deref()),
        (StatusCode::NOT_FOUND, Some("unknown"))
    );
    let (_, stage, _) = staged(&machine, "POST", "/parts/reset", "").await;
    let stage = stage.expect("stage");
    assert_eq!(stage.parts[0].lane.as_deref(), Some("A"), "as it opened");
    assert!(!stage.parts[1].muted);
    // Clear all lanes: every part off its lane, and the lanes of notes gone with them.
    let (status, stage, _) = staged(&machine, "POST", "/lanes/clear", "").await;
    assert_eq!(status, StatusCode::OK);
    let stage = stage.expect("stage");
    assert!(stage.parts.iter().all(|p| p.lane.is_none()));
    assert!(stage.lanes.iter().all(|l| l.shows != "notes"));
}

// -- The live channel ------------------------------------------------------------------------

/// The next server-sent event of `body`: its `(event, id, data)`.
async fn next_event(
    body: &mut (impl futures_util::Stream<Item = Result<axum::body::Bytes, axum::Error>> + Unpin),
    buffer: &mut String,
) -> (String, u64, serde_json::Value) {
    loop {
        if let Some(end) = buffer.find("\n\n") {
            let frame: String = buffer.drain(..end + 2).collect();
            let field = |name: &str| {
                frame
                    .lines()
                    .find_map(|line| line.strip_prefix(&format!("{name}:")))
                    .map(|v| v.trim().to_owned())
            };
            // A keep-alive comment has no event.
            let Some(event) = field("event") else {
                continue;
            };
            let id = field("id").expect("id").parse().expect("a version");
            let data = serde_json::from_str(&field("data").expect("data")).expect("json");
            return (event, id, data);
        }
        let chunk = tokio::time::timeout(std::time::Duration::from_secs(5), body.next())
            .await
            .expect("an event in time")
            .expect("more")
            .expect("bytes");
        buffer.push_str(std::str::from_utf8(&chunk).expect("text"));
    }
}

#[tokio::test]
async fn the_live_channel_starts_with_the_state_and_numbers_each_change() {
    let machine = Arc::new(TestMachine::default());
    let response = send(&machine, empty("GET", "/api/v1/events", From::Here)).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "text/event-stream"
    );
    let mut body = response.into_body().into_data_stream();
    let mut buffer = String::new();
    let (event, first, data) = next_event(&mut body, &mut buffer).await;
    assert_eq!(event, "state");
    assert_eq!(data["version"], first);
    assert_eq!(data["panels"][0]["id"], "practice");

    // A change made through the API comes back on the channel, one version on.
    send(
        &machine,
        json_body(
            "POST",
            "/api/v1/panels/practice/controls/speed",
            From::Here,
            r#"{"value":"up"}"#,
        ),
    )
    .await;
    let (event, id, data) = next_event(&mut body, &mut buffer).await;
    assert_eq!((event.as_str(), id), ("panel", first + 1));
    assert_eq!(data["version"], id);
    assert_eq!(data["panel"]["id"], "practice");

    // And so does one the app makes itself, as the remote or a click would.
    machine.open_song("Ode", "{}");
    let (event, id, data) = next_event(&mut body, &mut buffer).await;
    assert_eq!((event.as_str(), id), ("song", first + 2));
    assert_eq!(data["song"]["title"], "Ode");
    // Its Stage with it.
    let (event, id, data) = next_event(&mut body, &mut buffer).await;
    assert_eq!((event.as_str(), id), ("stage", first + 3));
    assert_eq!(data["stage"]["lanes"][0]["letter"], "A");
    send(
        &machine,
        empty("POST", "/api/v1/transport/play", From::Here),
    )
    .await;
    let (event, id, data) = next_event(&mut body, &mut buffer).await;
    assert_eq!((event.as_str(), id), ("transport", first + 4));
    assert_eq!(data["transport"]["playing"], true);

    // A lane changed through the API is a `stage` event.
    send(
        &machine,
        json_body(
            "PUT",
            "/api/v1/lanes/B/settings/hide",
            From::Here,
            r#"{"value":true}"#,
        ),
    )
    .await;
    let (event, id, data) = next_event(&mut body, &mut buffer).await;
    assert_eq!((event.as_str(), id), ("stage", first + 5));
    assert_eq!(data["stage"]["lanes"][1]["hidden"], true);
}

/// The version a reply carries in its `pm-version` header.
fn reply_version(response: &axum::response::Response) -> u64 {
    response.headers()[pm_api::VERSION_HEADER]
        .to_str()
        .expect("text")
        .parse()
        .expect("a version")
}

#[tokio::test]
async fn a_commands_reply_carries_the_version_of_the_change_it_made() {
    let machine = Arc::new(TestMachine::default());
    machine.open_song("Ode", "{}");
    let response = send(&machine, empty("GET", "/api/v1/events", From::Here)).await;
    let mut body = response.into_body().into_data_stream();
    let mut buffer = String::new();
    let (_, first, _) = next_event(&mut body, &mut buffer).await;

    // A 204 with no body carries it too.
    let played = send(
        &machine,
        empty("POST", "/api/v1/transport/play", From::Here),
    )
    .await;
    assert_eq!(played.status(), StatusCode::NO_CONTENT);
    let (event, id, _) = next_event(&mut body, &mut buffer).await;
    assert_eq!((event.as_str(), id), ("transport", first + 1));
    assert_eq!(reply_version(&played), id);

    // And a reply with a body of its own.
    let every = send(
        &machine,
        json_body(
            "PUT",
            "/api/v1/stage/every",
            From::Here,
            r#"{"value":true}"#,
        ),
    )
    .await;
    assert_eq!(every.status(), StatusCode::OK);
    let (event, id, _) = next_event(&mut body, &mut buffer).await;
    assert_eq!((event.as_str(), id), ("stage", first + 2));
    assert_eq!(reply_version(&every), id);

    // A command that changes nothing answers the version it found; a refusal says it too.
    let again = send(
        &machine,
        json_body(
            "PUT",
            "/api/v1/stage/every",
            From::Here,
            r#"{"value":true}"#,
        ),
    )
    .await;
    assert_eq!(reply_version(&again), first + 2);
    let refused = send(
        &machine,
        empty("POST", "/api/v1/lanes/Z/spotlight", From::Here),
    )
    .await;
    assert!(refused.status().is_client_error());
    assert_eq!(reply_version(&refused), first + 2);
}

// -- Who may ---------------------------------------------------------------------------------

#[tokio::test]
async fn the_network_needs_the_code_and_this_device_does_not() {
    let machine = Arc::new(TestMachine::default());
    let ask = |from| empty("GET", "/api/v1/state", from);
    assert_eq!(
        send(&machine, ask(From::Here)).await.status(),
        StatusCode::OK
    );
    let response = send(&machine, ask(From::Network(None))).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(error_code(response).await, "code_needed");
    let response = send(&machine, ask(From::Network(Some("111111")))).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(error_code(response).await, "wrong_code");
    let response = send(&machine, ask(From::Network(Some(CODE)))).await;
    assert_eq!(response.status(), StatusCode::OK);

    // A page gives it once, and keeps it in a cookie.
    let response = send(
        &machine,
        json_body(
            "POST",
            "/api/v1/admin/login",
            From::Network(None),
            &format!(r#"{{"code":"{CODE}"}}"#),
        ),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let cookie = response.headers()[header::SET_COOKIE]
        .to_str()
        .expect("text")
        .to_owned();
    assert!(cookie.starts_with(&format!("pm_code={CODE};")), "{cookie}");
    let with_cookie = request("GET", "/api/v1/state", From::Network(None))
        .header(header::COOKIE, format!("pm_code={CODE}"))
        .body(Body::empty())
        .expect("request");
    assert_eq!(send(&machine, with_cookie).await.status(), StatusCode::OK);
}

#[tokio::test]
async fn a_password_of_ones_own_replaces_the_code_for_everyone_but_the_browser_that_set_it() {
    let machine = Arc::new(TestMachine::default());
    let router = router(state(&machine));
    let go = |request| router.clone().oneshot(request);
    let chosen = |response| async { json::<serde_json::Value>(response).await["chosen"].clone() };

    let response = go(empty(
        "GET",
        "/api/v1/admin/password",
        From::Network(Some(CODE)),
    ))
    .await
    .expect("response");
    assert_eq!(chosen(response).await, serde_json::json!(false));

    // Too short, or with a space: refused, and the code still stands.
    for bad in [r#"{"password":"abc"}"#, r#"{"password":"two words"}"#, "{}"] {
        let response = go(json_body(
            "POST",
            "/api/v1/admin/password",
            From::Network(Some(CODE)),
            bad,
        ))
        .await
        .expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{bad}");
    }
    let response = go(empty("GET", "/api/v1/state", From::Network(Some(CODE))))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);

    // The network needs the code to set it.
    let response = go(json_body(
        "POST",
        "/api/v1/admin/password",
        From::Network(None),
        r#"{"password":"Fur;Elise"}"#,
    ))
    .await
    .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    let response = go(json_body(
        "POST",
        "/api/v1/admin/password",
        From::Network(Some(CODE)),
        r#"{"password":"Fur;Elise"}"#,
    ))
    .await
    .expect("response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let cookie = response.headers()[header::SET_COOKIE]
        .to_str()
        .expect("text")
        .to_owned();
    assert!(cookie.starts_with("pm_code=Fur%3BElise;"), "{cookie}");
    assert_eq!(
        machine.held.lock().expect("held").password.as_deref(),
        Some("Fur;Elise"),
        "the app keeps it"
    );

    // The old code is wrong now; the new password, in a header or the cookie set, is right.
    let response = go(empty("GET", "/api/v1/state", From::Network(Some(CODE))))
        .await
        .expect("response");
    assert_eq!(error_code(response).await, "wrong_code");
    let response = go(empty(
        "GET",
        "/api/v1/state",
        From::Network(Some("Fur;Elise")),
    ))
    .await
    .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let with_cookie = request("GET", "/api/v1/admin/password", From::Network(None))
        .header(header::COOKIE, "pm_code=Fur%3BElise")
        .body(Body::empty())
        .expect("request");
    let response = go(with_cookie).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(chosen(response).await, serde_json::json!(true));
}

#[tokio::test]
async fn too_many_wrong_codes_are_refused_before_they_are_compared() {
    let machine = Arc::new(TestMachine::default());
    let router = router(state(&machine));
    let ask = |code| empty("GET", "/api/v1/state", From::Network(Some(code)));
    for _ in 0..5 {
        let response = router
            .clone()
            .oneshot(ask("000000"))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
    let response = router.clone().oneshot(ask(CODE)).await.expect("response");
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(error_code(response).await, "too_many_tries");
}

#[tokio::test]
async fn another_sites_page_or_a_rebound_name_is_refused() {
    let machine = Arc::new(TestMachine::default());
    let from_page = request("POST", "/api/v1/transport/play", From::Here)
        .header(header::ORIGIN, "https://evil.example")
        .body(Body::empty())
        .expect("request");
    let reading = request("GET", "/api/v1/state", From::Network(Some(CODE)))
        .header(header::ORIGIN, "https://evil.example")
        .body(Body::empty())
        .expect("request");
    let rebound = Request::get("/api/v1/state")
        .header(header::HOST, "evil.example:7370")
        .extension(ConnectInfo(
            "127.0.0.1:50000".parse::<SocketAddr>().expect("peer"),
        ))
        .body(Body::empty())
        .expect("request");
    for request in [from_page, reading, rebound] {
        let response = send(&machine, request).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }
    assert!(machine.held.lock().expect("lock").transport.is_empty());

    // The app's own page, on its own address, is not another site.
    let own = request("POST", "/api/v1/transport/play", From::Network(Some(CODE)))
        .header(header::ORIGIN, "http://192.168.1.40:7370")
        .body(Body::empty())
        .expect("request");
    assert_eq!(send(&machine, own).await.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn an_unknown_path_is_a_json_404() {
    let machine = Arc::new(TestMachine::default());
    for path in ["/api/v1/nothing", "/elsewhere"] {
        let response = send(&machine, empty("GET", path, From::Here)).await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(error_code(response).await, "not_found");
    }
}

#[test]
fn every_error_code_is_listed_for_a_client_to_say() {
    use pm_api::ApiError;
    for error in [
        ApiError::BadRequest(String::new()),
        ApiError::CodeNeeded,
        ApiError::WrongCode,
        ApiError::TooManyTries,
        ApiError::Forbidden(String::new()),
        ApiError::LocalOnly(String::new()),
        ApiError::NotFound(String::new()),
        ApiError::NotTaken(String::new()),
        ApiError::TooLarge(String::new()),
        ApiError::Unknown(String::new()),
        ApiError::NoSong,
        ApiError::Rejected(String::new()),
        ApiError::Unavailable(String::new()),
        ApiError::Internal(String::new()),
    ] {
        assert!(ApiError::CODES.contains(&error.code()), "{}", error.code());
    }
}

// -- Listening -------------------------------------------------------------------------------

/// Asks `GET /api/v1/state` of the server at `ip:port` over a real connection, and answers the
/// status line.
fn status_of(ip: std::net::IpAddr, port: u16, code: Option<&str>) -> std::io::Result<String> {
    use std::io::{Read, Write};
    let mut stream = std::net::TcpStream::connect_timeout(
        &SocketAddr::new(ip, port),
        std::time::Duration::from_secs(2),
    )?;
    let code = code
        .map(|c| format!("x-pm-code: {c}\r\n"))
        .unwrap_or_default();
    write!(
        stream,
        "GET /api/v1/state HTTP/1.1\r\nHost: {ip}:{port}\r\n{code}Connection: close\r\n\r\n"
    )?;
    let mut answer = String::new();
    stream.read_to_string(&mut answer)?;
    Ok(answer.lines().next().unwrap_or_default().to_owned())
}

fn start(reach: pm_api::Reach) -> pm_api::Server {
    let machine = Arc::new(TestMachine::default());
    pm_api::Server::start(
        0,
        reach,
        CODE,
        Arc::clone(&machine) as Arc<dyn pm_api::Controller>,
        Arc::clone(&machine.live),
    )
    .expect("server")
}

#[test]
fn this_device_only_listens_on_the_loopback() {
    let server = start(pm_api::Reach::ThisDevice);
    let loopback = std::net::IpAddr::from([127, 0, 0, 1]);
    let status = status_of(loopback, server.port(), None).expect("answered");
    assert!(status.starts_with("HTTP/1.1 200"), "{status}");
    if let Some(lan) = pm_api::connect::lan_address() {
        assert!(
            status_of(lan.into(), server.port(), Some(CODE)).is_err(),
            "nothing listens at {lan}"
        );
    }
}

// The one test that listens on the home network. Listening there makes Windows (and macOS) ask
// about the firewall for every new test binary, which each worktree's build is, so it is left
// out of `task check` and run by Linux CI (`cargo test -p pm-api -- --ignored`). What it checks
// beyond the bind itself (`Reach::bind_address` in `connect.rs`) is checked over a real socket on
// the loopback by the simulated home network's tests below: the code, the cookie, the page and
// the wrong codes counted, for a connection seen from a device of the home network.
#[test]
#[ignore = "listens on the home network; run by Linux CI with --ignored"]
fn the_home_network_is_listened_to_with_the_code() {
    let server = start(pm_api::Reach::HomeNetwork);
    let loopback = std::net::IpAddr::from([127, 0, 0, 1]);
    let status = status_of(loopback, server.port(), None).expect("answered");
    assert!(status.starts_with("HTTP/1.1 200"), "this device: {status}");
    // A machine with no network has no address to be reached at.
    let Some(lan) = pm_api::connect::lan_address() else {
        return;
    };
    let status = status_of(lan.into(), server.port(), None).expect("answered");
    assert!(status.starts_with("HTTP/1.1 401"), "no code: {status}");
    let status = status_of(lan.into(), server.port(), Some(CODE)).expect("answered");
    assert!(status.starts_with("HTTP/1.1 200"), "the code: {status}");
}

#[test]
fn a_server_with_a_client_following_the_channel_still_stops() {
    use std::io::{Read, Write};
    let server = start(pm_api::Reach::ThisDevice);
    let mut stream = std::net::TcpStream::connect(("127.0.0.1", server.port())).expect("connect");
    stream
        .write_all(b"GET /api/v1/events HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n")
        .expect("write");
    let mut head = [0_u8; 64];
    let read = stream.read(&mut head).expect("read");
    assert!(head[..read].starts_with(b"HTTP/1.1 200"));
    drop(server);
}

// -- The home network, simulated ---------------------------------------------------------------
//
// A server that listens on the loopback address only and sees each connection as coming from a
// device of the home network (`Server::start_seen_from`), so the guard, the code, the cookie and
// the wrong codes counted run over a real socket without a test ever listening beyond the
// loopback, which would make a desktop's firewall ask about every new test binary.

/// What a server answered over a real connection.
struct Answer {
    status: u16,
    head: String,
    body: String,
}

/// Asks `method path` of the server on the loopback at `port`, as a device of the home network
/// would: its `Host` is the app's address there. `headers` are sent as they are.
fn ask_over_socket(port: u16, method: &str, path: &str, headers: &[(&str, &str)]) -> Answer {
    send_over_socket(port, method, path, headers, None)
}

/// [`ask_over_socket`] with a JSON `body`.
fn send_over_socket(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<&str>,
) -> Answer {
    use std::io::{Read, Write};
    let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).expect("connect");
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(5)))
        .expect("timeout");
    let mut request = format!("{method} {path} HTTP/1.1\r\nHost: 192.168.1.40:{port}\r\n");
    for (name, value) in headers {
        request.push_str(&format!("{name}: {value}\r\n"));
    }
    if let Some(body) = body {
        request.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            body.len()
        ));
    }
    request.push_str("Connection: close\r\n\r\n");
    request.push_str(body.unwrap_or_default());
    stream.write_all(request.as_bytes()).expect("write");
    let mut answer = String::new();
    stream.read_to_string(&mut answer).expect("read");
    let (head, body) = answer.split_once("\r\n\r\n").unwrap_or((&answer, ""));
    let status = head
        .split(' ')
        .nth(1)
        .and_then(|status| status.parse().ok())
        .unwrap_or_default();
    Answer {
        status,
        head: head.to_ascii_lowercase(),
        body: body.to_owned(),
    }
}

fn start_seen_from(peer: &pm_api::testing::Peer) -> pm_api::Server {
    let machine = Arc::new(TestMachine::default());
    pm_api::Server::start_seen_from(
        peer,
        CODE,
        Arc::clone(&machine) as Arc<dyn pm_api::Controller>,
        Arc::clone(&machine.live),
    )
    .expect("server")
}

#[test]
fn a_device_of_the_home_network_gives_the_code_over_a_real_connection() {
    let peer = pm_api::testing::Peer::new([192, 168, 1, 23]);
    let server = start_seen_from(&peer);
    let port = server.port();
    let state = |headers: &[(&str, &str)]| ask_over_socket(port, "GET", "/api/v1/state", headers);

    let answer = state(&[]);
    assert_eq!(answer.status, 401, "no code");
    assert!(answer.body.contains("\"code_needed\""), "{}", answer.body);
    let answer = state(&[("x-pm-code", "111111")]);
    assert_eq!(answer.status, 401, "a wrong code");
    assert!(answer.body.contains("\"wrong_code\""), "{}", answer.body);
    assert_eq!(state(&[("x-pm-code", CODE)]).status, 200, "the code");

    // The page, and the route that takes the code, are reached without it; the page asks for it.
    let page = ask_over_socket(port, "GET", "/admin/", &[]);
    assert_eq!(page.status, 200);
    assert!(
        page.body.contains("id=\"login\""),
        "the page asks for the code"
    );
    let login = send_over_socket(
        port,
        "POST",
        "/api/v1/admin/login",
        &[],
        Some(&format!(r#"{{"code":"{CODE}"}}"#)),
    );
    assert_eq!(login.status, 204, "{}", login.body);
    assert!(
        login.head.contains(&format!("set-cookie: pm_code={CODE};")),
        "{}",
        login.head
    );
    let cookie = format!("pm_code={CODE}");
    assert_eq!(state(&[("cookie", &cookie)]).status, 200, "the cookie");

    // The app's own page may write with the code; another site's page may not, even with it.
    let own = format!("http://192.168.1.40:{port}");
    let play = |origin: &str| {
        ask_over_socket(
            port,
            "POST",
            "/api/v1/transport/play",
            &[("cookie", &cookie), ("origin", origin)],
        )
        .status
    };
    assert_eq!(play(&own), 204, "the app's own page");
    assert_eq!(play("http://evil.example"), 403, "another site's page");

    // It listens on the loopback alone.
    if let Some(lan) = pm_api::connect::lan_address() {
        assert!(
            status_of(lan.into(), port, Some(CODE)).is_err(),
            "nothing listens at {lan}"
        );
    }
}

#[test]
fn wrong_codes_lock_out_the_device_that_sent_them_and_no_other() {
    let peer = pm_api::testing::Peer::new([192, 168, 1, 23]);
    let server = start_seen_from(&peer);
    let state = |code: &str| {
        ask_over_socket(
            server.port(),
            "GET",
            "/api/v1/state",
            &[("x-pm-code", code)],
        )
    };
    for _ in 0..5 {
        assert_eq!(state("000000").status, 401);
    }
    let answer = state("000000");
    assert_eq!(answer.status, 429, "the sixth wrong code");
    assert!(
        answer.body.contains("\"too_many_tries\""),
        "{}",
        answer.body
    );
    assert_eq!(state(CODE).status, 429, "the code too, while locked out");
    let login = send_over_socket(
        server.port(),
        "POST",
        "/api/v1/admin/login",
        &[],
        Some(&format!(r#"{{"code":"{CODE}"}}"#)),
    );
    assert_eq!(login.status, 429, "the page's way too");

    // Another device of the home network is not locked out.
    peer.set([192, 168, 1, 24]);
    assert_eq!(state(CODE).status, 200, "another device");
    assert_eq!(state("000000").status, 401, "counted for itself");
}
