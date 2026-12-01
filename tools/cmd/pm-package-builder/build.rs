//! Puts the application icon and version information in the Windows executable, so Explorer, the
//! taskbar and Alt+Tab show the Builder's own icon rather than Windows' default; the window reads
//! the same icon back out of the executable (see `desktop.rs`).
//!
//! Copied from KaraokeMachine's package builder, and like it **a missing resource compiler is a
//! warning, not a failure**: `rc.exe` comes with the Windows SDK, and a build without it still runs,
//! with the default icon and no version information. The icon is drawn by `src/icon.rs` and
//! written to `icon/pm-package-builder.ico` by `examples/builder-icon.rs` (`task builder-icon`).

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
    println!("cargo:rerun-if-changed=icon/pm-package-builder.ico");

    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("icon/pm-package-builder.ico");
    resource.set("ProductName", "PianoMachine");
    resource.set("FileDescription", "PM Package Builder");
    if let Err(error) = resource.compile() {
        println!("cargo:warning=could not attach the application icon: {error}");
        println!(
            "cargo:warning=pm-package-builder will build and run with Windows' default icon and no \
             version information. This needs rc.exe from the Windows SDK."
        );
    }
}
