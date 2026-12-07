//! Puts the application icon and version information in the Windows executable, so Explorer, the
//! taskbar and Alt+Tab show PianoMachine's own icon rather than Windows' default.
//!
//! As the Package Builder's, and like it **a missing resource compiler is a warning, not a
//! failure**: `rc.exe` comes with the Windows SDK, and a build without it still runs, with the
//! default icon and no version information. The icon is a temporary drawing in `pm-display`'s
//! `src/icon.rs`, written to the repository's `icon/pianomachine.ico` by `task icon`.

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
