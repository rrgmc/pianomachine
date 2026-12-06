//! The C surface: five functions, and nothing that thinks; `pm-machine-ios`'s, for Pocket.
//!
//! | C | What it does |
//! |---|---|
//! | `pm_machine_configure(support, documents)` | records the container's two folders |
//! | `pm_machine_set_bluetooth_pairing(show)` | records how to show the system's Bluetooth MIDI pairing |
//! | `pm_machine_set_package_picker(show)` | records how to show the system's document picker on packages |
//! | `pm_machine_open_package(path)` | queues a package chosen in that picker |
//! | `SDL_main(argc, argv)` | runs the app, and does not return until it stops |
//!
//! Its pair is `pm-machine-ios`'s `include/pm_machine.h`, hand-written and shared by both apps;
//! `tests/header_matches.rs` stops the two drifting. `pm_machine_open_package` is KaraokeMachine's `km_machine_open_package`: the song
//! list's Install shows the shell's document picker, and each file chosen comes back through it.
//!
//! **Every export catches its own panic.** An `extern "C"` function aborts the process on a panic
//! crossing it, which looks like the app vanishing; caught, the panic hook's report reaches the log
//! first. **The inbound strings are copied first**, since `fileSystemRepresentation` lives only as
//! long as its autorelease pool.

use std::ffi::{CStr, c_char, c_int};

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

/// Reads a C string, treating `NULL` and blank as "not given". The `String` is owned before this
/// returns.
///
/// # Safety
///
/// `value` must be `NULL` or a valid NUL-terminated string alive for this call.
#[expect(
    unsafe_code,
    reason = "reading the paths the shell passes; the only pointer dereference in this crate"
)]
unsafe fn read(value: *const c_char) -> Option<String> {
    if value.is_null() {
        return None;
    }
    let text = unsafe { CStr::from_ptr(value) }
        .to_string_lossy()
        .into_owned();
    (!text.trim().is_empty()).then_some(text)
}

/// Records the two folders the app's container gives it. Call it before `SDL_main`; both folders
/// must exist.
///
/// # Safety
///
/// Both arguments must be `NULL` or valid NUL-terminated strings alive for the call.
#[expect(
    unsafe_code,
    reason = "exporting the C symbol the shell links against, and reading the paths it passes"
)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pm_machine_configure(support: *const c_char, documents: *const c_char) {
    guard("configure", (), || {
        let support = unsafe { read(support) };
        let documents = unsafe { read(documents) };
        // The log first, so a complaint about either folder has somewhere to go.
        pm_machine_core::install_logging();
        let (Some(support), Some(documents)) = (support, documents) else {
            tracing::error!(
                "the container's folders were not both passed; the app will look for them where a \
                 desktop would"
            );
            return;
        };
        tracing::info!(%support, %documents, "the container named its folders");
        pm_machine_core::ioscfg::publish(&support, &documents);
    });
}

/// Records the shell's function that shows the system's Bluetooth MIDI pairing; `NULL` is none.
/// Call it before `SDL_main`.
#[expect(
    unsafe_code,
    reason = "exporting the C symbol the shell links against; the body touches no raw pointer"
)]
#[unsafe(no_mangle)]
pub extern "C" fn pm_machine_set_bluetooth_pairing(show: Option<extern "C" fn()>) {
    guard("set_bluetooth_pairing", (), || {
        if let Some(show) = show {
            pm_machine_core::ioscfg::publish_bluetooth_pairing(show);
        }
    });
}

/// Records the shell's function that shows the system's document picker on packages; `NULL` is
/// none. Call it before `SDL_main`.
#[expect(
    unsafe_code,
    reason = "exporting the C symbol the shell links against; the body touches no raw pointer"
)]
#[unsafe(no_mangle)]
pub extern "C" fn pm_machine_set_package_picker(show: Option<extern "C" fn()>) {
    guard("set_package_picker", (), || {
        if let Some(show) = show {
            pm_machine_core::ioscfg::publish_package_picker(show);
        }
    });
}

/// Installs a package the person chose in the shell's document picker.
///
/// Queued for the main loop, which adds it as it adds a dropped file. Call it on any thread, while
/// the app runs.
///
/// # Safety
///
/// `path` must be `NULL` or a valid NUL-terminated string alive for the call.
#[expect(
    unsafe_code,
    reason = "exporting the C symbol the shell calls, and reading the path it passes"
)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pm_machine_open_package(path: *const c_char) {
    guard("open_package", (), || match unsafe { read(path) } {
        Some(path) => pm_machine_core::ioscfg::open_package(path),
        None => tracing::warn!("the shell chose a package and passed no path"),
    });
}

/// Runs the app. Does not return until it stops.
///
/// **Defined here rather than in `pm-pocket`**: a `no_mangle` symbol in an upstream rlib need not
/// reach a `staticlib` that never references it, and then Xcode reports `_SDL_main` undefined.
#[expect(
    unsafe_code,
    reason = "exporting the C symbol SDL_RunApp calls; the body touches no raw pointer"
)]
#[unsafe(no_mangle)]
pub extern "C" fn SDL_main(_argc: c_int, _argv: *mut *mut c_char) -> c_int {
    guard("SDL_main", 1, pm_pocket::run_on_phone)
}
