//! Every path, in one place.
//!
//! The paths are `km-api`'s wherever it has the route, so a client written for one reads the other:
//! `/state`, `/events`, `/packages`, `/transport/…`, `/admin/packages/upload`, `/admin/login` and
//! `/debug/play-upload`. The favorites, the song's views and the panels have no `km-api` route,
//! and take paths of their own. There is no `/discover`. Every route is in
//! `docs/architecture/api.md`, which is the contract: **whatever a page does, a route does**, and
//! a page uses no route that is not there.
//!
//! **Who may use a route is not in its path**, as it is in `km-api`: everything from this device,
//! and everything from the network with the code ([`crate::server::guard`]).

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::{get, post};

use crate::connect::API_PATH;
use crate::error::ApiError;
use crate::handlers;
use crate::server::{ApiState, guard};

/// The routes this API serves, as `(method, path under /api/v1)`; what the tests walk.
pub const ROUTES: &[(&str, &str)] = &[
    ("GET", "/state"),
    ("GET", "/events"),
    ("GET", "/packages"),
    ("GET", "/favorites/folders"),
    ("GET", "/favorites"),
    ("POST", "/favorites"),
    ("GET", "/song/views"),
    ("POST", "/song/views"),
    ("GET", "/panels"),
    ("GET", "/panels/{panel}"),
    ("POST", "/panels/{panel}/controls/{control}"),
    ("POST", "/transport/play"),
    ("POST", "/transport/pause"),
    ("POST", "/transport/restart"),
    ("POST", "/transport/seek"),
    ("POST", "/admin/packages/upload"),
    ("POST", "/admin/login"),
    ("POST", "/debug/play-upload"),
];

/// A little over a route's largest file, for its other fields and the form's own bytes.
const fn limit(file: usize) -> DefaultBodyLimit {
    DefaultBodyLimit::max(file + 64 * 1024)
}

/// The router, guarded: the API under `/api/v1`.
pub fn router(state: ApiState) -> Router {
    let api = Router::new()
        .route("/state", get(handlers::get_state))
        .route("/events", get(handlers::events))
        .route("/packages", get(handlers::get_packages))
        .route("/favorites/folders", get(handlers::get_folders))
        .route(
            "/favorites",
            get(handlers::get_favorites)
                .post(handlers::post_favorites)
                .layer(limit(handlers::MAX_TEXT_BYTES)),
        )
        .route(
            "/song/views",
            get(handlers::get_song_views)
                .post(handlers::post_song_views)
                .layer(limit(handlers::MAX_TEXT_BYTES)),
        )
        .route("/panels", get(handlers::get_panels))
        .route("/panels/{panel}", get(handlers::get_panel))
        .route(
            "/panels/{panel}/controls/{control}",
            post(handlers::set_control),
        )
        .route("/transport/play", post(handlers::play))
        .route("/transport/pause", post(handlers::pause))
        .route("/transport/restart", post(handlers::restart))
        .route("/transport/seek", post(handlers::seek))
        .route(
            "/admin/packages/upload",
            post(handlers::upload_files).layer(limit(handlers::MAX_PACKAGE_BYTES)),
        )
        .route("/admin/login", post(handlers::login))
        .route(
            "/debug/play-upload",
            post(handlers::play_upload).layer(limit(handlers::MAX_UPLOAD_BYTES)),
        )
        .fallback(unknown_endpoint);
    Router::new()
        .nest(API_PATH, api)
        .fallback(unknown_endpoint)
        .layer(axum::middleware::from_fn_with_state(state.clone(), guard))
        .with_state(state)
}

/// Anything not routed: a JSON 404, so a client always reads one shape.
async fn unknown_endpoint(uri: axum::http::Uri) -> ApiError {
    ApiError::NotFound(format!("no endpoint at {}", uri.path()))
}
