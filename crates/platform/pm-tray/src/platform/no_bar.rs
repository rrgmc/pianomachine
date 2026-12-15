//! No icon bar: Linux, and every platform that is not Windows or macOS.

use anyhow::Result;

use super::{Command, Spec, Tray};

/// Nothing to hold where nothing was built.
pub(crate) type Held = ();

/// Everywhere else there is no bar to put an icon in; see the crate's documentation for why Linux
/// is one of those places.
///
/// # Errors
///
/// Always.
pub fn build(_spec: Spec, _on: impl Fn(Command) + Send + Sync + 'static) -> Result<Tray> {
    anyhow::bail!("this platform has no icon bar")
}
