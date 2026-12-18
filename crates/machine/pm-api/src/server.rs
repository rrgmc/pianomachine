//! The shared state, the guard, binding and serving.

use std::net::{IpAddr, SocketAddr, TcpListener};
use std::sync::{Arc, PoisonError, RwLock};
use std::thread::JoinHandle;

use axum::extract::connect_info::Connected;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{HeaderMap, Method, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::serve::{IncomingStream, Listener};
use tokio::sync::watch;

use crate::auth::{self, Tries};
use crate::connect::{API_PATH, Reach};
use crate::error::ApiError;
use crate::live::Live;
use crate::machine::Controller;
use crate::routes::Extra;

/// The code the network is asked for, which may change while the server runs: the six digits the
/// app made, or a password the person chose ([`Secret::chosen`]).
#[derive(Debug)]
pub struct Secret {
    now: RwLock<(Arc<str>, bool)>,
}

impl Secret {
    /// The secret `code`, a password the person chose when `chosen`.
    #[must_use]
    pub fn new(code: &str, chosen: bool) -> Self {
        Self {
            now: RwLock::new((code.into(), chosen)),
        }
    }

    /// The code asked for now.
    #[must_use]
    pub fn code(&self) -> Arc<str> {
        Arc::clone(&self.now.read().unwrap_or_else(PoisonError::into_inner).0)
    }

    /// Whether it is a password the person chose, rather than the code the app made.
    #[must_use]
    pub fn chosen(&self) -> bool {
        self.now.read().unwrap_or_else(PoisonError::into_inner).1
    }

    /// Asks for `code` from now on, a password the person chose when `chosen`. A browser or a
    /// remote holding the old one is asked again.
    pub fn set(&self, code: &str, chosen: bool) {
        *self.now.write().unwrap_or_else(PoisonError::into_inner) = (code.into(), chosen);
    }
}

/// What every request shares: the app, what it shows, its code and the wrong codes counted.
#[derive(Clone)]
pub struct ApiState {
    controller: Arc<dyn Controller>,
    live: Arc<Live>,
    secret: Arc<Secret>,
    tries: Arc<Tries>,
    stopping: watch::Receiver<bool>,
}

impl ApiState {
    /// The state for `controller`, showing `live`, whose code the network is asked for is
    /// `secret`'s. `stopping` turns true when the server stops, which ends the live channel's
    /// streams.
    pub fn new(
        controller: Arc<dyn Controller>,
        live: Arc<Live>,
        secret: Arc<Secret>,
        stopping: watch::Receiver<bool>,
    ) -> Self {
        Self {
            controller,
            live,
            secret,
            tries: Arc::new(Tries::default()),
            stopping,
        }
    }

    /// The app.
    #[must_use]
    pub fn controller(&self) -> Arc<dyn Controller> {
        Arc::clone(&self.controller)
    }

    /// What the app shows.
    #[must_use]
    pub fn live(&self) -> Arc<Live> {
        Arc::clone(&self.live)
    }

    /// The code the network is asked for, which a password route changes.
    #[must_use]
    pub fn secret(&self) -> &Secret {
        &self.secret
    }

    /// Turns true when the server stops.
    #[must_use]
    pub fn stopping(&self) -> watch::Receiver<bool> {
        self.stopping.clone()
    }

    /// Checks `given` from `from`: `Ok` when it is the code, else why not, with the wrong code
    /// counted. Refused before it is compared while `from`, or everyone, has spent the budget.
    pub fn check_code(&self, from: Option<IpAddr>, given: &str) -> Result<(), ApiError> {
        // A request with no peer, which only a test driving the router builds, counts as one.
        let from = from.unwrap_or(IpAddr::from([0, 0, 0, 0]));
        if !self.tries.may_try(from) {
            return Err(ApiError::TooManyTries);
        }
        if auth::matches(&self.secret.code(), given) {
            self.tries.right(from);
            Ok(())
        } else {
            tracing::info!(%from, "a wrong code");
            self.tries.wrong(from);
            Err(ApiError::WrongCode)
        }
    }
}

/// The route that takes the code itself, which the network reaches without it.
pub const LOGIN_PATH: &str = "/api/v1/admin/login";

/// The route that says what the app is, which the network reaches without the code: a remote
/// looking for apps asks it of every address ([`crate::discover`]).
pub const DISCOVER_PATH: &str = "/api/v1/discover";

/// The paths the network reaches without the code: the route that takes it, the route that says
/// what the app is (what its mDNS announcement says too), and the admin page and its files, which
/// hold nothing and ask for the code themselves.
fn open_path(path: &str) -> bool {
    path == LOGIN_PATH || path == DISCOVER_PATH || crate::page::is_page_path(path)
}

/// The code a request gives: in [`auth::HEADER`], from a program, or in [`auth::COOKIE`], from
/// a page.
pub fn given_code(headers: &HeaderMap) -> Option<String> {
    headers
        .get(auth::HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
        .or_else(|| auth::read_cookie(headers, auth::COOKIE))
}

/// Whether a request comes from another site's page: a write it did not make here (a form or a
/// fetch, which [`sm_web_guard::is_cross_site_headers`] finds by `Sec-Fetch-Site` and `Origin`),
/// or a script of another site reading, which sends an `Origin` naming it.
pub fn from_another_site(method: &Method, headers: &HeaderMap) -> bool {
    if sm_web_guard::is_cross_site_headers(method, headers) {
        return true;
    }
    let Some(origin) = headers.get(header::ORIGIN) else {
        return false;
    };
    let host = headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let origin = origin.to_str().unwrap_or_default();
    origin
        .strip_prefix("http://")
        .or_else(|| origin.strip_prefix("https://"))
        != Some(host)
}

/// Lets in what this device sends, and what the network sends with the code.
///
/// - **From another site's page, never**: its `Origin` or `Sec-Fetch-Site` names another site.
///   A page the app serves sends its own, and a program sends neither.
/// - **From this device (the loopback address) with no code**, as the Package Builder's ▶ needs,
///   unless the `Host` is not the loopback: a DNS name rebound to it, which a page elsewhere can
///   make a browser here send.
/// - **From the network, with the code**, in a header or a page's cookie, but for the route that
///   takes it ([`LOGIN_PATH`]), the one that says what the app is ([`DISCOVER_PATH`]) and the admin page's own paths ([`crate::page`]). A wrong code is counted ([`Tries`]), and too many lately are
///   refused before they are compared.
///
/// The peer is the connection's, which [`Server`] records; a request with none (only a test
/// driving the router builds one) counts as from the network.
pub async fn guard(State(state): State<ApiState>, request: Request, next: Next) -> Response {
    let headers = request.headers();
    if from_another_site(request.method(), headers) {
        return ApiError::Forbidden("a page of another site may not use this API".to_owned())
            .into_response();
    }
    let peer = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|info| info.0.ip());
    let here = peer.is_some_and(|ip| ip.is_loopback());
    if here {
        if let Some(host) = headers.get(header::HOST)
            && !host.to_str().is_ok_and(is_loopback_host)
        {
            return ApiError::Forbidden(
                "only this device may use this API without the code".to_owned(),
            )
            .into_response();
        }
        return next.run(request).await;
    }
    if open_path(request.uri().path()) {
        return next.run(request).await;
    }
    match given_code(headers) {
        Some(given) => match state.check_code(peer, &given) {
            Ok(()) => next.run(request).await,
            Err(refused) => refused.into_response(),
        },
        None => ApiError::CodeNeeded.into_response(),
    }
}

/// Gives every reply of the API but the live channel's the version of the last change the app
/// has published ([`crate::live::VERSION_HEADER`]), read after the handler has answered: a
/// command's handler answers once the app has applied it and published what changed, so the
/// version its reply carries is one the change is in by. A client that showed the change at once
/// keeps showing it until the live channel reaches that version.
pub async fn versioned(State(state): State<ApiState>, request: Request, next: Next) -> Response {
    let events = request.uri().path().ends_with("/events");
    let mut response = next.run(request).await;
    if !events {
        let version = state.live().version();
        response.headers_mut().insert(
            crate::live::VERSION_HEADER,
            axum::http::HeaderValue::from(version),
        );
    }
    response
}

pub use sm_web_guard::is_loopback_host;

/// The API, served on a thread of its own until dropped.
pub struct Server {
    port: u16,
    reach: Reach,
    secret: Arc<Secret>,
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    stopping: watch::Sender<bool>,
    thread: Option<JoinHandle<()>>,
}

impl Server {
    /// Listens on `port` (0 for any free port) as far as `reach` says, and serves `controller`
    /// there, showing `live`, asking the network for `code`.
    ///
    /// Binds before it returns, so a port in use is an error here rather than a log line later.
    pub fn start(
        port: u16,
        reach: Reach,
        code: &str,
        controller: Arc<dyn Controller>,
        live: Arc<Live>,
    ) -> std::io::Result<Self> {
        Self::start_with(port, reach, code, controller, live, Extra::default())
    }

    /// As [`Server::start`], serving what `extra` adds beside the app's routes: a song library's.
    pub fn start_with(
        port: u16,
        reach: Reach,
        code: &str,
        controller: Arc<dyn Controller>,
        live: Arc<Live>,
        extra: Extra,
    ) -> std::io::Result<Self> {
        let listener = TcpListener::bind(SocketAddr::from((reach.bind_address(), port)))?;
        Self::serve(listener, reach, code, controller, live, extra, |listener| {
            listener
        })
    }

    /// A test's home network: listens on the loopback address only, on a port of the system's
    /// choosing, and sees each connection as coming from the address `peer` holds when it is
    /// accepted, so the guard, the code, the cookie and the wrong codes counted run over a real
    /// socket with no address but the loopback listened on, and no firewall asked.
    ///
    /// Only a test can have one: it exists with the `testing` feature, which no release builds,
    /// and the peer is the test's own value, never anything a client sends.
    ///
    /// # Errors
    ///
    /// When no port can be had.
    #[cfg(any(test, feature = "testing"))]
    pub fn start_seen_from(
        peer: &crate::testing::Peer,
        code: &str,
        controller: Arc<dyn Controller>,
        live: Arc<Live>,
    ) -> std::io::Result<Self> {
        Self::start_seen_from_with(peer, code, controller, live, Extra::default())
    }

    /// As [`Server::start_seen_from`], with what `extra` adds: a song library's test.
    ///
    /// # Errors
    ///
    /// When no port can be had.
    #[cfg(any(test, feature = "testing"))]
    pub fn start_seen_from_with(
        peer: &crate::testing::Peer,
        code: &str,
        controller: Arc<dyn Controller>,
        live: Arc<Live>,
        extra: Extra,
    ) -> std::io::Result<Self> {
        use axum::serve::ListenerExt as _;
        let listener = TcpListener::bind(SocketAddr::from((Reach::ThisDevice.bind_address(), 0)))?;
        let peer = peer.clone();
        Self::serve(
            listener,
            Reach::HomeNetwork,
            code,
            controller,
            live,
            extra,
            // A tap that does nothing: axum gives the address a listener accepts with as the
            // connection's `ConnectInfo` for a `TapIo` of any listener, and otherwise for its
            // own listeners only.
            move |listener| crate::testing::SeenFrom::new(listener, peer).tap_io(|_| {}),
        )
    }

    /// Serves `controller` on `listener`, already bound, through what `wrap` makes of it: the
    /// listener itself but for a test's home network.
    fn serve<L>(
        listener: TcpListener,
        reach: Reach,
        code: &str,
        controller: Arc<dyn Controller>,
        live: Arc<Live>,
        extra: Extra,
        wrap: impl FnOnce(tokio::net::TcpListener) -> L + Send + 'static,
    ) -> std::io::Result<Self>
    where
        L: Listener<Addr = SocketAddr>,
        for<'a> SocketAddr: Connected<IncomingStream<'a, L>>,
    {
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("api")
            .enable_all()
            .build()?;
        let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
        let (stopping, stopping_seen) = watch::channel(false);
        let secret = Arc::new(Secret::new(code, false));
        let router = crate::routes::router_with(
            ApiState::new(controller, live, Arc::clone(&secret), stopping_seen),
            extra,
        );
        let thread = std::thread::Builder::new()
            .name("api".to_owned())
            .spawn(move || {
                runtime.block_on(async move {
                    let listener = match tokio::net::TcpListener::from_std(listener) {
                        Ok(listener) => wrap(listener),
                        Err(e) => {
                            tracing::error!("the API cannot listen: {e}");
                            return;
                        }
                    };
                    let served = axum::serve(
                        listener,
                        router.into_make_service_with_connect_info::<SocketAddr>(),
                    )
                    .with_graceful_shutdown(async {
                        let _ = stopped.await;
                    })
                    .await;
                    if let Err(e) = served {
                        tracing::error!("the API stopped: {e}");
                    }
                });
            })?;
        tracing::info!(port, ?reach, "API listening at {API_PATH}");
        Ok(Self {
            port,
            reach,
            secret,
            stop: Some(stop),
            stopping,
            thread: Some(thread),
        })
    }

    /// The port it listens on.
    #[must_use]
    pub fn port(&self) -> u16 {
        self.port
    }

    /// Who it listens to.
    #[must_use]
    pub fn reach(&self) -> Reach {
        self.reach
    }

    /// Asks the network for `code` from now on, a password the person chose when `chosen`: the
    /// app's own screen making a new code, or a password chosen when the server starts.
    pub fn set_code(&self, code: &str, chosen: bool) {
        self.secret.set(code, chosen);
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        // The live channel's streams end first, so the graceful stop has no open stream to wait
        // for.
        let _ = self.stopping.send(true);
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_loopback_is_recognized_in_every_spelling_and_nothing_else_is() {
        for host in [
            "127.0.0.1",
            "127.0.0.1:7370",
            "localhost",
            "LOCALHOST:7370",
            "[::1]",
            "[::1]:7370",
            "127.4.5.6:1",
        ] {
            assert!(is_loopback_host(host), "{host}");
        }
        for host in [
            "evil.example",
            "evil.example:7370",
            "10.0.0.2:7370",
            "localhost.example.com",
            "127.0.0.1.nip.io",
            "[fe80::1]:7370",
        ] {
            assert!(!is_loopback_host(host), "{host}");
        }
    }

    #[test]
    fn only_the_way_to_give_the_code_and_the_page_are_open() {
        for path in ["/api/v1/admin/login", "/", "/admin/", "/static/admin.js"] {
            assert!(open_path(path), "{path}");
        }
        for path in [
            "/api/v1/state",
            "/api/v1/admin/packages/upload",
            "/api/v1/events",
        ] {
            assert!(!open_path(path), "{path}");
        }
    }
}
