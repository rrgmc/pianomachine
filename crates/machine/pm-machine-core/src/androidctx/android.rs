//! Android: publishing SDL's Activity to `sm_android::context` and calling `MainActivity`.

use std::ffi::c_void;

/// Publishes the `JavaVM` and SDL's Activity to `ndk-context`, for cpal and midir to find; once,
/// however often it is called.
#[expect(
    unsafe_code,
    reason = "calling SDL_GetAndroidActivity to obtain SDL's local Activity reference"
)]
pub fn publish() {
    sm_android::context::publish(|| {
        // SAFETY: SDL documents this as callable from any thread once its Java side is up, which
        // it is by `SDL_main`. `sm_android::context::publish` promotes the local reference to a
        // global reference.
        unsafe { sdl3::sys::system::SDL_GetAndroidActivity() }
    });
}

/// Hands the shell's screens to what asks for them, before the app builds its song list and
/// panels: Install shows the system's file browser, and the Sound panel's Bluetooth MIDI row the
/// shell's dialog where the device has Bluetooth LE and MIDI.
pub fn publish_shell() {
    crate::ioscfg::publish_package_picker(choose_package);
    if can_pair_bluetooth() {
        crate::ioscfg::publish_bluetooth_pairing(pair_bluetooth);
    }
}

/// Whether Google Play installed this copy (`MainActivity.installedFromPlay`), which then updates
/// it. `false` when the shell cannot be asked, as for a copy from GitHub.
pub fn installed_from_store() -> bool {
    sm_android::context::call_activity_bool("installedFromPlay").unwrap_or_else(|error| {
        tracing::warn!(%error, "could not ask who installed the app");
        false
    })
}

/// Moves the app behind the others (`MainActivity.sendToBack`, `moveTaskToBack`), which keeps it
/// alive, so coming back finds it where it was.
pub fn send_to_back() {
    if let Err(error) = sm_android::context::call_activity_bool("sendToBack") {
        tracing::warn!(%error, "could not move the app to the back");
    }
}

/// Shows the system's file browser on documents to install (`MainActivity.choosePackage`).
pub extern "C" fn choose_package() {
    if let Err(error) = sm_android::context::call_activity_bool("choosePackage") {
        tracing::warn!(%error, "could not show the file browser");
    }
}

/// Shows the shell's Bluetooth MIDI dialog (`MainActivity.pairBluetooth`).
pub extern "C" fn pair_bluetooth() {
    if let Err(error) = sm_android::context::call_activity_bool("pairBluetooth") {
        tracing::warn!(%error, "could not show the Bluetooth MIDI dialog");
    }
}

/// Whether the device can connect a Bluetooth MIDI keyboard (`MainActivity.canPairBluetooth`).
pub fn can_pair_bluetooth() -> bool {
    sm_android::context::call_activity_bool("canPairBluetooth").unwrap_or_else(|error| {
        tracing::warn!(%error, "could not ask whether Bluetooth MIDI can be paired");
        false
    })
}

/// A file the shell staged, handed down by `MainActivity.nativeOpen`: queued in
/// [`crate::opened::hand`] for the app's main loop.
///
/// # Safety
///
/// `env` must be the `JNIEnv*` the JVM passed the native method, and `path` the `jstring`
/// argument it passed with it, both valid for the call.
#[expect(
    unsafe_code,
    reason = "forwarding the raw JNIEnv and jstring pointers to sm_android::context::read_jstring"
)]
pub unsafe fn handed(env: *mut c_void, path: *mut c_void) {
    // SAFETY: caller guarantees `env` and `path` are valid for this JNI call.
    match unsafe { sm_android::context::read_jstring(env, path) } {
        Ok(path) => crate::opened::hand(path),
        Err(error) => tracing::warn!(%error, "could not read a handed file's path"),
    }
}
