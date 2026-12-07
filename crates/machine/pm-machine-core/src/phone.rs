//! Running an app on a tablet or a phone: what every app does there before and after its own loop.
//!
//! **One body for both mobile platforms**, since SDL asks the same of each: on iOS `main.m` hands
//! `SDL_RunApp` the `SDL_main` that the app's iOS crate exports, and on Android `SDLActivity` will
//! calls the one the app's Android crate exports. The folders on iOS are handed down before this, by
//! the shell; on Android the context cpal and midir read is published here ([`crate::androidctx`]),
//! the APK's bundled font unpacked ([`crate::androidassets`]), and the folders are asked of SDL when
//! first wanted ([`crate::folders`]). Compiled everywhere, so a
//! desktop build checks it, and called only on a device.

use crate::settings::Settings;

/// Runs an app's `run` on a device, with the log (tagged `log_tag` in Android's log, see
/// [`crate::install_logging_as`]) and the panic logger installed, Android's context published, the
/// APK's assets unpacked and the settings read, and returns the exit code (which nothing reads: on a device any return ends
/// the app).
///
/// A panic is written to the log with a backtrace, since nothing else on a device would say it, and
/// a clean return is said, because on a device it looks like a crash: the window vanishes.
pub fn run_on_phone(
    log_tag: &'static std::ffi::CStr,
    run: impl FnOnce(Settings) -> anyhow::Result<()>,
) -> std::ffi::c_int {
    crate::install_logging_as(log_tag);
    install_panic_logger();
    // Before `run`, whose audio thread and MIDI ports are the first to ask for it. SDL's Activity
    // exists by now: `SDLActivity` calls `SDL_main` once it is up.
    crate::androidctx::publish();
    // Before `run` opens the window and its text, which looks for the bundled font where this
    // puts it. Nothing off Android.
    crate::androidassets::unpack();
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
