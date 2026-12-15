//! The server: the shared state, the routes, the static files and the two guards.
//!
//! KaraokeMachine's `km-package-builder::server`, cut to PianoMachine: one folder is open at a time,
//! through one connection on its `.pmbuild`; a scan opens its own. Routes keep KaraokeMachine's
//! paths. The server answers only on the loopback address, refuses a request whose `Host` is not
//! the loopback (a page elsewhere cannot reach it through a DNS name rebound to it), and refuses a
//! write from another origin.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use axum::Router;
use axum::extract::Request;
use axum::http::{StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use pm_curation::db::{Db, DbError};
use pm_curation::scan::Progress;
use sm_locale::{Catalog, Locale};
use tokio::sync::Notify;

use crate::handlers;
use crate::play::Player;
use crate::song_parts;
use crate::views::Chrome;

const PARTS_CSS: &str = include_str!("../static/parts.css");
const PARTS_JS: &str = include_str!("../static/parts.js");
const ICON_PNG: &[u8] = include_bytes!("../icon/pm-package-builder-256.png");

/// Shared by every request.
pub struct State {
    /// The folder open, through its database.
    open: Mutex<Option<Db>>,
    /// The scan running or last run.
    scan: Mutex<Option<Arc<Progress>>>,
    /// Test play.
    pub player: Player,
    /// The song test play last started, while it plays.
    playing: Mutex<Option<String>>,
    /// The song loaded in test play, playing or not: the one an edit of its parts reloads.
    loaded: Mutex<Option<String>>,
    /// Whether the pages are in the Builder's own window.
    windowed: AtomicBool,
    /// Whether this run reads and writes what it remembers for the person: the recent folders and
    /// the language chosen.
    remembers: AtomicBool,
    /// Rung by Quit.
    quit: Notify,
    /// The filter the Songs tab goes back to.
    songs_href: Mutex<String>,
    /// The language chosen for the pages; `None` follows the browser.
    locale: Mutex<Option<Locale>>,
    /// The song libraries on the home network, looked for from the first time something needs
    /// them: the Settings page's list, or a Send whose library is not where it was. Never from
    /// [`State::new`], so a test that does not ask opens no socket.
    libraries: Mutex<Option<pm_api::discover::Finder>>,
}

tokio::task_local! {
    /// The language the request being answered speaks, set by [`speak`] around every route.
    static LOCALE: Locale;
}

/// The language this request speaks: English outside a request (a log, a test calling a helper).
pub fn locale() -> Locale {
    LOCALE.try_with(|l| *l).unwrap_or_default()
}

/// The catalog this request speaks.
pub fn words() -> &'static Catalog {
    pm_curation::words::messages(locale())
}

/// Puts the request's language in reach of everything that answers it: the one chosen on the
/// Settings page, else the browser's `Accept-Language`, else English.
///
/// **A task-local rather than a parameter**, for the reason `sm_locale::filters` keeps the catalog
/// in askama's values store: every page, fragment and refusal speaks it, and threading it through
/// each handler would be a lot of edits to say one thing.
async fn speak(
    axum::extract::State(state): axum::extract::State<Arc<State>>,
    request: Request,
    next: Next,
) -> Response {
    let header = request
        .headers()
        .get(header::ACCEPT_LANGUAGE)
        .and_then(|v| v.to_str().ok());
    let locale = state
        .chosen_locale()
        .or_else(|| header.and_then(sm_locale::negotiate))
        .unwrap_or_default();
    LOCALE.scope(locale, next.run(request)).await
}

/// Locks, carrying on past a panic in another request: the data is a database handle, not
/// something a half-done request can leave inconsistent.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl State {
    /// The state, with nothing open.
    pub fn new(player: Player) -> Arc<Self> {
        Arc::new(Self {
            open: Mutex::new(None),
            scan: Mutex::new(None),
            player,
            playing: Mutex::new(None),
            loaded: Mutex::new(None),
            windowed: AtomicBool::new(false),
            remembers: AtomicBool::new(true),
            quit: Notify::new(),
            songs_href: Mutex::new("/songs".to_owned()),
            locale: Mutex::new(pm_curation::recent::locale()),
            libraries: Mutex::new(None),
        })
    }

    /// Opens the folder at `root` (or the folder of a `.pmbuild` given), creating its database when
    /// `create` is set, after closing the one open. Remembers it among the recent folders.
    pub fn open_folder(&self, given: &Path, create: bool) -> Result<PathBuf, String> {
        if self.scanning() {
            return Err(words().msg("open-scanning").into_owned());
        }
        let root = pm_curation::workspace::root_of(given);
        let root = std::path::absolute(&root).unwrap_or(root);
        self.close();
        let db = Db::open(&root, create).map_err(|e| e.said(words()))?;
        tracing::info!("opened {}", root.display());
        if self.remembers.load(Ordering::Relaxed) {
            pm_curation::recent::remember(&root);
        }
        *lock(&self.open) = Some(db);
        Ok(root)
    }

    /// Closes the folder open, if any.
    pub fn close(&self) {
        *lock(&self.open) = None;
        *lock(&self.scan) = None;
        *lock(&self.songs_href) = "/songs".to_owned();
        let _ = self.player.pause();
        *lock(&self.playing) = None;
        *lock(&self.loaded) = None;
    }

    /// The root folder open.
    pub fn root(&self) -> Option<PathBuf> {
        lock(&self.open).as_ref().map(|db| db.root().to_owned())
    }

    /// Runs `f` on the open database.
    pub fn with_db<T>(&self, f: impl FnOnce(&Db) -> Result<T, DbError>) -> Result<T, Refusal> {
        let open = lock(&self.open);
        let db = open.as_ref().ok_or_else(Refusal::no_folder)?;
        f(db).map_err(Refusal::from)
    }

    /// Whether a scan is running.
    pub fn scanning(&self) -> bool {
        lock(&self.scan).as_ref().is_some_and(|p| p.running())
    }

    /// The scan running or last run.
    pub fn scan(&self) -> Option<Arc<Progress>> {
        lock(&self.scan).clone()
    }

    /// Starts a scan of the open folder, unless one is running.
    pub fn start_scan(&self, force: bool) -> Result<Arc<Progress>, Refusal> {
        let root = self.root().ok_or_else(Refusal::no_folder)?;
        let mut scan = lock(&self.scan);
        if let Some(running) = scan.as_ref().filter(|p| p.running()) {
            return Ok(Arc::clone(running));
        }
        let progress = Arc::new(Progress::default());
        *scan = Some(Arc::clone(&progress));
        let running = Arc::clone(&progress);
        std::thread::Builder::new()
            .name("scan".to_owned())
            .spawn(move || pm_curation::scan::run(&root, force, &running))
            .map_err(|e| Refusal::new(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        Ok(progress)
    }

    /// The song test play last started, while it plays.
    pub fn playing(&self) -> Option<String> {
        let (_, plays) = self.player.status();
        let mut playing = lock(&self.playing);
        if !plays {
            *playing = None;
        }
        playing.clone()
    }

    /// Records the song test play started, or `None` when it stopped; answers the one before.
    pub fn set_playing(&self, id: Option<String>) -> Option<String> {
        std::mem::replace(&mut *lock(&self.playing), id)
    }

    /// The song loaded in test play, playing or not.
    pub fn loaded(&self) -> Option<String> {
        lock(&self.loaded).clone()
    }

    /// Records the song loaded in test play.
    pub fn set_loaded(&self, id: Option<String>) {
        *lock(&self.loaded) = id;
    }

    /// Marks the pages as drawn in the Builder's own window.
    pub fn set_windowed(&self, windowed: bool) {
        self.windowed.store(windowed, Ordering::Relaxed);
    }

    /// Whether the pages are drawn in the Builder's own window.
    pub fn windowed(&self) -> bool {
        self.windowed.load(Ordering::Relaxed)
    }

    /// Remembers the filter the Songs tab goes back to.
    pub fn set_songs_href(&self, query: &str) {
        *lock(&self.songs_href) = if query.is_empty() {
            "/songs".to_owned()
        } else {
            format!("/songs?{query}")
        };
    }

    /// The language chosen for the pages, if one was.
    pub fn chosen_locale(&self) -> Option<Locale> {
        *lock(&self.locale)
    }

    /// Chooses the pages' language, and remembers it for this person.
    pub fn set_locale(&self, locale: Locale) {
        *lock(&self.locale) = Some(locale);
        if self.remembers.load(Ordering::Relaxed) {
            pm_curation::recent::set_locale(locale);
        }
    }

    /// Keeps this run from reading or writing what it remembers for the person (the recent
    /// folders, the language chosen): for tests, which open folders nobody chose.
    pub fn remember_nothing(&self) {
        self.remembers.store(false, Ordering::Relaxed);
        *lock(&self.locale) = None;
    }

    /// Asks the server to stop.
    pub fn quit(&self) {
        self.finish();
        self.quit.notify_waiters();
        self.quit.notify_one();
    }

    /// Resolves once Quit was pressed.
    pub async fn quit_requested(&self) {
        self.quit.notified().await;
    }

    /// Lets go of what is open before the process ends: stops a scan, closes the database.
    pub fn finish(&self) {
        if let Some(scan) = self.scan() {
            scan.stop.store(true, Ordering::Relaxed);
        }
        let _ = self.player.pause();
    }

    /// What the header shows, on the tab `tab`.
    pub fn chrome(&self, tab: &'static str) -> Chrome {
        let open = lock(&self.open);
        let (root, counts) = match open.as_ref() {
            Some(db) => (db.root().display().to_string(), db.counts().ok()),
            None => (String::new(), None),
        };
        drop(open);
        Chrome {
            tab,
            root,
            counts,
            windowed: self.windowed(),
            songs_href: lock(&self.songs_href).clone(),
            playing: self.playing(),
            // Only when there is no sound at all: the bundled bank playing is said on Settings.
            sound_notice: self.player.problem().map(str::to_owned),
            app: self.playing_on().on_app.then(|| self.app_url()),
        }
    }
}

/// The port the app listens on unless `--api-port` moved it: where Play goes when the box is
/// empty.
pub fn default_app_port() -> u16 {
    pm_api::DEFAULT_PORT
}

impl State {
    /// Where the row's ▶ plays: the folder's choice, or the Builder with no folder open.
    pub fn playing_on(&self) -> pm_curation::settings::Playing {
        self.with_db(pm_curation::settings::Playing::load)
            .unwrap_or_default()
    }

    /// The song last sent to the app, whose ▶ stays lit.
    pub fn last_sent(&self) -> Option<String> {
        self.with_db(|db| db.setting(pm_curation::settings::LAST_PLAYED))
            .ok()
            .flatten()
            .filter(|id| !id.is_empty())
    }

    /// Records the song sent to the app. Failing to remember it does not turn a play that worked
    /// into an error.
    pub fn set_last_sent(&self, id: &str) {
        let _ = self.with_db(|db| db.set_setting(pm_curation::settings::LAST_PLAYED, id));
    }

    /// The app's address: the loopback, at the port set or the default.
    ///
    /// A port that does not read as a number falls back to the default, so a box typed into badly
    /// still plays somewhere that can be seen.
    pub fn app_url(&self) -> String {
        let port = self
            .playing_on()
            .app_port
            .trim()
            .parse::<u16>()
            .unwrap_or_else(|_| default_app_port());
        pm_api::connect::loopback_url(port)
    }

    /// A client for the app.
    pub fn app_client(&self) -> crate::app::Client {
        crate::app::Client::new(&self.app_url())
    }
}

/// How long a Send looks for its library on the network when it is not where it answered last:
/// an mDNS answer is a moment, and a sweep of the home network finds a library near the start.
const FOLLOW_FOR: std::time::Duration = std::time::Duration::from_secs(4);

impl State {
    /// The song libraries found on the home network so far, by name. The first call starts looking
    /// (`_pmlibrary._tcp`, and a sweep of this computer's networks at the library's port), which
    /// goes on for the rest of the run.
    pub fn libraries_found(&self) -> Vec<pm_api::discover::Sighting> {
        let mut finder = lock(&self.libraries);
        let finder = finder.get_or_insert_with(|| {
            pm_api::discover::Finder::start_for(
                &pm_api::discover::LIBRARY_SERVICE,
                "",
                pm_api::library::DEFAULT_PORT,
            )
        });
        finder.poll();
        finder.found()
    }

    /// The song library this folder sends packages to, if one was chosen.
    pub fn chosen_library(&self) -> Option<pm_curation::chosen::Chosen> {
        self.with_db(pm_curation::chosen::load).ok().flatten()
    }

    /// The library chosen, reached: asked at its address whether it is still the library with its
    /// id, else looked for by that id on the network and followed to where it answers now, as
    /// KaraokeMachine's Builder follows its machine. `Ok(None)` when none is chosen; the first
    /// answer's error when it is nowhere to be found.
    pub async fn reach_library(
        &self,
    ) -> Result<
        Option<(crate::library::Client, pm_curation::chosen::Chosen)>,
        crate::library::LibraryError,
    > {
        let Some(chosen) = self.chosen_library() else {
            return Ok(None);
        };
        let client = crate::library::Client::new(&chosen.url, &chosen.code);
        let first = match client.discover().await {
            Ok(found) if found.id == chosen.id => return Ok(Some((client, chosen))),
            Ok(_) => crate::library::LibraryError::AnotherLibrary {
                url: chosen.url.clone(),
            },
            Err(error) => error,
        };
        let until = std::time::Instant::now() + FOLLOW_FOR;
        loop {
            if let Some(url) = crate::library::followed(&chosen, &self.libraries_found()) {
                let moved = crate::library::Client::new(&url, &chosen.code);
                if moved
                    .discover()
                    .await
                    .is_ok_and(|found| found.id == chosen.id)
                {
                    tracing::info!(from = %chosen.url, to = %url, "following the song library");
                    let _ = self.with_db(|db| pm_curation::chosen::moved(db, &url));
                    return Ok(Some((moved, pm_curation::chosen::Chosen { url, ..chosen })));
                }
                break;
            }
            if std::time::Instant::now() >= until {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        }
        Err(first)
    }
}

/// A request refused, with the reason in words, which `ui.js` shows as a toast.
#[derive(Debug)]
pub struct Refusal {
    /// The status.
    pub status: StatusCode,
    /// Why.
    pub message: String,
}

impl Refusal {
    /// A refusal with `status` and `message`.
    pub fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    /// A request that makes no sense.
    pub fn bad(message: impl Into<String>) -> Self {
        Self::new(StatusCode::UNPROCESSABLE_ENTITY, message)
    }

    /// Nothing is open.
    pub fn no_folder() -> Self {
        Self::new(
            StatusCode::CONFLICT,
            words().msg("refused-no-folder").into_owned(),
        )
    }

    /// Nothing by that name.
    pub fn not_found(what: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, what)
    }
}

impl From<DbError> for Refusal {
    fn from(e: DbError) -> Self {
        let status = match e {
            DbError::Refused(_) => StatusCode::UNPROCESSABLE_ENTITY,
            DbError::Sql(rusqlite_error) if is_busy(&rusqlite_error) => {
                return Self::new(
                    StatusCode::SERVICE_UNAVAILABLE,
                    words().msg("refused-busy").into_owned(),
                );
            }
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        Self::new(status, e.said(words()))
    }
}

fn is_busy(e: &pm_curation::db::SqlError) -> bool {
    e.sqlite_error_code() == Some(pm_curation::db::ErrorCode::DatabaseBusy)
}

impl From<askama::Error> for Refusal {
    fn from(e: askama::Error) -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("cannot draw the page: {e}"),
        )
    }
}

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        if self.status.is_server_error() {
            tracing::error!("{}", self.message);
        }
        (
            self.status,
            [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
            self.message,
        )
            .into_response()
    }
}

/// The router over `state`.
pub fn router(state: Arc<State>) -> Router {
    Router::new()
        .route("/", get(handlers::index))
        .route("/open", get(handlers::open_page))
        .route("/open/list", get(handlers::open_list))
        .route("/open/open", post(handlers::open_folder))
        .route("/open/forget", post(handlers::open_forget))
        .route("/open/close", post(handlers::open_close))
        .route("/quit", post(handlers::quit))
        .route("/browser", post(handlers::open_in_browser))
        .route("/songs", get(handlers::songs))
        .route("/songs/rows", get(handlers::song_rows))
        .route("/songs/language-bulk", post(handlers::bulk_language))
        .route("/songs/tag-bulk", post(handlers::bulk_tag))
        .route("/songs/delete-bulk", post(handlers::bulk_delete))
        .route("/songs/favorite-bulk", post(handlers::bulk_favorite))
        .route("/songs/{id}", get(handlers::song))
        .route("/songs/{id}/row", get(handlers::song_row))
        .route("/songs/{id}/rename", post(handlers::rename))
        .route("/songs/{id}/edit", post(handlers::edit_song))
        .route("/songs/{id}/language", post(handlers::set_song_language))
        .route("/songs/{id}/user-score", post(handlers::user_score))
        .route(
            "/songs/{id}/favorites/new",
            post(handlers::song_favorite_new),
        )
        .route(
            "/songs/{id}/favorites/{favorite}",
            post(handlers::song_favorite),
        )
        .route("/songs/{id}/play", post(handlers::play))
        .route("/songs/{id}/send", post(handlers::send_to_app))
        .route(
            "/songs/{id}/parts",
            get(handlers::song_parts_page).post(song_parts::parts),
        )
        .route(
            "/songs/{id}/parts/suggestion",
            post(song_parts::back_to_suggestion),
        )
        .route("/songs/{id}/parts/copy", post(song_parts::copy_parts))
        .route("/songs/{id}/fixes", post(song_parts::fixes))
        .route("/songs/{id}/transpose", post(song_parts::transpose))
        .route(
            "/songs/{id}/test",
            get(song_parts::test_status).post(song_parts::test),
        )
        .route(
            "/favorites",
            get(handlers::favorites).post(handlers::create_favorite),
        )
        .route("/favorites/add", post(handlers::add_to_favorite))
        .route("/favorites/{id}/rename", post(handlers::rename_favorite))
        .route("/favorites/{id}/delete", post(handlers::delete_favorite))
        .route(
            "/favorites/{id}/temporary",
            post(handlers::favorite_temporary),
        )
        .route("/lyrics", get(handlers::lyric_search))
        .route("/lyrics/hits", get(handlers::lyric_hits))
        .route("/folders", get(handlers::folders))
        .route("/duplicates", get(handlers::duplicates))
        .route("/duplicates/suggest", post(handlers::suggest_duplicates))
        .route(
            "/packages",
            get(handlers::packages).post(handlers::create_package),
        )
        .route("/packages/add", post(handlers::add_to_package))
        .route("/packages/from-filter", post(handlers::package_from_filter))
        .route("/packages/{id}", get(handlers::package))
        .route("/packages/{id}/delete", post(handlers::delete_package))
        .route("/packages/{id}/settings", post(handlers::package_settings))
        .route("/packages/{id}/number", post(handlers::package_number))
        .route("/packages/{id}/remove", post(handlers::package_remove))
        .route("/packages/{id}/renumber", post(handlers::package_renumber))
        .route(
            "/packages/{id}/sources/add",
            post(handlers::package_source_add),
        )
        .route(
            "/packages/{id}/sources/remove",
            post(handlers::package_source_remove),
        )
        .route("/packages/{id}/sync", post(handlers::sync_package))
        .route("/packages/{id}/build", post(handlers::build_package))
        .route("/packages/{id}/send", post(handlers::send_package))
        .route("/scan", get(handlers::scan_page).post(handlers::start_scan))
        .route("/scan/progress", get(handlers::scan_progress))
        .route("/scan/stop", post(handlers::stop_scan))
        .route("/scan/failures/remove", post(handlers::remove_failures))
        .route("/scan/failures/restore", post(handlers::restore_failures))
        .route(
            "/settings",
            get(handlers::settings).post(handlers::save_settings),
        )
        .route("/settings/locale", post(handlers::save_locale))
        .route("/settings/play", post(handlers::save_playing))
        .route("/settings/discover", post(handlers::discover_libraries))
        .route("/settings/library", post(handlers::choose_library))
        .route("/settings/library/forget", post(handlers::forget_library))
        .route("/settings/kmbuild", post(handlers::import_kmbuild))
        .route("/settings/kmbuild/lists", post(handlers::kmbuild_lists))
        .route(
            "/static/style.css",
            get(|| embedded("text/css; charset=utf-8", sm_web_static::STYLE_CSS)),
        )
        .route(
            "/static/parts.css",
            get(|| embedded("text/css; charset=utf-8", PARTS_CSS)),
        )
        .route(
            "/static/ui.js",
            get(|| embedded("text/javascript; charset=utf-8", sm_web_static::UI_JS)),
        )
        .route(
            "/static/parts.js",
            get(|| embedded("text/javascript; charset=utf-8", PARTS_JS)),
        )
        .route(
            "/static/htmx.min.js",
            get(|| embedded("text/javascript; charset=utf-8", sm_web_static::HTMX_JS)),
        )
        .route(
            "/static/icon.png",
            get(|| async { ([(header::CONTENT_TYPE, "image/png")], ICON_PNG) }),
        )
        .layer(axum::middleware::from_fn_with_state(
            Arc::clone(&state),
            require_folder,
        ))
        .layer(axum::middleware::from_fn_with_state(
            Arc::clone(&state),
            speak,
        ))
        .layer(axum::middleware::from_fn(
            sm_web_guard::loopback_and_same_origin,
        ))
        .with_state(state)
}

async fn embedded(content_type: &'static str, body: &'static str) -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        body,
    )
}

/// Sends a request that needs a folder to the Open page when none is open: `HX-Redirect` for an
/// htmx request (a 302 would swap the Open page into whatever the button aimed at), a 302 for a
/// page.
async fn require_folder(
    axum::extract::State(state): axum::extract::State<Arc<State>>,
    request: Request,
    next: Next,
) -> Response {
    let path = request.uri().path();
    let free = path == "/"
        || path.starts_with("/open")
        || path.starts_with("/static/")
        || path == "/quit"
        || path == "/browser";
    if free || state.root().is_some() {
        return next.run(request).await;
    }
    if request.headers().contains_key("hx-request") {
        return (StatusCode::OK, [("HX-Redirect", "/open")]).into_response();
    }
    Redirect::to("/open").into_response()
}
