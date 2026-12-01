//! What `GET /api/v1/discover` says: which app this is, and enough to show it on a list.
//!
//! The payload of `km-api`'s route of the same name, without what PianoMachine has no use for yet
//! (an instance id, reachable URLs, the password state, the optional features).

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

/// The version of this payload.
pub const DISCOVERY_VERSION: u32 = 1;

/// The application's name, so a client that reached a port by mistake knows what it found.
pub const APP: &str = "pianomachine";

/// Where the API lives.
pub const API_PATH: &str = "/api/v1";

/// The answer to `GET /api/v1/discover`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Discovery {
    /// Payload version.
    pub v: u32,
    /// What to call the app on a list.
    pub name: String,
    /// The application, always [`APP`].
    ///
    /// `Cow` rather than `&'static str`, for `km-api`'s reason: a client deserializes this from a
    /// body it just read, which a `&'static str` cannot borrow from.
    pub app: Cow<'static, str>,
    /// The build's version.
    pub version: Cow<'static, str>,
    /// Where the API lives.
    pub api: Cow<'static, str>,
    /// The port.
    pub port: u16,
    /// How many songs its catalog holds, when it could say.
    pub song_count: Option<usize>,
    /// Whether it takes a song sent to `POST /debug/play-upload`.
    ///
    /// Always on while the API is loopback-only; here so a client asks before it sends, as
    /// KaraokeMachine's Builder does.
    pub debug_enabled: bool,
}
