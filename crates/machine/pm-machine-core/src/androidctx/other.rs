//! Everywhere but Android: no context to publish and no shell to call.

/// Nothing to publish off Android.
pub fn publish() {}

/// No shell screens to hand over off Android: iOS's shell hands its own down.
pub fn publish_shell() {}

/// Off Android, only iOS has a store that carries the app, and its shell says so.
pub fn installed_from_store() -> bool {
    crate::ioscfg::is_from_store()
}

/// Nothing to move behind off Android: iOS has no BACK, and a desktop quits.
pub fn send_to_back() {}
