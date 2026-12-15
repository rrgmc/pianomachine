//! The console executable: `pm-library-console`.
//!
//! The same library as `pm-library`, with no icon, no window and its console kept. It exists
//! because its twin is GUI-subsystem on Windows and so cannot answer `--help` or show the code to
//! somebody at a terminal. Built only with the `desktop` feature, as KaraokeMachine's
//! `km-library-console`: without it the other executable already *is* this one.

fn main() -> anyhow::Result<()> {
    pm_library::run::run(pm_library::run::Shell::Console)
}
