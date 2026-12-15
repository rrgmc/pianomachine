//! `pm-library`: the song library. See the crate's documentation.
//!
//! **With the `desktop` feature on Windows this is a GUI-subsystem executable**, as
//! KaraokeMachine's `km-library`, so a start at sign-in puts an icon in the bar and flashes no
//! console. `pm-library-console` beside it is the one to type at. Without the feature, and on
//! Linux always, this is the headless server.
#![cfg_attr(all(windows, feature = "desktop"), windows_subsystem = "windows")]

fn main() -> anyhow::Result<()> {
    pm_library::run::run(pm_library::run::Shell::Windowed)
}
