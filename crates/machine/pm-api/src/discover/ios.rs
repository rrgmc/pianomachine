//! iOS: multicast needs `com.apple.developer.networking.multicast`, which Apple grants only after a
//! review, and without it the packets are dropped without a word. The app neither announces itself
//! nor looks: an iPhone or an iPad reads the QR code with its camera, or the address is typed.

/// Whether this platform lets the app multicast: not without the entitlement.
pub const MULTICAST: bool = false;
