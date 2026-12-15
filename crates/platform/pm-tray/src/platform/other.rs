//! Neither an application menu nor an icon bar: Linux, and every platform not Windows or macOS.

use anyhow::Result;

use crate::{AppMenu, Command};

/// No menu bar to hold anything for.
pub(crate) type MenuHeld = ();

/// There is no application menu to put anything in.
///
/// # Errors
///
/// Always.
pub fn install_app_menu(
    _app_name: &str,
    _on: impl Fn(Command) + Send + Sync + 'static,
) -> Result<AppMenu> {
    anyhow::bail!("this platform has no application menu")
}
