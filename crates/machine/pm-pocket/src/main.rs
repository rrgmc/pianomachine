//! PianoMachine Pocket: `pianomachine-pocket`. Everything is in the library ([`pm_pocket::main`]).
//!
//! **On Windows this is a GUI-subsystem executable**, as the app's `pianomachine` is: a
//! console-subsystem one is given a console by Explorer before `main` runs, so a double-click
//! opened a black window beside it. `--help` and the log print nowhere when this one is run from a
//! terminal; `pianomachine-pocket-console` (`src/bin/`), the same program with no attribute, is the
//! one to type. A `cargo run` still prints, since cargo hands its own output on.
#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() -> anyhow::Result<()> {
    pm_pocket::main()
}
