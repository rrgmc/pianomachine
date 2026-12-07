//! The exported surface: four functions, and nothing that thinks; `pm-machine-android`'s, for Pocket.
//!
//! | Symbol | Who calls it | What it does |
//! |---|---|---|
//! | `JNI_OnLoad(vm, reserved)` | Android's loader, on `System.loadLibrary` | keeps the `JavaVM` for `androidctx`, returns the JNI version |
//! | `SDL_main(argc, argv)` | SDL, from `SDLActivity` | runs the app, and does not return until it stops |
//! | `Java_com_rrgmc_pianomachine_AudioFocus_onAudioFocusChange` | `AudioFocus`'s listener, on Android's main thread | keeps the change for the app's next frame |
//! | `Java_com_rrgmc_pianomachine_MainActivity_nativeOpen` | `MainActivity`, on its staging thread | queues a staged document for the app to open |
//!
//! `Java_org_libsdl_app_*` are not here, and that is correct: they are `libSDL3.so`'s, which
//! registers them from its own `JNI_OnLoad`.
//!
//! **Every export catches its own panic.** An `extern "C"` function aborts the process on a panic
//! crossing it, which looks like the app vanishing; caught, the panic hook's report reaches the log
//! first.

use std::ffi::{c_char, c_int, c_void};

/// JNI's `jint`.
type Jint = i32;

/// JNI 1.6, the version this library needs (not the one the device offers): it predates every
/// Android release the app supports, and nothing here uses anything newer.
const JNI_VERSION_1_6: Jint = 0x0001_0006;

/// Runs `body`, returning `fallback` if it panics. The panic hook has already logged it.
fn guard<T>(what: &str, fallback: T, body: impl FnOnce() -> T) -> T {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)) {
        Ok(value) => value,
        Err(_) => {
            tracing::error!("{what} panicked; see the panic report above");
            fallback
        }
    }
}

/// Android's entry point for a freshly loaded native library, called before `SDL_main`.
///
/// It only keeps the `JavaVM*` ([`pm_machine_core::androidctx::on_load`]), which the device run
/// publishes to `ndk-context` with SDL's Activity, for cpal and midir. Nothing else, on purpose: the
/// loader calls it with the Java side only half set up, so registering natives or touching the
/// Activity here would be a worse kind of bug.
#[expect(
    unsafe_code,
    reason = "exporting the C symbol Android's loader looks for; the body only stores a pointer"
)]
#[unsafe(no_mangle)]
pub extern "C" fn JNI_OnLoad(vm: *mut c_void, _reserved: *mut c_void) -> Jint {
    pm_machine_core::androidctx::on_load(vm);
    JNI_VERSION_1_6
}

/// Runs the app. Does not return until it stops.
///
/// **Defined here rather than in `pm-pocket`**: a `no_mangle` symbol in an upstream rlib need not
/// reach the `cdylib` built from this crate, and then SDL finds no `SDL_main` at launch.
#[expect(
    unsafe_code,
    reason = "exporting the C symbol SDLActivity calls; the body touches no raw pointer"
)]
#[unsafe(no_mangle)]
pub extern "C" fn SDL_main(_argc: c_int, _argv: *mut *mut c_char) -> c_int {
    guard("SDL_main", 1, pm_pocket::run_on_phone)
}

/// Android's audio focus listener (`AudioFocus.onAudioFocusChange`, a `native` method), on the
/// main thread: keeps the change for the app's next frame
/// ([`pm_machine_core::audiofocus::report`]).
///
/// **Here for `SDL_main`'s reason**, and found by its name: the JVM resolves a `native` method by
/// `Java_<class>_<method>` the first time it is called. One atomic store, with nothing in it that
/// can panic; this is the thread an ANR is measured on.
#[expect(
    unsafe_code,
    reason = "exporting the C symbol the JVM looks up by name; the body stores one integer"
)]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_rrgmc_pianomachine_AudioFocus_onAudioFocusChange(
    _env: *mut c_void,
    _this: *mut c_void,
    change: Jint,
) {
    pm_machine_core::audiofocus::report(change);
}

/// A document the shell staged (`MainActivity.nativeOpen`, a `native` method): opened in the app
/// from a file manager or chosen with Install, copied into the app's own folder, and queued here
/// for the app to open as a dropped file ([`pm_machine_core::androidctx::handed`]).
///
/// **Here for `SDL_main`'s reason**, and found by its name as `onAudioFocusChange` is. Not SDL's
/// drop event, which is lost when sent before `SDL_Init`, as a small file opened from a file
/// manager can be.
#[expect(
    unsafe_code,
    reason = "exporting the C symbol the JVM looks up by name, with the raw arguments it passes"
)]
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_rrgmc_pianomachine_MainActivity_nativeOpen(
    env: *mut c_void,
    _this: *mut c_void,
    path: *mut c_void,
) {
    // SAFETY: the environment and the `String` argument the JVM passed this native method.
    unsafe { pm_machine_core::androidctx::handed(env, path) };
}
