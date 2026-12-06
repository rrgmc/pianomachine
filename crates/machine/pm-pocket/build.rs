//! Puts Pocket's icon and version information in the Windows executable, so Explorer, the taskbar
//! and Alt+Tab show PianoMachine Pocket's own icon rather than Windows' default.
//!
//! As the app's, and like it **a missing resource compiler is a warning, not a failure**: `rc.exe`
//! comes with the Windows SDK, and a build without it still runs, with the default icon and no
//! version information. The icon is a temporary drawing in `pm-display`'s `src/icon.rs`, written
//! to the repository's `icon/pianomachine-pocket.ico` by `task icon`.

fn main() {
    // Host and target are two questions: the `#[cfg]` keeps this compiling where `winresource` is
    // not a build-dependency (a non-Windows host), and the check below keeps a resource compiler
    // away from a non-Windows target.
    #[cfg(windows)]
    attach_icon();
}

#[cfg(windows)]
fn attach_icon() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    const ICON: &str = "../../../icon/pianomachine-pocket.ico";
    println!("cargo:rerun-if-changed={ICON}");

    let mut resource = winresource::WindowsResource::new();
    resource.set_icon(ICON);
    resource.set("ProductName", "PianoMachine Pocket");
    resource.set("FileDescription", "PianoMachine Pocket");
    if let Err(error) = resource.compile() {
        println!("cargo:warning=could not attach the application icon: {error}");
        println!(
            "cargo:warning=pianomachine-pocket will build and run with Windows' default icon and \
             no version information. This needs rc.exe from the Windows SDK."
        );
    }
}
