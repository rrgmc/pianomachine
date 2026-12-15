//! Linux, and anything else: no sign-in to start at. As KaraokeMachine's.
//!
//! **A Linux library is a service, not a login.** The box it runs on has nobody signing in, so it
//! starts with the computer, as a systemd service. `--autostart` therefore registers nothing here
//! and says what to do instead, and exits non-zero so a script notices.

use super::{Launch, Registration};

/// What to do on this platform instead.
const INSTEAD: &str = "On Linux the library starts with the computer rather than at sign-in: \
                       `sudo systemctl enable --now pm-library` starts its service now and at \
                       every boot, and `sudo systemctl disable pm-library` stops that.";

pub fn registration() -> Registration {
    Registration::Unavailable(INSTEAD.to_owned())
}

pub fn set(_on: bool, _launch: &Launch) -> anyhow::Result<()> {
    anyhow::bail!("{INSTEAD}")
}
