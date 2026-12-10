//! Android: the log goes to logcat, under the app's tag, since Android points standard error at
//! nothing.

use tracing_subscriber::EnvFilter;

pub(crate) fn init(filter: EnvFilter, tag: &'static std::ffi::CStr) {
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(sm_androidlog::Logcat::new(tag))
        // Logcat stamps each line and shows no colors.
        .with_ansi(false)
        .without_time()
        .init();
}
