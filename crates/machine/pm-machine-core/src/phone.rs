//! Running an app on a tablet or a phone: what every app does there before and after its own loop.
//!
//! **One body for both mobile platforms**, since SDL asks the same of each: on iOS `main.m` hands
//! `SDL_RunApp` the `SDL_main` that the app's iOS crate exports, and on Android `SDLActivity` will
//! call one the app exports. Each platform's own steps (the folders on iOS, a JavaVM and assets on
//! Android) happen before this, in its shell. Compiled everywhere, so a desktop build checks it,
//! and called only on a device.

use crate::settings::Settings;

/// Runs an app's `run` on a device, with the log and the panic logger installed and the settings
/// read, and returns the exit code (which nothing reads: on a device any return ends the app).
///
/// A panic is written to the log with a backtrace, since nothing else on a device would say it, and
/// a clean return is said, because on a device it looks like a crash: the window vanishes.
pub fn run_on_phone(run: impl FnOnce(Settings) -> anyhow::Result<()>) -> std::ffi::c_int {
    crate::install_logging();
    install_panic_logger();
    match run(Settings::load()) {
        Ok(()) => {
            tracing::info!("the app stopped normally");
            0
        }
        Err(e) => {
            tracing::error!("the app stopped with an error: {e:#}");
            1
        }
    }
}

/// Logs a panic through `tracing`, with a backtrace, then hands it to the hook that was there.
/// `RUST_BACKTRACE` is set by nothing on a device, so the backtrace is forced.
fn install_panic_logger() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!(
            panic = %info,
            backtrace = %std::backtrace::Backtrace::force_capture(),
            "the app panicked"
        );
        previous(info);
    }));
}
