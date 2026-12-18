//! When a run with no icon is asked to stop.
//!
//! **A headless library stops the way *Quit* stops one with an icon**: its announcement is
//! withdrawn, so devices stop seeing a library that is going, and the server is dropped, so the
//! requests in flight finish first. What differs per platform is only what "asked to stop" is, so
//! that is all this module holds.
//!
//! Without it the program never handled SIGTERM. Under systemd the signal's default action ended
//! it with no goodbye on the network; as PID 1 in a container the kernel ignored the signal, and
//! `docker stop` waited out its grace period and killed it.

#[cfg(unix)]
#[path = "stop/unix.rs"]
mod platform;

#[cfg(not(unix))]
#[path = "stop/other.rs"]
mod platform;

/// Waits on this thread until the operating system or the person at the console asks the library
/// to stop.
///
/// # Errors
///
/// When the runtime the wait needs cannot be made.
pub(crate) fn wait() -> std::io::Result<()> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(platform::requested());
    Ok(())
}
