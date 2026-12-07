//! Android and iOS: the entry point a device's `SDL_main` calls. Only the two phone platforms
//! compile this file.

/// Runs the app on a tablet or a phone, and returns its exit code (which nothing reads: on a device
/// any return ends the app). KaraokeMachine's `run_on_phone`; the steps every app takes on a
/// device are [`pm_machine_core::phone::run_on_phone`]'s.
///
/// **There is no command line**, as SDL calls the entry point with an argument vector it made up,
/// so every switch starts from the settings. **The API is off**: it serves a Package Builder on the
/// same computer, and a tablet has none (`docs/research/mobile-port.md`, "How songs reach the
/// tablet").
pub fn run_on_phone() -> std::ffi::c_int {
    pm_machine_core::phone::run_on_phone(c"pianomachine", |settings| {
        let mut args = super::parse_args(&settings, std::iter::empty())?;
        args.api = Some(false);
        super::run(settings, args)
    })
}
