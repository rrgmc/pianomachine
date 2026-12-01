//! The PM Spec Editor: `pm-spec-editor`. Everything is in the library ([`pm_spec_editor::cli`]).
//!
//! **With a window on Windows, this is a GUI-subsystem executable**, as KaraokeMachine's tools are:
//! a console-subsystem one is given a console by Explorer before `main` runs, so a double-click
//! opened a black window beside the editor's. The cost is that `--help` prints nowhere when this
//! one is run from a terminal; `pm-spec-editor-console` (`src/bin/`), the same program with no
//! attribute, is the one to type.
#![cfg_attr(all(windows, feature = "desktop"), windows_subsystem = "windows")]

fn main() -> anyhow::Result<()> {
    pm_spec_editor::cli::main()
}
