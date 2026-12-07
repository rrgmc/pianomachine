//! Without a window: a build without the `desktop` feature, or on a platform with no webview of
//! its own (Linux). The browser shows the pages.

use std::sync::Arc;

use tokio::runtime::Runtime;
use tokio::task::JoinHandle;

use crate::server::State;

/// The server, handed back for the browser to show.
pub struct NoWindow {
    /// The server's task.
    pub serving: JoinHandle<()>,
    /// The runtime it runs on.
    pub runtime: Runtime,
}

/// There is no window to show, so the server comes straight back.
pub fn show(
    _browser: bool,
    _state: &Arc<State>,
    _url: &str,
    serving: JoinHandle<()>,
    runtime: Runtime,
) -> NoWindow {
    NoWindow { serving, runtime }
}
