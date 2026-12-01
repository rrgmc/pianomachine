//! The PM Package Builder: `pm-package-builder`. Everything is in the library, as KaraokeMachine's.
//!
//! **With a window on Windows, this is a GUI-subsystem executable**, as KaraokeMachine's
//! `km-package-builder` is: a console-subsystem one is given a console by Explorer before `main`
//! runs, so a double-click opened a black window beside the Builder's. The cost is that `--help`
//! and the log print nowhere when this one is run from a terminal; `pm-package-builder-console`
//! (`src/bin/`), the same program with no attribute, is the one to type.
#![cfg_attr(all(windows, feature = "desktop"), windows_subsystem = "windows")]

fn main() -> anyhow::Result<()> {
    pm_package_builder::main()
}
