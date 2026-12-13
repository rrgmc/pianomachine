//! Android and iOS: the entry point a device's `SDL_main` calls. Only the two phone platforms
//! compile this file.

/// Runs the app on a tablet or a phone, and returns its exit code (which nothing reads: on a device
/// any return ends the app). KaraokeMachine's `run_on_phone`; the steps every app takes on a
/// device are [`pm_machine_core::phone::run_on_phone`]'s.
///
/// **There is no command line**, as SDL calls the entry point with an argument vector it made up,
/// so every switch starts from the settings, the API's listening too: off until Settings turns it
/// on, but on a television, which starts on the home network (`docs/decisions/interface.md`, "The
/// app has an API on the home network, on every platform").
pub fn run_on_phone() -> std::ffi::c_int {
    pm_machine_core::phone::run_on_phone(c"pianomachine", |settings| {
        let args = super::parse_args(&settings, std::iter::empty())?;
        super::run(settings, args)
    })
}
