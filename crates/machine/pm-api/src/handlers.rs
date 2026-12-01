//! One function per route.

use axum::Json;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{Multipart, State};
use pm_pkg::SongEntry;

use crate::discover::Discovery;
use crate::dto::StateDto;
use crate::error::{ApiError, ApiResult};
use crate::server::ApiState;

/// The largest song `POST /debug/play-upload` takes, with its entry.
///
/// A MIDI file is kilobytes; the largest in a corpus of half a million is a few megabytes.
pub const MAX_UPLOAD_BYTES: usize = 16 * 1024 * 1024;

/// The multipart field carrying the song's MIDI or KAR file, as in `km-api`.
pub const FILE_FIELD: &str = "file";

/// The multipart field carrying the song's package entry, as JSON: its parts, fixes and transpose.
///
/// The same [`SongEntry`] a package's manifest holds, so a song sent here plays exactly as it would
/// from the package being built.
pub const ENTRY_FIELD: &str = "entry";

/// `GET /api/v1/discover`
///
/// Always answers; it says only what the app is.
pub async fn discover(State(state): State<ApiState>) -> Json<Discovery> {
    Json(state.discovery())
}

/// `POST /api/v1/debug/play-upload`
///
/// A song sent in the body, played at once: `km-api`'s route of the same name, which is how a
/// curator hears a song where it will be played. Multipart, with [`FILE_FIELD`] holding the file
/// and [`ENTRY_FIELD`] its package entry; both are required.
pub async fn play_upload(
    State(state): State<ApiState>,
    form: Result<Multipart, MultipartRejection>,
) -> ApiResult<Json<StateDto>> {
    let mut form = form.map_err(|e| ApiError::BadRequest(format!("not a multipart form: {e}")))?;
    let mut midi = None;
    let mut entry = None;
    while let Some(field) = form
        .next_field()
        .await
        .map_err(|e| read_failed(&e.to_string(), e.status()))?
    {
        match field.name() {
            Some(FILE_FIELD) => {
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| read_failed(&e.to_string(), e.status()))?;
                midi = Some(bytes.to_vec());
            }
            Some(ENTRY_FIELD) => {
                let text = field
                    .text()
                    .await
                    .map_err(|e| read_failed(&e.to_string(), e.status()))?;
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
    let controller = state.controller();
    // Off the runtime: the app parses the file before it answers.
    let now = tokio::task::spawn_blocking(move || controller.play_upload(midi, entry))
        .await
        .map_err(|e| ApiError::Internal(format!("the play stopped: {e}")))??;
    tracing::info!(title, "playing a song sent to the API");
    Ok(Json(StateDto {
        now_playing: Some(now),
    }))
}

/// A body that stopped being readable: too large, or broken off.
fn read_failed(why: &str, status: axum::http::StatusCode) -> ApiError {
    if status == axum::http::StatusCode::PAYLOAD_TOO_LARGE {
        ApiError::TooLarge(format!(
            "the song is larger than {} MB",
            MAX_UPLOAD_BYTES / 1024 / 1024
        ))
    } else {
        ApiError::BadRequest(format!("the form does not read: {why}"))
    }
}
