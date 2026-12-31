//! Publishing the Android context for cpal and midir and calling `MainActivity` through JNI,
//! backed by [`sm_android::context`].

pub use sm_android::context::on_load;

// What only Android compiles is `androidctx/android.rs`, and every other platform's stand-in
// `androidctx/other.rs`, so CI can tell the two apart from a path.
#[cfg(target_os = "android")]
#[path = "androidctx/android.rs"]
mod platform;
#[cfg(not(target_os = "android"))]
#[path = "androidctx/other.rs"]
mod platform;

#[cfg(target_os = "android")]
pub use platform::{can_pair_bluetooth, choose_package, handed, pair_bluetooth};
pub use platform::{installed_from_store, publish, publish_shell, send_to_back};
