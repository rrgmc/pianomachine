//! The local web server: the page, and the JSON API it drives.
//!
//! **One spec is open at a time, held in memory**; every edit changes it there and marks it
//! unsaved, and only `POST /api/save` writes it. Every answer about a song is worked out again
//! from its MIDI file (read once and kept until the file changes), so problems and the score are
//! never stale. Failures come back as `{"error": "..."}` with the reason, for the page to show.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use axum::extract::{Path as UrlPath, Request, State as AxumState};
use axum::http::{StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use pm_pkg::spec::{Spec, SpecError, SpecSong};
use pm_pkg::{PackageError, PackageMeta};
use pm_song::GM_PROGRAMS;
use serde::{Deserialize, Serialize};
use tokio::sync::Notify;

use crate::dialog::{self, Dialogs};
use crate::edit::{self, PartOp};
use crate::play::Player;
use crate::view::{self, SongSummary, SongView, Sources};

const INDEX_HTML: &str = include_str!("page/index.html");
const APP_JS: &str = include_str!("page/app.js");
const STYLE_CSS: &str = include_str!("page/style.css");

/// The extensions of the files a new spec offers.
const SONG_EXTENSIONS: &[&str] = &["mid", "midi", "kar"];

/// The most files a folder listing returns.
const MAX_LISTED: usize = 5000;

/// Everything the server holds.
pub struct State {
    session: Mutex<Session>,
    player: Player,
    quit: Notify,
    /// Native dialogs, when a window shows the page.
    dialogs: OnceLock<Box<dyn Dialogs>>,
}

/// The open spec, and what has been read for it.
#[derive(Default)]
struct Session {
    /// Where the spec is saved; its songs' paths are relative to it.
    path: Option<PathBuf>,
    spec: Option<Spec>,
    /// Whether it has changed since it was saved.
    dirty: bool,
    sources: Sources,
    /// The song loaded in the player, by number.
    playing: Option<u32>,
    /// Why the song last asked for could not be loaded in the player.
    play_error: Option<String>,
}

impl State {
    /// A server with no spec open, playing through `player`.
    pub fn new(player: Player) -> Arc<Self> {
        Arc::new(Self {
            session: Mutex::default(),
            player,
            quit: Notify::new(),
            dialogs: OnceLock::new(),
        })
    }

    /// Gives the page native open and save dialogs, shown by `dialogs`. Only the first call counts.
    pub fn set_dialogs(&self, dialogs: Box<dyn Dialogs>) {
        let _ = self.dialogs.set(dialogs);
    }

    /// Opens the spec at `path`, as `POST /api/open` does.
    pub fn open(&self, path: &Path) -> Result<(), String> {
        let path = absolute(path);
        let spec = Spec::load(&path).map_err(|e| e.to_string())?;
        let mut session = self.lock();
        session.path = Some(path);
        session.spec = Some(spec);
        session.dirty = false;
        session.playing = None;
        session.play_error = None;
        Ok(())
    }

    /// Whether the open spec has unsaved changes.
    pub fn dirty(&self) -> bool {
        self.lock().dirty
    }

    /// The open spec's file name, for a window title.
    pub fn title(&self) -> Option<String> {
        let session = self.lock();
        let path = session.path.as_ref()?;
        Some(path.file_name()?.to_string_lossy().into_owned())
    }

    /// Waits until the page asks the Builder to quit.
    pub async fn quit_requested(&self) {
        self.quit.notified().await;
    }

    fn lock(&self) -> MutexGuard<'_, Session> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The router: the page, and the API under `/api`.
pub fn router(state: Arc<State>) -> Router {
    Router::new()
        .route("/", get(|| page(INDEX_HTML, "text/html; charset=utf-8")))
        .route(
            "/app.js",
            get(|| page(APP_JS, "text/javascript; charset=utf-8")),
        )
        .route(
            "/style.css",
            get(|| page(STYLE_CSS, "text/css; charset=utf-8")),
        )
        .route("/api/state", get(get_state))
        .route("/api/open", post(open))
        .route("/api/new", post(new_spec))
        .route("/api/folder", post(folder))
        .route("/api/save", post(save))
        .route("/api/close", post(close))
        .route("/api/package", put(set_package))
        .route("/api/songs", post(add_songs))
        .route(
            "/api/songs/{number}",
            get(get_song).put(put_song).delete(delete_song),
        )
        .route("/api/songs/{number}/parts", post(part_op))
        .route("/api/songs/{number}/move", post(move_song))
        .route("/api/renumber", post(renumber))
        .route("/api/build", post(build))
        .route("/api/play", get(play_status).post(play))
        .route("/api/play/mutes", post(play_mutes))
        .route("/api/dialog", post(show_dialog))
        .route("/api/quit", post(quit))
        .layer(axum::middleware::from_fn(loopback_only))
        .with_state(state)
}

async fn page(body: &'static str, kind: &'static str) -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, kind),
            (header::CACHE_CONTROL, "no-store"),
        ],
        body,
    )
}

/// Refuses a request addressed to any host but this machine's loopback, so a web page elsewhere
/// cannot reach the server through a DNS name rebound to 127.0.0.1.
async fn loopback_only(request: Request, next: Next) -> Response {
    let host = request
        .headers()
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .map(str::to_owned);
    if let Some(host) = host {
        let name = match host.rsplit_once(':') {
            Some((name, port)) if port.chars().all(|c| c.is_ascii_digit()) => name,
            _ => host.as_str(),
        };
        if !matches!(name, "127.0.0.1" | "localhost" | "[::1]") {
            return ApiError::new(StatusCode::FORBIDDEN, format!("not served to {host}"))
                .into_response();
        }
    }
    next.run(request).await
}

/// A failure, as `{"error": "..."}`.
#[derive(Debug)]
struct ApiError(StatusCode, String);

impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self(status, message.into())
    }

    fn bad(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, message)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(serde_json::json!({ "error": self.1 }))).into_response()
    }
}

type ApiResult<T> = Result<Json<T>, ApiError>;

/// Shared state, as handlers take it.
type Shared = AxumState<Arc<State>>;

/// The spec and its path, or the refusal to send when none is open.
fn opened(session: &mut Session) -> Result<(&mut Spec, PathBuf, &mut Sources), ApiError> {
    match (&mut session.spec, &session.path) {
        (Some(spec), Some(path)) => Ok((spec, path.clone(), &mut session.sources)),
        _ => Err(ApiError::new(StatusCode::CONFLICT, "no spec is open")),
    }
}

/// What the page shows of the Builder as a whole.
#[derive(Debug, Serialize)]
pub struct StateView {
    /// The open spec's path, if one is.
    pub spec_path: Option<PathBuf>,
    /// Whether it has unsaved changes.
    pub dirty: bool,
    /// The package's metadata.
    pub package: Option<PackageMeta>,
    /// What is wrong with the spec as a whole, such as a song number used twice.
    pub problems: Vec<String>,
    /// Its songs.
    pub songs: Vec<SongSummary>,
    /// Where a build goes unless told otherwise.
    pub default_out: Option<PathBuf>,
    /// Why there is no sound, if there is none.
    pub audio_problem: Option<String>,
    /// Why the bundled SoundFont plays rather than one set, if it does.
    pub audio_notice: Option<String>,
    /// The General MIDI program names, by number.
    pub programs: &'static [&'static str],
    /// Whether `POST /api/dialog` shows native dialogs; without them paths are typed.
    pub dialogs: bool,
}

async fn get_state(AxumState(state): Shared) -> Json<StateView> {
    let mut session = state.lock();
    let session = &mut *session;
    let mut view = StateView {
        spec_path: session.path.clone(),
        dirty: session.dirty,
        package: None,
        problems: Vec::new(),
        songs: Vec::new(),
        default_out: None,
        audio_problem: state.player.problem().map(str::to_owned),
        audio_notice: state.player.notice().map(str::to_owned),
        programs: &GM_PROGRAMS,
        dialogs: state.dialogs.get().is_some(),
    };
    if let (Some(spec), Some(path)) = (&session.spec, &session.path) {
        view.package = Some(spec.package.clone());
        view.problems = view::spec_problems(&spec.package, &spec.songs);
        view.songs = spec
            .songs
            .iter()
            .map(|song| view::summary(song, &session.sources.get(&song.midi_path(path))))
            .collect();
        view.default_out = Some(default_out(path, &spec.package));
    }
    Json(view)
}

/// `<package id>.pmpkg`, beside the spec.
fn default_out(spec_path: &Path, package: &PackageMeta) -> PathBuf {
    let id = match package.id.trim() {
        "" => "package",
        id => id,
    };
    spec_path
        .parent()
        .unwrap_or(Path::new(""))
        .join(format!("{id}.{}", pm_pkg::EXTENSION))
}

#[derive(Debug, Deserialize)]
struct PathBody {
    path: PathBuf,
}

async fn open(AxumState(state): Shared, Json(body): Json<PathBody>) -> ApiResult<()> {
    state.open(&body.path).map_err(ApiError::bad)?;
    let _ = state.player.pause();
    Ok(Json(()))
}

#[derive(Debug, Deserialize)]
struct NewBody {
    /// Where to save the spec.
    spec: PathBuf,
    /// The MIDI and KAR files to put in it.
    files: Vec<PathBuf>,
}

/// What creating a spec did.
#[derive(Debug, Serialize)]
struct Created {
    /// How many songs it has.
    songs: usize,
    /// Files left out, with why.
    skipped: Vec<String>,
}

async fn new_spec(AxumState(state): Shared, Json(body): Json<NewBody>) -> ApiResult<Created> {
    let path = absolute(&body.spec);
    if path.extension().is_none_or(|e| e != "json") {
        return Err(ApiError::bad("a spec is a .json file"));
    }
    if path.exists() {
        return Err(ApiError::bad(format!(
            "{} already exists: open it instead",
            path.display()
        )));
    }
    if body.files.is_empty() {
        return Err(ApiError::bad("pick at least one song"));
    }
    let (songs, skipped) = songs_for(&path, &body.files, 1);
    if songs.is_empty() {
        return Err(ApiError::bad(format!(
            "none of the files reads: {}",
            skipped.join("; ")
        )));
    }
    let mut spec = Spec::for_files(&path, &[]).map_err(|e| ApiError::bad(e.to_string()))?;
    spec.songs = songs;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| ApiError::bad(format!("{}: {e}", parent.display())))?;
    }
    spec.save(&path).map_err(|e| ApiError::bad(e.to_string()))?;
    let created = Created {
        songs: spec.songs.len(),
        skipped,
    };
    let mut session = state.lock();
    session.path = Some(path);
    session.spec = Some(spec);
    session.dirty = false;
    session.playing = None;
    session.play_error = None;
    drop(session);
    let _ = state.player.pause();
    Ok(Json(created))
}

/// Spec songs for `files`, with suggested parts, numbered from `first`; and the files that do not
/// read, with why.
fn songs_for(spec_path: &Path, files: &[PathBuf], first: u32) -> (Vec<SpecSong>, Vec<String>) {
    let mut songs = Vec::new();
    let mut skipped = Vec::new();
    for file in files {
        match Spec::for_files(spec_path, std::slice::from_ref(file)) {
            Ok(spec) => {
                for mut song in spec.songs {
                    song.entry.number = first + songs.len() as u32;
                    songs.push(song);
                }
            }
            Err(e) => skipped.push(e.to_string()),
        }
    }
    (songs, skipped)
}

/// The songs a folder offers.
#[derive(Debug, Serialize)]
struct Listing {
    /// `.mid`, `.midi` and `.kar` files in the folder and its subfolders, one level down.
    files: Vec<PathBuf>,
    /// Whether there were more than are listed.
    truncated: bool,
}

async fn folder(Json(body): Json<PathBody>) -> ApiResult<Listing> {
    let root = absolute(&body.path);
    let mut files = Vec::new();
    let mut folders = vec![(root.clone(), 0)];
    let mut truncated = false;
    while let Some((dir, depth)) = folders.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if dir == root => {
                return Err(ApiError::bad(format!("{}: {e}", root.display())));
            }
            Err(e) => {
                tracing::warn!(dir = %dir.display(), "cannot list: {e}");
                continue;
            }
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if depth == 0 {
                    folders.push((path, 1));
                }
            } else if is_song(&path) {
                if files.len() == MAX_LISTED {
                    truncated = true;
                    break;
                }
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(Json(Listing { files, truncated }))
}

fn is_song(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| SONG_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

async fn save(AxumState(state): Shared) -> ApiResult<()> {
    let mut session = state.lock();
    let (spec, path, _) = opened(&mut session)?;
    spec.save(&path).map_err(|e| ApiError::bad(e.to_string()))?;
    session.dirty = false;
    tracing::info!(spec = %path.display(), "saved");
    Ok(Json(()))
}

async fn close(AxumState(state): Shared) -> ApiResult<()> {
    let mut session = state.lock();
    let sources = std::mem::take(&mut session.sources);
    *session = Session {
        sources,
        ..Session::default()
    };
    drop(session);
    let _ = state.player.pause();
    Ok(Json(()))
}

async fn set_package(AxumState(state): Shared, Json(meta): Json<PackageMeta>) -> ApiResult<()> {
    let mut session = state.lock();
    let (spec, _, _) = opened(&mut session)?;
    if spec.package != meta {
        spec.package = meta;
        session.dirty = true;
    }
    Ok(Json(()))
}

#[derive(Debug, Deserialize)]
struct AddBody {
    paths: Vec<PathBuf>,
}

async fn add_songs(AxumState(state): Shared, Json(body): Json<AddBody>) -> ApiResult<Created> {
    let mut session = state.lock();
    let (spec, path, _) = opened(&mut session)?;
    let first = spec.songs.iter().map(|s| s.entry.number).max().unwrap_or(0) + 1;
    let (songs, skipped) = songs_for(&path, &body.paths, first);
    let created = Created {
        songs: songs.len(),
        skipped,
    };
    if !songs.is_empty() {
        spec.songs.extend(songs);
        session.dirty = true;
    }
    Ok(Json(created))
}

/// The position of song `number` in the spec.
fn index_of(spec: &Spec, number: u32) -> Result<usize, ApiError> {
    spec.songs
        .iter()
        .position(|s| s.entry.number == number)
        .ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, format!("there is no song {number}")))
}

/// Song `number` in full.
fn song_view(session: &mut Session, number: u32) -> Result<SongView, ApiError> {
    let (spec, path, sources) = opened(session)?;
    let song = &spec.songs[index_of(spec, number)?];
    let midi = song.midi_path(&path);
    let source = sources.get(&midi);
    Ok(view::song_view(song, midi, &source))
}

async fn get_song(AxumState(state): Shared, UrlPath(number): UrlPath<u32>) -> ApiResult<SongView> {
    Ok(Json(song_view(&mut state.lock(), number)?))
}

async fn put_song(
    AxumState(state): Shared,
    UrlPath(number): UrlPath<u32>,
    Json(body): Json<serde_json::Value>,
) -> ApiResult<SongView> {
    let song: SpecSong =
        serde_json::from_value(body).map_err(|e| ApiError::bad(format!("not a song: {e}")))?;
    let mut session = state.lock();
    let (spec, _, _) = opened(&mut session)?;
    let i = index_of(spec, number)?;
    let new_number = song.entry.number;
    if new_number == 0 {
        return Err(ApiError::bad("song numbers start at 1"));
    }
    if new_number != number && spec.songs.iter().any(|s| s.entry.number == new_number) {
        return Err(ApiError::bad(format!("song {new_number} already exists")));
    }
    if spec.songs[i] != song {
        spec.songs[i] = song;
        session.dirty = true;
    }
    if session.playing == Some(number) {
        session.playing = Some(new_number);
    }
    reload(&state, &mut session, new_number);
    Ok(Json(song_view(&mut session, new_number)?))
}

async fn delete_song(AxumState(state): Shared, UrlPath(number): UrlPath<u32>) -> ApiResult<()> {
    let mut session = state.lock();
    let (spec, _, _) = opened(&mut session)?;
    let i = index_of(spec, number)?;
    spec.songs.remove(i);
    session.dirty = true;
    if session.playing == Some(number) {
        session.playing = None;
        let _ = state.player.pause();
    }
    Ok(Json(()))
}

#[derive(Debug, Deserialize)]
struct MoveBody {
    /// Places to move by: negative is up the list, towards the first song.
    by: i64,
}

/// Moves song `number` up or down the list, keeping its number. A move past either end stops
/// there, so holding a key at the top does nothing rather than fail.
async fn move_song(
    AxumState(state): Shared,
    UrlPath(number): UrlPath<u32>,
    Json(body): Json<MoveBody>,
) -> ApiResult<()> {
    let mut session = state.lock();
    let (spec, _, _) = opened(&mut session)?;
    let from = index_of(spec, number)?;
    let last = spec.songs.len() - 1;
    let to = usize::try_from(
        i64::try_from(from)
            .unwrap_or(i64::MAX)
            .saturating_add(body.by),
    )
    .unwrap_or(0)
    .min(last);
    if to != from {
        let song = spec.songs.remove(from);
        spec.songs.insert(to, song);
        session.dirty = true;
    }
    Ok(Json(()))
}

/// What renumbering did.
#[derive(Debug, Serialize)]
struct Renumbered {
    /// Each song's number before and after, in list order, so the page can follow the song it
    /// shows.
    numbers: Vec<(u32, u32)>,
}

/// Numbers the songs 1 to N in the order they are listed.
async fn renumber(AxumState(state): Shared) -> ApiResult<Renumbered> {
    let mut session = state.lock();
    let (spec, _, _) = opened(&mut session)?;
    let mut numbers = Vec::with_capacity(spec.songs.len());
    for (i, song) in spec.songs.iter_mut().enumerate() {
        let new = u32::try_from(i + 1).unwrap_or(u32::MAX);
        numbers.push((song.entry.number, new));
        song.entry.number = new;
    }
    if numbers.iter().any(|(old, new)| old != new) {
        session.dirty = true;
    }
    if let Some(playing) = session.playing {
        session.playing = numbers
            .iter()
            .find(|(old, _)| *old == playing)
            .map(|(_, new)| *new);
    }
    Ok(Json(Renumbered { numbers }))
}

async fn part_op(
    AxumState(state): Shared,
    UrlPath(number): UrlPath<u32>,
    Json(op): Json<PartOp>,
) -> ApiResult<SongView> {
    let mut session = state.lock();
    let (spec, path, sources) = opened(&mut session)?;
    let i = index_of(spec, number)?;
    let source = sources
        .get(&spec.songs[i].midi_path(&path))
        .map_err(ApiError::bad)?;
    let mut song = source.song.clone();
    song.apply_fixes(&spec.songs[i].entry.fixes);
    edit::apply(&mut spec.songs[i].entry, &song, &op).map_err(ApiError::bad)?;
    session.dirty = true;
    reload(&state, &mut session, number);
    Ok(Json(song_view(&mut session, number)?))
}

/// Loads song `number` into the player again after an edit, keeping its position, if it is the
/// one loaded.
fn reload(state: &State, session: &mut Session, number: u32) {
    if session.playing == Some(number) {
        session.play_error = load(state, session, number, true).err();
    }
}

/// Loads song `number` into the player, prepared exactly as a package plays it.
fn load(state: &State, session: &mut Session, number: u32, keep: bool) -> Result<(), String> {
    let (spec, path, sources) = opened(session).map_err(|e| e.1)?;
    let song = &spec.songs[index_of(spec, number).map_err(|e| e.1)?];
    let source = sources.get(&song.midi_path(&path))?;
    let loaded = pm_pkg::prepare(&source.bytes, &song.entry).map_err(|e| match e {
        PackageError::Refused(why) => format!("cannot play it: {}", why.join("; ")),
        e => format!("cannot play it: {e}"),
    })?;
    state.player.load(loaded, keep)
}

/// What the page sends to the transport.
#[derive(Debug, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
enum PlayBody {
    /// Load song `number` (stopped at the start, unless it is the one already loaded) and play it.
    Play {
        number: u32,
    },
    Pause,
    Seek {
        ms: u64,
    },
}

/// What the transport shows.
#[derive(Debug, Serialize)]
struct PlayStatus {
    /// The song loaded, by number.
    song: Option<u32>,
    /// Milliseconds from its start.
    position_ms: u64,
    /// Whether it plays.
    playing: bool,
    /// Why it cannot play, if it cannot.
    error: Option<String>,
}

fn play_status_of(state: &State, session: &Session) -> PlayStatus {
    let (us, playing) = state.player.status();
    PlayStatus {
        song: session.playing,
        position_ms: us / 1000,
        playing: playing && session.playing.is_some(),
        error: session
            .play_error
            .clone()
            .or_else(|| state.player.problem().map(str::to_owned)),
    }
}

async fn play_status(AxumState(state): Shared) -> Json<PlayStatus> {
    let session = state.lock();
    Json(play_status_of(&state, &session))
}

async fn play(AxumState(state): Shared, Json(body): Json<PlayBody>) -> ApiResult<PlayStatus> {
    let mut session = state.lock();
    let result = match body {
        PlayBody::Play { number } => {
            if session.playing == Some(number) {
                state.player.play()
            } else {
                let loaded = load(&state, &mut session, number, false);
                session.play_error = loaded.as_ref().err().cloned();
                loaded.and_then(|()| {
                    session.playing = Some(number);
                    state.player.play()
                })
            }
        }
        PlayBody::Pause => state.player.pause(),
        PlayBody::Seek { ms } => state.player.seek(ms.saturating_mul(1000)),
    };
    result.map_err(ApiError::bad)?;
    Ok(Json(play_status_of(&state, &session)))
}

#[derive(Debug, Deserialize)]
struct MutesBody {
    /// Per part, in order, then one for the notes in no part.
    muted: Vec<bool>,
}

async fn play_mutes(AxumState(state): Shared, Json(body): Json<MutesBody>) -> ApiResult<()> {
    state.player.mutes(body.muted).map_err(ApiError::bad)?;
    Ok(Json(()))
}

/// What a build did.
#[derive(Debug, Serialize)]
struct Built {
    /// Where the package was written.
    path: PathBuf,
    /// How many songs it holds.
    songs: usize,
}

#[derive(Debug, Deserialize)]
struct BuildBody {
    /// Where to write it; beside the spec, named by the package id, when absent.
    out: Option<PathBuf>,
}

async fn build(AxumState(state): Shared, Json(body): Json<BuildBody>) -> Response {
    let mut session = state.lock();
    let (spec, path, _) = match opened(&mut session) {
        Ok(opened) => opened,
        Err(e) => return e.into_response(),
    };
    let out = match body.out.filter(|o| !o.as_os_str().is_empty()) {
        Some(out) => absolute(&out),
        None => default_out(&path, &spec.package),
    };
    match spec.build(&path, &out) {
        Ok(manifest) => {
            tracing::info!(package = %out.display(), "built");
            Json(Built {
                path: out,
                songs: manifest.songs.len(),
            })
            .into_response()
        }
        Err(e) => {
            let reasons = match e {
                SpecError::Package(PackageError::Refused(reasons)) => reasons,
                e => vec![e.to_string()],
            };
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(serde_json::json!({
                    "error": "the package was not built",
                    "reasons": reasons,
                })),
            )
                .into_response()
        }
    }
}

/// The paths a dialog picked.
#[derive(Debug, Serialize)]
struct Picked {
    /// None when it was cancelled.
    paths: Vec<PathBuf>,
}

/// Shows a native dialog and waits for it, off the session lock, so the server keeps answering
/// (the transport's polling included) while it is open.
async fn show_dialog(
    AxumState(state): Shared,
    Json(request): Json<dialog::Request>,
) -> ApiResult<Picked> {
    let Some(dialogs) = state.dialogs.get() else {
        return Err(ApiError::new(
            StatusCode::NOT_IMPLEMENTED,
            "no file dialogs in a browser: type the path",
        ));
    };
    let answer = dialogs.show(request);
    // A dropped sender (the window closing under the dialog) is a cancel.
    let paths = answer.await.unwrap_or_default();
    Ok(Json(Picked { paths }))
}

async fn quit(AxumState(state): Shared) -> Json<()> {
    state.quit.notify_one();
    Json(())
}

/// `path` made absolute against the working folder.
fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_owned())
}
