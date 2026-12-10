//! The window: the Builder's pages in a platform webview (WebView2 on Windows, WKWebView on
//! macOS), with `tao` owning the window and its event loop. KaraokeMachine's package builder window,
//! cut down: no tray, no menu bar. A `.pmbuild` double-clicked on macOS arrives as an Apple Event
//! ([`Event::Opened`]), as KaraokeMachine's `.kmbuild` does, and opens its folder.
//!
//! Closing the window quits: everything is in the database already, so there is nothing to ask
//! about. A link to anywhere but the Builder opens in the default browser, never in the window.

use std::sync::Arc;

use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy};
use tao::window::{Icon, Window, WindowBuilder};
use tokio::runtime::Runtime;
use tokio::task::JoinHandle;
use wry::{WebView, WebViewBuilder};

use crate::server::State;

/// What wakes the event loop from elsewhere.
#[derive(Debug)]
enum Wake {
    /// The server stopped: Ctrl+C, or Quit.
    ServerStopped,
    /// The page's title changed.
    Title(String),
}

/// The size the window asks for, before it is fitted to the screen.
const WANTED: (f64, f64) = (1500.0, 950.0);

/// The server, handed back when no window could be made.
pub struct NoWindow {
    /// The server's task.
    pub serving: JoinHandle<()>,
    /// The runtime it runs on.
    pub runtime: Runtime,
}

/// Shows the page at `url` in a window, unless `browser` (`--browser`) asks for the browser: see
/// [`run`]. Returns the server when there is no window, and the browser is then the fallback.
pub fn show(
    browser: bool,
    state: &Arc<State>,
    url: &str,
    serving: JoinHandle<()>,
    runtime: Runtime,
) -> NoWindow {
    if browser {
        return NoWindow { serving, runtime };
    }
    run(state, url, serving, runtime)
}

/// Shows the page at `url` in a window until it is closed or the server stops, then exits the
/// process. Returns only if no window or webview can be made, with the reason printed.
fn run(state: &Arc<State>, url: &str, serving: JoinHandle<()>, runtime: Runtime) -> NoWindow {
    let event_loop: EventLoop<Wake> = EventLoopBuilder::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let (window, webview) = match open_window(&event_loop, url, &proxy) {
        Ok(opened) => opened,
        Err(why) => {
            println!("No window ({why}): opening the page in a browser instead.");
            return NoWindow { serving, runtime };
        }
    };
    state.set_windowed(true);
    runtime.spawn(async move {
        let _ = serving.await;
        let _ = proxy.send_event(Wake::ServerStopped);
    });
    let state = Arc::clone(state);
    let start = url.to_owned();
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(Wake::ServerStopped) => *control_flow = ControlFlow::Exit,
            Event::UserEvent(Wake::Title(title)) => window.set_title(&title),
            // macOS only: LaunchServices hands a double-clicked `.pmbuild` to the app as an Apple
            // Event, never in `argv`, at launch and to a copy already running alike.
            Event::Opened { urls } => {
                for url in &urls {
                    let Ok(path) = url.to_file_path() else {
                        tracing::warn!("asked to open {url}, which is not a file");
                        continue;
                    };
                    match state.open_folder(&path, false) {
                        Ok(root) => {
                            tracing::info!("opened {}", root.display());
                            if let Err(e) = webview.load_url(&start) {
                                tracing::warn!("could not show the folder: {e}");
                            }
                        }
                        Err(why) => tracing::warn!("cannot open {}: {why}", path.display()),
                    }
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                state.finish();
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    })
}

fn open_window(
    event_loop: &EventLoop<Wake>,
    url: &str,
    proxy: &EventLoopProxy<Wake>,
) -> Result<(Window, WebView), String> {
    let (size, position) = sm_webshell::opening_geometry(event_loop, WANTED);
    let mut builder = sm_webshell::with_icons_or(
        WindowBuilder::new()
            .with_title(crate::APP_NAME)
            .with_inner_size(size),
        || {
            const SIZE: u32 = 32;
            Icon::from_rgba(crate::icon::rgba(SIZE), SIZE, SIZE)
                .map_err(|e| tracing::debug!("cannot draw the icon: {e}"))
                .ok()
        },
    );
    if let Some(position) = position {
        builder = builder.with_position(position);
    }
    let window = builder
        .build(event_loop)
        .map_err(|e| format!("could not open a window: {e}"))?;
    let mut context = wry::WebContext::new(webview_data_dir());
    let base = url.to_owned();
    let proxy = proxy.clone();
    let webview = WebViewBuilder::new_with_web_context(&mut context)
        .with_url(url)
        .with_document_title_changed_handler(move |title| {
            let _ = proxy.send_event(Wake::Title(title));
        })
        .with_navigation_handler(move |to| {
            if to.starts_with(&base) || !to.starts_with("http") {
                return true;
            }
            open_outside(to);
            false
        })
        .with_new_window_req_handler(|to, _features| {
            // A song opened in a new tab stays in the window; anything else goes to the browser.
            open_outside(to);
            wry::NewWindowResponse::Deny
        })
        .build(&window)
        .map_err(|e| format!("could not open a webview: {e}"))?;
    Ok((window, webview))
}

/// Opens `url` in the default browser, off the event loop.
fn open_outside(url: String) {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        tracing::warn!(%url, "declined to open: not a web address");
        return;
    }
    std::thread::spawn(move || {
        if let Err(e) = sm_osopen::open_url(&url) {
            tracing::warn!(%url, "could not open it: {e}");
        }
    });
}

/// Where the webview keeps its profile: the user's cache folder, not beside the executable.
fn webview_data_dir() -> Option<std::path::PathBuf> {
    let dirs = directories::ProjectDirs::from("", "", "PianoMachine")?;
    let dir = dirs.cache_dir().join("package-builder-webview");
    match std::fs::create_dir_all(&dir) {
        Ok(()) => Some(dir),
        Err(e) => {
            tracing::debug!(dir = %dir.display(), "no webview profile folder: {e}");
            None
        }
    }
}
