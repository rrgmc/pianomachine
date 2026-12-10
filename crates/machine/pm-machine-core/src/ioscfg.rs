//! The two folders an iOS app is given (from [`sm_ios`]), plus PianoMachine's shell callbacks
//! for Bluetooth MIDI pairing and the document picker.

use std::sync::OnceLock;

pub use sm_ios::{Dirs, dirs, publish_dirs as publish};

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
