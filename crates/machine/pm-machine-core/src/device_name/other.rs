//! Everywhere but Android: the computer's host name, as the system's settings name it.

/// The host's name, as the system gives it.
pub fn raw_name() -> String {
    gethostname::gethostname().to_string_lossy().into_owned()
}
