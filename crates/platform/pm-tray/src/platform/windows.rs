//! Windows: the tray's picture, and no application menu.

use anyhow::Result;

use crate::{AppMenu, Command, ICON_ORDINAL};

/// No menu bar to hold anything for.
pub(crate) type MenuHeld = ();

/// The picture, out of this executable's own resources: the ordinal the program's `build.rs`
/// wrote. A build made without `rc.exe` has none, so `None` is an ordinary answer.
pub(crate) fn icon(_png: &[u8]) -> Option<tray_icon::Icon> {
    /// What the notification area draws at, asked for so the `.ico`'s exact 16-pixel frame is
    /// taken rather than the 32-pixel one squashed.
    const TRAY_ICON: u32 = 16;

    match tray_icon::Icon::from_resource(ICON_ORDINAL, Some((TRAY_ICON, TRAY_ICON))) {
        Ok(icon) => Some(icon),
        Err(error) => {
            tracing::debug!(%error, "no icon in this executable; the tray gets the platform's default");
            None
        }
    }
}

/// Windows has an icon bar and no application menu bar.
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
