//! Everywhere but iOS: multicast is a socket like any other.

/// Whether this platform lets the app multicast: mDNS works here.
pub const MULTICAST: bool = true;
