//! The pages and actions, driven through the router with no audio device over a synthetic corpus:
//! opened, scanned, browsed, filtered, rated, filed, packaged and built.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use midly::num::{u4, u7, u15, u28};
use midly::{Format, Header, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
use pm_package_builder::{Player, State, router};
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

fn song(notes: u8, base: u8) -> Vec<u8> {
    let mut tracks = Vec::new();
    for (channel, program) in [(0u8, 0u8), (1, 48)] {
        let mut track = vec![midi(
            channel,
            0,
            MidiMessage::ProgramChange {
                program: u7::new(program),
            },
        )];
        for i in 0..notes {
            let key = u7::new(base + channel * 12 + i % 12);
            track.push(midi(
                channel,
                0,
                MidiMessage::NoteOn {
                    key,
                    vel: u7::new(90),
                },
            ));
            track.push(midi(
                channel,
                240,
                MidiMessage::NoteOff {
                    key,
                    vel: u7::new(0),
                },
            ));
        }
        tracks.push(track);
    }
    let smf = Smf {
        header: Header::new(Format::Parallel, Timing::Metrical(u15::new(480))),
        tracks,
    };
    let mut out = Vec::new();
    smf.write_std(&mut out).expect("write");
    out
}

fn corpus(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pm-builder-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("Rock")).unwrap();
    std::fs::write(dir.join("Queen - Bohemian Rhapsody.mid"), song(60, 48)).unwrap();
    std::fs::write(dir.join("Rock/Another One.kar"), song(40, 55)).unwrap();
    std::fs::write(dir.join("Rock/broken.mid"), b"not midi").unwrap();
    dir
}

struct Tool {
    app: Router,
    state: Arc<State>,
}

impl Tool {
    fn new() -> Self {
        let state = State::new(Player::none("no audio in tests"));
        // A test opens folders nobody chose: the person's recent list and language stay alone.
        state.remember_nothing();
        Self {
            app: router(Arc::clone(&state)),
            state,
        }
    }

    async fn send(&self, request: Request<Body>) -> (StatusCode, String, axum::http::HeaderMap) {
        let response = self.app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        (
            status,
            String::from_utf8_lossy(&bytes).into_owned(),
            headers,
        )
    }

    async fn get(&self, uri: &str) -> (StatusCode, String) {
        let (status, body, _) = self.get_with_headers(uri).await;
        (status, body)
    }

    async fn get_with_headers(&self, uri: &str) -> (StatusCode, String, axum::http::HeaderMap) {
        self.send(
            Request::get(uri)
                .header("host", "127.0.0.1:1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
    }

    async fn post(&self, uri: &str, form: &str) -> (StatusCode, String, axum::http::HeaderMap) {
        self.send(
            Request::post(uri)
                .header("host", "127.0.0.1:1")
                .header("hx-request", "true")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from(form.to_owned()))
                .unwrap(),
        )
        .await
    }

    async fn scan(&self) {
        let (status, body, _) = self.post("/scan", "").await;
        assert_eq!(status, StatusCode::OK, "{body}");
        for _ in 0..200 {
            if !self.state.scanning() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("the scan did not finish");
    }
}

fn enc(path: &Path) -> String {
    path.display()
        .to_string()
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// The first song id in a page of rows.
fn first_id(body: &str) -> String {
    let at = body.find("id=\"row-").expect("a row") + 8;
    body[at..at + 64].to_owned()
}

#[tokio::test]
async fn a_folder_is_curated_through_the_pages() {
    let root = corpus("flow");
    let tool = Tool::new();

    // Nothing open: everything goes to the Open page.
    let (status, _) = tool.get("/songs").await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let (status, body) = tool.get("/open").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Browse this computer"));
    let (status, body) = tool.get(&format!("/open/list?at={}", enc(&root))).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Rock") && body.contains("Start curating this folder"));

    // Opening a folder never curated asks; creating makes its database.
    let (_, body, _) = tool
        .post("/open/open", &format!("path={}", enc(&root)))
        .await;
    assert!(body.contains("message error"), "{body}");
    let (_, _, headers) = tool
        .post("/open/open", &format!("path={}&create=1", enc(&root)))
        .await;
    assert_eq!(headers["hx-redirect"], "/songs");
    assert!(root.join("pm-package-builder.pmbuild").is_file());

    tool.scan().await;
    let (status, body) = tool.get("/scan").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Files that could not be read"), "{body}");
    assert!(body.contains("2 songs"));

    // The list, filtered.
    let (status, body) = tool.get("/songs").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Bohemian Rhapsody") && body.contains("Another One"));
    let (_, rows) = tool.get("/songs/rows?q=bohem").await;
    assert!(rows.contains("Bohemian Rhapsody") && !rows.contains("Another One"));
    assert!(
        rows.contains("words: bohem"),
        "the chips say what narrows it"
    );
    let id = first_id(&rows);
    let (_, page) = tool.get("/songs?q=bohem").await;
    assert_eq!(
        page.matches("id=\"filter-chips\"").count(),
        1,
        "the full page draws the chips once, not again under the rows"
    );

    // Row actions.
    let (status, row, _) = tool
        .post(&format!("/songs/{id}/user-score"), "score=9")
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(row.contains("<option value=\"9\" selected"), "{row}");
    let (_, row, _) = tool
        .post(
            &format!("/songs/{id}/rename"),
            "title=Bo+Rhap&row_artist=Queen",
        )
        .await;
    assert!(row.contains("Bo Rhap") && row.contains("edited"));
    let (_, row, _) = tool
        .post(&format!("/songs/{id}/favorites/new"), "name=Piano")
        .await;
    assert!(row.contains("&#9733; Piano"), "{row}");
    let (_, row) = tool.get(&format!("/songs/{id}/row?editing=1")).await;
    assert!(row.contains("name=\"row_artist\""));
    let (status, page) = tool.get(&format!("/songs/{id}")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        page.contains("Suggested parts") && page.contains("Curator&#x27;s rating")
            || page.contains("Curator")
    );
    // The words are scored apart: no words here, and the suitability is not moved by it.
    assert!(
        page.contains("Lyrics suitability") && page.contains("no_lyrics"),
        "{page}"
    );
    // No words, so nothing ties a channel to the singing: no sung line is claimed.
    assert!(
        page.contains("Sung line:") && page.contains("none claimed:") && !page.contains('⟦'),
        "{page}"
    );
    // The pushed URL and the Songs tab carry the page shown: an offset past the end is the last page.
    let (_, _, headers) = tool
        .get_with_headers("/songs/rows?q=bohem&offset=500")
        .await;
    assert_eq!(headers["hx-push-url"], "/songs?q=bohem");
    let (_, page) = tool.get("/favorites").await;
    assert!(page.contains("href=\"/songs?q=bohem\""), "{page}");
    let (_, rows) = tool.get("/songs/rows?lyrics_suitability=0-4").await;
    assert!(rows.contains("lyrics suitability: 0-4"), "{rows}");

    // Test play with no audio device says why.
    let (_, said, _) = tool.post(&format!("/songs/{id}/play"), "").await;
    assert!(said.contains("Cannot play it: no audio in tests"), "{said}");

    // Bulk: a write over a filter asks first.
    let (_, ask, _) = tool
        .post(
            "/songs/tag-bulk",
            "scope=matching&tag_action=add&set_tag=slow",
        )
        .await;
    assert!(ask.contains("Tag 2 songs with slow?"), "{ask}");
    let (_, done, headers) = tool
        .post(
            "/songs/tag-bulk",
            "scope=matching&tag_action=add&set_tag=slow&confirmed=1",
        )
        .await;
    assert!(done.contains("Tagged 2 songs"), "{done}");
    assert_eq!(headers["hx-trigger"], "rows-changed");
    let (_, rows) = tool.get("/songs/rows?tags=slow").await;
    assert!(
        rows.contains("2 of 2") || rows.contains("1–2 of 2"),
        "{rows}"
    );

    // Favorites and a package from them, built.
    let (_, body) = tool.get("/favorites").await;
    assert!(body.contains("Piano"));
    let (_, _, headers) = tool
        .post("/packages", "name=Book&version=1&start_number=1")
        .await;
    assert_eq!(headers["hx-redirect"], "/packages/book");
    let (_, body) = tool.get("/packages/book").await;
    assert!(body.contains("Also source from"));
    let favorite = body
        .split("<option value=\"")
        .nth(1)
        .and_then(|s| s.split('"').next())
        .unwrap()
        .to_owned();
    // The panel comes back out of band rather than the page reloading, which would land on the
    // Songs tab and lose the place of somebody adding one list after another.
    let (_, added, headers) = tool
        .post(
            "/packages/book/sources/add",
            &format!("favorite={favorite}"),
        )
        .await;
    assert!(added.contains("Now sourced from"), "{added}");
    assert!(
        added.contains(r#"id="package-sourcing" class="panel" hx-swap-oob="true""#),
        "{added}"
    );
    assert!(!headers.contains_key("hx-redirect") && !headers.contains_key("hx-refresh"));
    let (_, synced, _) = tool.post("/packages/book/sync", "").await;
    assert!(synced.contains("Added 1 song"), "{synced}");
    let out = root.join("_pmout").join("book.pmpkg");
    let (_, built, _) = tool
        .post("/packages/book/build", &format!("file={}", enc(&out)))
        .await;
    assert!(built.contains("Built Book with 1 song"), "{built}");
    assert_eq!(pm_pkg::Package::open(&out).unwrap().manifest.songs.len(), 1);

    // The other pages draw.
    for page in [
        "/lyrics",
        "/folders",
        "/folders?path=Rock%2F&sort=-songs",
        "/duplicates",
        "/settings",
        "/packages",
    ] {
        let (status, body) = tool.get(page).await;
        assert_eq!(status, StatusCode::OK, "{page}: {body}");
    }
    let (_, saved, _) = tool
        .post("/settings", "publisher=Me&default_tags=beginner")
        .await;
    assert!(saved.contains("Saved"));
    let (_, body) = tool.get("/songs").await;
    assert!(
        body.contains("<option value=\"beginner\">"),
        "a suggested tag is offered"
    );

    // The pages speak the browser's language until one is chosen, and fragments speak it too.
    let (_, portuguese, _) = tool
        .send(
            Request::get("/songs")
                .header("host", "127.0.0.1:1")
                .header("accept-language", "pt-BR,pt;q=0.9,en;q=0.5")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
    assert!(portuguese.contains("lang=\"pt-BR\""), "{portuguese}");
    assert!(
        !portuguese.contains('⟦'),
        "a key with no message: {portuguese}"
    );
    assert!(!portuguese.contains(">Songs<"), "the nav is translated");
    let (_, english) = tool.get("/songs").await;
    assert!(english.contains(">Songs<") && !english.contains('⟦'));
    // Chosen on Settings, a language wins over the browser's.
    let (status, _, headers) = tool.post("/settings/locale", "locale=pt-BR").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers["hx-refresh"], "true");
    let (_, chosen) = tool.get("/scan").await;
    assert!(chosen.contains("lang=\"pt-BR\""), "{chosen}");
    tool.post("/settings/locale", "locale=en").await;

    // Static files, and the guards.
    let (status, css) = tool.get("/static/style.css").await;
    assert_eq!(status, StatusCode::OK);
    assert!(css.contains("color-scheme"));
    let (status, _, _) = tool
        .send(
            Request::get("/songs")
                .header("host", "evil.example:80")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _, _) = tool
        .send(
            Request::post("/quit")
                .header("host", "127.0.0.1:1")
                .header("sec-fetch-site", "cross-site")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    tool.state.close();
    let _ = std::fs::remove_dir_all(&root);
}

#[tokio::test]
async fn the_play_button_sends_a_song_to_the_pianomachine_app_when_settings_say_so() {
    let root = corpus("app");
    let tool = Tool::new();
    let (_, _, headers) = tool
        .post("/open/open", &format!("path={}&create=1", enc(&root)))
        .await;
    assert_eq!(headers["hx-redirect"], "/songs");
    tool.scan().await;
    let (_, rows) = tool.get("/songs/rows?q=bohem").await;
    let id = first_id(&rows);

    // By default the button plays here, and the header says so.
    let (_, page) = tool.get("/settings").await;
    assert!(page.contains("▶ here"), "{page}");

    // The app, in memory, on a port of its own.
    let machine = Arc::new(pm_api::testing::TestMachine::default());
    let server = pm_api::testing::serve(&machine).expect("app");
    let port = server.port();
    let (status, said, headers) = tool
        .post("/settings/play", &format!("play_on=app&app_port={port}"))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers["hx-refresh"], "true");
    assert!(said.contains("Saved"), "{said}");
    let (_, page) = tool.get("/settings").await;
    assert!(
        page.contains("▶ PianoMachine") && page.contains(&port.to_string()),
        "{page}"
    );

    let (_, said, _) = tool.post(&format!("/songs/{id}/play"), "").await;
    assert!(said.contains("on PianoMachine at"), "{said}");
    {
        let played = machine.played.lock().unwrap();
        assert_eq!(played.len(), 1);
        let (bytes, entry) = &played[0];
        assert!(bytes.starts_with(b"MThd"));
        assert!(entry.title.contains("Bohemian"), "{}", entry.title);
        assert!(!entry.parts.is_empty(), "the suggested parts go with it");
    }
    // The song sent stays lit, as KaraokeMachine's does, and its ▶ sends it again.
    let (_, page) = tool.get(&format!("/songs/{id}")).await;
    assert!(
        page.contains(r#"class="primary""#) && page.contains("press to play it again"),
        "{page}"
    );

    // With the app gone, the button says so, and plays nothing here.
    drop(server);
    let (_, said, _) = tool.post(&format!("/songs/{id}/play"), "").await;
    assert!(said.contains("is not answering"), "{said}");
    assert!(tool.state.playing().is_none());

    tool.state.close();
    let _ = std::fs::remove_dir_all(&root);
}

/// Every tab on the song page has the four parts a tab is made of, and they agree about its name:
/// a radio, a label pointing at it, a pane, and a stylesheet arm showing the pane. A pane is
/// `display: none` until its arm shows it, so a name that agrees in three of the four is a tab
/// that takes the click and shows nothing. Every radio also comes before every pane, because the
/// arms are `:checked ~ .pane`, and `~` only reaches forward.
#[tokio::test]
async fn every_song_page_tab_has_a_radio_a_label_a_pane_and_a_rule() {
    let root = corpus("song-tabs");
    let tool = Tool::new();
    tool.post("/open/open", &format!("path={}&create=1", enc(&root)))
        .await;
    tool.scan().await;
    let (_, rows) = tool.get("/songs/rows?q=bohem").await;
    let id = first_id(&rows);
    let (status, html) = tool.get(&format!("/songs/{id}")).await;
    assert_eq!(status, StatusCode::OK);
    let (_, style) = tool.get("/static/style.css").await;
    let (_, parts) = tool.get("/static/parts.css").await;
    let css = format!("{style}\n{parts}");
    for tab in ["details", "parts", "files", "filing", "lyrics"] {
        assert!(
            html.contains(&format!(r#"id="song-tab-{tab}""#)),
            "no radio for {tab}"
        );
        assert!(
            html.contains(&format!(r#"for="song-tab-{tab}""#)),
            "no label for {tab}"
        );
        assert!(
            html.contains(&format!(r#"class="pane {tab}""#)),
            "no pane for {tab}"
        );
        assert!(
            css.contains(&format!("#song-tab-{tab}:checked ~ .pane.{tab}")),
            "nothing shows the {tab} pane"
        );
        assert!(
            css.contains(&format!(
                r#"#song-tab-{tab}:checked ~ .tabstrip label[for="song-tab-{tab}"]"#
            )),
            "the {tab} tab is not underlined when open"
        );
        assert!(
            css.contains(&format!(
                r#"#song-tab-{tab}:focus-visible ~ .tabstrip label[for="song-tab-{tab}"]"#
            )),
            "the {tab} tab takes no focus ring"
        );
    }
    let last_radio = html.rfind(r#"name="song-tab""#).expect("a radio");
    let first_pane = html.find(r#"class="pane "#).expect("a pane");
    assert!(
        last_radio < first_pane,
        "a pane before a radio is one nothing can show"
    );
    // The message every tab's buttons answer into sits outside the panes, so it shows from any.
    assert!(html.find(r#"id="action-result""#).expect("the message") < first_pane);

    tool.state.close();
    let _ = std::fs::remove_dir_all(&root);
}

#[tokio::test]
async fn a_songs_parts_are_edited_on_a_page_of_their_own_that_sends_them_to_the_app() {
    let root = corpus("parts-page");
    let tool = Tool::new();
    tool.post("/open/open", &format!("path={}&create=1", enc(&root)))
        .await;
    tool.scan().await;
    let (_, rows) = tool.get("/songs/rows?q=bohem").await;
    let id = first_id(&rows);
    let parts_href = format!("/songs/{id}/parts");
    assert!(rows.contains(&format!("href=\"{parts_href}\"")), "{rows}");

    // The song page shows the settings and leads to the parts page; it edits nothing there.
    let (_, page) = tool.get(&format!("/songs/{id}")).await;
    assert!(
        page.contains("id=\"parts-summary\"")
            && page.contains(&format!("href=\"{parts_href}\""))
            && !page.contains("id=\"parts-panel\"")
            && !page.contains(&format!("hx-post=\"{parts_href}\"")),
        "{page}"
    );

    let (status, page) = tool.get(&parts_href).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        page.contains("id=\"parts-panel\"")
            && page.contains("id=\"score-panel\"")
            && page.contains(&format!("hx-post=\"/songs/{id}/send\"")),
        "{page}"
    );

    // An edit made there shows on the song page.
    tool.post(&format!("/songs/{id}/transpose"), "semitones=3")
        .await;
    let (_, page) = tool.get(&format!("/songs/{id}")).await;
    assert!(page.contains("+3 semitones"), "{page}");

    // Settings say ▶ plays here, yet the page sends to the app, with the edit.
    let machine = Arc::new(pm_api::testing::TestMachine::default());
    let server = pm_api::testing::serve(&machine).expect("app");
    tool.post(
        "/settings/play",
        &format!("play_on=here&app_port={}", server.port()),
    )
    .await;
    let (_, said, _) = tool.post(&format!("/songs/{id}/send"), "").await;
    assert!(said.contains("on PianoMachine at"), "{said}");
    assert!(
        !said.contains("id=\"play-"),
        "no ▶ stands for the app: {said}"
    );
    {
        let played = machine.played.lock().unwrap();
        assert_eq!(played.len(), 1);
        assert_eq!(played[0].1.default_transpose, 3);
    }

    drop(server);
    tool.state.close();
    let _ = std::fs::remove_dir_all(&root);
}

/// One channel that bends up and back, the way back squeezed into one tick in an order that ends
/// a quarter of the way up, then plays two notes on that bend.
fn stranded_bend_song() -> Vec<u8> {
    let bend = |delta: u32, offset: i16| {
        midi(
            0,
            delta,
            MidiMessage::PitchBend {
                bend: midly::PitchBend::from_int(offset),
            },
        )
    };
    let mut track = vec![
        bend(0, 2144),
        bend(10, 8191),
        bend(10, 5536),
        bend(10, 3520),
        bend(0, 576),
        bend(0, 0),
        bend(0, 1792),
    ];
    let mut delta = 960;
    for key in [60u8, 62] {
        track.push(midi(
            0,
            delta,
            MidiMessage::NoteOn {
                key: u7::new(key),
                vel: u7::new(90),
            },
        ));
        track.push(midi(
            0,
            240,
            MidiMessage::NoteOff {
                key: u7::new(key),
                vel: u7::new(0),
            },
        ));
        delta = 720;
    }
    let smf = Smf {
        header: Header::new(Format::SingleTrack, Timing::Metrical(u15::new(480))),
        tracks: vec![track],
    };
    let mut out = Vec::new();
    smf.write_std(&mut out).expect("write");
    out
}

#[tokio::test]
async fn a_bend_left_off_center_is_suggested_on_the_parts_page_and_added_with_a_click() {
    let dir = std::env::temp_dir().join(format!("pm-builder-bend-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Sharp Ending.mid"), stranded_bend_song()).unwrap();
    let tool = Tool::new();
    tool.post("/open/open", &format!("path={}&create=1", enc(&dir)))
        .await;
    tool.scan().await;
    let (_, rows) = tool.get("/songs/rows?q=sharp").await;
    let id = first_id(&rows);
    let parts_href = format!("/songs/{id}/parts");

    // The song page names it too, with the way to the page that adds it.
    let offered = "Channel 1 has a bend left off center recentered";
    let (_, summary) = tool.get(&format!("/songs/{id}")).await;
    assert!(
        summary.contains(&format!("Suggested: {offered}"))
            && summary.contains(&format!(
                "<a href=\"{parts_href}\">add it in Edit the parts</a>"
            )),
        "{summary}"
    );

    // Offered, not applied: no fix is in force yet.
    let (_, page) = tool.get(&parts_href).await;
    let field = "name=\"fix\" value=\"";
    let suggestion = page
        .find(field)
        .map(|at| &page[at + field.len()..])
        .and_then(|rest| rest.split('"').next())
        .expect("a suggested fix")
        .replace("&quot;", "\"")
        .replace("&#34;", "\"");
    assert!(
        page.contains(offered) && page.contains("Suggested:") && suggestion.contains("channel"),
        "{page}"
    );

    // A click adds it, and it is offered no more.
    let form = format!("op=add_json&fix={}", enc(Path::new(&suggestion)));
    let (status, panel, _) = tool.post(&format!("/songs/{id}/fixes"), &form).await;
    assert_eq!(status, StatusCode::OK, "{panel}");
    assert!(
        panel.contains(offered) && !panel.contains("Suggested:"),
        "{panel}"
    );
    let (_, summary) = tool.get(&format!("/songs/{id}")).await;
    assert!(
        summary.contains(offered) && !summary.contains("Suggested:"),
        "{summary}"
    );

    tool.state.close();
    let _ = std::fs::remove_dir_all(&dir);
}

/// A song library, `pm-library`, on a free port, seen from the home network, so its code is asked
/// as a library in another room asks it; removed with its folder when dropped.
struct ScratchLibrary {
    dir: PathBuf,
    library: pm_library::Library,
    server: Option<pm_api::Server>,
}

impl ScratchLibrary {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("pm-builder-library-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let library = pm_library::Library::open(pm_library::Dirs::at(dir.join("library")), "9.9.9")
            .expect("the library opens");
        let server = library
            .serve_seen_from(&pm_api::testing::Peer::new([192, 168, 1, 23]))
            .expect("the library serves");
        Self {
            dir,
            library,
            server: Some(server),
        }
    }

    fn port(&self) -> u16 {
        self.server.as_ref().expect("serving").port()
    }

    fn code(&self) -> String {
        self.library.host().settings().code
    }

    fn id(&self) -> String {
        self.library.host().settings().id
    }

    /// A six-digit code that is not this library's.
    fn wrong_code(&self) -> String {
        if self.code() == "000000" {
            "111111".to_owned()
        } else {
            "000000".to_owned()
        }
    }
}

impl Drop for ScratchLibrary {
    fn drop(&mut self) {
        drop(self.server.take());
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[tokio::test]
async fn a_package_is_sent_to_the_song_library_chosen_in_settings() {
    let root = corpus("library");
    let tool = Tool::new();
    tool.post("/open/open", &format!("path={}&create=1", enc(&root)))
        .await;
    tool.scan().await;
    let (_, rows) = tool.get("/songs/rows?q=bohem").await;
    let id = first_id(&rows);
    tool.post("/packages", "name=Book&version=1&start_number=1")
        .await;
    let (_, added, _) = tool
        .post("/packages/add", &format!("song_id={id}&package_id=book"))
        .await;
    assert!(added.contains("Added 1 song"), "{added}");
    let out = root.join("_pmout").join("book.pmpkg");

    // No library chosen: the page says where to choose one, and offers no Send.
    let (_, page) = tool.get("/packages/book").await;
    assert!(
        page.contains("To send packages to a song library") && !page.contains("/send"),
        "{page}"
    );
    let (_, sent, _) = tool
        .post("/packages/book/send", &format!("file={}", enc(&out)))
        .await;
    assert!(sent.contains("Choose a song library in Settings"), "{sent}");
    let (_, page) = tool.get("/settings").await;
    assert!(
        page.contains("id=\"library-panel\"") && page.contains("sent to no song library yet"),
        "{page}"
    );
    // The list of libraries found is inside the panel's form, and swaps itself, not the panel.
    let found = &page[page.find("id=\"libraries-found\"").expect("the list")..];
    assert!(
        found[..found.find('>').unwrap()].contains("hx-target=\"this\""),
        "{found}"
    );

    // An app is not a library, and is not taken for one.
    let machine = Arc::new(pm_api::testing::TestMachine::default());
    let app = pm_api::testing::serve(&machine).expect("app");
    let (_, refused, _) = tool
        .post(
            "/settings/library",
            &format!("address=127.0.0.1:{}&code=482913", app.port()),
        )
        .await;
    assert!(
        refused.contains("is a PianoMachine app, not a song library"),
        "{refused}"
    );
    drop(app);

    // A library refuses a wrong code; nothing is kept, and the code box is asked for again.
    let library = ScratchLibrary::new("send");
    let port = library.port();
    let (_, refused, _) = tool
        .post(
            "/settings/library",
            &format!("address=127.0.0.1:{port}&code={}", library.wrong_code()),
        )
        .await;
    assert!(
        refused.contains("refused the code") && refused.contains("autofocus"),
        "{refused}"
    );
    assert!(
        refused.contains("sent to no song library yet"),
        "nothing kept: {refused}"
    );

    // Picked from the list, it must answer with the id it was found under.
    let (_, refused, _) = tool
        .post(
            "/settings/library",
            &format!(
                "found=http://127.0.0.1:{port}&found_id=fedcba9876543210&code={}",
                library.code()
            ),
        )
        .await;
    assert!(
        refused.contains("Another song library answers"),
        "{refused}"
    );
    let (_, chosen, _) = tool
        .post(
            "/settings/library",
            &format!(
                "found=http://127.0.0.1:{port}&found_id={}&code={}",
                library.id(),
                library.code()
            ),
        )
        .await;
    assert!(
        chosen.contains("Packages will be sent to") && chosen.contains(&format!(":{port}")),
        "{chosen}"
    );
    let (_, page) = tool.get("/settings").await;
    assert!(page.contains("page sends it to"), "{page}");

    // Send builds the package and the library takes it.
    let (_, page) = tool.get("/packages/book").await;
    assert!(
        page.contains("/packages/book/send") && page.contains("Send to "),
        "{page}"
    );
    let (_, sent, _) = tool
        .post("/packages/book/send", &format!("file={}", enc(&out)))
        .await;
    assert!(
        sent.contains("message ok") && sent.contains("sent it to"),
        "{sent}"
    );
    assert!(out.is_file(), "built first");
    assert_eq!(
        library.library.host().counts(),
        (1, 1),
        "one package, one song"
    );

    // A code the library no longer takes is said plainly, with where to type it again.
    let mut kept = tool.state.chosen_library().expect("chosen");
    kept.code = library.wrong_code();
    tool.state
        .with_db(|db| pm_curation::chosen::save(db, &kept))
        .expect("kept");
    let (_, refused, _) = tool
        .post("/packages/book/send", &format!("file={}", enc(&out)))
        .await;
    assert!(
        refused.contains("refused the code") && refused.contains("again in Settings"),
        "{refused}"
    );

    // A password chosen on the library's page is given where its code was.
    library
        .library
        .host()
        .change(|s| s.choose_password("Fur;Elise"))
        .expect("kept");
    library
        .server
        .as_ref()
        .expect("serving")
        .set_code("Fur;Elise", true);
    let (_, chosen, _) = tool
        .post(
            "/settings/library",
            &format!(
                "address=127.0.0.1:{port}&code={}",
                enc(Path::new("Fur;Elise"))
            ),
        )
        .await;
    assert!(chosen.contains("Packages will be sent to"), "{chosen}");
    let (_, sent, _) = tool
        .post("/packages/book/send", &format!("file={}", enc(&out)))
        .await;
    assert!(sent.contains("message ok"), "{sent}");

    // Forgotten, packages go nowhere.
    let (_, forgot, _) = tool.post("/settings/library/forget", "").await;
    assert!(forgot.contains("sent to no song library now"), "{forgot}");
    assert!(tool.state.chosen_library().is_none());

    tool.state.close();
    drop(library);
    let _ = std::fs::remove_dir_all(&root);
}
