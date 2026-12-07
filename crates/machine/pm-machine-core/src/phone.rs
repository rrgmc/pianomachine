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
    // Install in the song list shows the system's file browser, as iOS's shell hands down its
    // document picker; before `run` builds the song list, which asks whether there is one.
    #[cfg(target_os = "android")]
    crate::ioscfg::publish_package_picker(crate::androidctx::choose_package);
    // The Sound panel's Bluetooth MIDI row shows the shell's dialog, as on iOS the system's pairing
    // screen; only where the device has Bluetooth LE and MIDI. Before `run` builds the panel.
    #[cfg(target_os = "android")]
    if crate::androidctx::can_pair_bluetooth() {
        crate::ioscfg::publish_bluetooth_pairing(crate::androidctx::pair_bluetooth);
    }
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

/// Reads Android's BACK as Esc: SDL hands it over as `AC Back`, and everything an app closes with
/// Esc (a search, a list, a panel, a song) is what BACK closes. Every other key is itself.
pub fn back_as_escape(key: sdl3::keyboard::Keycode) -> sdl3::keyboard::Keycode {
    use sdl3::keyboard::Keycode;
    if key == Keycode::AcBack {
        Keycode::Escape
    } else {
        key
    }
}

/// Moves the app behind the others, as Android's home does, when BACK (or Esc) is pressed with
/// nothing left to close: Esc never ends the app on a phone (the decision of that name, in
/// `docs/decisions/interface.md`), and a BACK that did nothing at all would feel broken. `moveTaskToBack` keeps the app alive,
/// so coming back finds it where it was. Nothing off Android: iOS has no BACK, and a desktop quits.
pub fn to_back() {
    #[cfg(target_os = "android")]
    if let Err(error) = crate::androidctx::call_activity(jni::jni_str!("sendToBack")) {
        tracing::warn!(%error, "could not move the app to the back");
    }
}

#[cfg(test)]
mod tests {
    use sdl3::keyboard::Keycode;

    #[test]
    fn back_is_escape_and_nothing_else_changes() {
        assert_eq!(super::back_as_escape(Keycode::AcBack), Keycode::Escape);
        assert_eq!(super::back_as_escape(Keycode::Escape), Keycode::Escape);
        assert_eq!(
            super::back_as_escape(Keycode::Backspace),
            Keycode::Backspace
        );
    }
}
