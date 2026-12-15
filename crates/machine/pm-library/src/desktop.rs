//! The icon in the bar, and the window behind it: the `desktop` feature, on Windows and macOS.
//! KaraokeMachine's `km-library` `desktop`, on PianoMachine's own page and code.
//!
//! **The window is the library's own page**, `/admin/` on the loopback address, in a webview: one
//! page, served by the library, whether it is looked at here or in a browser on another device. On
//! the loopback the page needs no code, as the app's admin page does not on its own computer, so
//! the window needs no signing in (where KaraokeMachine's mints an admin token).
//!
//! **Closing the window hides it; *Quit* on the icon stops the library.** Devices in other rooms
//! depend on it for the whole evening, and somebody closing its window wants it out of the way,
//! not gone. The icon is there from the first start, so it never runs unannounced. With no icon
//! (the bar refused one), closing the window quits, being the only sign the library is running.
//!
//! **A start at sign-in shows the icon and no window**: `--background` on Windows, the launch's
//! own Apple Event on macOS; and the first start on macOS asks once whether to start at sign-in at
//! all. Both are [`platform`]'s, in `desktop/<platform>.rs`.
//!
//! **Never on Linux**: `wry` links libwebkit2gtk and `tray-icon` libayatana-appindicator at load
//! time, so a Linux library is headless.

use std::path::PathBuf;

use pm_api::Server;
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy};
use tao::window::{Window, WindowBuilder};
use wry::{WebView, WebViewBuilder};

use crate::run::shows_the_window_at_start;
use crate::{APP_NAME, Library, autostart};

#[cfg(target_os = "macos")]
#[path = "desktop/macos.rs"]
mod platform;

#[cfg(not(target_os = "macos"))]
#[path = "desktop/other.rs"]
mod platform;

/// The size to open at, before the screen is consulted: the page's cards, not a dashboard.
const WANTED: (f64, f64) = (900.0, 760.0);

/// The library's mark, for the icon in the macOS menu bar. Windows reads the executable's own
/// resource, which `build.rs` attaches.
const TRAY_ICON_PNG: &[u8] = include_bytes!("../../../../icon/pm-library-256.png");

/// Why the loop was woken from somewhere that is not the window.
enum Wake {
    /// The icon in the bar, or the macOS application menu, was used.
    Tray(pm_tray::Command),
    /// The page's title changed: the library's name.
    Title(String),
}

/// Puts the icon in the bar, keeps the window behind it, and runs the event loop until *Quit*.
/// Never returns.
///
/// `network` is where the home network reaches the library (`http://<address>:<port>`), which the
/// icon's menu shows; the window and *Open in browser* use the loopback address.
pub(crate) fn run(
    server: Server,
    library: &Library,
    network: &str,
    background: bool,
) -> anyhow::Result<()> {
    let event_loop: EventLoop<Wake> = EventLoopBuilder::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let base = pm_api::connect::loopback_url(server.port());
    let here = format!("{base}{}", pm_api::page::PAGE_PATH);
    let shown = format!("{network}{}", pm_api::page::PAGE_PATH);

    // **Built hidden**, and shown at the first turn of the loop unless this is a start at sign-in:
    // on macOS that is only knowable once the application has finished launching.
    let window = build_window(&event_loop, &base, &here, library, &proxy);

    // ⌘Q, ⌘C and ⌘V on macOS, which a shell with no menu bar has none of. Nothing on Windows.
    let _app_menu = pm_tray::install_app_menu(APP_NAME, {
        let proxy = proxy.clone();
        move |command| {
            let _ = proxy.send_event(Wake::Tray(command));
        }
    })
    .inspect_err(
        |error| tracing::debug!(%error, "no menu bar; the library is serving all the same"),
    )
    .ok();

    if window.is_none() {
        tracing::warn!("could not open a window; pm-library is still serving at {shown}");
    }

    let host = library.host();
    let mut server = Some(server);
    // **Made on `StartCause::Init`, not before the loop**: `tray-icon`'s rule on macOS, and
    // harmless on Windows. Held here, because dropping it takes the icon out of the bar.
    let mut tray: Option<pm_tray::Tray> = None;
    event_loop.run(move |event, _target, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::NewEvents(StartCause::Init) => {
                tray = build_tray(&shown, window.is_some(), &proxy);
                if shows_the_window_at_start(
                    background,
                    platform::launched_at_sign_in(),
                    tray.is_some(),
                ) {
                    show(window.as_ref());
                }
                ask_once(&host);
            }
            // **Closing hides.** The library goes on serving the devices that depend on it.
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if tray.is_some() {
                    if let Some((window, _)) = window.as_ref() {
                        window.set_visible(false);
                    }
                } else {
                    // No icon to come back from: closing the only sign of the library quits it.
                    drop(server.take());
                    *control_flow = ControlFlow::Exit;
                }
            }
            // The Dock tile, clicked while the window is hidden.
            Event::Reopen { .. } => show(window.as_ref()),
            Event::UserEvent(Wake::Title(title)) => {
                if let Some((window, _)) = window.as_ref() {
                    window.set_title(&title);
                }
            }
            Event::UserEvent(Wake::Tray(command)) => match command {
                pm_tray::Command::Quit => {
                    // The server stops when dropped: requests in flight finish, then it ends.
                    drop(server.take());
                    *control_flow = ControlFlow::Exit;
                }
                pm_tray::Command::OpenInBrowser => open_outside(here.clone()),
                pm_tray::Command::Show => show(window.as_ref()),
            },
            Event::LoopDestroyed => {
                tray = None;
            }
            _ => {}
        }
    })
}

/// Brings the window up and to the front.
fn show(window: Option<&(Window, WebView)>) {
    if let Some((window, _)) = window {
        window.set_visible(true);
        window.set_focus();
    }
}

/// The first start's question, where the platform asks one, once.
///
/// Remembered as *asked*, whatever the answer: the answer is the registration, which the operating
/// system holds.
fn ask_once(host: &crate::LibraryHost) {
    if !autostart::should_ask(
        autostart::ASKS_AT_FIRST_START,
        autostart::asked(host),
        &autostart::registration(),
    ) {
        return;
    }
    if let Some(wanted) = platform::ask_about_sign_in() {
        match autostart::launch() {
            Ok(launch) => {
                if let Err(error) = autostart::set(wanted, &launch) {
                    tracing::warn!(%error, "could not change starting at sign-in");
                }
            }
            Err(error) => tracing::warn!(%error, "could not find this program to register"),
        }
    }
    if let Err(error) = autostart::note_asked(host) {
        tracing::warn!(%error, "could not write down that the first start asked");
    }
}

/// Puts the icon in the bar, or says why not and carries on.
fn build_tray(
    url: &str,
    has_a_window: bool,
    proxy: &EventLoopProxy<Wake>,
) -> Option<pm_tray::Tray> {
    let spec = pm_tray::Spec {
        title: APP_NAME,
        url: url.to_owned(),
        icon_png: TRAY_ICON_PNG,
        has_a_window,
    };
    let proxy = proxy.clone();
    match pm_tray::build(spec, move |command| {
        let _ = proxy.send_event(Wake::Tray(command));
    }) {
        Ok(tray) => Some(tray),
        Err(error) => {
            tracing::warn!(%error, "no icon in the bar; the window stays the way in");
            None
        }
    }
}

/// Builds the window, hidden, and the webview in it on the library's page at `url`, under `base`,
/// or says why not.
fn build_window(
    event_loop: &EventLoop<Wake>,
    base: &str,
    url: &str,
    library: &Library,
    proxy: &EventLoopProxy<Wake>,
) -> Option<(Window, WebView)> {
    let (size, position) = sm_webshell::opening_geometry(event_loop, WANTED);
    let mut builder = WindowBuilder::new()
        .with_title(APP_NAME)
        .with_inner_size(size)
        .with_visible(false);
    if let Some(position) = position {
        builder = builder.with_position(position);
    }
    let window = match sm_webshell::with_icons(builder).build(event_loop) {
        Ok(window) => window,
        Err(error) => {
            tracing::warn!(%error, "could not open a window");
            return None;
        }
    };

    let mut context = wry::WebContext::new(webview_data_dir(library));
    let base = base.to_owned();
    let proxy = proxy.clone();
    let webview = match WebViewBuilder::new_with_web_context(&mut context)
        .with_url(url)
        .with_document_title_changed_handler(move |title| {
            let _ = proxy.send_event(Wake::Title(title));
        })
        // The page stays in the window; an address of the library on the home network, or any
        // other link, belongs in a browser.
        .with_navigation_handler(move |to| {
            if to.starts_with(&base) || !to.starts_with("http") {
                return true;
            }
            open_outside(to);
            false
        })
        .with_new_window_req_handler(|to, _features| {
            open_outside(to);
            wry::NewWindowResponse::Deny
        })
        .build(&window)
    {
        Ok(webview) => webview,
        Err(error) => {
            tracing::warn!(%error, "could not open a webview");
            return None;
        }
    };
    Some((window, webview))
}

/// Opens `url` in the default browser, off the event loop.
fn open_outside(url: String) {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        tracing::warn!(%url, "declined to open: not a web address");
        return;
    }
    std::thread::spawn(move || {
        if let Err(error) = sm_osopen::open_url(&url) {
            tracing::warn!(%url, "could not open it: {error}");
        }
    });
}

/// Where WebView2 keeps its profile: the library's data folder, not beside the executable.
///
/// **Windows only**, as in KaraokeMachine's shells: WKWebView keeps its state in the application's
/// own container and discards the path. Made here, so a folder that cannot be made is a default
/// profile rather than no window.
fn webview_data_dir(library: &Library) -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    let dir = library.host().dirs().webview_dir();
    std::fs::create_dir_all(&dir).ok().map(|()| dir)
}
