//! The console executable: `pianomachine-pocket-console`.
//!
//! The same program as `pianomachine-pocket`, without its `#![windows_subsystem]` attribute, so it
//! has a console on Windows: `--help`, the log and `--screenshot`'s report reach the terminal that
//! started it. Built on every platform, and staged only on Windows, where the two differ.

fn main() -> anyhow::Result<()> {
    pm_pocket::main()
}
