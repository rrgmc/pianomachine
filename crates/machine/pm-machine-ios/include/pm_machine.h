/*
 * The app, as an iOS application links it. Copied from KaraokeMachine's km_machine.h.
 *
 * Hand-written and committed. `tests/header_matches.rs` keeps this file and `src/ffi.rs` agreeing:
 * a C symbol has no mangling, so a changed signature still links and goes wrong only on a device.
 *
 * Included by `ports/machine/ios/PianoMachine/main.m`.
 *
 * THREADING
 *   Call pm_machine_configure on the main thread before SDL_main. SDL_RunApp calls SDL_main on the
 *   thread SDL owns.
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
