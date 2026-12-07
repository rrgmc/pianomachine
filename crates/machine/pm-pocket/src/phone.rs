//! Android and iOS: the entry point a device's `SDL_main` calls. Only the two phone platforms
//! compile this file.

/// Runs Pocket on a phone, and returns its exit code (which nothing reads: on a device any return
/// ends the app): what `pm-pocket-ios`'s `SDL_main` calls. The full app's `run_on_phone`, with
/// Pocket's settings file; the steps every app takes on a device are
/// [`pm_machine_core::phone::run_on_phone`]'s.
///
/// **There is no command line**, as SDL calls the entry point with an argument vector it made up,
/// so every switch starts from the settings.
pub fn run_on_phone() -> std::ffi::c_int {
    // Before the settings are read, which `run_on_phone` does first.
    super::settings::use_file_name(super::SETTINGS_FILE);
    pm_machine_core::phone::run_on_phone(c"pm-pocket", |settings| {
        let args = super::parse_args(&settings, std::iter::empty())?;
        super::run(settings, args)
    })
}
