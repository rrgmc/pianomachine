//! Publishing the Android context that cpal and midir expect somebody else to have published,
//! copied from KaraokeMachine's `androidctx`.
//!
//! cpal's AAudio backend and midir's AMidi backend both reach the Java side through
//! `ndk_context::android_context()`, which reads a `JavaVM` pointer and an Activity out of a static
//! in the `ndk-context` crate. Something has to put them there; in the usual Android-Rust app that is
//! `android-activity`, which owns the Activity. Here the Activity is SDL's, and SDL keeps its JNI
//! handles to itself, so nothing would, and the first to ask (the audio thread, opening the output)
//! panics with `android context was not initialized`. KaraokeMachine's device showed that only as
//! "no sound".
//!
//! **Both halves have to be genuine**: cpal takes the VM to attach a thread, then calls methods on
//! the Activity to reach `AudioManager`; midir does the same for `MidiManager`.
//!
//! - **The VM comes from the library's own `JNI_OnLoad`** ([`on_load`]): Android calls it with the
//!   `JavaVM*` when `System.loadLibrary` loads the app's library, before `SDL_main`, which is the
//!   order needed. No JNI call, no borrowed environment.
//! - **The Activity comes from SDL** ([`publish`]), whose `SDL_GetAndroidActivity` returns a *local*
//!   reference. `ndk-context` keeps the pointer for the life of the process, so it is promoted to a
//!   global reference, never released.
//!
//! **One `ndk-context` in the graph, or none of this works**: the context is a private static, so a
//! second version would be a second static, filled here and empty where cpal or midir look. The pin
//! is in this crate's `Cargo.toml`.
//!
//! Compiled everywhere, so `task check` covers it: off Android [`on_load`] keeps a pointer nothing
//! reads and [`publish`] does nothing.

use std::ffi::c_void;
use std::sync::atomic::{AtomicPtr, Ordering};

/// The `JavaVM*`, as `JNI_OnLoad` was handed it; null until then, and everywhere but Android.
static JAVA_VM: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());

/// Keeps the `JavaVM*` Android's loader handed the library's `JNI_OnLoad`, for [`publish`].
///
/// Called by `pm-machine-android`'s and `pm-pocket-android`'s `JNI_OnLoad`, and nothing else; it
/// only stores the pointer, since the Java side is half set up when the loader calls.
pub fn on_load(vm: *mut c_void) {
    JAVA_VM.store(vm, Ordering::Release);
}

// What only Android compiles is `androidctx/android.rs`, and every other platform's stand-in
// `androidctx/other.rs`, so CI can tell the two apart from a path.
#[cfg(target_os = "android")]
#[path = "androidctx/android.rs"]
mod platform;
#[cfg(not(target_os = "android"))]
#[path = "androidctx/other.rs"]
mod platform;

#[cfg(target_os = "android")]
pub use platform::{call_activity, can_pair_bluetooth, choose_package, handed, pair_bluetooth};
pub use platform::{publish, publish_shell, send_to_back};
