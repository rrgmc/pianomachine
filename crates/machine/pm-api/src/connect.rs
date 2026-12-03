//! The address the app listens on.

/// The port the app listens on, unless told another.
///
/// **PianoMachine's ports are 7370–7379, and never one of KaraokeMachine's** (8177–8182, and
/// x77–x81 in every hundred from 8200 up, which its checkouts take), so both apps run on one
/// computer and a Builder pointed at one can never reach the other. See `PianoMachine never uses
/// KaraokeMachine's ports` in `docs/decisions/repository.md`.
pub const DEFAULT_PORT: u16 = 7370;

/// Where the API lives, under the base URL.
pub const API_PATH: &str = "/api/v1";

/// The base URL of an app on this computer at `port`, as a client is given it.
#[must_use]
pub fn loopback_url(port: u16) -> String {
    format!("http://127.0.0.1:{port}")
}
