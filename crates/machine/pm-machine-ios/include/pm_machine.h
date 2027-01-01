/*
 * The app, as an iOS application links it. Copied from KaraokeMachine's km_machine.h.
 *
 * Hand-written and committed. `tests/header_matches.rs` keeps this file and `src/ffi.rs` agreeing:
 * a C symbol has no mangling, so a changed signature still links and goes wrong only on a device.
 *
 * Included by `ports/machine/ios/PianoMachine/main.m`; libpm_machine_ios.a exports it.
 *
 * THREADING
 *   Call pm_machine_configure on the main thread before SDL_main. SDL_RunApp calls SDL_main on the
 *   thread SDL owns. pm_machine_open_package may be called on any thread while the app runs.
 *
 * OWNERSHIP
 *   Every string passed in is copied before the call returns. Nothing here returns a pointer.
 */

#ifndef PM_MACHINE_H
#define PM_MACHINE_H

#ifdef __cplusplus
extern "C" {
#endif

/*
 * Records the two folders the app's container gives it.
 *
 *   support    Library/Application Support/PianoMachine: settings.json and the downloaded bank.
 *   documents  Documents, which UIFileSharingEnabled shows in the Files app. Packages are read from
 *              <documents>/packages and song views kept in <documents>/Views, which this library
 *              appends itself.
 *
 * Create both before calling: this library creates neither. Either may be NULL, which is logged and
 * not fatal: the app then looks where a desktop would, and fails visibly on the first write.
 *
 * Calling it twice keeps the first pair and logs the second.
 */
void pm_machine_configure(const char *support, const char *documents);

/*
 * Records the shell's function that shows the system's Bluetooth MIDI pairing (on iOS,
 * CABTMIDICentralViewController). The Settings panel then has a Bluetooth MIDI row, whose button
 * calls it on the main thread. A device paired there shows in the MIDI ports as any other. NULL is
 * none: the row is left out.
 *
 * Call it before SDL_main. Calling it twice keeps the first.
 */
void pm_machine_set_bluetooth_pairing(void (*show)(void));

/*
 * Records the shell's function that shows the system's document picker on .pmpkg files (on iOS,
 * UIDocumentPickerViewController, which reaches iCloud Drive and every other file provider). The
 * song list then has an Install button, which calls it on the main thread. NULL is none: the
 * button is left out.
 *
 * Call it before SDL_main. Calling it twice keeps the first.
 */
void pm_machine_set_package_picker(void (*show)(void));

/*
 * Says that the App Store or TestFlight installed this copy. The store updates it, so the app looks
 * for no newer release, and its Settings panel links to the privacy policy instead.
 *
 * Call it before SDL_main, and only for such a copy.
 */
void pm_machine_installed_by_store(void);

/*
 * Installs a package chosen in the shell's document picker.
 *
 *   path  the file's path. The app copies the package into its packages folder, as it does a
 *         dropped file, so the file may be a temporary copy.
 *
 * Queued, and taken by the main loop within a frame. A file that is not a package is refused on
 * the screen. NULL is logged and ignored.
 */
void pm_machine_open_package(const char *path);

/*
 * Runs the app. Does not return until it stops.
 *
 * SDL's own entry point, with SDL's signature. The arguments are ignored: there is no command line
 * on a device, so every setting comes from settings.json. Returns 0 when the app stopped normally
 * and 1 when it stopped with an error.
 */
int SDL_main(int argc, char *argv[]);

#ifdef __cplusplus
}
#endif

#endif /* PM_MACHINE_H */
