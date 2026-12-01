//! The HTTP surface, driven through the router with the in-memory machine.

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use pm_api::dto::{ErrorDto, StateDto};
use pm_api::handlers::{ENTRY_FIELD, FILE_FIELD};
use pm_api::machine::ControlError;
use pm_api::routes::router;
use pm_api::testing::TestMachine;
use pm_api::{ApiState, Discovery};
use tower::ServiceExt;

const BOUNDARY: &str = "pm-api-test-boundary";

const ENTRY: &str = r#"{"number":1,"title":"Für Elise","artist":"Beethoven","default_transpose":-2,
    "fixes":[{"fix":"mute_channel","channel":3}],
    "parts":[{"name":"Piano, right hand","program":0,"selectors":[{"channel":0}]},
             {"name":"Piano, left hand","program":0,"selectors":[{"channel":1}]}]}"#;

fn state(machine: &Arc<TestMachine>) -> ApiState {
    ApiState::new(Arc::clone(machine) as Arc<dyn pm_api::Controller>, 7370)
}

/// A multipart body of `(name, value)` text parts, the file part given as bytes.
fn form(parts: &[(&str, &[u8])]) -> Vec<u8> {
    let mut body = Vec::new();
    for (name, value) in parts {
        body.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
        if *name == FILE_FIELD {
            body.extend_from_slice(
                format!(
                    "Content-Disposition: form-data; name=\"{name}\"; filename=\"song.mid\"\r\n\
                     Content-Type: audio/midi\r\n\r\n"
                )
                .as_bytes(),
            );
        } else {
            body.extend_from_slice(
                format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes(),
            );
        }
        body.extend_from_slice(value);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{BOUNDARY}--\r\n").as_bytes());
    body
}

fn upload(body: Vec<u8>) -> Request<Body> {
    Request::post("/api/v1/debug/play-upload")
        .header(header::HOST, "127.0.0.1:7370")
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={BOUNDARY}"),
        )
        .body(Body::from(body))
        .expect("request")
}

async fn json<T: serde::de::DeserializeOwned>(response: axum::response::Response) -> T {
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    serde_json::from_slice(&bytes).expect("json")
}

#[tokio::test]
async fn discover_says_what_the_app_is() {
    let machine = Arc::new(TestMachine::default());
    let response = router(state(&machine))
        .oneshot(
            Request::get("/api/v1/discover")
                .header(header::HOST, "localhost:7370")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let said: Discovery = json(response).await;
    assert_eq!(said.app, "pianomachine");
    assert_eq!(said.api, "/api/v1");
    assert_eq!(said.port, 7370);
    assert_eq!(said.song_count, Some(3));
    assert!(said.debug_enabled);
}

#[tokio::test]
async fn a_song_sent_is_played_with_its_entry() {
    let machine = Arc::new(TestMachine::default());
    let body = form(&[
        (ENTRY_FIELD, ENTRY.as_bytes()),
        (FILE_FIELD, b"MThd-not-really"),
    ]);
    let response = router(state(&machine))
        .oneshot(upload(body))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let said: StateDto = json(response).await;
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
        form(&[(ENTRY_FIELD, ENTRY.as_bytes())]),
        form(&[(FILE_FIELD, b"MThd")]),
        form(&[(ENTRY_FIELD, b"{not json"), (FILE_FIELD, b"MThd")]),
        form(&[(ENTRY_FIELD, ENTRY.as_bytes()), (FILE_FIELD, b"")]),
    ] {
        let response = router(state(&machine))
            .oneshot(upload(body))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let said: ErrorDto = json(response).await;
        assert_eq!(said.error, "bad_request");
    }
    assert!(machine.played.lock().expect("lock").is_empty());
}

#[tokio::test]
async fn the_apps_refusal_reaches_the_client_in_its_words() {
    let machine = Arc::new(TestMachine {
        refuse: Some(ControlError::Rejected("not a MIDI file".to_owned())),
        ..TestMachine::default()
    });
    let body = form(&[(ENTRY_FIELD, ENTRY.as_bytes()), (FILE_FIELD, b"junk")]);
    let response = router(state(&machine))
        .oneshot(upload(body))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let said: ErrorDto = json(response).await;
    assert_eq!(said.error, "rejected");
    assert_eq!(said.message, "not a MIDI file");
}

#[tokio::test]
async fn a_page_or_a_rebound_name_is_refused() {
    let machine = Arc::new(TestMachine::default());
    let from_page = Request::get("/api/v1/discover")
        .header(header::HOST, "127.0.0.1:7370")
        .header(header::ORIGIN, "https://evil.example")
        .body(Body::empty())
        .expect("request");
    let rebound = Request::get("/api/v1/discover")
        .header(header::HOST, "evil.example:7370")
        .body(Body::empty())
        .expect("request");
    for request in [from_page, rebound] {
        let response = router(state(&machine))
            .oneshot(request)
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }
}

#[tokio::test]
async fn an_unknown_path_is_a_json_404() {
    let machine = Arc::new(TestMachine::default());
    for path in ["/api/v1/nothing", "/elsewhere"] {
        let response = router(state(&machine))
            .oneshot(
                Request::get(path)
                    .header(header::HOST, "127.0.0.1")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        let said: ErrorDto = json(response).await;
        assert_eq!(said.error, "not_found");
    }
}

#[test]
fn the_server_listens_and_answers_on_the_loopback() {
    use std::io::{Read, Write};
    let machine = Arc::new(TestMachine::default());
    let server = pm_api::Server::start(0, machine).expect("server");
    let mut stream = std::net::TcpStream::connect(("127.0.0.1", server.port())).expect("connect");
    stream
        .write_all(b"GET /api/v1/discover HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
        .expect("write");
    let mut answer = String::new();
    stream.read_to_string(&mut answer).expect("read");
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    assert!(answer.contains("\"app\":\"pianomachine\""), "{answer}");
    drop(server);
}
