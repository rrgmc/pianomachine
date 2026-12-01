//! The app: `pianomachine`. Everything is in the library ([`pianomachine::main`]).
//!
//! **On Windows this is a GUI-subsystem executable**, as KaraokeMachine's `karaokemachine` is: a
//! console-subsystem one is given a console by Explorer before `main` runs, so a double-click opened
//! a black window beside the keyboard. The cost is that `--help` and the log print nowhere when this
//! one is run from a terminal; `pianomachine-console` (`src/bin/`), the same program with no
//! attribute, is the one to type. A `cargo run` still prints, since cargo hands its own output on.
//!
//! The condition is `windows` alone: the app always has a window.
#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() -> anyhow::Result<()> {
    pianomachine::main()
}
