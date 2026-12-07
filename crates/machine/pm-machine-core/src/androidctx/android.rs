//! The fallible part of [`super::publish`], on Android.

use std::sync::atomic::Ordering;

use super::JAVA_VM;

/// Reads the VM and the Activity, promotes the Activity to a global reference and hands both to
/// `ndk-context`.
#[expect(
    unsafe_code,
    reason = "rebuilding jni handles from raw pointers the loader and SDL gave, and handing them \
              to ndk-context; both are null-checked first"
)]
pub(super) fn collect() -> Result<(), String> {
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
