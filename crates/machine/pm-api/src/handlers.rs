//! One function per route.

use std::path::{Path, PathBuf};

use std::convert::Infallible;

use axum::Json;
use axum::extract::multipart::{Field, MultipartRejection};
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{ConnectInfo, Multipart, Path as RoutePath, Query, Request, State};
use axum::http::{StatusCode, header};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use futures_util::Stream;
use pm_pkg::SongEntry;
use tokio::io::AsyncWriteExt;
use tokio::sync::broadcast::error::RecvError;

use crate::auth;
use crate::dto::{
    ControlValue, FileSongDto, FolderCommand, FolderDto, LanguageDto, LoginRequest, MoveLaneDto,
    NameDto, NewLaneOptionDto, NowPlayingDto, OpenSongDto, PackageDto, PanelDto, PasswordDto,
    PlayedDto, ReportDto, SaveViewDto, SeekDto, SetControlDto, SetPasswordDto, SongFilterDto,
    SongPageDto, SongSearch, SongsParams, StageCommand, StageDto, StateDto, TransportCommand,
    ViewCommand,
};
use crate::error::{ApiError, ApiResult};
use crate::live::{Published, state_event};
use crate::machine::{ControlError, Controller, FileOut};
use crate::server::ApiState;

/// The largest song `POST /debug/play-upload` takes, with its entry.
///
/// A MIDI file is kilobytes; the largest in a corpus of half a million is a few megabytes.
pub const MAX_UPLOAD_BYTES: usize = 16 * 1024 * 1024;

/// The most `POST /admin/packages/upload` takes in one request: a package of thousands of songs
/// is tens of megabytes, and the files are written to disk as they arrive, never held whole.
pub const MAX_PACKAGE_BYTES: usize = 256 * 1024 * 1024;

/// The largest favorites or views file taken: either is kilobytes of JSON.
pub const MAX_TEXT_BYTES: usize = 4 * 1024 * 1024;

/// The multipart field carrying a file: the song's MIDI or KAR file, a package, a favorites or a
/// views file, as in `km-api`.
pub const FILE_FIELD: &str = "file";

/// The multipart field carrying the song's package entry, as JSON: its parts, fixes and transpose.
///
/// The same [`SongEntry`] a package's manifest holds, so a song sent here plays exactly as it would
/// from the package being built.
pub const ENTRY_FIELD: &str = "entry";

/// The multipart field of `POST /favorites` naming the folder every song goes into, by its
/// [`FolderDto::index`]; left out or empty, the folders go in as they are in the file.
pub const FOLDER_FIELD: &str = "folder";

/// What `POST /admin/packages/upload` takes, by extension: a package, or a MIDI or KAR file.
pub const FILE_EXTENSIONS: [&str; 4] = ["pmpkg", "mid", "midi", "kar"];

/// Runs `ask` against the app off the async runtime, since the app may wait for its main loop.
pub(crate) async fn ask<T: Send + 'static>(
    state: &ApiState,
    ask: impl FnOnce(&dyn Controller) -> Result<T, ControlError> + Send + 'static,
) -> ApiResult<T> {
    let controller = state.controller();
    tokio::task::spawn_blocking(move || ask(controller.as_ref()))
        .await
        .map_err(|e| ApiError::Internal(format!("the request stopped: {e}")))?
        .map_err(ApiError::from)
}

/// `POST /api/v1/debug/play-upload`
///
/// A song sent in the body, played at once: `km-api`'s route of the same name, which is how a
/// curator hears a song where it will be played. Multipart, with [`FILE_FIELD`] holding the file
/// and [`ENTRY_FIELD`] its package entry; both are required.
pub async fn play_upload(
    State(state): State<ApiState>,
    form: Result<Multipart, MultipartRejection>,
) -> ApiResult<Json<PlayedDto>> {
    let mut form = form.map_err(|e| ApiError::BadRequest(format!("not a multipart form: {e}")))?;
    let mut midi = None;
    let mut entry = None;
    while let Some(field) = form
        .next_field()
        .await
        .map_err(|e| read_failed(&e.to_string(), e.status(), MAX_UPLOAD_BYTES))?
    {
        match field.name() {
            Some(FILE_FIELD) => {
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| read_failed(&e.to_string(), e.status(), MAX_UPLOAD_BYTES))?;
                midi = Some(bytes.to_vec());
            }
            Some(ENTRY_FIELD) => {
                let text = field
                    .text()
                    .await
                    .map_err(|e| read_failed(&e.to_string(), e.status(), MAX_UPLOAD_BYTES))?;
                let parsed: SongEntry = serde_json::from_str(&text)
                    .map_err(|e| ApiError::BadRequest(format!("the entry does not read: {e}")))?;
                entry = Some(parsed);
            }
            // An unknown field is ignored, so a newer client can send more to an older app.
            _ => {}
        }
    }
    let midi = midi.ok_or_else(|| ApiError::BadRequest(format!("no `{FILE_FIELD}` part")))?;
    let entry = entry.ok_or_else(|| ApiError::BadRequest(format!("no `{ENTRY_FIELD}` part")))?;
    if midi.is_empty() {
        return Err(ApiError::BadRequest("the file is empty".to_owned()));
    }

    let title = entry.title.clone();
    let now = ask(&state, move |app| app.play_upload(midi, entry)).await?;
    tracing::info!(title, "playing a song sent to the API");
    Ok(Json(PlayedDto {
        now_playing: Some(now),
    }))
}

/// `GET /api/v1/state`: everything the app shows a client, at its version: its name and version,
/// the song open, the transport, the song's lanes and parts, and the panels described. As
/// `km-api`'s route of the same name says what its machine is doing.
pub async fn get_state(State(state): State<ApiState>) -> Json<StateDto> {
    Json(state.live().state())
}

/// `GET /api/v1/discover`: what the app is, open to the network without the code, for a remote's
/// sweep (`crate::discover`); what its mDNS announcement says.
pub async fn get_discover(State(state): State<ApiState>) -> Json<crate::dto::DiscoveryDto> {
    if let Some(own) = state.controller().discovery() {
        return Json(own);
    }
    let app = state.live().app();
    Json(crate::dto::DiscoveryDto {
        v: crate::discover::PROTOCOL_VERSION,
        app: crate::discover::APP.to_owned(),
        id: app.id,
        name: app.device,
        version: app.version,
        auth: None,
    })
}

/// `GET /api/v1/events`: the live channel, as server-sent events. The whole state first, as a
/// `state` event, then an event for each change, each with the next version; a client that falls
/// behind is sent the whole state again. See [`crate::live`].
pub async fn events(
    State(state): State<ApiState>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let live = state.live();
    let (first, receiver) = live.subscribe();
    let stopping = state.stopping();
    let start = (Some(state_event(&first)), receiver, live, stopping);
    let stream = futures_util::stream::unfold(
        start,
        |(first, mut receiver, live, mut stopping)| async move {
            if let Some(first) = first {
                return Some((Ok(sse(&first)), (None, receiver, live, stopping)));
            }
            if *stopping.borrow() {
                return None;
            }
            let next = tokio::select! {
                next = receiver.recv() => next,
                _ = stopping.changed() => return None,
            };
            match next {
                Ok(published) => Some((Ok(sse(&published)), (None, receiver, live, stopping))),
                Err(RecvError::Lagged(missed)) => {
                    tracing::debug!(missed, "a client fell behind; sending it the whole state");
                    let (now, receiver) = live.subscribe();
                    Some((
                        Ok(sse(&state_event(&now))),
                        (None, receiver, live, stopping),
                    ))
                }
                Err(RecvError::Closed) => None,
            }
        },
    );
    Sse::new(stream).keep_alive(KeepAlive::default())
}

/// An event as server-sent: its kind, its version as its id, and its JSON.
fn sse(published: &Published) -> Event {
    Event::default()
        .event(published.kind)
        .id(published.version.to_string())
        .data(published.json.as_str())
}

/// `GET /api/v1/panels`: the panels described, each whole.
pub async fn get_panels(State(state): State<ApiState>) -> Json<Vec<PanelDto>> {
    Json(state.live().state().panels)
}

/// `GET /api/v1/panels/{panel}`: one panel described.
pub async fn get_panel(
    State(state): State<ApiState>,
    RoutePath(panel): RoutePath<String>,
) -> ApiResult<Json<PanelDto>> {
    state
        .live()
        .panel(&panel)
        .map(Json)
        .ok_or_else(|| ApiError::Unknown(format!("no panel `{panel}` is described")))
}

/// `POST /api/v1/panels/{panel}/controls/{control}`: sets a control, as a click on the panel
/// would; JSON, [`SetControlDto`], or no body. Answers the panel as it is then.
///
/// A control only the app's own screen may press ([`crate::dto::only_on_the_apps_screen`]: one
/// that picks a path on the app's machine, changes who can reach the API, or opens something on
/// the app's screen) is refused, 403 `local_only`, before the app is asked, whoever sends it and
/// from wherever.
pub async fn set_control(
    State(state): State<ApiState>,
    RoutePath((panel, control)): RoutePath<(String, String)>,
    body: axum::body::Bytes,
) -> ApiResult<Json<PanelDto>> {
    if crate::dto::only_on_the_apps_screen(&control) {
        return Err(ApiError::LocalOnly(format!(
            "`{control}` is set only on PianoMachine's own screen"
        )));
    }
    let value = value_of(&body)?;
    ask(&state, move |app| app.set_control(&panel, &control, value))
        .await
        .map(|panel| Json(panel.for_clients()))
}

/// A [`SetControlDto`] body's value; no body at all is a press, a switch turned over, a button
/// pressed.
fn value_of(body: &[u8]) -> ApiResult<Option<ControlValue>> {
    if body.iter().all(u8::is_ascii_whitespace) {
        return Ok(None);
    }
    Ok(serde_json::from_slice::<SetControlDto>(body)
        .map_err(|e| ApiError::BadRequest(format!("the body does not read: {e}")))?
        .value)
}

/// A [`SetControlDto`] body's value, which must be there.
fn value_needed(body: &[u8]) -> ApiResult<ControlValue> {
    value_of(body)?.ok_or_else(|| ApiError::BadRequest("the body has no `value`".to_owned()))
}

/// `GET /api/v1/stage`: the Stage and the song's lanes and parts; 409 `no_song` with none open.
pub async fn get_stage(State(state): State<ApiState>) -> ApiResult<Json<StageDto>> {
    state.live().state().stage.map(Json).ok_or(ApiError::NoSong)
}

/// `PUT /api/v1/stage/every`: All parts on (`{"value": true}`) or off, the Stage shown, as the
/// title row's All parts.
pub async fn set_every(
    State(state): State<ApiState>,
    body: axum::body::Bytes,
) -> ApiResult<Json<StageDto>> {
    let every = match value_needed(&body)? {
        ControlValue::Bool(every) => every,
        _ => return Err(ApiError::BadRequest("`value` is true or false".to_owned())),
    };
    stage(&state, StageCommand::Every(every)).await
}

/// `PUT /api/v1/stage/band`: the parts band over the Stage shown (`{"value": true}`) or hidden,
/// as the title row's Parts band. Shown from All parts, it is shown once the Stage is.
pub async fn set_band(
    State(state): State<ApiState>,
    body: axum::body::Bytes,
) -> ApiResult<Json<StageDto>> {
    let band = match value_needed(&body)? {
        ControlValue::Bool(band) => band,
        _ => return Err(ApiError::BadRequest("`value` is true or false".to_owned())),
    };
    stage(&state, StageCommand::Band(band)).await
}

/// `PUT /api/v1/song/browsing`: the song list on the app's screen (`{"value": true}`), as the
/// title row's ‹ Songs, the song paused and kept open; or back to the song open (`false`), as the
/// list's *Back to the song*, 409 `no_song` with none open. Answers 204.
pub async fn set_browsing(
    State(state): State<ApiState>,
    body: axum::body::Bytes,
) -> ApiResult<StatusCode> {
    let browsing = match value_needed(&body)? {
        ControlValue::Bool(browsing) => browsing,
        _ => return Err(ApiError::BadRequest("`value` is true or false".to_owned())),
    };
    ask(&state, move |app| app.browse(browsing)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `PUT /api/v1/song/panel`: opens a side panel on the app's screen (`{"value": "lanes"}`), as
/// its tab does, or closes the one open (`{"value": null}`, or no body).
pub async fn set_panel(
    State(state): State<ApiState>,
    body: axum::body::Bytes,
) -> ApiResult<StatusCode> {
    let panel = match value_of(&body)? {
        None => None,
        Some(ControlValue::Name(panel)) => Some(panel),
        Some(_) => {
            return Err(ApiError::BadRequest(
                "`value` is a panel's name or null".to_owned(),
            ));
        }
    };
    ask(&state, move |app| app.show_panel(panel)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `PUT /api/v1/stage/dividers/{divider}`: moves a divider to `{"value": percent}` of its split,
/// as a drag on the room between two boxes; it snaps and stops as a drag does.
pub async fn set_divider(
    State(state): State<ApiState>,
    RoutePath(divider): RoutePath<String>,
    body: axum::body::Bytes,
) -> ApiResult<Json<StageDto>> {
    let divider = place(&divider, "divider")?;
    let percent = match value_needed(&body)? {
        ControlValue::Number(percent) => percent,
        _ => return Err(ApiError::BadRequest("`value` is a percent".to_owned())),
    };
    stage(&state, StageCommand::Divider(divider, percent)).await
}

/// `POST /api/v1/stage/lanes/{lane}/move`: drops a lane on another's box, as Arrange does: on an
/// edge it docks there, on the middle the two swap. JSON, [`MoveLaneDto`].
pub async fn move_lane(
    State(state): State<ApiState>,
    RoutePath(lane): RoutePath<String>,
    body: Result<Json<MoveLaneDto>, JsonRejection>,
) -> ApiResult<Json<StageDto>> {
    let Json(MoveLaneDto { onto, to }) = body.map_err(not_read)?;
    stage(&state, StageCommand::Move { lane, onto, to }).await
}

/// `PUT /api/v1/stage/layout`: stands the lanes as `{"value": "A|(B/C)"}` says, as a shape picked
/// from Arrange's *Shapes*.
pub async fn set_layout(
    State(state): State<ApiState>,
    body: axum::body::Bytes,
) -> ApiResult<Json<StageDto>> {
    let layout = match value_needed(&body)? {
        ControlValue::Name(layout) => layout,
        _ => {
            return Err(ApiError::BadRequest(
                "`value` is a layout's text".to_owned(),
            ));
        }
    };
    stage(&state, StageCommand::Layout(layout)).await
}

/// `POST /api/v1/lanes`: a new lane, as *New lane* makes it; JSON, [`NewLaneOptionDto`] with
/// `part` or `shows`.
pub async fn new_lane(
    State(state): State<ApiState>,
    body: Result<Json<NewLaneOptionDto>, JsonRejection>,
) -> ApiResult<Json<StageDto>> {
    let Json(with) = body.map_err(not_read)?;
    if with.part.is_some() == with.shows.is_some() {
        return Err(ApiError::BadRequest(
            "a new lane is made with a `part` or what it `shows`".to_owned(),
        ));
    }
    stage(&state, StageCommand::NewLane(with)).await
}

/// `POST /api/v1/lanes/clear`: every part off its lane, as the app's `0`: the lanes of notes go
/// with them, those of chords and lyrics stay. The admin asks twice before it sends it.
pub async fn clear_lanes(State(state): State<ApiState>) -> ApiResult<Json<StageDto>> {
    stage(&state, StageCommand::ClearLanes).await
}

/// `DELETE /api/v1/lanes/{lane}`: removes a lane; its parts go on no lane.
pub async fn delete_lane(
    State(state): State<ApiState>,
    RoutePath(lane): RoutePath<String>,
) -> ApiResult<Json<StageDto>> {
    stage(&state, StageCommand::RemoveLane(lane)).await
}

/// `PUT /api/v1/lanes/{lane}/name`: names a lane; JSON, [`NameDto`], an empty name taking its
/// name away.
pub async fn rename_lane(
    State(state): State<ApiState>,
    RoutePath(lane): RoutePath<String>,
    body: Result<Json<NameDto>, JsonRejection>,
) -> ApiResult<Json<StageDto>> {
    let Json(NameDto { name }) = body.map_err(not_read)?;
    stage(
        &state,
        StageCommand::RenameLane(lane, name.trim().to_owned()),
    )
    .await
}

/// `PUT /api/v1/lanes/{lane}/letter`: the lane takes `{"value": "B"}`'s letter and B takes its,
/// each keeping its settings and parts.
pub async fn swap_letters(
    State(state): State<ApiState>,
    RoutePath(lane): RoutePath<String>,
    body: axum::body::Bytes,
) -> ApiResult<Json<StageDto>> {
    let other = match value_needed(&body)? {
        ControlValue::Name(other) => other,
        _ => {
            return Err(ApiError::BadRequest(
                "`value` is a lane's letter".to_owned(),
            ));
        }
    };
    stage(&state, StageCommand::SwapLetters(lane, other)).await
}

/// `PUT /api/v1/lanes/{lane}/settings/{setting}`: one of a lane's switches (`i-play`, `solo`,
/// `hide`: `true`, `false`, or no body to turn it over), `wait` (`true`, or no body: wait mode
/// waits on this lane of notes), or settings (a value's name, as the lane's `settings` list them).
pub async fn lane_setting(
    State(state): State<ApiState>,
    RoutePath((lane, setting)): RoutePath<(String, String)>,
    body: axum::body::Bytes,
) -> ApiResult<Json<StageDto>> {
    let value = value_of(&body)?;
    stage(
        &state,
        StageCommand::LaneSetting {
            lane,
            setting,
            value,
        },
    )
    .await
}

/// `PUT /api/v1/parts/{part}/settings/{setting}`: one of a part's: `lane` (`none`, a letter or
/// `new`), `mute` and `solo` (`true`, `false`, or no body to turn it over), `color` (`#rrggbb`,
/// or no body for its kind's).
pub async fn part_setting(
    State(state): State<ApiState>,
    RoutePath((part, setting)): RoutePath<(String, String)>,
    body: axum::body::Bytes,
) -> ApiResult<Json<StageDto>> {
    let part = place(&part, "part")?;
    let value = value_of(&body)?;
    stage(
        &state,
        StageCommand::PartSetting {
            part,
            setting,
            value,
        },
    )
    .await
}

/// `PUT /api/v1/parts/chord-part`: the chord part, `{"value": 2}` (a part's number) or
/// `{"value": "auto"}`.
pub async fn set_chord_part(
    State(state): State<ApiState>,
    body: axum::body::Bytes,
) -> ApiResult<Json<StageDto>> {
    let part = match value_needed(&body)? {
        ControlValue::Name(auto) if auto == "auto" => None,
        ControlValue::Number(part) => Some(
            usize::try_from(part)
                .map_err(|_| ApiError::BadRequest(format!("{part} is not a part")))?,
        ),
        ControlValue::Name(part) => Some(place(&part, "part")?),
        ControlValue::Bool(_) => {
            return Err(ApiError::BadRequest(
                "`value` is a part or `auto`".to_owned(),
            ));
        }
    };
    stage(&state, StageCommand::ChordPart(part)).await
}

/// `POST /api/v1/parts/{part}/spotlight`: finds the part's notes on the screen for two seconds,
/// as pressing its number in the app's Parts panel; picks the part too.
pub async fn spotlight_part(
    State(state): State<ApiState>,
    RoutePath(part): RoutePath<String>,
) -> ApiResult<Json<StageDto>> {
    let part = place(&part, "part")?;
    stage(&state, StageCommand::Spotlight(part)).await
}

/// `POST /api/v1/parts/{part}/pick`: picks the part out in the app's Lanes and Parts panels, as
/// a click on its name there; nothing else changes.
pub async fn pick_part(
    State(state): State<ApiState>,
    RoutePath(part): RoutePath<String>,
) -> ApiResult<Json<StageDto>> {
    let part = place(&part, "part")?;
    stage(&state, StageCommand::Pick(part)).await
}

/// `PUT /api/v1/lanes/{lane}/open`: the lane's parts shown in the app's Lanes panel
/// (`{"value": true}`) or folded away, as a click on the lane's header there.
pub async fn open_lane(
    State(state): State<ApiState>,
    RoutePath(lane): RoutePath<String>,
    body: axum::body::Bytes,
) -> ApiResult<Json<StageDto>> {
    let open = match value_needed(&body)? {
        ControlValue::Bool(open) => open,
        _ => return Err(ApiError::BadRequest("`value` is true or false".to_owned())),
    };
    stage(&state, StageCommand::OpenLane(lane, open)).await
}

/// `POST /api/v1/lanes/{lane}/spotlight`: finds the lane's parts' notes on the screen for two
/// seconds, every other part fading back, as a press on the lane's letter on the admin page.
pub async fn spotlight_lane(
    State(state): State<ApiState>,
    RoutePath(lane): RoutePath<String>,
) -> ApiResult<Json<StageDto>> {
    stage(&state, StageCommand::SpotlightLane(lane)).await
}

/// `POST /api/v1/parts/reset`: every part back as the song opened, as the Parts panel's Reset
/// once confirmed.
pub async fn reset_parts(State(state): State<ApiState>) -> ApiResult<Json<StageDto>> {
    stage(&state, StageCommand::Reset).await
}

/// Asks the app for `command`; answers the Stage as it is then.
async fn stage(state: &ApiState, command: StageCommand) -> ApiResult<Json<StageDto>> {
    ask(state, move |app| app.stage(command)).await.map(Json)
}

/// `POST /api/v1/transport/play`: plays the song open, as `km-api`'s route.
pub async fn play(State(state): State<ApiState>) -> ApiResult<StatusCode> {
    transport(&state, TransportCommand::Play).await
}

/// `POST /api/v1/transport/pause`: pauses it.
pub async fn pause(State(state): State<ApiState>) -> ApiResult<StatusCode> {
    transport(&state, TransportCommand::Pause).await
}

/// `POST /api/v1/transport/restart`: back to its start, or the loop's, as the bottom bar's
/// Restart.
pub async fn restart(State(state): State<ApiState>) -> ApiResult<StatusCode> {
    transport(&state, TransportCommand::Restart).await
}

/// `POST /api/v1/transport/seek`: to a position; JSON, [`SeekDto`].
pub async fn seek(
    State(state): State<ApiState>,
    body: Result<Json<SeekDto>, JsonRejection>,
) -> ApiResult<StatusCode> {
    let Json(SeekDto { position_ms }) =
        body.map_err(|e| ApiError::BadRequest(format!("the body is not a position: {e}")))?;
    transport(&state, TransportCommand::Seek(position_ms)).await
}

/// Asks the app for `command`; answers 204.
async fn transport(state: &ApiState, command: TransportCommand) -> ApiResult<StatusCode> {
    ask(state, move |app| app.transport(command)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/v1/packages`: the packages the song list reads, as `km-api`'s.
pub async fn get_packages(State(state): State<ApiState>) -> ApiResult<Json<Vec<PackageDto>>> {
    ask(&state, Controller::packages).await.map(Json)
}

/// `GET /api/v1/song-library`: the song library this device uses, and how its copy stands.
pub async fn get_song_library(
    State(state): State<ApiState>,
) -> ApiResult<Json<crate::library::SongLibraryDto>> {
    ask(&state, Controller::song_library).await.map(Json)
}

/// `PUT /api/v1/song-library`: uses the library the body names, once it answers as one; 403
/// `password_needed` when it wants its read password, or was given a wrong one.
pub async fn choose_song_library(
    State(state): State<ApiState>,
    body: Result<Json<crate::library::ChooseLibraryRequest>, JsonRejection>,
) -> ApiResult<Json<crate::library::SongLibraryDto>> {
    let Json(asked) =
        body.map_err(|e| ApiError::BadRequest(format!("the body is not a library: {e}")))?;
    ask(&state, move |c| c.choose_song_library(asked))
        .await
        .map(Json)
}

/// `DELETE /api/v1/song-library`: stops using the song library, its copy deleted.
pub async fn leave_song_library(
    State(state): State<ApiState>,
) -> ApiResult<Json<crate::library::SongLibraryDto>> {
    ask(&state, Controller::leave_song_library).await.map(Json)
}

/// `GET /api/v1/song-library/found`: the song libraries on the home network, after a few
/// seconds' look.
pub async fn find_song_libraries(
    State(state): State<ApiState>,
) -> ApiResult<Json<Vec<crate::library::FoundLibraryDto>>> {
    ask(&state, Controller::find_song_libraries).await.map(Json)
}

/// `DELETE /api/v1/admin/packages/{id}`: takes a package away, `km-api`'s route: a song library's,
/// which every device using it then loses too. The app refuses it ([`Controller::remove_package`]).
pub async fn remove_package(
    State(state): State<ApiState>,
    RoutePath(id): RoutePath<String>,
) -> ApiResult<Json<ReportDto>> {
    ask(&state, move |c| c.remove_package(&id))
        .await
        .map(|report| Json(ReportDto { report }))
}

/// `GET /api/v1/favorites/folders`: the favorites folders, which `POST /favorites` names one of.
pub async fn get_folders(State(state): State<ApiState>) -> ApiResult<Json<Vec<FolderDto>>> {
    ask(&state, Controller::folders).await.map(Json)
}

/// `POST /api/v1/admin/packages/upload`: packages, and MIDI or KAR files, sent to the app, as
/// `km-api`'s route of the same name sends packages to its machine.
///
/// Multipart, any number of [`FILE_FIELD`] parts, each named by its file's name, which says what it
/// is ([`FILE_EXTENSIONS`]). Each is written to the app's own folder as it arrives, then taken as a
/// file opened in the app is; the answer says what came of each, in the app's words.
pub async fn upload_files(
    State(state): State<ApiState>,
    form: Result<Multipart, MultipartRejection>,
) -> ApiResult<Json<ReportDto>> {
    let mut form = form.map_err(|e| ApiError::BadRequest(format!("not a multipart form: {e}")))?;
    let dir = state
        .controller()
        .upload_dir()
        .join(format!("upload-{}", random_name()));
    let received = receive_files(&mut form, &dir).await;
    let report = match received {
        Ok(files) if files.is_empty() => {
            Err(ApiError::BadRequest(format!("no `{FILE_FIELD}` part")))
        }
        Ok(files) => add_files(&state, files).await,
        Err(e) => Err(e),
    };
    let _ = tokio::fs::remove_dir_all(&dir).await;
    // And the app's folder, unless another request is using it: nothing is left behind.
    if let Some(parent) = dir.parent() {
        let _ = tokio::fs::remove_dir(parent).await;
    }
    report.map(|report| Json(ReportDto { report }))
}

/// Writes every file of `form` into `dir`, in the order sent: each one's path and the name it was
/// sent as.
async fn receive_files(form: &mut Multipart, dir: &Path) -> ApiResult<Vec<(PathBuf, String)>> {
    let mut files = Vec::new();
    while let Some(field) = form
        .next_field()
        .await
        .map_err(|e| read_failed(&e.to_string(), e.status(), MAX_PACKAGE_BYTES))?
    {
        if field.name() != Some(FILE_FIELD) {
            continue;
        }
        let name = field
            .file_name()
            .map(safe_name)
            .filter(|name| !name.is_empty())
            .ok_or_else(|| ApiError::BadRequest("a file was sent with no name".to_owned()))?;
        if !takes(&name) {
            return Err(ApiError::NotTaken(format!(
                "{name} is not a package or a MIDI or KAR file"
            )));
        }
        // Two files of one name in a request each keep their own folder, and their name.
        let path = dir.join((files.len() + 1).to_string()).join(&name);
        write_field(field, &path).await?;
        files.push((path, name));
    }
    Ok(files)
}

/// Adds each file received, in order, and joins what the app said of each.
async fn add_files(state: &ApiState, files: Vec<(PathBuf, String)>) -> ApiResult<String> {
    ask(state, move |app| {
        let said: Result<Vec<String>, ControlError> = files
            .iter()
            .map(|(path, name)| app.add_file(path, name))
            .collect();
        said.map(|said| said.join("\n"))
    })
    .await
}

/// Whether `name` is a file `POST /admin/packages/upload` takes, by its extension.
fn takes(name: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| FILE_EXTENSIONS.iter().any(|k| e.eq_ignore_ascii_case(k)))
}

/// A file's name as sent, cut to its last part and rid of what a file's name may not hold, so it
/// can name a file in the app's folder.
fn safe_name(sent: &str) -> String {
    let last = sent.rsplit(['/', '\\']).next().unwrap_or_default();
    let cleaned: String = last
        .chars()
        .map(|c| match c {
            ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    cleaned.trim().trim_start_matches('.').to_owned()
}

/// Sixteen random hex digits, to name a request's own folder.
fn random_name() -> String {
    let mut bytes = [0_u8; 8];
    let _ = getrandom::fill(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Writes `field` into a new file at `path`, a piece at a time.
async fn write_field(mut field: Field<'_>, path: &Path) -> ApiResult<()> {
    let cannot = |e: std::io::Error| ApiError::Internal(format!("the file cannot be kept: {e}"));
    if let Some(dir) = path.parent() {
        tokio::fs::create_dir_all(dir).await.map_err(cannot)?;
    }
    let mut file = tokio::fs::File::create(path).await.map_err(cannot)?;
    while let Some(piece) = field
        .chunk()
        .await
        .map_err(|e| read_failed(&e.to_string(), e.status(), MAX_PACKAGE_BYTES))?
    {
        file.write_all(&piece).await.map_err(cannot)?;
    }
    file.flush().await.map_err(cannot)
}

/// `GET /api/v1/favorites`: the favorites, as the file the favorites list exports.
pub async fn get_favorites(State(state): State<ApiState>) -> ApiResult<Response> {
    ask(&state, Controller::favorites).await.map(file_response)
}

/// `POST /api/v1/favorites`: a favorites file added, taking nothing away. Multipart: the file in
/// [`FILE_FIELD`], and the folder its songs go into in [`FOLDER_FIELD`].
pub async fn post_favorites(
    State(state): State<ApiState>,
    form: Result<Multipart, MultipartRejection>,
) -> ApiResult<Json<ReportDto>> {
    let (text, name, folder) = read_text_form(form).await?;
    let into = match folder.as_deref().map(str::trim) {
        None | Some("") => None,
        Some(index) => Some(index.parse::<usize>().map_err(|_| {
            ApiError::BadRequest(format!("`{FOLDER_FIELD}` is not a folder's number"))
        })?),
    };
    let report = ask(&state, move |app| app.add_favorites(&text, &name, into)).await?;
    Ok(Json(ReportDto { report }))
}

/// `GET /api/v1/song/views`: the song open's views, as a file.
pub async fn get_song_views(State(state): State<ApiState>) -> ApiResult<Response> {
    ask(&state, Controller::song_views).await.map(file_response)
}

/// `POST /api/v1/song/views`: views added to the song open, as views read off a QR code are: those
/// of a name it has replace its own, the others are added, none is taken away. Multipart, the file
/// in [`FILE_FIELD`].
pub async fn post_song_views(
    State(state): State<ApiState>,
    form: Result<Multipart, MultipartRejection>,
) -> ApiResult<Json<ReportDto>> {
    let (text, _, _) = read_text_form(form).await?;
    let report = ask(&state, move |app| app.add_song_views(&text)).await?;
    Ok(Json(ReportDto { report }))
}

/// A form of one text file in [`FILE_FIELD`], and perhaps a [`FOLDER_FIELD`]: the file's text, the
/// name it was sent as, and the folder.
async fn read_text_form(
    form: Result<Multipart, MultipartRejection>,
) -> ApiResult<(String, String, Option<String>)> {
    let mut form = form.map_err(|e| ApiError::BadRequest(format!("not a multipart form: {e}")))?;
    let mut text = None;
    let mut name = String::new();
    let mut folder = None;
    while let Some(field) = form
        .next_field()
        .await
        .map_err(|e| read_failed(&e.to_string(), e.status(), MAX_TEXT_BYTES))?
    {
        match field.name() {
            Some(FILE_FIELD) => {
                name = field.file_name().map(safe_name).unwrap_or_default();
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| read_failed(&e.to_string(), e.status(), MAX_TEXT_BYTES))?;
                // A file that is not text is the app's to call damaged, in its own words.
                text = Some(String::from_utf8_lossy(&bytes).into_owned());
            }
            Some(FOLDER_FIELD) => {
                folder = Some(
                    field
                        .text()
                        .await
                        .map_err(|e| read_failed(&e.to_string(), e.status(), MAX_TEXT_BYTES))?,
                );
            }
            _ => {}
        }
    }
    let text = text.ok_or_else(|| ApiError::BadRequest(format!("no `{FILE_FIELD}` part")))?;
    Ok((text, name, folder))
}

/// A file given out: JSON, saved under its name.
fn file_response(file: FileOut) -> Response {
    (
        [
            (
                header::CONTENT_TYPE,
                "application/json; charset=utf-8".to_owned(),
            ),
            (header::CONTENT_DISPOSITION, attachment(&file.name)),
        ],
        file.bytes,
    )
        .into_response()
}

/// `attachment` with `name`: plainly for an old browser, its letters outside ASCII as `_`, and
/// whole as `filename*` for every other.
fn attachment(name: &str) -> String {
    let plain: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_graphic() && c != '"' && c != '\\' || c == ' ' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let encoded: String = name
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect();
    format!("attachment; filename=\"{plain}\"; filename*=UTF-8''{encoded}")
}

/// `GET /api/v1/songs`: a page of the song list, as `km-api`'s route of the same name: the songs
/// the search ([`SongsParams`]) finds, under one of the song list's filters and perhaps one
/// language, in its order.
pub async fn get_songs(
    State(state): State<ApiState>,
    params: Result<Query<SongsParams>, QueryRejection>,
) -> ApiResult<Json<SongPageDto>> {
    let Query(params) =
        params.map_err(|e| ApiError::BadRequest(format!("the query does not read: {e}")))?;
    let search = song_search(params)?;
    ask(&state, move |app| app.songs(search)).await.map(Json)
}

/// The search `params` asks for, or why it cannot be read.
fn song_search(params: SongsParams) -> ApiResult<SongSearch> {
    let needs = |value: Option<usize>, name: &str| {
        value.ok_or_else(|| ApiError::BadRequest(format!("this filter needs `{name}`")))
    };
    let filter = match params.filter.as_deref().map(str::trim) {
        None | Some("" | "all") => SongFilterDto::All,
        Some("recent") => SongFilterDto::Recent,
        Some("favorites") => SongFilterDto::Favorites(needs(params.folder, "folder")?),
        Some("package") => SongFilterDto::Package(needs(params.package, "package")?),
        Some("files") => SongFilterDto::Files,
        Some(other) => {
            return Err(ApiError::BadRequest(format!(
                "there is no filter `{other}`"
            )));
        }
    };
    Ok(SongSearch {
        query: params.q.unwrap_or_default(),
        filter,
        language: params.language.filter(|l| !l.trim().is_empty()),
        offset: params.offset.unwrap_or(0),
        limit: params
            .limit
            .unwrap_or(SongSearch::PAGE)
            .clamp(1, SongSearch::MOST),
    })
}

/// `GET /api/v1/songs/languages`: the languages the songs are in, for `GET /songs?language=`.
pub async fn get_languages(State(state): State<ApiState>) -> ApiResult<Json<Vec<LanguageDto>>> {
    ask(&state, Controller::languages).await.map(Json)
}

/// `POST /api/v1/songs/open`: opens a song of the song list on the app's screen, as a tap on it;
/// JSON, [`OpenSongDto`]. Answers the song opened.
pub async fn open_song(
    State(state): State<ApiState>,
    body: Result<Json<OpenSongDto>, JsonRejection>,
) -> ApiResult<Json<NowPlayingDto>> {
    let Json(OpenSongDto { key }) = body.map_err(not_read)?;
    ask(&state, move |app| app.open_song(&key)).await.map(Json)
}

/// `POST /api/v1/favorites/folders`: makes a favorites folder, last; JSON, [`NameDto`].
pub async fn make_folder(
    State(state): State<ApiState>,
    body: Result<Json<NameDto>, JsonRejection>,
) -> ApiResult<Json<ReportDto>> {
    let Json(NameDto { name }) = body.map_err(not_read)?;
    folder_command(&state, FolderCommand::Make(named(name)?)).await
}

/// `PUT /api/v1/favorites/folders/{folder}/name`: renames a favorites folder; JSON, [`NameDto`].
pub async fn rename_folder(
    State(state): State<ApiState>,
    RoutePath(folder): RoutePath<String>,
    body: Result<Json<NameDto>, JsonRejection>,
) -> ApiResult<Json<ReportDto>> {
    let folder = place(&folder, "folder")?;
    let Json(NameDto { name }) = body.map_err(not_read)?;
    folder_command(&state, FolderCommand::Rename(folder, named(name)?)).await
}

/// `DELETE /api/v1/favorites/folders/{folder}`: deletes a favorites folder, its songs leaving
/// it; never the last.
pub async fn delete_folder(
    State(state): State<ApiState>,
    RoutePath(folder): RoutePath<String>,
) -> ApiResult<Json<ReportDto>> {
    let folder = place(&folder, "folder")?;
    folder_command(&state, FolderCommand::Delete(folder)).await
}

/// `POST /api/v1/favorites/folders/{folder}/songs`: puts a song in a favorites folder, or takes it
/// out, as its star's list does; JSON, [`FileSongDto`].
pub async fn file_song(
    State(state): State<ApiState>,
    RoutePath(folder): RoutePath<String>,
    body: Result<Json<FileSongDto>, JsonRejection>,
) -> ApiResult<Json<ReportDto>> {
    let folder = place(&folder, "folder")?;
    let Json(FileSongDto { key, put }) = body.map_err(not_read)?;
    folder_command(&state, FolderCommand::File { folder, key, put }).await
}

/// Asks the app for `command`; answers what it said.
async fn folder_command(state: &ApiState, command: FolderCommand) -> ApiResult<Json<ReportDto>> {
    let report = ask(state, move |app| app.favorites_folder(command)).await?;
    Ok(Json(ReportDto { report }))
}

/// `POST /api/v1/song/views/save`: saves the parts as they are as a new view of the song open;
/// JSON, [`SaveViewDto`], or no body for the next "View N".
pub async fn save_view(
    State(state): State<ApiState>,
    body: axum::body::Bytes,
) -> ApiResult<Json<ReportDto>> {
    let name = if body.iter().all(u8::is_ascii_whitespace) {
        None
    } else {
        serde_json::from_slice::<SaveViewDto>(&body)
            .map_err(|e| ApiError::BadRequest(format!("the body does not read: {e}")))?
            .name
            .filter(|name| !name.trim().is_empty())
    };
    view_command(&state, ViewCommand::Save(name)).await
}

/// `POST /api/v1/song/views/{view}/update`: saves the parts as they are into a view, keeping its
/// name and place, as the Views list's line for the view put back and changed since.
pub async fn update_view(
    State(state): State<ApiState>,
    RoutePath(view): RoutePath<String>,
) -> ApiResult<Json<ReportDto>> {
    let view = place(&view, "view")?;
    view_command(&state, ViewCommand::Update(view)).await
}

/// `POST /api/v1/song/views/{view}/apply`: puts a view back.
pub async fn apply_view(
    State(state): State<ApiState>,
    RoutePath(view): RoutePath<String>,
) -> ApiResult<Json<ReportDto>> {
    let view = place(&view, "view")?;
    view_command(&state, ViewCommand::Apply(view)).await
}

/// `PUT /api/v1/song/views/{view}/name`: renames a view; JSON, [`NameDto`].
pub async fn rename_view(
    State(state): State<ApiState>,
    RoutePath(view): RoutePath<String>,
    body: Result<Json<NameDto>, JsonRejection>,
) -> ApiResult<Json<ReportDto>> {
    let view = place(&view, "view")?;
    let Json(NameDto { name }) = body.map_err(not_read)?;
    view_command(&state, ViewCommand::Rename(view, named(name)?)).await
}

/// `DELETE /api/v1/song/views/{view}`: deletes a view.
pub async fn delete_view(
    State(state): State<ApiState>,
    RoutePath(view): RoutePath<String>,
) -> ApiResult<Json<ReportDto>> {
    let view = place(&view, "view")?;
    view_command(&state, ViewCommand::Delete(view)).await
}

/// Asks the app for `command`; answers what it said.
async fn view_command(state: &ApiState, command: ViewCommand) -> ApiResult<Json<ReportDto>> {
    let report = ask(state, move |app| app.song_view(command)).await?;
    Ok(Json(ReportDto { report }))
}

/// A place in a list, as a path names it: a folder or a view.
fn place(text: &str, what: &str) -> ApiResult<usize> {
    text.parse()
        .map_err(|_| ApiError::BadRequest(format!("`{text}` is not a {what}'s number")))
}

/// A name given, trimmed; an empty one is refused.
fn named(name: String) -> ApiResult<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(ApiError::BadRequest("the name is empty".to_owned()));
    }
    Ok(name.to_owned())
}

/// A JSON body that does not read.
fn not_read(e: JsonRejection) -> ApiError {
    ApiError::BadRequest(format!("the body does not read: {e}"))
}

/// `POST /api/v1/admin/login`: the code, given once by the page, kept in its cookie; `km-api`'s
/// route of the same name. JSON, [`LoginRequest`]. A wrong code is counted, as every one is.
pub async fn login(State(state): State<ApiState>, request: Request) -> ApiResult<Response> {
    let peer = request
        .extensions()
        .get::<ConnectInfo<std::net::SocketAddr>>()
        .map(|info| info.0.ip());
    let body = axum::body::to_bytes(request.into_body(), 4096)
        .await
        .map_err(|e| ApiError::BadRequest(format!("the body does not read: {e}")))?;
    let LoginRequest { code } = serde_json::from_slice(&body)
        .map_err(|e| ApiError::BadRequest(format!("the body is not a code: {e}")))?;
    state.check_code(peer, &code)?;
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, auth::set_cookie(code.trim()))],
    )
        .into_response())
}

/// `GET /api/v1/admin/password`: whether the network is asked for the code the app made or a
/// password the person chose. Never the secret itself.
pub async fn get_password(State(state): State<ApiState>) -> Json<PasswordDto> {
    Json(PasswordDto {
        chosen: state.secret().chosen(),
    })
}

/// `POST /api/v1/admin/password`: KaraokeMachine's route of the same name. The person's own
/// password, kept by the app and asked for from now on; the browser that sent it gets it as its
/// cookie, so it stays signed in, and every other browser and remote is asked again. One that is
/// not [`auth::is_password`] is refused with a 400, and changes nothing.
pub async fn set_password(
    State(state): State<ApiState>,
    body: Result<Json<SetPasswordDto>, JsonRejection>,
) -> ApiResult<Response> {
    let Json(SetPasswordDto { password }) =
        body.map_err(|e| ApiError::BadRequest(format!("the body is not a password: {e}")))?;
    if !auth::is_password(&password) {
        return Err(ApiError::BadRequest(format!(
            "a password is {} to {} letters, digits and signs, with no space",
            auth::PASSWORD_MIN,
            auth::PASSWORD_MAX
        )));
    }
    let kept = password.clone();
    ask(&state, move |c| c.set_password(&kept)).await?;
    state.secret().set(&password, true);
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, auth::set_cookie(&password))],
    )
        .into_response())
}

/// A body that stopped being readable: larger than `limit`, or broken off.
fn read_failed(why: &str, status: StatusCode, limit: usize) -> ApiError {
    if status == StatusCode::PAYLOAD_TOO_LARGE {
        ApiError::TooLarge(format!(
            "that is larger than this app takes: {} MB",
            limit / 1024 / 1024
        ))
    } else {
        ApiError::BadRequest(format!("the form does not read: {why}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sent_name_keeps_its_last_part_and_nothing_a_file_may_not_hold() {
        assert_eq!(safe_name("C:\\songs\\Für Elise.mid"), "Für Elise.mid");
        assert_eq!(safe_name("../../etc/passwd"), "passwd");
        assert_eq!(safe_name("a:b?.kar"), "a_b_.kar");
        assert_eq!(safe_name("..."), "");
    }

    #[test]
    fn only_packages_and_songs_are_taken() {
        assert!(takes("Bach.pmpkg"));
        assert!(takes("song.MID"));
        assert!(takes("song.kar"));
        assert!(!takes("song.mp3"));
        assert!(!takes("pmpkg"));
    }

    #[test]
    fn a_name_is_saved_plainly_and_whole() {
        assert_eq!(
            attachment("Für Elise views.json"),
            "attachment; filename=\"F_r Elise views.json\"; \
             filename*=UTF-8''F%C3%BCr%20Elise%20views.json"
        );
    }
}
