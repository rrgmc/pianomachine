//! Both ends of a song library's own routes: their paths and bodies, as `km_api::library` is.
//!
//! `pm-library` serves them beside the app's routes, and a device using a library
//! (`pm_machine_core::library`) asks them. The decisions are `docs/decisions/library.md`.
//!
//! | Route | Who may | Does |
//! |---|---|---|
//! | `GET /library/v1/packages/manifest.json` | a reader | every package file, by name, size and SHA-256 (`sm-mirror`) |
//! | `GET /library/v1/packages/files/{name}` | a reader | one of them, by range |
//! | `POST /library/v1/login` | anyone | [`PasswordRequest`] for a [`ReadToken`]; the read password's tries are counted |
//! | `GET /library/v1/admin/summary` | the code | [`SummaryDto`] |
//! | `PUT /library/v1/admin/read-password` | the code | [`ReadPasswordRequest`]: sets the read password, or clears it |
//! | `PUT /library/v1/admin/name` | the code | `{"name"}`: renames the library |
//!
//! A reader is anyone while no read password is set, and else a request with
//! `Authorization: Bearer <token>`. The code is the app's: [`crate::auth::HEADER`] or its cookie,
//! asked of the network only.

use serde::{Deserialize, Serialize};

/// Where a library's own routes are.
pub const LIBRARY_PREFIX: &str = "/library/v1";

/// The packages' manifest, under [`LIBRARY_PREFIX`]; the files are at `…/packages/files/{name}`.
pub const MANIFEST_PATH: &str = "/library/v1/packages/manifest.json";

/// The route that takes the read password.
pub const LOGIN_PATH: &str = "/library/v1/login";

/// The owner's summary.
pub const SUMMARY_PATH: &str = "/library/v1/admin/summary";

/// The route that sets or clears the read password.
pub const READ_PASSWORD_PATH: &str = "/library/v1/admin/read-password";

/// The route that renames the library.
pub const NAME_PATH: &str = "/library/v1/admin/name";

/// The port a library listens on unless told otherwise: the app's block's next free one.
pub const DEFAULT_PORT: u16 = 7372;

/// The read password, sent for a token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PasswordRequest {
    /// The password, as typed.
    pub password: String,
}

/// What the read password is exchanged for, which a device keeps in place of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadToken {
    /// Sent as `Authorization: Bearer <token>` with every read.
    pub token: String,
}

/// A new read password, or `null` to open reading to the home network again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadPasswordRequest {
    /// The password; `None` (or empty) clears it.
    #[serde(default)]
    pub password: Option<String>,
}

/// What the owner's page shows of the library.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SummaryDto {
    /// Its id.
    pub id: String,
    /// What a list calls it.
    pub name: String,
    /// The build's version.
    pub version: String,
    /// The port it listens on.
    pub port: u16,
    /// Where the home network reaches its page, the likeliest first.
    pub addresses: Vec<String>,
    /// Its code, to a browser on the computer it runs on only: seeing that computer is being in
    /// the room.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// How many packages it holds.
    pub packages: usize,
    /// How many songs they hold.
    pub songs: usize,
    /// Whether reading it needs its read password.
    pub read_password: bool,
}
