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
    // not a build-dependency (a non-Windows host), and the check in `build/windows.rs` keeps a
    // resource compiler away from a non-Windows target.
    #[cfg(windows)]
    windows::attach_icon();
}

// Windows' half is a file of its own, so CI can tell a change that only Windows compiles
// (`platforms` in .github/workflows/ci.yml).
#[cfg(windows)]
#[path = "build/windows.rs"]
mod windows;
