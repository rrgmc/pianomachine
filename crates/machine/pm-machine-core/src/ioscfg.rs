//! The two folders an iOS app is given, rather than the two it could work out, copied from
//! KaraokeMachine's `ioscfg`.
//!
//! **The shell creates them and hands them down; nothing here guesses.** `directories` has no iOS
//! answer of its own: it gives a macOS path outside the app's container, which resolves and cannot
//! be written to. So `main.m` names the container's folders, `pm-machine-ios` passes them to
//! [`publish`] before SDL starts, and the data, settings and views folders read them from here.
//!
//! **A static, because `SDL_main` takes no arguments** that mean anything: SDL calls it with an
//! argument vector it made up. A value published before SDL starts is the only way through.
//!
//! - **Application Support** holds `settings.json` and the downloaded bank: backed up, and not shown
//!   to the person.
//! - **Documents** is what `UIFileSharingEnabled` shows in the Files app and in Finder over USB, so
//!   `Documents/packages` is where a `.pmpkg` arrives by hand and `Documents/Views` is where song
//!   views are kept.
//!
//! On every other platform nothing publishes, [`dirs`] is `None`, and the desktop folders apply.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The folders, once the shell has named them.
static DIRS: OnceLock<Dirs> = OnceLock::new();

/// Where an iOS app keeps its two kinds of thing.
#[derive(Debug, Clone)]
pub struct Dirs {
    /// `Library/Application Support/PianoMachine`: settings and the downloaded bank.
    pub support: PathBuf,
    /// `Documents`: the folder the person can see, with `packages` and `Views` in it.
    pub documents: PathBuf,
}

/// Records the two folders the app's container gives it.
///
/// Called by `pm_machine_configure` before SDL starts. A second call keeps the first pair and logs
/// the second: the container cannot change within a run.
pub fn publish(support: impl AsRef<Path>, documents: impl AsRef<Path>) {
    let dirs = Dirs {
        support: support.as_ref().to_path_buf(),
        documents: documents.as_ref().to_path_buf(),
    };
    if DIRS.set(dirs).is_err() {
        tracing::warn!("the container's folders were handed down twice; keeping the first pair");
    }
}

/// The folders, or `None` where nothing published them: every desktop, and a unit test.
pub fn dirs() -> Option<&'static Dirs> {
    DIRS.get()
}

/// The shell's way to show the system's Bluetooth MIDI pairing, once it has handed one down.
static BLUETOOTH_PAIRING: OnceLock<extern "C" fn()> = OnceLock::new();

/// Records how the shell shows the system's Bluetooth MIDI pairing: on iOS,
/// `CABTMIDICentralViewController`; on Android, the shell's own dialog
/// ([`crate::androidctx::pair_bluetooth`]), since Android has none. A paired device then shows in
/// the MIDI ports as any other.
///
/// Called by `pm_machine_set_bluetooth_pairing` before SDL starts, and on Android at the start of
/// the device run where the device has Bluetooth LE and MIDI; a second call keeps the first.
pub fn publish_bluetooth_pairing(show: extern "C" fn()) {
    if BLUETOOTH_PAIRING.set(show).is_err() {
        tracing::warn!("the Bluetooth pairing was handed down twice; keeping the first");
    }
}

/// Whether this device can show Bluetooth MIDI pairing: the shell handed down a way to.
pub fn has_bluetooth_pairing() -> bool {
    BLUETOOTH_PAIRING.get().is_some()
}

/// Shows the system's Bluetooth MIDI pairing over the app; nothing where there is none.
pub fn show_bluetooth_pairing() {
    if let Some(show) = BLUETOOTH_PAIRING.get() {
        show();
    }
}

/// The shell's way to show the system's document picker on packages, once it has handed one down.
static PACKAGE_PICKER: OnceLock<extern "C" fn()> = OnceLock::new();

/// Records how the shell shows the system's document picker on `.pmpkg` files: on iOS,
/// `UIDocumentPickerViewController`, which reaches every file provider the device has (iCloud
/// Drive, Google Drive, Dropbox, OneDrive…), each file chosen coming back through
/// [`open_package`]; on Android, `ACTION_OPEN_DOCUMENT` ([`crate::androidctx::choose_package`]),
/// each document staged by the shell and coming back through [`crate::opened::hand`].
///
/// Called by `pm_machine_set_package_picker` before SDL starts, and on Android at the start of the
/// device run; a second call keeps the first.
pub fn publish_package_picker(show: extern "C" fn()) {
    if PACKAGE_PICKER.set(show).is_err() {
        tracing::warn!("the package picker was handed down twice; keeping the first");
    }
}

/// Whether this device can show a document picker for packages: the shell handed down a way to.
pub fn has_package_picker() -> bool {
    PACKAGE_PICKER.get().is_some()
}

/// Shows the system's document picker on packages; nothing where there is none.
pub fn show_package_picker() {
    if let Some(show) = PACKAGE_PICKER.get() {
        show();
    }
}

pub use crate::opened::open_package;
