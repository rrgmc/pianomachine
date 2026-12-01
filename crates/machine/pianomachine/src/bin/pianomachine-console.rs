//! The console executable: `pianomachine-console`.
//!
//! The same app as `pianomachine`, without its `#![windows_subsystem]` attribute, so it has a
//! console on Windows: `--help`, the log and `--screenshot`'s report reach the terminal that started
//! it. Built on every platform, as KaraokeMachine's `karaokemachine-console` is, and staged only on
//! Windows, where the two differ.

fn main() -> anyhow::Result<()> {
    pianomachine::main()
}
