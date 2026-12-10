//! Unpacking the APK's bundled assets into the app's private folder, backed by
//! [`sm_android::assets`].

use std::path::PathBuf;

pub use sm_android::assets::{Entry, MANIFEST, departed, entries, is_safe_asset_path};

/// Where the assets are unpacked: `assets` in the app's internal folder
/// ([`crate::folders::device_dirs`]' `support`). `None` where there is no device folder.
pub fn dir() -> Option<PathBuf> {
    crate::folders::device_dirs().map(|dirs| dirs.support.join("assets"))
}

/// Unpacks the bundled assets into [`dir`] if they are missing or out of date; nothing off Android.
pub fn unpack() {
    apk::unpack();
}

// The unpacking is `androidassets/android.rs`, which only Android compiles; `other.rs` is every
// other platform's stand-in.
#[cfg(target_os = "android")]
#[path = "androidassets/android.rs"]
mod apk;
#[cfg(not(target_os = "android"))]
#[path = "androidassets/other.rs"]
mod apk;
