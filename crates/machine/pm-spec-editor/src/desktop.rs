//! The window: the Builder's page in a platform webview (WebView2 on Windows, WKWebView on macOS),
//! with `tao` owning the window and its event loop. The shape is KaraokeMachine's package builder
//! window, copied and cut down: no tray, no menu bar, no documents opened by Apple Event.
//!
//! Closing the window quits, after the page has asked about unsaved changes. A link to anywhere
//! but the Builder opens in the default browser, never inside the window.
//!
//! **The native file dialogs are shown from here**, because they need the window as their parent
//! (so they open in front of it and keep it modal) and the window belongs to the event loop. The
//! server's request comes in as a [`Wake::Dialog`]; the loop builds `rfd`'s *async* dialog over the
//! window and hands the waiting to the server's runtime, so neither the loop nor a runtime thread
//! is blocked while the dialog is open. On Windows `rfd` runs the dialog on a thread of its own; on
//! macOS it is a sheet run by the main thread's event loop, which is this one.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use pm_spec_editor::State;
use pm_spec_editor::dialog::{Ask, Dialogs, Request};
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy};
use tao::window::{Window, WindowBuilder};
use tokio::runtime::Runtime;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use wry::{WebView, WebViewBuilder};

/// What wakes the event loop from elsewhere.
#[derive(Debug)]
enum Wake {
    /// The server stopped: Ctrl+C, or the page asked to quit.
    ServerStopped,
    /// The page's title changed.
    Title(String),
    /// The page asked for a file dialog; the paths picked go back on the channel.
    Dialog(Request, oneshot::Sender<Vec<PathBuf>>),
}

/// The server's way to the dialogs: a message to the event loop.
struct WindowDialogs(Mutex<EventLoopProxy<Wake>>);

impl Dialogs for WindowDialogs {
    fn show(&self, request: Request) -> oneshot::Receiver<Vec<PathBuf>> {
        let (answer, answered) = oneshot::channel();
        let proxy = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        // If the loop is gone the sender is dropped with the event, which the server takes as a
        // cancel.
        let _ = proxy.send_event(Wake::Dialog(request, answer));
        answered
    }
}

/// The size the window asks for, before it is fitted to the screen.
const WANTED: (f64, f64) = (1400.0, 900.0);

/// The share of the screen a window may take at most.
const SCREEN_SHARE: f64 = 0.9;

const TITLE: &str = "PM Spec Editor";

/// The server, handed back when no window could be made.
pub struct NoWindow {
    /// The server's task.
    pub serving: JoinHandle<()>,
    /// The runtime it runs on.
    pub runtime: Runtime,
}

/// Shows the page at `url` in a window until it is closed or the server stops, then exits the
/// process. Returns only if no window or webview can be made, with the reason printed.
pub fn run(state: Arc<State>, url: &str, serving: JoinHandle<()>, runtime: Runtime) -> NoWindow {
    let event_loop: EventLoop<Wake> = EventLoopBuilder::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let (window, webview) = match open_window(&event_loop, url, &proxy) {
        Ok(opened) => opened,
        Err(why) => {
            println!("No window ({why}): opening the page in a browser instead.");
            return NoWindow { serving, runtime };
        }
    };
    state.set_dialogs(Box::new(WindowDialogs(Mutex::new(proxy.clone()))));
    runtime.spawn(async move {
        let _ = serving.await;
        let _ = proxy.send_event(Wake::ServerStopped);
    });

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(Wake::ServerStopped) => *control_flow = ControlFlow::Exit,
            Event::UserEvent(Wake::Title(title)) => window.set_title(&title),
            Event::UserEvent(Wake::Dialog(request, answer)) => {
                let picked = show_dialog(&window, &request);
                runtime.spawn(async move {
                    let _ = answer.send(picked.await);
                });
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if !state.dirty() {
                    *control_flow = ControlFlow::Exit;
                } else if let Err(e) = webview.evaluate_script("pmConfirmClose()") {
                    // The page asks, and quits through the server if the curator agrees.
                    tracing::warn!("cannot ask the page about unsaved changes: {e}");
                    *control_flow = ControlFlow::Exit;
                }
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
    let (size, position) = geometry(event_loop);
    let mut builder = with_icons(WindowBuilder::new().with_title(TITLE).with_inner_size(size));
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
            open_outside(to);
            wry::NewWindowResponse::Deny
        })
        .build(&window)
        .map_err(|e| format!("could not open a webview: {e}"))?;
    Ok((window, webview))
}

/// Which resource holds the icon: `winresource`'s default icon id, which `build.rs`'s `set_icon`
/// writes. Named, because the two have to agree and nothing checks that they do.
#[cfg(windows)]
const ICON_ORDINAL: u16 = 1;

/// Gives the window its icons.
///
/// **Windows keeps two, and both have to be filled**, as KaraokeMachine found the hard way:
/// `ICON_SMALL` is the title bar, `ICON_BIG` the taskbar button and Alt+Tab. `tao` sets the small one
/// from `with_window_icon` and *clears* the big one unless `with_taskbar_icon` is given, and with
/// only the small one set the taskbar stretches a 16-pixel drawing. So the small metric goes to the
/// title bar and the large one (`None`: the system's, scaled with the display) to the taskbar, both
/// read out of the executable's own icon, which carries an exact frame for each size.
///
/// An executable built without `rc.exe` has no icon to read; the icon is then drawn
/// ([`pm_spec_editor::icon`]) at 32 pixels for both, which is coarser but not Windows' default.
///
/// macOS has no title bar icon and takes the application's from its bundle, so the builder comes
/// back untouched there.
fn with_icons(builder: WindowBuilder) -> WindowBuilder {
    #[cfg(windows)]
    {
        use tao::platform::windows::{IconExtWindows, WindowBuilderExtWindows};
        use tao::window::Icon;

        let from_resource = |size| Icon::from_resource(ICON_ORDINAL, size).ok();
        let small = from_resource(Some(tao::dpi::PhysicalSize::new(16, 16)));
        let big = from_resource(None);
        let drawn = || {
            const SIZE: u32 = 32;
            Icon::from_rgba(pm_spec_editor::icon::rgba(SIZE), SIZE, SIZE)
                .map_err(|e| tracing::debug!("cannot draw the icon: {e}"))
                .ok()
        };
        if small.is_none() {
            tracing::debug!("no icon in this executable (built without rc.exe?): drawing it");
        }
        builder
            .with_window_icon(small.or_else(drawn))
            .with_taskbar_icon(big.or_else(drawn))
    }
    #[cfg(not(windows))]
    {
        builder
    }
}

/// Opens the dialog asked for over `window`, and answers a future of the paths picked.
fn show_dialog(
    window: &Window,
    request: &Request,
) -> impl Future<Output = Vec<PathBuf>> + Send + 'static {
    let mut dialog = rfd::AsyncFileDialog::new()
        .set_title(request.ask.title())
        .set_parent(window);
    let (folder, name) = request.start_at();
    if let Some(folder) = folder {
        dialog = dialog.set_directory(folder);
    }
    if let Some((label, extensions)) = request.ask.filter() {
        dialog = dialog.add_filter(label, extensions);
    }
    let ask = request.ask;
    if let (Some(name), Ask::SaveSpec | Ask::SavePackage) = (name, ask) {
        dialog = dialog.set_file_name(name);
    }
    let one =
        |file: Option<rfd::FileHandle>| file.map(|f| f.path().to_owned()).into_iter().collect();
    async move {
        match ask {
            Ask::OpenSpec => one(dialog.pick_file().await),
            Ask::SaveSpec | Ask::SavePackage => one(dialog.save_file().await),
            Ask::Folder => one(dialog.pick_folder().await),
            Ask::Songs => dialog
                .pick_files()
                .await
                .unwrap_or_default()
                .iter()
                .map(|f| f.path().to_owned())
                .collect(),
        }
    }
}

/// Opens `url` in the default browser, off the event loop.
fn open_outside(url: String) {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        tracing::warn!(%url, "declined to open: not a web address");
        return;
    }
    std::thread::spawn(move || {
        if let Err(e) = crate::browser::open(&url) {
            tracing::warn!(%url, "could not open it: {e}");
        }
    });
}

/// The window's size, fitted to the primary screen, and its position, centered on it.
fn geometry(event_loop: &EventLoop<Wake>) -> (LogicalSize<f64>, Option<LogicalPosition<f64>>) {
    let Some(monitor) = event_loop.primary_monitor() else {
        return (LogicalSize::new(WANTED.0, WANTED.1), None);
    };
    let scale = monitor.scale_factor();
    let screen = monitor.size().to_logical::<f64>(scale);
    let corner = monitor.position().to_logical::<f64>(scale);
    let (width, height) = fit(WANTED, (screen.width, screen.height));
    (
        LogicalSize::new(width, height),
        Some(LogicalPosition::new(
            corner.x + ((screen.width - width) / 2.0).max(0.0),
            corner.y + ((screen.height - height) / 2.0).max(0.0),
        )),
    )
}

/// `wanted`, no bigger than [`SCREEN_SHARE`] of `screen` on either axis.
fn fit(wanted: (f64, f64), screen: (f64, f64)) -> (f64, f64) {
    (
        wanted.0.min(screen.0 * SCREEN_SHARE),
        wanted.1.min(screen.1 * SCREEN_SHARE),
    )
}

/// Where the webview keeps its profile: the user's cache folder, not beside the executable.
fn webview_data_dir() -> Option<std::path::PathBuf> {
    let dirs = directories::ProjectDirs::from("", "", "PianoMachine")?;
    let dir = dirs.cache_dir().join("builder-webview");
    match std::fs::create_dir_all(&dir) {
        Ok(()) => Some(dir),
        Err(e) => {
            tracing::debug!(dir = %dir.display(), "no webview profile folder: {e}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_never_opens_bigger_than_the_screen() {
        let (w, h) = fit((1400.0, 900.0), (1280.0, 720.0));
        assert!(w <= 1280.0 * SCREEN_SHARE && h <= 720.0 * SCREEN_SHARE);
        assert_eq!(fit((1400.0, 900.0), (2560.0, 1440.0)), (1400.0, 900.0));
    }
}
