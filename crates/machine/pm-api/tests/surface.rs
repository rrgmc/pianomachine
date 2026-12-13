//! The HTTP surface, driven through the router with the in-memory machine.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode, header};
use futures_util::StreamExt;
use pm_api::ApiState;
use pm_api::dto::{
    ControlDto, ErrorDto, FolderDto, PanelDto, PlayedDto, ReportDto, StateDto, TransportCommand,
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
        CODE,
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
            .replace("{control}", "metronome");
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
    send(
        &machine,
        empty("POST", "/api/v1/transport/play", From::Here),
    )
    .await;
    let (event, id, data) = next_event(&mut body, &mut buffer).await;
    assert_eq!((event.as_str(), id), ("transport", first + 3));
    assert_eq!(data["transport"]["playing"], true);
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

#[test]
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
