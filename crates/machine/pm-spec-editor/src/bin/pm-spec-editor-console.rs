//! The console executable: `pm-spec-editor-console`.
//!
//! The same program as `pm-spec-editor`, without its `#![windows_subsystem]` attribute, so it has a
//! console on Windows: `--help` and what the server prints reach the terminal that started it.
//! Built only with the `desktop` feature, as KaraokeMachine's twins are: without a window the other
//! executable is already a console program.

fn main() -> anyhow::Result<()> {
    pm_spec_editor::cli::main()
}
