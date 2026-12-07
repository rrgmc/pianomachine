//! Android: publishing the context, and calling the shell (`MainActivity`) through JNI.

use std::ffi::c_void;
use std::sync::atomic::Ordering;

use super::JAVA_VM;

/// Publishes the `JavaVM` and SDL's Activity to `ndk-context`, for cpal and midir to find; once,
/// however often it is called.
///
/// Called at the start of a device run ([`crate::phone::run_on_phone`]), before the audio thread
/// asks. Reports rather than fails: with no context there is no sound or MIDI, which the app says,
/// and refusing to start would be worse.
pub fn publish() {
    /// `ndk_context::initialize_android_context` asserts nothing was set before, so a second
    /// call would abort the process.
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| match collect() {
        Ok(()) => tracing::debug!("published the JavaVM and Activity for cpal and midir"),
        Err(error) => tracing::error!(
            %error,
            "could not publish the Android context; there will be no sound and no MIDI"
        ),
    });
}

/// Hands the shell's screens to what asks for them, before the app builds its song list and
/// panels: Install shows the system's file browser, as iOS's shell hands down its document picker,
/// and the Sound panel's Bluetooth MIDI row the shell's dialog, as on iOS the system's pairing
/// screen, only where the device has Bluetooth LE and MIDI.
pub fn publish_shell() {
    crate::ioscfg::publish_package_picker(choose_package);
    if can_pair_bluetooth() {
        crate::ioscfg::publish_bluetooth_pairing(pair_bluetooth);
    }
}

/// Moves the app behind the others (`MainActivity.sendToBack`, `moveTaskToBack`), which keeps it
/// alive, so coming back finds it where it was.
pub fn send_to_back() {
    if let Err(error) = call_activity(jni::jni_str!("sendToBack")) {
        tracing::warn!(%error, "could not move the app to the back");
    }
}

/// Calls the no-argument `boolean` method `method` on the Activity (`MainActivity`, SDL's), from
/// any thread, and returns its answer: how Rust reaches the shell for audio focus and for leaving
/// the screen.
///
/// **On the Activity rather than a class**, which is what makes it work from a thread the JVM did
/// not start: `FindClass` there searches the system class loader, which knows none of the app's
/// classes, while a method on an object asks its own class. Both handles come from `ndk-context`,
/// which [`publish`] filled in. Copied from KaraokeMachine's `audiofocus::call`.
#[expect(
    unsafe_code,
    reason = "rebuilding jni handles from the raw pointers publish stored; both are null-checked"
)]
pub fn call_activity(method: &jni::strings::JNIStr) -> Result<bool, String> {
    let context = ndk_context::android_context();
    let raw_vm = context.vm();
    let raw_activity = context.context();
    if raw_vm.is_null() || raw_activity.is_null() {
        return Err("the Android context was never published".to_owned());
    }
    // SAFETY: the loader's VM pointer, which outlives the process's use of it.
    let vm = unsafe { jni::JavaVM::from_raw(raw_vm.cast()) };
    vm.attach_current_thread(|env: &mut jni::Env<'_>| {
        // SAFETY: the global reference `publish` made and never releases.
        let activity = unsafe { jni::objects::JObject::from_raw(env, raw_activity.cast()) };
        env.call_method(&activity, method, jni::jni_sig!("()Z"), &[])?
            .z()
    })
    .map_err(|error: jni::errors::Error| error.to_string())
}

/// Shows the system's file browser on documents to install (`MainActivity.choosePackage`, an
/// `ACTION_OPEN_DOCUMENT`): what Install in the song list does on Android, handed to
/// [`crate::ioscfg::publish_package_picker`] as the iOS shell hands its document picker. Each
/// document chosen comes back staged, through [`handed`].
pub extern "C" fn choose_package() {
    if let Err(error) = call_activity(jni::jni_str!("choosePackage")) {
        tracing::warn!(%error, "could not show the file browser");
    }
}

/// Shows the shell's Bluetooth MIDI dialog (`MainActivity.pairBluetooth`), which finds keyboards
/// advertising BLE MIDI and keeps the chosen one connected, so it shows among midir's ports: what
/// the Sound panel's Bluetooth MIDI row does on Android, handed to
/// [`crate::ioscfg::publish_bluetooth_pairing`] as the iOS shell hands its pairing screen.
pub extern "C" fn pair_bluetooth() {
    if let Err(error) = call_activity(jni::jni_str!("pairBluetooth")) {
        tracing::warn!(%error, "could not show the Bluetooth MIDI dialog");
    }
}

/// Whether the device can connect a Bluetooth MIDI keyboard (`MainActivity.canPairBluetooth`:
/// Bluetooth LE and Android's MIDI), so [`pair_bluetooth`] is worth offering. `false` when the shell
/// cannot be asked.
pub fn can_pair_bluetooth() -> bool {
    call_activity(jni::jni_str!("canPairBluetooth")).unwrap_or_else(|error| {
        tracing::warn!(%error, "could not ask whether Bluetooth MIDI can be paired");
        false
    })
}

/// A file the shell staged, handed down by `MainActivity.nativeOpen` (a `native` method): queued
/// in [`crate::opened::hand`] for the app's main loop. Called on the shell's staging thread, which
/// the JVM attached; any thread, and before `SDL_Init` too, which is why this is not SDL's drop.
///
/// Called from `pm-machine-android`'s and `pm-pocket-android`'s export of that name, with the raw
/// arguments the JVM passed it. Never panics across the JNI boundary: `with_env` catches.
///
/// # Safety
///
/// `env` must be the `JNIEnv*` the JVM passed the native method, and `path` the `jstring`
/// argument it passed with it, both valid for the call.
#[expect(
    unsafe_code,
    reason = "rebuilding the JNIEnv and the jstring the JVM passed a native method"
)]
pub unsafe fn handed(env: *mut c_void, path: *mut c_void) {
    // SAFETY: the JVM's own environment pointer for this call, as the caller promises.
    let mut unowned = unsafe { jni::EnvUnowned::from_raw(env.cast()) };
    let read = unowned
        .with_env(|env| -> Result<String, jni::errors::Error> {
            // SAFETY: the `jstring` argument of this native call, as the caller promises.
            let path = unsafe { jni::objects::JString::from_raw(env, path.cast()) };
            path.try_to_string(env)
        })
        .into_outcome();
    match read {
        jni::Outcome::Ok(path) => crate::opened::hand(path),
        jni::Outcome::Err(error) => tracing::warn!(%error, "could not read a handed file's path"),
        jni::Outcome::Panic(_) => tracing::error!("reading a handed file's path panicked"),
    }
}

/// Reads the VM and the Activity, promotes the Activity to a global reference and hands both to
/// `ndk-context`.
#[expect(
    unsafe_code,
    reason = "rebuilding jni handles from raw pointers the loader and SDL gave, and handing them \
              to ndk-context; both are null-checked first"
)]
fn collect() -> Result<(), String> {
    let raw_vm = JAVA_VM.load(Ordering::Acquire);
    if raw_vm.is_null() {
        return Err("JNI_OnLoad was never called, so there is no JavaVM".to_owned());
    }
    // SAFETY: the loader gave this pointer, and the VM outlives every use the process makes.
    let vm = unsafe { jni::JavaVM::from_raw(raw_vm.cast()) };

    // SAFETY: SDL documents this as callable from any thread once its Java side is up, which
    // it is by `SDL_main`. The reference is local, which is dealt with below.
    let activity = unsafe { sdl3::sys::system::SDL_GetAndroidActivity() };
    if activity.is_null() {
        return Err("SDL reported no Activity".to_owned());
    }

    let context = vm
        .attach_current_thread(|env: &mut jni::Env<'_>| {
            // SAFETY: a non-null local reference SDL keeps alive for this frame.
            let local = unsafe { jni::objects::JObject::from_raw(env, activity.cast()) };
            // `into_raw` hands out the pointer without deleting the reference: dropping the
            // `Global` would call `DeleteGlobalRef` and leave `ndk-context` a dead pointer.
            // Never released, on purpose: cpal and midir use it as long as the app runs.
            env.new_global_ref(&local).map(jni::refs::Global::into_raw)
        })
        .map_err(|error: jni::errors::Error| error.to_string())?;

    // SAFETY: the VM pointer is the loader's and outlives the process's use of it; `context` is
    // a global reference never deleted. `publish`'s `Once` keeps the assert inside from firing.
    unsafe {
        ndk_context::initialize_android_context(raw_vm, context.cast());
    }
    Ok(())
}
