//! HTTP API for the PianoMachine app.
//!
//! KaraokeMachine's `km-api`, cut to what PianoMachine needs: `axum` over `tokio`, JSON in and
//! out, laid out with `km-api`'s modules and paths so a route moves between the two with the least
//! translation. The crate never touches the window, the player or the catalog, only the trait in
//! [`machine`], so the whole surface is testable without them; the `testing` feature supplies an
//! in-memory machine.
//!
//! Where to look:
//!
//! * [`routes`] — every path. Start here.
//! * [`machine`] — the seam: what the API can ask the app to do.
//! * [`dto`] — the wire format, in one place.
//! * [`handlers`] — one function per route.
//! * [`server`] — the shared state, the guard, binding and serving.
//! * [`live`] — what the app shows a client, and the live channel of what changed.
//! * [`auth`] — the code the home network is asked for.
//! * [`connect`] — the address the app listens on, and the one the home network reaches.
//! * [`discover`] — the app announced on the home network, and the others found there (mDNS).
//! * [`page`] — the admin page at `/admin/`, one client of the routes, and [`words`], its words.
//! * `described` (the `display` feature) — a panel's description to and from its DTO, and a
//!   click on a panel drawn from it as the request to send.
//!
//! **On this device, or the home network behind a code.** The app listens on the loopback address,
//! or on every address when the person chooses the home network ([`connect::Reach`]). From this
//! device nothing is asked, but the `Host` must be the loopback; from the network every request
//! gives the six-digit code the app shows on its screen; from another site's page, nothing is
//! taken ([`server::guard`]).
//!
//! **Everything a page does is a route here**: a page is one client of this API, with no route,
//! form or channel of its own. `docs/architecture/api.md` lists them.

pub mod auth;
pub mod connect;
#[cfg(feature = "display")]
pub mod described;
pub mod discover;
pub mod dto;
pub mod error;
pub mod handlers;
pub mod library;
pub mod live;
pub mod machine;
pub mod page;
pub mod routes;
pub mod server;
pub mod words;

#[cfg(any(test, feature = "testing"))]
pub mod testing;

pub use crate::connect::{API_PATH, DEFAULT_PORT, Reach};
pub use crate::error::{ApiError, ApiResult};
pub use crate::live::{Live, Snapshot, VERSION_HEADER};
pub use crate::machine::{ControlError, Controller, FileOut};
pub use crate::server::{ApiState, Server};
