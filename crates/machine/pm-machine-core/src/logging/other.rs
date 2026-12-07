//! Everywhere but Android: the log goes to standard error, and the tag is unused.

use tracing_subscriber::EnvFilter;

pub(crate) fn init(filter: EnvFilter, _tag: &'static std::ffi::CStr) {
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .init();
}
