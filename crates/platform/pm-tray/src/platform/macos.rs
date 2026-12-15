//! macOS: the application menu bar, and the tray's picture decoded from a PNG.

use anyhow::Result;

use crate::{AppMenu, BarItem, Command, app_menu_items, edit_menu_items, id_of, menu_bar_label};

/// The menu bar, held so it stays installed.
pub(crate) type MenuHeld = tray_icon::menu::Menu;

/// Installs the application menu bar: the product's submenu, ending in Quit (⌘Q), and Edit, with
/// the platform's own editing actions.
///
/// # Errors
///
/// When `muda` would not make a menu.
pub fn install_app_menu(
    app_name: &str,
    on: impl Fn(Command) + Send + Sync + 'static,
) -> Result<AppMenu> {
    use std::sync::Arc;

    use tray_icon::menu::{Menu, Submenu};

    crate::bar::route_menu_events(Arc::new(on));

    let bar = Menu::new();

    let app = Submenu::new(app_name, true);
    bar.append(&app)?;
    for item in app_menu_items() {
        append_bar_item(&app, item, app_name)?;
    }

    let edit = Submenu::new("Edit", true);
    bar.append(&edit)?;
    for item in edit_menu_items() {
        append_bar_item(&edit, item, app_name)?;
    }

    bar.init_for_nsapp();

    Ok(AppMenu { _menu: bar })
}

fn append_bar_item(into: &tray_icon::menu::Submenu, item: BarItem, app_name: &str) -> Result<()> {
    use tray_icon::menu::{MenuItem, PredefinedMenuItem};

    match item {
        BarItem::Separator => into.append(&PredefinedMenuItem::separator())?,
        BarItem::About => into.append(&PredefinedMenuItem::about(None, None))?,
        BarItem::Hide => into.append(&PredefinedMenuItem::hide(None))?,
        BarItem::HideOthers => into.append(&PredefinedMenuItem::hide_others(None))?,
        BarItem::ShowAll => into.append(&PredefinedMenuItem::show_all(None))?,
        BarItem::Undo => into.append(&PredefinedMenuItem::undo(None))?,
        BarItem::Redo => into.append(&PredefinedMenuItem::redo(None))?,
        BarItem::Cut => into.append(&PredefinedMenuItem::cut(None))?,
        BarItem::Copy => into.append(&PredefinedMenuItem::copy(None))?,
        BarItem::Paste => into.append(&PredefinedMenuItem::paste(None))?,
        BarItem::SelectAll => into.append(&PredefinedMenuItem::select_all(None))?,
        BarItem::Command(command) => into.append(&MenuItem::with_id(
            id_of(command),
            menu_bar_label(command, app_name),
            true,
            accelerator_for(command),
        ))?,
    }
    Ok(())
}

/// ⌘Q for Quit; nothing else here has a key.
fn accelerator_for(command: Command) -> Option<tray_icon::menu::accelerator::Accelerator> {
    use tray_icon::menu::accelerator::{Accelerator, CMD_OR_CTRL, Code};

    match command {
        Command::Quit => Some(Accelerator::new(Some(CMD_OR_CTRL), Code::KeyQ)),
        Command::Show | Command::OpenInBrowser => None,
    }
}

/// The picture, decoded from the mark's PNG at the height the menu bar draws at.
pub(crate) fn icon(png: &[u8]) -> Option<tray_icon::Icon> {
    match decode(png) {
        Ok((rgba, width, height)) => match tray_icon::Icon::from_rgba(rgba, width, height) {
            Ok(icon) => Some(icon),
            Err(error) => {
                tracing::warn!(%error, "the mark would not become an icon; the icon in the bar is blank");
                None
            }
        },
        Err(error) => {
            tracing::warn!(%error, "could not decode the mark; the icon in the bar is blank");
            None
        }
    }
}

/// The PNG as RGBA, resized to 44 physical pixels high (22 points on a Retina bar).
fn decode(png: &[u8]) -> Result<(Vec<u8>, u32, u32)> {
    const MENU_BAR_ICON: u32 = 44;

    let decoded = image::load_from_memory_with_format(png, image::ImageFormat::Png)?.to_rgba8();
    let (width, height) = decoded.dimensions();
    if height == 0 || width == 0 {
        anyhow::bail!("the mark has no pixels in it");
    }
    let wanted = (u64::from(width) * u64::from(MENU_BAR_ICON) / u64::from(height)).max(1);
    let wanted = u32::try_from(wanted).unwrap_or(MENU_BAR_ICON);
    let resized = image::imageops::resize(
        &decoded,
        wanted,
        MENU_BAR_ICON,
        image::imageops::FilterType::Lanczos3,
    );
    Ok((resized.into_raw(), wanted, MENU_BAR_ICON))
}
