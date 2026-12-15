//! The remote's song list against a channel the test feeds, and against `pm-api`'s in-memory app.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use pm_api::dto::{FolderDto, LibraryDto, SongPageDto, SongRowDto, StateDto};
use pm_api::testing::TestMachine;
use pm_display::ui::Scale;
use sdl3::render::FRect;

use super::super::client::{Channel, Client, Event, Heard};
use super::super::{Remote, RemoteTarget};
use super::*;

/// How long a test waits for the app at most.
const PATIENCE: Duration = Duration::from_secs(10);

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

    fn sent(&self) -> Vec<Request> {
        std::mem::take(&mut *self.sent.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// The paths sent since last asked.
    fn paths(&self) -> Vec<String> {
        self.sent().into_iter().map(|r| r.path).collect()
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

fn library(songs: usize, recent: &[&str]) -> LibraryDto {
    LibraryDto {
        songs,
        packages: 1,
        folders: ["Favorites", "Recital"]
            .iter()
            .enumerate()
            .map(|(index, name)| FolderDto {
                index,
                name: (*name).into(),
                songs: 0,
            })
            .collect(),
        recent: recent.iter().map(|&k| k.to_owned()).collect(),
    }
}

fn key(i: usize) -> String {
    format!("sha256:{i:04}")
}

/// The page at `offset` of a list of `total` songs, those in `starred` in folder 1.
fn page(total: usize, offset: usize, starred: &[usize]) -> serde_json::Value {
    let songs = (offset..total.min(offset + PAGE))
        .map(|i| SongRowDto {
            key: key(i),
            title: format!("Song {i}"),
            folders: if starred.contains(&i) {
                vec![1]
            } else {
                Vec::new()
            },
            ..SongRowDto::default()
        })
        .collect();
    serde_json::to_value(SongPageDto {
        total,
        offset,
        songs,
    })
    .expect("a page")
}

/// A remote over a fed channel, its app on the song list with `songs` songs.
fn fed_remote(songs: usize) -> (Fed, Remote) {
    let fed = Fed::default();
    let remote = Remote::over(RemoteTarget::default(), Box::new(fed.clone()));
    fed.hear(Heard::Linked);
    fed.hear(Heard::Event(Event::State(Box::new(StateDto {
        version: 1,
        library: library(songs, &[]),
        ..StateDto::default()
    }))));
    (fed, remote)
}

/// `request` answered with `json`, the app at `version`.
fn answer(request: Request, version: u64, json: serde_json::Value) -> Heard {
    Heard::Answer {
        request,
        result: Ok(Answered {
            version: Some(version),
            answer: Answer::Json(json),
        }),
    }
}

/// Answers each page asked in `sent` from a list of `total` songs, `starred` in folder 1.
fn answer_pages(fed: &Fed, sent: Vec<Request>, total: usize, starred: &[usize], version: u64) {
    for request in sent {
        if let Some(at) = request.path.find("offset=") {
            let offset: usize = request.path[at + 7..]
                .split('&')
                .next()
                .and_then(|n| n.parse().ok())
                .expect("an offset");
            fed.hear(answer(request, version, page(total, offset, starred)));
        }
    }
}

#[test]
fn the_list_is_asked_a_page_at_a_time_as_it_scrolls() {
    let (fed, mut remote) = fed_remote(250);
    let now = Instant::now();
    remote.poll(now);
    let sent = fed.sent();
    assert_eq!(
        sent.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(),
        [
            "/packages",
            "/songs/languages",
            "/songs?filter=all&offset=0&limit=100"
        ]
    );
    answer_pages(&fed, sent, 250, &[], 1);
    remote.poll(now);
    assert_eq!(remote.songs.list.total, Some(250));
    assert!(fed.sent().is_empty(), "nothing more until it scrolls");

    // Twenty in view: near the page's end, the next one is asked for, and only it.
    remote.songs.grid.set((4, 5));
    remote.songs.scroll_by(18);
    assert_eq!(remote.songs.first, 72);
    remote.poll(now);
    assert_eq!(fed.paths(), ["/songs?filter=all&offset=100&limit=100"]);
    remote.poll(now);
    assert!(fed.sent().is_empty(), "asked once");
}

#[test]
fn the_search_goes_out_once_it_rests_with_the_filter_and_the_language() {
    let (fed, mut remote) = fed_remote(250);
    remote.poll(Instant::now());
    answer_pages(&fed, fed.sent(), 250, &[], 1);
    remote.poll(Instant::now());

    remote.type_songs("f");
    remote.type_songs("ü r");
    remote.poll(Instant::now());
    assert!(fed.sent().is_empty(), "not a request a letter");
    assert_eq!(remote.songs.query, "fü r", "shown at once");
    remote.poll(Instant::now() + SEARCH_REST + Duration::from_millis(50));
    assert_eq!(
        fed.paths(),
        ["/songs?q=f%C3%BC%20r&filter=all&offset=0&limit=100"]
    );

    remote.set_filter(SongFilter::Favorites(1));
    remote.set_language(Some("pt".into()));
    remote.poll(Instant::now());
    assert_eq!(
        fed.paths(),
        ["/songs?q=f%C3%BC%20r&filter=favorites&folder=1&language=pt&offset=0&limit=100"]
    );
}

/// How the window is in these tests: a computer's, 1280 by 800.
fn look(text: &pm_display::text::Text) -> Look<'_> {
    Look {
        text,
        scale: Scale::mouse(1.0),
        size: (1280.0, 800.0),
        room: FRect::new(0.0, 0.0, 1280.0, 800.0),
        compact: false,
        pointer: None,
        battery: None,
    }
}

/// Where on the window the song list's `wanted` is.
fn point_of(remote: &Remote, look: &Look, wanted: BrowserHit) -> (f32, f32) {
    let layout = remote.songs_layout(look);
    remote.songs.grid.set((layout.cols, layout.rows));
    let in_view = remote.songs.rows_in_view().len();
    (0..800)
        .step_by(4)
        .flat_map(|y| (0..1280).step_by(4).map(move |x| (x as f32, y as f32)))
        .find(|&(x, y)| layout.hit(in_view, x, y) == Some(wanted))
        .expect("on the screen")
}

#[test]
fn a_tap_on_a_song_opens_it_on_the_app_and_shows_it_at_once() {
    let text = pm_display::text::debug();
    let look = look(&text);
    let (fed, mut remote) = fed_remote(3);
    remote.poll(Instant::now());
    answer_pages(&fed, fed.sent(), 3, &[], 1);
    remote.poll(Instant::now());

    let at = point_of(&remote, &look, BrowserHit::Song(1));
    assert_eq!(remote.press_at(&look, at), Outcome::Stay);
    assert!(fed.sent().is_empty(), "a tap opens when it lifts");
    remote.release(&look);
    let sent = fed.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].path, "/songs/open");
    assert_eq!(sent[0].body, Some(json!({ "key": key(1) })));
    assert_ne!(sent[0].tag, 0, "a press");
    assert!(remote.copy().on_song(), "the song shown at once");
    assert_eq!(remote.copy().song().expect("a song").title, "Song 1");
}

#[test]
fn a_finger_dragged_on_the_songs_scrolls_them_and_opens_none() {
    let text = pm_display::text::debug();
    let look = look(&text);
    let (fed, mut remote) = fed_remote(250);
    remote.poll(Instant::now());
    answer_pages(&fed, fed.sent(), 250, &[], 1);
    remote.poll(Instant::now());

    let at = point_of(&remote, &look, BrowserHit::Song(0));
    remote.press_at(&look, at);
    let line = remote.songs_layout(&look).row_height();
    remote.drag_to(&look, (at.0, at.1 - 2.5 * line));
    remote.release(&look);
    assert!(fed.sent().is_empty(), "nothing opened");
    assert_eq!(remote.songs.first, 2 * remote.songs.grid.get().0);
}

#[test]
fn a_star_shows_on_its_row_at_once_and_stays_until_the_list_has_it() {
    let text = pm_display::text::debug();
    let look = look(&text);
    let (fed, mut remote) = fed_remote(3);
    remote.poll(Instant::now());
    answer_pages(&fed, fed.sent(), 3, &[], 1);
    remote.poll(Instant::now());

    // The star opens the song's folders list; its second line is Recital.
    let at = point_of(&remote, &look, BrowserHit::Star(0));
    remote.press_at(&look, at);
    let list = remote.songs.choices().expect("the folders list");
    assert_eq!(list.items[..2], ["Favorites", "Recital"]);
    remote.songs_choice_hit(ChoiceHit::Item(1));
    let sent = fed.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].path, "/favorites/folders/1/songs");
    assert_eq!(sent[0].body, Some(json!({ "key": key(0), "put": true })));
    assert_eq!(remote.songs.row(0).expect("a row").folders, [1], "at once");

    // The reply, then the library event of that version: the page is asked again, and the
    // row keeps its star until the page comes with it.
    fed.hear(answer(
        sent[0].clone(),
        2,
        json!({ "report": "Put in Recital" }),
    ));
    let mut starred = library(3, &[]);
    starred.folders[1].songs = 1;
    fed.hear(Heard::Event(Event::Library {
        version: 2,
        library: starred,
    }));
    remote.poll(Instant::now());
    assert_eq!(
        remote.songs.notice.as_ref().expect("said").0,
        "Put in Recital"
    );
    let sent = fed.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].path, "/songs?filter=all&offset=0&limit=100");
    assert_eq!(
        remote.songs.row(0).expect("a row").folders,
        [1],
        "no flicker"
    );
    answer_pages(&fed, sent, 3, &[0], 2);
    remote.poll(Instant::now());
    assert!(remote.songs.stars.is_empty(), "the list has it now");
    assert_eq!(remote.songs.row(0).expect("a row").folders, [1]);
}

#[test]
fn a_star_refused_goes_at_once() {
    let (fed, mut remote) = fed_remote(3);
    remote.poll(Instant::now());
    answer_pages(&fed, fed.sent(), 3, &[], 1);
    remote.poll(Instant::now());
    remote.file_star(&key(2), 0);
    assert_eq!(remote.songs.row(2).expect("a row").folders, [0]);
    let sent = fed.sent();
    fed.hear(Heard::Answer {
        request: sent[0].clone(),
        result: Err(Failure::Away),
    });
    remote.poll(Instant::now());
    assert!(remote.songs.row(2).expect("a row").folders.is_empty());
}

#[test]
fn the_library_event_asks_again_for_the_pages_in_view_keeping_the_place() {
    let (fed, mut remote) = fed_remote(250);
    remote.poll(Instant::now());
    answer_pages(&fed, fed.sent(), 250, &[], 1);
    remote.poll(Instant::now());
    remote.songs.grid.set((4, 5));
    remote.songs.scroll_by(30);
    remote.poll(Instant::now());
    answer_pages(&fed, fed.sent(), 250, &[], 1);
    remote.poll(Instant::now());
    assert_eq!(remote.songs.first, 120);

    fed.hear(Heard::Event(Event::Library {
        version: 2,
        library: library(250, &[&key(7)]),
    }));
    remote.poll(Instant::now());
    assert_eq!(fed.paths(), ["/songs?filter=all&offset=100&limit=100"]);
    assert_eq!(remote.songs.first, 120, "the place kept");
    assert!(
        remote.songs.row(120).is_some(),
        "shown until it comes again"
    );
    assert!(
        remote.songs.row(0).is_none(),
        "a page out of view forgotten"
    );
}

#[test]
fn a_page_answered_for_an_older_search_is_dropped() {
    let (fed, mut remote) = fed_remote(250);
    remote.poll(Instant::now());
    let first = fed.sent();
    remote.set_search("x".into());
    remote.poll(Instant::now());
    let second = fed.sent();
    answer_pages(&fed, first, 250, &[], 1);
    remote.poll(Instant::now());
    assert_eq!(remote.songs.list.total, None, "the old search's page");
    answer_pages(&fed, second, 3, &[], 1);
    remote.poll(Instant::now());
    assert_eq!(remote.songs.list.total, Some(3));
}

/// Polls `remote` until `done` holds of it.
fn until(remote: &mut Remote, what: &str, done: impl Fn(&Remote) -> bool) {
    let start = Instant::now();
    while !done(remote) {
        assert!(start.elapsed() < PATIENCE, "never: {what}");
        remote.poll(Instant::now());
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn against_the_app_the_list_searches_stars_and_opens() {
    let machine = Arc::new(TestMachine::default());
    let server = pm_api::testing::serve(&machine).expect("served");
    let target = RemoteTarget {
        host: "127.0.0.1".into(),
        port: server.port(),
        code: String::new(),
    };
    let api = super::super::client::Api::new(target.base(), "");
    let mut remote = Remote::over(target, Box::new(Client::start(api)));
    until(&mut remote, "the songs", Remote::settled);
    assert_eq!(remote.songs.list.total, Some(3));
    assert_eq!(remote.songs.packages.len(), 1);
    assert_eq!(remote.songs.languages.len(), 2);
    // Für Elise is in Favorites already.
    assert_eq!(remote.songs.row(0).expect("a row").folders, [0]);

    remote.search_songs("gymno");
    until(&mut remote, "searched", Remote::settled);
    assert_eq!(remote.songs.list.total, Some(1));
    let gymnopedie = remote.songs.row(0).expect("a row");
    assert_eq!(gymnopedie.title, "Gymnopédie No. 1");

    remote.file_star(&gymnopedie.key, 1);
    until(&mut remote, "starred", |r| {
        r.settled() && r.songs.stars.is_empty()
    });
    assert_eq!(remote.songs.row(0).expect("a row").folders, [1]);
    let held = machine.held.lock().unwrap_or_else(PoisonError::into_inner);
    assert_eq!(held.folders[1].1, std::slice::from_ref(&gymnopedie.key));
    drop(held);

    assert!(remote.songs_key(Keycode::Return, Mod::NOMOD));
    assert!(remote.copy().on_song());
    until(&mut remote, "opened", |r| r.copy().pending() == 0);
    let held = machine.held.lock().unwrap_or_else(PoisonError::into_inner);
    assert_eq!(held.opened, std::slice::from_ref(&gymnopedie.key));
}
