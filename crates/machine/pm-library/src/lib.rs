//! The song library: one computer holds the home's packages, and every PianoMachine on the home
//! network that uses it lists them beside its own.
//!
//! **No screen and no sound.** It needs packages, the API's guard and a page, and nothing that
//! draws or plays, so it runs on a desktop in another room or a box with no monitor. The decisions
//! are `docs/decisions/library.md`, and how it is built `docs/architecture/library.md`.
//!
//! **The app's routes, from the app's code.** `pm_api::routes::router_with` serves the app's whole
//! surface over [`LibraryHost`], so `GET /api/v1/discover` (`app: "pm-library"`),
//! `GET /api/v1/packages`, `POST /api/v1/admin/packages/upload` and
//! `DELETE /api/v1/admin/packages/{id}` mean what they mean on an app, behind the same code with the
//! same counted tries. What this crate adds is beside them, under
//! [`pm_api::library::LIBRARY_PREFIX`]: the packages' manifest and files for a device's copy
//! (`sm-mirror`), behind the read password when one is set; the read password's login; and the
//! owner's summary, name and read password, behind the code. And its page at `/admin/`
//! ([`page`]).
//!
//! Where to look: [`settings`] for the files, [`host`] for the packages and the controller, and
//! [`Library`] for how they are put together and served; [`run`] for the command line,
//! [`autostart`] for starting at sign-in, and `desktop` for the icon in the bar and the window
//! (the `desktop` feature, on Windows and macOS).

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::extract::{ConnectInfo, Path, Request};
use axum::http::{HeaderMap, StatusCode};
use axum::middleware::{Next, from_fn, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use pm_api::library::{
    AUTOSTART_PATH, AutostartRequest, LOGIN_PATH, MANIFEST_PATH, NAME_PATH, PasswordRequest,
    READ_PASSWORD_PATH, ReadPasswordRequest, ReadToken, SUMMARY_PATH, SummaryDto,
};
use pm_api::routes::Extra;
use pm_api::{ApiError, ApiState, Live, Reach, Server};
use sm_web_guard::LoginError;

pub mod autostart;
pub mod host;
pub mod page;
pub mod run;
pub mod settings;
mod stop;

// The icon in the bar and the window: Windows and macOS, with the `desktop` feature. Never Linux,
// where `wry` and `tray-icon` link libraries at load time that a library box does not have.
#[cfg(all(feature = "desktop", any(windows, target_os = "macos")))]
mod desktop;

/// The library's name as a program: its window, its icon's tooltip, its Start menu entry and its
/// macOS bundle.
pub const APP_NAME: &str = "PM Library";

pub use crate::host::LibraryHost;
pub use crate::settings::{Dirs, Settings};

/// A library, ready to serve.
#[derive(Clone)]
pub struct Library {
    host: Arc<LibraryHost>,
    live: Arc<Live>,
}

impl Library {
    /// The library in `dirs`, of build `version`: its folders made, its settings read or made.
    ///
    /// # Errors
    ///
    /// When the folders cannot be made or the settings written.
    pub fn open(dirs: Dirs, version: &str) -> std::io::Result<Self> {
        dirs.create()?;
        clear_uploads(&dirs);
        let settings = Settings::load_or_create(&dirs)?;
        let live = Arc::new(Live::new(pm_api::dto::AppDto {
            name: settings.name.clone(),
            version: version.to_owned(),
            locale: "en".to_owned(),
            id: settings.id.clone(),
            device: settings.name.clone(),
        }));
        Ok(Self {
            host: Arc::new(LibraryHost::new(dirs, version, settings)),
            live,
        })
    }

    /// What the routes reach.
    #[must_use]
    pub fn host(&self) -> Arc<LibraryHost> {
        Arc::clone(&self.host)
    }

    /// What the library adds to the app's routes: its page, its owner's routes behind the code,
    /// and the copy's and the login's, which guard themselves.
    #[must_use]
    pub fn extra(&self) -> Extra {
        let host = self.host();
        let read = host.read_gate();
        let copy: Router<ApiState> = Router::new()
            .route(
                MANIFEST_PATH,
                get({
                    let host = host.clone();
                    move || manifest(host.clone())
                }),
            )
            .route(
                "/library/v1/packages/files/{*name}",
                get({
                    let host = host.clone();
                    move |Path(name): Path<String>, headers: HeaderMap| {
                        let dir = host.dirs().packages_dir();
                        async move { sm_mirror::serve_entry(dir, &name, &headers).await }
                    }
                }),
            )
            .layer(from_fn_with_state(read, sm_web_guard::require_token));
        let open = copy
            .route(
                LOGIN_PATH,
                post({
                    let host = host.clone();
                    move |request: Request| login(host.clone(), request)
                }),
            )
            .layer(from_fn(same_site));
        let guarded = Router::new()
            .route(
                SUMMARY_PATH,
                get({
                    let host = host.clone();
                    move |request: Request| summary(host.clone(), request)
                }),
            )
            .route(
                READ_PASSWORD_PATH,
                put({
                    let host = host.clone();
                    move |Json(asked): Json<ReadPasswordRequest>| {
                        set_read_password(host.clone(), asked)
                    }
                }),
            )
            .route(
                NAME_PATH,
                put({
                    let host = host.clone();
                    move |Json(asked): Json<NameRequest>| rename(host.clone(), asked)
                }),
            )
            .route(
                AUTOSTART_PATH,
                get(|| async { autostart::current().await.map(Json) }).put(
                    |Json(asked): Json<AutostartRequest>| async move {
                        autostart::change(asked.on).await.map(Json)
                    },
                ),
            );
        Extra {
            page: Some(page::routes()),
            guarded,
            open,
        }
    }

    /// Serves the library on `port` of every address, as `reach` says, and announces it.
    ///
    /// # Errors
    ///
    /// When the port cannot be had.
    pub fn serve(&self, port: u16, reach: Reach) -> std::io::Result<Server> {
        let settings = self.host.settings();
        let server = Server::start_with(
            port,
            reach,
            &settings.code,
            self.host(),
            Arc::clone(&self.live),
            self.extra(),
        )?;
        server.set_code(&settings.code, settings.chosen);
        self.host.advertise(server.port());
        Ok(server)
    }

    /// As [`Library::serve`], on a test's home network: see `Server::start_seen_from`.
    ///
    /// # Errors
    ///
    /// When no port can be had.
    #[cfg(feature = "testing")]
    pub fn serve_seen_from(&self, peer: &pm_api::testing::Peer) -> std::io::Result<Server> {
        let settings = self.host.settings();
        let server = Server::start_seen_from_with(
            peer,
            &settings.code,
            self.host(),
            Arc::clone(&self.live),
            self.extra(),
        )?;
        server.set_code(&settings.code, settings.chosen);
        Ok(server)
    }
}

/// `PUT /library/v1/admin/name`'s body.
#[derive(Debug, serde::Deserialize)]
struct NameRequest {
    name: String,
}

/// Empties the upload folder: what a request cut short left there.
fn clear_uploads(dirs: &Dirs) {
    let Ok(entries) = std::fs::read_dir(dirs.upload_dir()) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let _ = if path.is_dir() {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };
    }
}

/// Refuses what another site's page sends, as the app's guard does: the login is open to the
/// network, never to a page elsewhere.
async fn same_site(request: Request, next: Next) -> Response {
    if pm_api::server::from_another_site(request.method(), request.headers()) {
        return ApiError::Forbidden("a page of another site may not use this library".to_owned())
            .into_response();
    }
    next.run(request).await
}

/// The peer a request came from; the unspecified address for a test that drives the router.
fn peer_of(request: &Request) -> IpAddr {
    request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map_or(IpAddr::from([0, 0, 0, 0]), |info| info.0.ip())
}

/// `GET /library/v1/packages/manifest.json`.
async fn manifest(host: Arc<LibraryHost>) -> Response {
    match tokio::task::spawn_blocking(move || host.manifest()).await {
        Ok(Ok(manifest)) => Json(manifest.as_ref().clone()).into_response(),
        Ok(Err(error)) => {
            ApiError::Internal(format!("the packages cannot be listed: {error}")).into_response()
        }
        Err(error) => ApiError::Internal(format!("the request stopped: {error}")).into_response(),
    }
}

/// `POST /library/v1/login`: the read password for a token.
async fn login(host: Arc<LibraryHost>, request: Request) -> Result<Json<ReadToken>, ApiError> {
    let from = peer_of(&request);
    let body = axum::body::to_bytes(request.into_body(), 4096)
        .await
        .map_err(|e| ApiError::BadRequest(format!("the body does not read: {e}")))?;
    let PasswordRequest { password } = serde_json::from_slice(&body)
        .map_err(|e| ApiError::BadRequest(format!("the body is not a password: {e}")))?;
    let gate = host.read_gate();
    let grant = tokio::task::spawn_blocking(move || gate.login(from, &password))
        .await
        .map_err(|e| ApiError::Internal(format!("the request stopped: {e}")))?;
    match grant {
        Ok(grant) => Ok(Json(ReadToken { token: grant.token })),
        Err(LoginError::Rejected) => Err(ApiError::WrongCode),
        Err(LoginError::RateLimited { .. }) => Err(ApiError::TooManyTries),
        Err(LoginError::NotConfigured) => Err(ApiError::Rejected(
            "this library has no read password: anyone may read it".to_owned(),
        )),
        Err(LoginError::BadStoredHash) => Err(ApiError::Internal(
            "the stored read password does not read".to_owned(),
        )),
    }
}

/// `GET /library/v1/admin/summary`, with the code the library made to a browser on this computer
/// only, and a password its owner chose to none.
async fn summary(host: Arc<LibraryHost>, request: Request) -> Json<SummaryDto> {
    let here = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .is_some_and(|info| info.0.ip().is_loopback());
    let port = request
        .headers()
        .get(axum::http::header::HOST)
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.rsplit_once(':'))
        .and_then(|(_, port)| port.parse().ok())
        .unwrap_or(pm_api::library::DEFAULT_PORT);
    let counted = host.clone();
    let (packages, songs) = tokio::task::spawn_blocking(move || counted.counts())
        .await
        .unwrap_or_default();
    let settings = host.settings();
    let addresses = pm_api::connect::rank(&pm_api::connect::interfaces())
        .into_iter()
        .map(|ip| format!("http://{ip}:{port}"))
        .collect();
    Json(SummaryDto {
        id: settings.id,
        name: settings.name,
        version: host.version().to_owned(),
        port,
        addresses,
        code: (here && !settings.chosen).then_some(settings.code),
        packages,
        songs,
        read_password: settings.read_password_hash.is_some(),
    })
}

/// `PUT /library/v1/admin/read-password`.
async fn set_read_password(
    host: Arc<LibraryHost>,
    asked: ReadPasswordRequest,
) -> Result<StatusCode, ApiError> {
    let password = asked.password.filter(|p| !p.trim().is_empty());
    let hash = match password {
        Some(password) => Some(
            tokio::task::spawn_blocking(move || sm_web_guard::hash_password(&password))
                .await
                .map_err(|e| ApiError::Internal(format!("the request stopped: {e}")))?
                .map_err(|e| ApiError::Internal(e.to_string()))?,
        ),
        None => None,
    };
    let set = hash.is_some();
    tokio::task::spawn_blocking(move || {
        host.change(|s| {
            s.read_password_hash = hash;
            // Every token given before ends, whichever way it changed.
            s.read_epoch = s.read_epoch.wrapping_add(1);
        })
    })
    .await
    .map_err(|e| ApiError::Internal(format!("the request stopped: {e}")))?
    .map_err(|e| ApiError::Internal(format!("the settings cannot be written: {e}")))?;
    tracing::info!(set, "the read password changed");
    Ok(StatusCode::NO_CONTENT)
}

/// `PUT /library/v1/admin/name`.
async fn rename(host: Arc<LibraryHost>, asked: NameRequest) -> Result<StatusCode, ApiError> {
    let name = settings::clean_name(&asked.name);
    tokio::task::spawn_blocking(move || host.change(|s| s.name = name))
        .await
        .map_err(|e| ApiError::Internal(format!("the request stopped: {e}")))?
        .map_err(|e| ApiError::Internal(format!("the settings cannot be written: {e}")))?;
    Ok(StatusCode::NO_CONTENT)
}
