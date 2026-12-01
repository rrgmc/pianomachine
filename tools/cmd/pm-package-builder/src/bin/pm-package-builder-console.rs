//! The console executable: `pm-package-builder-console`.
//!
//! The same program as `pm-package-builder`, without its `#![windows_subsystem]` attribute, so it
//! has a console on Windows: `--help` and the log reach the terminal that started it. Built only
//! with the `desktop` feature, as KaraokeMachine's `km-package-builder-console` is: without a window
//! the other executable is already a console program.

fn main() -> anyhow::Result<()> {
    pm_package_builder::main()
}
