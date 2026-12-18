//! The library over a real socket, seen from the home network: the code, the packages, the read
//! password and the copy a device keeps.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use pm_api::testing::Peer;
use pm_library::{Dirs, Library};
use pm_pkg::{PackageBuilder, PackageMeta, SongEntry};

/// A one-note MIDI file.
const ONE_NOTE: [u8; 30] = [
    b'M', b'T', b'h', b'd', 0, 0, 0, 6, 0, 0, 0, 1, 0x01, 0xE0, b'M', b'T', b'r', b'k', 0, 0, 0,
    12, 0x00, 0x90, 60, 100, 0x60, 0x80, 60, 0,
];

/// A scratch folder, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("pm-library-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Version `version` of a package of `songs` one-note songs with the id `id`, as bytes.
fn package(scratch: &Path, id: &str, version: &str, songs: u32) -> Vec<u8> {
    let mut builder = PackageBuilder::new(PackageMeta {
        id: id.into(),
        name: format!("Package {id}"),
        version: version.into(),
        publisher: None,
        created: None,
    });
    for number in 1..=songs {
        let entry: SongEntry = serde_json::from_str(&format!(
            r#"{{"number": {number}, "title": "Song {number}", "file": "", "duration_ms": 0,
                "parts": [{{"name": "Piano", "selectors": [{{"channel": 0}}]}}]}}"#
        ))
        .unwrap();
        builder.add(entry, ONE_NOTE.to_vec()).unwrap();
    }
    let path = scratch.join(format!("{id}-{version}.pmpkg"));
    builder.write(&path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    bytes
}

struct Answer {
    status: u16,
    head: String,
    body: Vec<u8>,
}

impl Answer {
    fn json(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body)
            .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&self.body)))
    }
}

/// Sends a request to the library at `port`, as a device on the home network would.
fn send(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<(&str, &[u8])>,
) -> Answer {
    let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).expect("connect");
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(10)))
        .expect("timeout");
    let mut request = format!("{method} {path} HTTP/1.1\r\nHost: 192.168.1.40:{port}\r\n");
    for (name, value) in headers {
        request.push_str(&format!("{name}: {value}\r\n"));
    }
    if let Some((kind, body)) = body {
        request.push_str(&format!(
            "Content-Type: {kind}\r\nContent-Length: {}\r\n",
            body.len()
        ));
    }
    request.push_str("Connection: close\r\n\r\n");
    let mut bytes = request.into_bytes();
    if let Some((_, body)) = body {
        bytes.extend_from_slice(body);
    }
    stream.write_all(&bytes).expect("write");
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).expect("read");
    let split = answer
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("a head");
    let head = String::from_utf8_lossy(&answer[..split]).to_ascii_lowercase();
    let status = head
        .split(' ')
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or_default();
    Answer {
        status,
        head,
        body: answer[split + 4..].to_vec(),
    }
}

fn json(port: u16, method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> Answer {
    send(
        port,
        method,
        path,
        headers,
        Some(("application/json", body.as_bytes())),
    )
}

/// A multipart form of `files`, each a `file` part.
fn form(files: &[(&str, &[u8])]) -> (String, Vec<u8>) {
    let boundary = "pm-library-test-boundary";
    let mut body = Vec::new();
    for (name, bytes) in files {
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(bytes);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

fn open(scratch: &Scratch) -> (Library, pm_api::Server, String) {
    let library = Library::open(Dirs::at(scratch.0.join("library")), "9.9.9").expect("opens");
    let server = library
        .serve_seen_from(&Peer::new([192, 168, 1, 23]))
        .expect("serves");
    let code = library.host().settings().code;
    (library, server, code)
}

#[test]
fn it_says_it_is_a_library_and_lists_nothing_until_given_a_package() {
    let scratch = Scratch::new("discover");
    let (library, server, code) = open(&scratch);
    let port = server.port();

    let found = send(port, "GET", "/api/v1/discover", &[], None);
    assert_eq!(found.status, 200);
    let found = found.json();
    assert_eq!(found["app"], "pm-library");
    assert_eq!(found["id"], library.host().settings().id);
    assert_eq!(found["auth"], false, "open to read");
    assert_eq!(found["version"], "9.9.9");

    assert_eq!(
        send(port, "GET", "/api/v1/packages", &[], None).status,
        401,
        "the code first"
    );
    let listed = send(
        port,
        "GET",
        "/api/v1/packages",
        &[("x-pm-code", &code)],
        None,
    );
    assert_eq!(listed.status, 200);
    assert_eq!(listed.json(), serde_json::json!([]));

    // What only an app with a screen does is refused, not pretended.
    let state = send(
        port,
        "POST",
        "/api/v1/transport/play",
        &[("x-pm-code", &code)],
        None,
    );
    assert_eq!(state.status, 503);

    // The page, open to the network, and the summary behind the code, which it never shows there.
    assert_eq!(send(port, "GET", "/admin/", &[], None).status, 200);
    assert_eq!(
        send(port, "GET", "/library/v1/admin/summary", &[], None).status,
        401
    );
    let summary = send(
        port,
        "GET",
        "/library/v1/admin/summary",
        &[("x-pm-code", &code)],
        None,
    );
    assert_eq!(summary.status, 200);
    let summary = summary.json();
    assert_eq!(summary["packages"], 0);
    assert!(
        summary.get("code").is_none(),
        "the code is never sent to the network"
    );
}

#[test]
fn a_password_of_the_owners_replaces_the_code_and_outlives_a_restart() {
    const PASSWORD: &str = "/api/v1/admin/password";
    let scratch = Scratch::new("password");
    let (library, server, code) = open(&scratch);
    let port = server.port();
    let coded: &[(&str, &str)] = &[("x-pm-code", &code)];
    let own: &[(&str, &str)] = &[("x-pm-code", "Fur;Elise")];

    let now = send(port, "GET", PASSWORD, coded, None);
    assert_eq!(now.json()["chosen"], false);

    // Behind the code, and one the page would refuse changes nothing.
    let set = r#"{"password":"Fur;Elise"}"#;
    assert_eq!(json(port, "POST", PASSWORD, &[], set).status, 401);
    let short = json(port, "POST", PASSWORD, coded, r#"{"password":"abc"}"#);
    assert_eq!(short.status, 400);
    assert_eq!(library.host().settings().code, code);

    // Set: the browser that set it stays in, and the code is wrong from now on.
    let answer = json(port, "POST", PASSWORD, coded, set);
    assert_eq!(answer.status, 204);
    assert!(
        answer.head.contains("set-cookie: pm_code=fur%3belise;"),
        "{}",
        answer.head
    );
    assert_eq!(
        send(port, "GET", "/api/v1/packages", coded, None).status,
        401
    );
    assert_eq!(
        send(port, "GET", PASSWORD, own, None).json()["chosen"],
        true
    );

    // Kept: the library started again asks for it, and still knows it was chosen.
    drop(server);
    drop(library);
    let (_library, server, _) = open(&scratch);
    let port = server.port();
    assert_eq!(
        send(port, "GET", "/api/v1/packages", coded, None).status,
        401
    );
    assert_eq!(
        send(port, "GET", PASSWORD, own, None).json()["chosen"],
        true
    );
}

#[test]
fn the_librarys_own_computer_reads_the_code_but_never_a_password() {
    let scratch = Scratch::new("own-computer");
    let library = Library::open(Dirs::at(scratch.0.join("library")), "9.9.9").expect("opens");
    let server = library
        .serve_seen_from(&Peer::new([127, 0, 0, 1]))
        .expect("serves");
    let here = format!("localhost:{}", server.port());
    let summary = || {
        let mut stream = std::net::TcpStream::connect(("127.0.0.1", server.port())).expect("in");
        write!(
            stream,
            "GET /library/v1/admin/summary HTTP/1.1\r\nHost: {here}\r\nConnection: close\r\n\r\n"
        )
        .expect("write");
        let mut answer = String::new();
        stream.read_to_string(&mut answer).expect("read");
        answer
    };
    let code = library.host().settings().code;
    assert!(summary().contains(&code), "the code it made");
    library
        .host()
        .change(|s| s.choose_password("Fur;Elise"))
        .expect("kept");
    let answer = summary();
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    assert!(!answer.contains("Fur;Elise"), "{answer}");
}

#[test]
fn a_package_sent_is_listed_replaced_by_its_next_version_and_taken_away() {
    let scratch = Scratch::new("packages");
    let (library, server, code) = open(&scratch);
    let port = server.port();
    let with_code = [("x-pm-code", code.as_str())];

    let (kind, body) = form(&[("songs.pmpkg", &package(&scratch.0, "songs", "1", 2))]);
    let sent = send(
        port,
        "POST",
        "/api/v1/admin/packages/upload",
        &[],
        Some((&kind, &body)),
    );
    assert_eq!(sent.status, 401, "adding needs the code");
    let sent = send(
        port,
        "POST",
        "/api/v1/admin/packages/upload",
        &with_code,
        Some((&kind, &body)),
    );
    assert_eq!(sent.status, 200, "{}", String::from_utf8_lossy(&sent.body));
    assert!(
        sent.json()["report"]
            .as_str()
            .unwrap()
            .contains("added, 2 songs")
    );

    let (kind, body) = form(&[("songs.pmpkg", &package(&scratch.0, "songs", "2", 3))]);
    let sent = send(
        port,
        "POST",
        "/api/v1/admin/packages/upload",
        &with_code,
        Some((&kind, &body)),
    );
    assert!(
        sent.json()["report"]
            .as_str()
            .unwrap()
            .contains("replaced, 3 songs")
    );
    let listed = send(port, "GET", "/api/v1/packages", &with_code, None).json();
    assert_eq!(
        listed.as_array().unwrap().len(),
        1,
        "one version kept: {listed}"
    );
    assert_eq!(listed[0]["id"], "songs");
    assert_eq!(listed[0]["version"], "2");
    assert_eq!(listed[0]["songs"], 3);

    let (kind, body) = form(&[("song.mid", &ONE_NOTE)]);
    let refused = send(
        port,
        "POST",
        "/api/v1/admin/packages/upload",
        &with_code,
        Some((&kind, &body)),
    );
    assert_eq!(refused.status, 422, "a library takes packages only");

    assert_eq!(
        send(port, "DELETE", "/api/v1/admin/packages/songs", &[], None).status,
        401
    );
    let removed = send(
        port,
        "DELETE",
        "/api/v1/admin/packages/songs",
        &with_code,
        None,
    );
    assert_eq!(removed.status, 200);
    assert_eq!(
        send(port, "GET", "/api/v1/packages", &with_code, None).json(),
        serde_json::json!([])
    );
    assert_eq!(
        send(
            port,
            "DELETE",
            "/api/v1/admin/packages/songs",
            &with_code,
            None
        )
        .status,
        404
    );
    let left: Vec<_> = std::fs::read_dir(library.host().dirs().packages_dir())
        .unwrap()
        .collect();
    assert!(left.is_empty(), "nothing left behind");
}

#[test]
fn a_device_copies_the_packages_and_the_read_password_closes_the_copy() {
    let scratch = Scratch::new("copy");
    let (_library, server, code) = open(&scratch);
    let port = server.port();
    let with_code = [("x-pm-code", code.as_str())];
    let (kind, body) = form(&[
        ("a.pmpkg", &package(&scratch.0, "a", "1", 1)),
        ("b.pmpkg", &package(&scratch.0, "b", "1", 2)),
    ]);
    assert_eq!(
        send(
            port,
            "POST",
            "/api/v1/admin/packages/upload",
            &with_code,
            Some((&kind, &body))
        )
        .status,
        200
    );

    // Open to read: a device's copy takes both, with no code.
    let manifest = format!("http://127.0.0.1:{port}{}", pm_api::library::MANIFEST_PATH);
    let copy = scratch.0.join("copy");
    let report = sm_mirror::sync(&manifest, &copy).expect("copied");
    assert_eq!(report.added.len(), 2, "{report:?}");
    let catalog = pm_pkg::Catalog::scan(std::slice::from_ref(&copy));
    assert_eq!(catalog.songs.len(), 3, "{:?}", catalog.problems);

    // A read password closes the copy, and its token opens it again.
    let set = json(
        port,
        "PUT",
        "/library/v1/admin/read-password",
        &with_code,
        r#"{"password":"tuba"}"#,
    );
    assert_eq!(set.status, 204);
    assert_eq!(
        send(port, "GET", "/api/v1/discover", &[], None).json()["auth"],
        true
    );
    let refused = sm_mirror::sync(&manifest, &copy).expect_err("closed");
    assert!(!refused.is_unreachable(), "refused, not gone: {refused}");
    assert_eq!(
        copy.read_dir().unwrap().count(),
        2,
        "the copy is kept as it was"
    );

    let wrong = json(
        port,
        "POST",
        "/library/v1/login",
        &[],
        r#"{"password":"oboe"}"#,
    );
    assert_eq!(wrong.status, 401);
    let right = json(
        port,
        "POST",
        "/library/v1/login",
        &[],
        r#"{"password":"tuba"}"#,
    );
    assert_eq!(right.status, 200);
    let token = right.json()["token"].as_str().expect("a token").to_owned();
    let bearer = format!("Bearer {token}");
    let mirror = sm_mirror::Mirror::with_options(sm_mirror::Options {
        headers: vec![("Authorization".to_owned(), bearer.clone())],
        ..sm_mirror::Options::default()
    });
    assert!(
        mirror
            .sync(&manifest, &copy)
            .expect("opened")
            .is_unchanged()
    );

    // A package taken away from the library goes from the copy.
    assert_eq!(
        send(port, "DELETE", "/api/v1/admin/packages/a", &with_code, None).status,
        200
    );
    let report = mirror.sync(&manifest, &copy).expect("followed");
    assert_eq!(report.removed.len(), 1, "{report:?}");

    // Opening reading again ends the token's need, and every token given before.
    let open = json(
        port,
        "PUT",
        "/library/v1/admin/read-password",
        &with_code,
        r#"{"password":null}"#,
    );
    assert_eq!(open.status, 204);
    assert!(sm_mirror::sync(&manifest, &copy).is_ok());
    let file = send(
        port,
        "GET",
        "/library/v1/packages/manifest.json",
        &[("Authorization", &bearer)],
        None,
    );
    assert_eq!(
        file.status, 200,
        "an old token on an open library is no bar"
    );
    assert!(file.head.contains("application/json"));
}

#[test]
fn another_sites_page_may_not_log_in() {
    let scratch = Scratch::new("site");
    let (_library, server, _code) = open(&scratch);
    let refused = json(
        server.port(),
        "POST",
        "/library/v1/login",
        &[("Origin", "http://evil.example")],
        r#"{"password":"x"}"#,
    );
    assert_eq!(refused.status, 403);
}

#[test]
fn whether_it_starts_at_sign_in_is_behind_the_code_and_read_from_the_system() {
    let scratch = Scratch::new("autostart");
    let (_library, server, code) = open(&scratch);
    let port = server.port();

    assert_eq!(
        send(port, "GET", "/library/v1/admin/autostart", &[], None).status,
        401,
        "the code first"
    );
    // Refused before anything is registered: a test never changes the computer's sign-in.
    assert_eq!(
        json(
            port,
            "PUT",
            "/library/v1/admin/autostart",
            &[],
            r#"{"on": true}"#
        )
        .status,
        401
    );

    let read = send(
        port,
        "GET",
        "/library/v1/admin/autostart",
        &[("x-pm-code", &code)],
        None,
    );
    assert_eq!(read.status, 200);
    let read = read.json();
    // Only read here, never set: what the system says is whatever this computer holds.
    assert_eq!(
        read["available"],
        cfg!(any(windows, target_os = "macos")),
        "{read}"
    );
    assert!(read["on"].is_boolean(), "{read}");
}
