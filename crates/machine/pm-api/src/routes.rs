//! Every path, in one place.
//!
//! The paths are `km-api`'s wherever it has the route, so a client written for one reads the other:
//! `/state`, `/events`, `/packages`, `/songs`, `/transport/…`, `/admin/packages/upload`,
//! `/admin/login` and `/debug/play-upload`; a name is set with `PUT …/name`, as `km-api` renames a
//! singer. The favorites, the song's views and the panels have no `km-api` route, and take paths
//! of their own, as do the Stage, the lanes and the parts. `/discover` answers without the code, as
//! `km-api`'s does, for a remote's sweep (`crate::discover`). Every route is in
//! `docs/architecture/api.md`, which is the contract: **whatever a page does, a route does**, and
//! a page uses no route that is not there.
//!
//! **Who may use a route is not in its path**, as it is in `km-api`: everything from this device,
//! and everything from the network with the code ([`crate::server::guard`]).

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::{delete, get, post, put};

use crate::connect::API_PATH;
use crate::error::ApiError;
use crate::handlers;
use crate::server::{ApiState, guard, versioned};

/// The routes this API serves, as `(method, path under /api/v1)`; what the tests walk.
pub const ROUTES: &[(&str, &str)] = &[
    ("GET", "/discover"),
    ("GET", "/state"),
    ("GET", "/events"),
    ("GET", "/packages"),
    ("GET", "/song-library"),
    ("PUT", "/song-library"),
    ("DELETE", "/song-library"),
    ("GET", "/song-library/found"),
    ("GET", "/songs"),
    ("GET", "/songs/languages"),
    ("POST", "/songs/open"),
    ("GET", "/favorites/folders"),
    ("POST", "/favorites/folders"),
    ("PUT", "/favorites/folders/{folder}/name"),
    ("DELETE", "/favorites/folders/{folder}"),
    ("POST", "/favorites/folders/{folder}/songs"),
    ("GET", "/favorites"),
    ("POST", "/favorites"),
    ("GET", "/song/views"),
    ("POST", "/song/views"),
    ("POST", "/song/views/save"),
    ("POST", "/song/views/{view}/update"),
    ("POST", "/song/views/{view}/apply"),
    ("PUT", "/song/views/{view}/name"),
    ("DELETE", "/song/views/{view}"),
    ("PUT", "/song/browsing"),
    ("PUT", "/song/panel"),
    ("GET", "/panels"),
    ("GET", "/panels/{panel}"),
    ("POST", "/panels/{panel}/controls/{control}"),
    ("GET", "/stage"),
    ("PUT", "/stage/every"),
    ("PUT", "/stage/band"),
    ("PUT", "/stage/dividers/{divider}"),
    ("POST", "/stage/lanes/{lane}/move"),
    ("PUT", "/stage/layout"),
    ("POST", "/lanes"),
    ("POST", "/lanes/clear"),
    ("DELETE", "/lanes/{lane}"),
    ("PUT", "/lanes/{lane}/name"),
    ("PUT", "/lanes/{lane}/letter"),
    ("PUT", "/lanes/{lane}/settings/{setting}"),
    ("PUT", "/lanes/{lane}/open"),
    ("POST", "/lanes/{lane}/spotlight"),
    ("PUT", "/parts/{part}/settings/{setting}"),
    ("PUT", "/parts/chord-part"),
    ("POST", "/parts/{part}/spotlight"),
    ("POST", "/parts/{part}/pick"),
    ("POST", "/parts/reset"),
    ("POST", "/transport/play"),
    ("POST", "/transport/pause"),
    ("POST", "/transport/restart"),
    ("POST", "/transport/seek"),
    ("POST", "/admin/packages/upload"),
    ("DELETE", "/admin/packages/{id}"),
    ("POST", "/admin/login"),
    ("GET", "/admin/password"),
    ("POST", "/admin/password"),
    ("POST", "/debug/play-upload"),
];

/// A little over a route's largest file, for its other fields and the form's own bytes.
const fn limit(file: usize) -> DefaultBodyLimit {
    DefaultBodyLimit::max(file + 64 * 1024)
}

/// What a host other than the app adds to its routes: a song library's (`pm-library`).
pub struct Extra {
    /// Its own page and files in place of the app's admin page; `None` serves the app's.
    pub page: Option<Router<ApiState>>,
    /// Routes behind the guard, as the app's are: the code from the network. At their full paths.
    pub guarded: Router<ApiState>,
    /// Routes the guard never sees, which guard themselves (a library's read password). At their
    /// full paths.
    pub open: Router<ApiState>,
}

impl Default for Extra {
    fn default() -> Self {
        Self {
            page: None,
            guarded: Router::new(),
            open: Router::new(),
        }
    }
}

/// The router, guarded: the API under `/api/v1`, and the admin page that uses it.
pub fn router(state: ApiState) -> Router {
    router_with(state, Extra::default())
}

/// The router, as [`router`], with what `extra` adds: the app's routes are a song library's too,
/// with the same meaning, so a client sends a package to either the same way.
pub fn router_with(state: ApiState, extra: Extra) -> Router {
    let api = Router::new()
        .route("/discover", get(handlers::get_discover))
        .route("/state", get(handlers::get_state))
        .route("/events", get(handlers::events))
        .route("/packages", get(handlers::get_packages))
        .route(
            "/song-library",
            get(handlers::get_song_library)
                .put(handlers::choose_song_library)
                .delete(handlers::leave_song_library),
        )
        .route("/song-library/found", get(handlers::find_song_libraries))
        .route("/songs", get(handlers::get_songs))
        .route("/songs/languages", get(handlers::get_languages))
        .route("/songs/open", post(handlers::open_song))
        .route(
            "/favorites/folders",
            get(handlers::get_folders).post(handlers::make_folder),
        )
        .route(
            "/favorites/folders/{folder}/name",
            put(handlers::rename_folder),
        )
        .route(
            "/favorites/folders/{folder}",
            delete(handlers::delete_folder),
        )
        .route(
            "/favorites/folders/{folder}/songs",
            post(handlers::file_song),
        )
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
        .route("/song/views/save", post(handlers::save_view))
        .route("/song/views/{view}/update", post(handlers::update_view))
        .route("/song/views/{view}/apply", post(handlers::apply_view))
        .route("/song/views/{view}/name", put(handlers::rename_view))
        .route("/song/views/{view}", delete(handlers::delete_view))
        .route("/song/browsing", put(handlers::set_browsing))
        .route("/song/panel", put(handlers::set_panel))
        .route("/panels", get(handlers::get_panels))
        .route("/panels/{panel}", get(handlers::get_panel))
        .route(
            "/panels/{panel}/controls/{control}",
            post(handlers::set_control),
        )
        .route("/stage", get(handlers::get_stage))
        .route("/stage/every", put(handlers::set_every))
        .route("/stage/band", put(handlers::set_band))
        .route("/stage/dividers/{divider}", put(handlers::set_divider))
        .route("/stage/lanes/{lane}/move", post(handlers::move_lane))
        .route("/stage/layout", put(handlers::set_layout))
        .route("/lanes", post(handlers::new_lane))
        .route("/lanes/clear", post(handlers::clear_lanes))
        .route("/lanes/{lane}", delete(handlers::delete_lane))
        .route("/lanes/{lane}/name", put(handlers::rename_lane))
        .route("/lanes/{lane}/letter", put(handlers::swap_letters))
        .route(
            "/lanes/{lane}/settings/{setting}",
            put(handlers::lane_setting),
        )
        .route("/lanes/{lane}/open", put(handlers::open_lane))
        .route("/lanes/{lane}/spotlight", post(handlers::spotlight_lane))
        .route(
            "/parts/{part}/settings/{setting}",
            put(handlers::part_setting),
        )
        .route("/parts/chord-part", put(handlers::set_chord_part))
        .route("/parts/{part}/spotlight", post(handlers::spotlight_part))
        .route("/parts/{part}/pick", post(handlers::pick_part))
        .route("/parts/reset", post(handlers::reset_parts))
        .route("/transport/play", post(handlers::play))
        .route("/transport/pause", post(handlers::pause))
        .route("/transport/restart", post(handlers::restart))
        .route("/transport/seek", post(handlers::seek))
        .route(
            "/admin/packages/upload",
            post(handlers::upload_files).layer(limit(handlers::MAX_PACKAGE_BYTES)),
        )
        .route("/admin/packages/{id}", delete(handlers::remove_package))
        .route("/admin/login", post(handlers::login))
        .route(
            "/admin/password",
            get(handlers::get_password).post(handlers::set_password),
        )
        .route(
            "/debug/play-upload",
            post(handlers::play_upload).layer(limit(handlers::MAX_UPLOAD_BYTES)),
        )
        .fallback(unknown_endpoint)
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            versioned,
        ));
    let page = extra.page.unwrap_or_else(crate::page::routes);
    Router::new()
        .nest(API_PATH, api)
        .merge(page)
        .merge(extra.guarded)
        .layer(axum::middleware::from_fn_with_state(state.clone(), guard))
        // After the guard's layer, which wraps only the routes before it.
        .merge(extra.open)
        .fallback(unknown_endpoint)
        .with_state(state)
}

/// Anything not routed: a JSON 404, so a client always reads one shape.
async fn unknown_endpoint(uri: axum::http::Uri) -> ApiError {
    ApiError::NotFound(format!("no endpoint at {}", uri.path()))
}
