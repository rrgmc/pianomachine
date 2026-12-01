//! The shared state, the guard, binding and serving.

use std::borrow::Cow;
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::sync::Arc;
use std::thread::JoinHandle;

use axum::extract::Request;
use axum::http::header;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::discover::{API_PATH, APP, DISCOVERY_VERSION, Discovery};
use crate::error::ApiError;
use crate::machine::Controller;

/// What every request shares: the app, and the port it was reached on.
#[derive(Clone)]
pub struct ApiState {
    controller: Arc<dyn Controller>,
    port: u16,
}

impl ApiState {
    /// The state for `controller`, served on `port`.
    pub fn new(controller: Arc<dyn Controller>, port: u16) -> Self {
        Self { controller, port }
    }

    /// The app.
    #[must_use]
    pub fn controller(&self) -> Arc<dyn Controller> {
        Arc::clone(&self.controller)
    }

    /// What `GET /discover` answers.
    #[must_use]
    pub fn discovery(&self) -> Discovery {
        Discovery {
            v: DISCOVERY_VERSION,
            name: self.controller.name(),
            app: Cow::Borrowed(APP),
            version: Cow::Borrowed(env!("CARGO_PKG_VERSION")),
            api: Cow::Borrowed(API_PATH),
            port: self.port,
            song_count: self.controller.song_count(),
            debug_enabled: true,
        }
    }
}

/// Refuses what did not come from a program on this computer.
///
/// The listener is on the loopback address, so nothing on the network reaches it; what remains is a
/// page in a browser on this computer. A `Host` that is not the loopback is a DNS name rebound to it,
/// and an `Origin` is a page posting a form or a script fetching: neither is a client of this API,
/// which never sends one.
pub async fn guard(request: Request, next: Next) -> Response {
    let headers = request.headers();
    if let Some(host) = headers.get(header::HOST) {
        let loopback = host.to_str().is_ok_and(is_loopback_host);
        if !loopback {
            return ApiError::Forbidden("only this computer may use this API".to_owned())
                .into_response();
        }
    }
    if headers.contains_key(header::ORIGIN) {
        return ApiError::Forbidden("a web page may not use this API".to_owned()).into_response();
    }
    next.run(request).await
}

/// Whether a `Host` header names the loopback: `127.0.0.1`, `localhost` or `[::1]`, with any port.
#[must_use]
pub fn is_loopback_host(host: &str) -> bool {
    let name = if let Some(rest) = host.strip_prefix('[') {
        rest.split(']').next().unwrap_or_default()
    } else {
        host.rsplit_once(':').map_or(host, |(name, _)| name)
    };
    if name.eq_ignore_ascii_case("localhost") {
        return true;
    }
    name.parse::<std::net::IpAddr>()
        .is_ok_and(|ip| ip.is_loopback())
}

/// The API, served on a thread of its own until dropped.
pub struct Server {
    port: u16,
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Server {
    /// Listens on `127.0.0.1:port` (0 for any free port) and serves `controller` there.
    ///
    /// Binds before it returns, so a port in use is an error here rather than a log line later.
    pub fn start(port: u16, controller: Arc<dyn Controller>) -> std::io::Result<Self> {
        let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port)))?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("api")
            .enable_all()
            .build()?;
        let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
        let router = crate::routes::router(ApiState::new(controller, port));
        let thread = std::thread::Builder::new()
            .name("api".to_owned())
            .spawn(move || {
                runtime.block_on(async move {
                    let listener = match tokio::net::TcpListener::from_std(listener) {
                        Ok(listener) => listener,
                        Err(e) => {
                            tracing::error!("the API cannot listen: {e}");
                            return;
                        }
                    };
                    let served = axum::serve(listener, router)
                        .with_graceful_shutdown(async {
                            let _ = stopped.await;
                        })
                        .await;
                    if let Err(e) = served {
                        tracing::error!("the API stopped: {e}");
                    }
                });
            })?;
        tracing::info!(port, "API listening on 127.0.0.1");
        Ok(Self {
            port,
            stop: Some(stop),
            thread: Some(thread),
        })
    }

    /// The port it listens on.
    #[must_use]
    pub fn port(&self) -> u16 {
        self.port
    }
}

impl Drop for Server {
    fn drop(&mut self) {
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
            "192.168.1.2:7370",
            "localhost.example.com",
            "127.0.0.1.nip.io",
            "[fe80::1]:7370",
        ] {
            assert!(!is_loopback_host(host), "{host}");
        }
    }
}
