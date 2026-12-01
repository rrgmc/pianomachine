//! HTTP control API for the PianoMachine app.
//!
//! KaraokeMachine's `km-api`, cut to what PianoMachine needs so far: `axum` over `tokio`, JSON in
//! and out, laid out with `km-api`'s modules and paths so a route moves between the two with the
//! least translation. The crate never touches the window, the player or the catalog, only the trait
//! in [`machine`], so the whole surface is testable without them; the `testing` feature supplies an
//! in-memory machine.
//!
//! Where to look:
//!
//! * [`routes`] — every path. Start here.
//! * [`machine`] — the seam: what the API can ask the app to do.
//! * [`dto`] — the wire format, in one place.
//! * [`discover`] — what `GET /api/v1/discover` says about the app.
//! * [`handlers`] — one function per route.
//! * [`server`] — the shared state, the guard, binding and serving.
//!
//! **Loopback only, for now.** The app binds `127.0.0.1`, and [`server`] refuses a request whose
//! `Host` is not the loopback or that carries an `Origin`, so neither a machine on the network nor a
//! page in a browser can reach it. KaraokeMachine's passwords, access list and discovery over mDNS
//! come when the app is meant to be reached from elsewhere.

pub mod connect;
pub mod discover;
pub mod dto;
pub mod error;
pub mod handlers;
pub mod machine;
pub mod routes;
pub mod server;

#[cfg(any(test, feature = "testing"))]
pub mod testing;

pub use crate::connect::DEFAULT_PORT;
pub use crate::discover::Discovery;
pub use crate::error::{ApiError, ApiResult};
pub use crate::machine::{ControlError, Controller};
pub use crate::server::{ApiState, Server};
