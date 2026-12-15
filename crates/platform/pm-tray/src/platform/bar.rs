//! The icon in the bar, on the two platforms that have a bar to put one in: Windows and macOS.

use std::sync::{Arc, OnceLock};

use anyhow::Result;

use super::{
    Command, Item, Spec, Tray, command_for, id_of, items_for, label_of, left_click, tooltip,
};

/// What a [`Tray`] holds here: the icon.
pub(crate) struct Held {
    _icon: tray_icon::TrayIcon,
}

/// Puts the icon in the bar. Call it from inside a running event loop.
///
/// `on` is called on the platform's own event thread whenever somebody picks something; the shell
/// forwards it to its event loop rather than acting there.
///
/// **A failure here is not fatal and the caller must not treat it as one**: an icon that could not
/// be made is a blemish, and a program that refuses to run over one is a bug.
///
/// # Errors
///
/// When the platform would not make the menu or the icon.
pub fn build(spec: Spec, on: impl Fn(Command) + Send + Sync + 'static) -> Result<Tray> {
    use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem};
    use tray_icon::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

    let menu = Menu::new();
    for item in items_for(&spec) {
        match item {
            // Disabled on purpose: the address is there to be read, not clicked.
            Item::Address => menu.append(&MenuItem::new(&spec.url, false, None))?,
            Item::Separator => menu.append(&PredefinedMenuItem::separator())?,
            Item::Command(command) => menu.append(&MenuItem::with_id(
                id_of(command),
                label_of(command),
                true,
                None,
            ))?,
        }
    }

    let on: Arc<dyn Fn(Command) + Send + Sync> = Arc::new(on);
    route_menu_events(Arc::clone(&on));

    let clicked = left_click(&spec);
    TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            on(clicked);
        }
    }));

    let mut builder = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        // A tile, so not a template: its silhouette would be a solid square.
        .with_icon_as_template(false)
        .with_tooltip(tooltip(spec.title, &spec.url));
    if let Some(icon) = super::os::icon(spec.icon_png) {
        builder = builder.with_icon(icon);
    }

    // **Windows only**: there a left click opens the thing and a right click its menu; on macOS a
    // click on a status item *is* how its menu opens.
    #[cfg(windows)]
    {
        builder = builder.with_menu_on_left_click(false);
    }

    Ok(Tray {
        _held: Held {
            _icon: builder.build()?,
        },
    })
}

/// Where a picked menu item is sent, whichever menu it was picked from: process-wide, as `muda`'s
/// own handler slot is.
static FORWARD: OnceLock<Arc<dyn Fn(Command) + Send + Sync>> = OnceLock::new();

/// Points `muda`'s one handler at `on`, if nothing has pointed it anywhere yet.
///
/// Called by [`build`] and by `install_app_menu`, and the first wins: both hand over a forwarder
/// onto the one event loop, so which one does not matter. The handler captures nothing and looks
/// the forwarder up, so the two `OnceCell`s cannot disagree.
pub(crate) fn route_menu_events(on: Arc<dyn Fn(Command) + Send + Sync>) {
    use tray_icon::menu::MenuEvent;

    let _ = FORWARD.set(on);
    MenuEvent::set_event_handler(Some(|event: MenuEvent| {
        if let Some(command) = command_for(event.id.as_ref())
            && let Some(forward) = FORWARD.get()
        {
            forward(command);
        }
    }));
}
