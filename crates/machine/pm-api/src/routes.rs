//! Every path, in one place.
//!
//! The paths are `km-api`'s, so a client written for one reads the other: `/api/v1/debug/play-upload`
//! so far. There is no `/discover`: the Package Builder reaches the app on this computer at a port
//! it is given, so it has nothing to discover; see `The app has a control API` in
//! `docs/decisions/interface.md`.

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::post;

use crate::connect::API_PATH;
use crate::error::ApiError;
use crate::handlers;
use crate::server::{ApiState, guard};

/// The routes this API serves, as `(method, path under /api/v1)`; what the tests walk.
pub const ROUTES: &[(&str, &str)] = &[("POST", "/debug/play-upload")];

/// The router, guarded.
pub fn router(state: ApiState) -> Router {
    let api = Router::new()
        .route(
            "/debug/play-upload",
            // A little over the song, for the entry and the form's own bytes.
            post(handlers::play_upload).layer(DefaultBodyLimit::max(
                handlers::MAX_UPLOAD_BYTES + 64 * 1024,
            )),
        )
        .fallback(unknown_endpoint);
    Router::new()
        .nest(API_PATH, api)
        .fallback(unknown_endpoint)
        .layer(axum::middleware::from_fn(guard))
        .with_state(state)
}

/// Anything not routed: a JSON 404, so a client always reads one shape.
async fn unknown_endpoint(uri: axum::http::Uri) -> ApiError {
    ApiError::NotFound(format!("no endpoint at {}", uri.path()))
}
