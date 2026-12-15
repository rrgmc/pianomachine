//! A device on a song library: choosing a real `pm-library` over a socket, its read password,
//! and the copy that follows it, read beside the device's own packages.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use pm_api::testing::Peer;
use pm_library::{Dirs, Library};
use pm_machine_core::library::{self, Following, Link, Refusal};
use pm_pkg::{Catalog, PackageBuilder, PackageMeta, SongEntry};

/// A one-note MIDI file.
const ONE_NOTE: [u8; 30] = [
    b'M', b'T', b'h', b'd', 0, 0, 0, 6, 0, 0, 0, 1, 0x01, 0xE0, b'M', b'T', b'r', b'k', 0, 0, 0,
    12, 0x00, 0x90, 60, 100, 0x60, 0x80, 60, 0,
];

/// A scratch folder, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("pm-device-{name}-{}", std::process::id()));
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

/// Writes package `id` of `songs` one-note songs into `dir`.
fn package(dir: &Path, id: &str, songs: u32) {
    std::fs::create_dir_all(dir).unwrap();
    let mut builder = PackageBuilder::new(PackageMeta {
        id: id.into(),
        name: format!("Package {id}"),
        version: "1.0.0".into(),
        publisher: None,
        created: None,
    });
    for number in 1..=songs {
        let entry: SongEntry = serde_json::from_str(&format!(
            r#"{{"number": {number}, "title": "{id} {number}", "file": "", "duration_ms": 0,
                "parts": [{{"name": "Piano", "selectors": [{{"channel": 0}}]}}]}}"#
        ))
        .unwrap();
        builder.add(entry, ONE_NOTE.to_vec()).unwrap();
    }
    builder.write(&dir.join(format!("{id}.pmpkg"))).unwrap();
}

/// Waits until `link`'s copy is ready, or says how it stood.
fn ready(link: &Link) {
    let until = Instant::now() + Duration::from_secs(20);
    loop {
        match link.following() {
            Following::Ready => return,
            Following::Copying if Instant::now() < until => {
                std::thread::sleep(Duration::from_millis(50));
            }
            other => panic!("the copy stands at {other:?}"),
        }
    }
}

#[test]
fn a_device_copies_a_librarys_packages_and_lists_its_own_first() {
    let scratch = Scratch::new("copy");
    let dirs = Dirs::at(scratch.0.join("library"));
    let served = Library::open(dirs.clone(), "9.9.9").expect("opens");
    let server = served
        .serve_seen_from(&Peer::new([192, 168, 1, 23]))
        .expect("serves");
    let address = format!("127.0.0.1:{}", server.port());
    package(&dirs.packages_dir(), "shared", 2);
    package(&dirs.packages_dir(), "classics", 3);

    // The device has its own `shared`, with one song.
    let own = scratch.0.join("own");
    package(&own, "shared", 1);
    let root = scratch.0.join("device");

    let id = served.host().settings().id;
    assert!(matches!(
        library::choose(&root, &address, Some("someone-else"), None),
        Err(Refusal::NotTheOne(_))
    ));
    let choice = library::choose(&root, &address, Some(&id), None).expect("chosen");
    assert_eq!(choice.id, id);

    let link = Link::start(&root, choice.clone());
    ready(&link);
    let copy = library::copy_dir(&root, &id);
    let catalog = Catalog::scan_beside(std::slice::from_ref(&own), Some(&copy), None);
    assert_eq!(catalog.packages.len(), 2, "{:?}", catalog.problems);
    assert_eq!(catalog.songs.len(), 1 + 3, "the device's own `shared` wins");
    assert!(catalog.packages[0].path.starts_with(&own));
    assert!(catalog.packages[1].path.starts_with(&copy));
    drop(link);

    // Leaving deletes the copy.
    library::forget(&root, &id);
    assert!(!library::dir(&root, &id).exists());
}

#[test]
fn a_read_password_is_asked_for_once_and_kept_as_a_token() {
    let scratch = Scratch::new("password");
    let dirs = Dirs::at(scratch.0.join("library"));
    let served = Library::open(dirs.clone(), "9.9.9").expect("opens");
    let server = served
        .serve_seen_from(&Peer::new([192, 168, 1, 23]))
        .expect("serves");
    let address = format!("127.0.0.1:{}", server.port());
    package(&dirs.packages_dir(), "classics", 1);
    let code = served.host().settings().code;
    let set = reqwest::blocking::Client::new()
        .put(format!("http://{address}/library/v1/admin/read-password"))
        .header("x-pm-code", code)
        .json(&serde_json::json!({ "password": "tuba" }))
        .send()
        .expect("sent");
    assert_eq!(set.status().as_u16(), 204);
    let root = scratch.0.join("device");

    assert!(matches!(
        library::choose(&root, &address, None, None),
        Err(Refusal::PasswordNeeded)
    ));
    assert!(matches!(
        library::choose(&root, &address, None, Some("trumpet")),
        Err(Refusal::WrongPassword)
    ));
    let choice = library::choose(&root, &address, None, Some("tuba")).expect("chosen");
    assert!(library::token(&root, &choice.id).is_some());
    // Chosen again later, the kept token answers for the password.
    library::choose(&root, &address, Some(&choice.id), None).expect("the token opens it");

    let link = Link::start(&root, choice.clone());
    ready(&link);
    let copy = library::copy_dir(&root, &choice.id);
    assert_eq!(Catalog::scan_beside(&[], Some(&copy), None).songs.len(), 1);
}

#[test]
fn what_is_not_a_library_is_refused() {
    let root = Scratch::new("refused");
    assert!(matches!(
        library::choose(&root.0, "not an address at all", None, None),
        Err(Refusal::NotAnAddress(_))
    ));
    // A port nothing listens on.
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = closed.local_addr().unwrap().port();
    drop(closed);
    assert!(matches!(
        library::choose(&root.0, &format!("127.0.0.1:{port}"), None, None),
        Err(Refusal::Unreachable(_))
    ));
}
