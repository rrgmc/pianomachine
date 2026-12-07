# The Android port

PianoMachine Pocket on Android phones first, then the full app on Android tablets, from one Gradle
project and one shell ([the decision](../decisions/foundations.md#the-android-port-pocket-first-then-the-full-app)).
It is KaraokeMachine's Android machine (`ports/machine/android`, `tools/port/machine/android` and its
`docs/architecture/android.md`), copied and cut down as the iOS port was: no video, no television,
no headset, no web pages, no 32-bit build. What a mobile port involves was surveyed in
[the mobile research](../research/mobile-port.md); what the iOS port found is in
[the iOS notes](../architecture/ios.md), and most of it holds here.

**Most of the app is already done.** Everything both mobile platforms share is in `pm-machine-core`
and the two apps' crates: `run_on_phone`, the panic log, touch and flings, the on-screen keyboard
rule, the fixed window, the battery, Esc never ending the app, and every `cfg!` that already names
`target_os = "android"` beside `"ios"`. So this plan is mostly a shell, a build and checks on a
device, as [the iPad decision](../decisions/foundations.md#the-ipad-port-runs-the-whole-app-and-starts-now)
intended.

**The device is a phone.** There is no Android tablet: Pocket is checked on the phone, the full app
on an emulator's tablet and on the phone in landscape. An emulator cannot show sound, latency, MIDI
or how touch feels, so each milestone says what it leaves for the phone.

**Done when Pocket and the full app are in every release as signed APKs, and Pocket plays a song
along with a keyboard over USB MIDI on the phone.** Then this plan is deleted, and what it found
moves to `docs/architecture/android.md` and the decisions.

## Ground rules, for every milestone

- **Mirror KaraokeMachine's names and layout** ([the decision](../decisions/repository.md#the-code-mirrors-karaokemachines)):
  `ports/machine/android` for the Gradle project, `tools/port/machine/android/{build,stage,assets}.sh`
  for the scripts and `tools/port/ndk.sh` for finding the NDK, which they share, `MainActivity` over SDL's `SDLActivity`, `androidctx`, `androidassets` and
  `audiofocus` for the Rust modules, `pm-androidlog` for `km-androidlog`. Every copy goes in
  [`from-karaokemachine.md`](../architecture/from-karaokemachine.md) in the same change.
- **The shell is Kotlin**, with `build.gradle.kts` and `gradle/libs.versions.toml`, AGP 9, JDK 21
  ([the decision](../decisions/repository.md#the-android-shell-is-kotlin-in-karaokemachines-layout));
  SDL's own Java is vendored verbatim and never edited.
- **Cargo builds the native side and Gradle only packages it**: no `externalNativeBuild`. Staged
  libraries go to each flavor's `app/src/<flavor>/jniLibs/<abi>/` (`machine`, `pocket`), gitignored,
  so an APK carries only its own app; the Gradle build fails with a readable message when they are
  missing.
- **What both mobile platforms need goes in `pm-machine-core` or the app crates**, never the shell;
  what only Android needs sits behind `cfg(target_os = "android")` and compiles (as a stub) on every
  desktop, so `task check` covers it.
- **`docs/architecture/android.md` is written as the work lands**, in PianoMachine's own words,
  and [`BUILDING.md`](../../BUILDING.md) says how to build and install.
- **Nothing committed names the phone, its serial, or a local SDK path**; those go in
  `CLAUDE.local.md`.

## 1. The native libraries

**Done 2026-12-07**; what it found is in [the Android notes](../architecture/android.md).

Every crate the two apps link, cross-compiled with `cargo-ndk` for `arm64-v8a` (the phone) and
`x86_64` (the emulator), on Windows. **Done when** `task build:android:native` writes both apps'
libraries and `libSDL3.so`/`libSDL3_ttf.so` for both ABIs, and their symbol tables read right.

- **`pm-machine-android` and `pm-pocket-android`**, `cdylib` crates beside `pm-machine-ios` and
  `pm-pocket-ios` (and shaped like KaraokeMachine's `km-remote-android`): each exports `SDL_main`,
  calling its app's `run_on_phone`, and `JNI_OnLoad`. `SDL_main` lives in the crate the library is
  built from, for the reason the iOS notes give. On a desktop each compiles to an empty library.
- **SDL shared on Android, static everywhere else.** The workspace's `sdl3` asks for
  `build-from-source-static` for every target today; the split has to be declared in every crate
  that names `sdl3` (`pm-ui`, `pm-display`, `pm-machine-core`, the apps), since Cargo features add
  up and one static request undoes it. Checked by `libSDL3.so` in each library's `DT_NEEDED`.
- **KaraokeMachine's four build fixes**, each a comment in `build.sh`: Ninja as CMake's generator,
  the NDK's toolchain file, the API level through `-P` (not `-p`), and no armv7 (so no `LIBC_N`
  map). **No `-L` on the NDK sysroot**: KaraokeMachine's first launch crashed on a statically linked
  bionic that one brought in; `DT_NEEDED` must list `libc.so`.
- **`minSdk` 29 (Android 10)**: midir's Android backend uses AMidi, which starts there; AAudio
  needs 26. Both apps share it.
- **`pm-androidlog`** (copied from `km-androidlog`): `tracing` to `__android_log_write`, line
  buffered, tested on every platform. `install_logging` picks it on Android, so the panic logger
  already in `phone.rs` reaches `logcat`.
- **`androidctx`** (copied): the `JavaVM` from `JNI_OnLoad` and the Activity from
  `SDL_GetAndroidActivity`, promoted to a global reference, published to `ndk-context`. **Both cpal
  and midir read it**, so `ndk-context` (and `jni`, if their versions differ) is pinned with `=` to
  what both resolve; two versions would be two statics and one of them empty.
- **The folders**: `SDL_GetAndroidInternalStoragePath` for settings, song lists and the Colombo
  bank; `SDL_GetAndroidExternalStoragePath` for `packages` and `Views`, as KaraokeMachine's
  `Paths` does. Where `ioscfg` publishes the folders `main.m` hands down, Android asks SDL, so it
  needs no export.
- **`task build:android:native`** (`build.sh`, `stage.sh`, and `tools/port/ndk.sh` finding the NDK
  for both), with `RELEASE=1` and `ARM64=1`, staging into each flavor's `jniLibs`, and
  **`readelf` checks in `stage.sh`**: `JNI_OnLoad` and `SDL_main` in `.dynsym`, `libc.so` and
  `libSDL3.so` in `DT_NEEDED`. (`Java_org_libsdl_app_*` not exported is correct: SDL registers its
  natives from `JNI_OnLoad`.)

## 2. The shell, with Pocket in the emulator

**Done 2026-12-07**; what it found is in [the Android notes](../architecture/android.md). The
full app's song list keeps inside the safe area too, so milestone 6 need not.

The Gradle project, building Pocket, run on an emulator phone. **Done when** `task build:android`
writes Pocket's debug APK, and on the emulator it starts full screen, lists songs, opens one and
plays it (the clock runs and AAudio opens; the emulator's sound is not judged).

- **`ports/machine/android`, one `app` module with two flavors**: `pocket`
  (`com.rrgmc.pianomachine.pocket`, "PM Pocket", portrait and both landscapes) and `machine`
  (`com.rrgmc.pianomachine`, "PianoMachine", landscape only), the iOS bundle identifiers.
  `src/main` holds what both share; each flavor's `MainActivity.getLibraries()` names its own
  library. Each flavor stages only its own library, so an APK never carries both.
- **The version is Cargo.toml's**, handed to Gradle as `-PappVersion` by the build, as the iOS
  build hands `PM_VERSION` to xcodegen: no copy to fall behind. `versionCode` comes from it.
- **The font, bundled**: `assets.sh` stages the DejaVu Sans 2.37 the iOS build fetches (same
  checksum, same cache) into `app/src/main/assets`, and **`androidassets`** (copied) unpacks it on
  the first start through `SDL_IOFromFile` against a `MANIFEST` written last, removing what left the
  manifest. `pm-ui`'s `text.rs` gets an Android branch: the unpacked DejaVu, then
  `/system/fonts`' Noto CJK and Thai faces as fallbacks (to check on the phone in milestone 3).
- **The bank needs no asset**: `pm-bank` compiles GeneralUser GS in, and Colombo downloads into the
  internal folder as on the desktop, so the manifest asks for `INTERNET`.
- **The manifest**: `android.software.midi` and `android.hardware.touchscreen` as
  `required="false"`, nothing that silently filters devices (KaraokeMachine's Wi-Fi lesson),
  `singleInstance`, no `--` in a comment.
- **Edge to edge**: `targetSdk` 35 and up draws under the status and navigation bars whatever the
  app asks. SDL reports the safe area, and Pocket already lays out in it (`Pocket::songs_rect`);
  the full app's song list does not, which an iPad without a notch never needed.
- **`task build:android`, `task build:android:pocket`, `task install:android:pocket DEVICE=<serial>`**
  (adb install and start), and `JAVA_HOME` checked for a JDK 17 or 21 up front, as KaraokeMachine's
  Taskfile does.

## 3. Pocket on the phone

The same APK on the phone, and what only a device shows. **Done when** a song is played along with
on the phone in both orientations, with sound, and the list below is checked.

**Under way (2026-12-07)**, on a Galaxy S23; what it found is in
[the Android notes](../architecture/android.md#checked). Built and checked over adb: audio focus,
BACK, the keyboard's own BACK, leaving and coming back, the screen kept on, CJK and Thai names,
taps and flings, frames and memory, and AAudio's low-latency path. **Left for a person with the
phone**: the sound and its latency heard against the notes, a call and another app's music pausing
the song, the two landscapes and the cutout through the turns (and the keyboard in landscape), and
how touch feels.

- **Sound** heard through AAudio, its latency felt against the falling notes, and **audio focus**
  (`audiofocus`, copied): a call or another app's music pauses the song.
- **Leaving the screen pauses** (`SDL_EVENT_WILL_ENTER_BACKGROUND`, as on iOS), and coming back
  finds the app alive; Samsung's killer is expected and is not a fault.
- **BACK** arrives as Esc: it clears a search and closes lists, panels and dialogs; on the song list
  with nothing open it moves the app to the back (`moveTaskToBack`) rather than ending it, as
  [Esc never ends the app](../decisions/interface.md#esc-never-ends-the-app-on-a-tablet-or-a-phone)
  asks. A decision entry if it ends up different.
- **Touch**: a tap clicks once (SDL sends a finger event and a mouse event made from it; the app
  already takes the mouse one), drags scroll, flings coast, nothing stays lit after a lift.
- **The on-screen keyboard** leaves the search in view (`SDL_SetTextInputArea`, and the
  activity's `windowSoftInputMode`).
- **The safe area** around a camera cutout, in portrait and both landscapes, and through the turns.
- **The screen kept on** while a song plays and allowed to sleep when paused; **the battery**
  shown (`SHOWS_BATTERY` already names Android).
- **Fonts**: CJK and Thai song names drawn from `/system/fonts`.
- **Frame rate and memory**: sixty frames a second while playing, and `dumpsys meminfo` flat over
  a long song with Colombo loaded. `unsafe_textures` is on in the workspace, as it was when
  KaraokeMachine leaked a texture per string per frame on Android; the text cache should prevent
  that here, and the graphics figure is what shows it. The renderer (OpenGL ES or Vulkan) is chosen
  by measurement, as iOS's was.

## 4. Songs onto the phone

**Done 2026-12-07**; what it found is in
[the Android notes](../architecture/android.md#songs-onto-the-phone). Two departures from the list
below: the staged path reaches Rust through `MainActivity.nativeOpen` into a queue, not SDL's drop
event, which is lost before `SDL_Init`; and Install's documents come back the same way, not through
`pm_machine_open_package`, so a MIDI file chosen there plays.

How packages and MIDI files reach a device with no cable, which on Android is opening a document,
the route KaraokeMachine built ([the mobile research](../research/mobile-port.md#how-songs-reach-the-tablet)). **Done when**
a `.pmpkg` from the Downloads app installs, a `.mid` opened from a file manager plays, and Install
in the song list picks a package.

- **Open in**: an intent filter for the package type and a second one for
  `application/octet-stream` (Android has no MIME type for `.pmpkg`), the `content:` stream staged
  into `files/incoming/` as a `.part` and renamed, then handed to SDL's drop event, which
  `Pocket::open` and the full app already take. The launch intent is replaced with a bare `MAIN`
  before `super.onCreate`, and `onNewIntent` takes the next one, as KaraokeMachine's `MainActivity`.
- **Install**: `ACTION_OPEN_DOCUMENT` under its own request code, the chosen documents staged the
  same way. The song list offers Install once the shell says it can (`has_package_picker`, as on
  iOS); the Kotlin side reaches Rust through one exported function, as `pm_machine_open_package` does.
- **The packages folder** (the external files folder) takes `adb push` for development; Android 11
  hides it from file managers, so the song list's empty-state text points to Install, not to a folder.
- **SDL's own file dialog** exists on Android but answers with `content:` URIs, which the app's
  paths do not take; `SONG_FILE_DIALOG` stays off on Android until that is worth teaching.

## 5. MIDI

A keyboard over USB, then over Bluetooth, on the phone. **Done when** a keyboard plugged into the
phone lights the lanes and plays through its own sound, and one paired over Bluetooth shows in the
MIDI lists.

**Bluetooth done, USB left (2026-12-07)**; what it found is in
[the Android notes](../architecture/android.md#midi).
The USB attach filter and the Bluetooth MIDI dialog are in both apps; on the phone, Pocket's
Bluetooth MIDI row shows and asks for Nearby devices, a refusal says why, and a scan Android
refuses for want of scanners (another app had taken them all) says to turn Bluetooth off and on;
after that the scan runs, filtered to the BLE MIDI service. Two departures: the
dialog is the platform's `AlertDialog`, not Compose, and a device the shell opens is listed to
midir by Android itself, so the shell hands nothing down. **A keyboard over Bluetooth** (Yamaha's
MD-BT01 adapter) was found, connected and listed under MIDI out and in; the song played on the
keyboard's sound and the keys played on it lit. **Left for a person with the phone**: a USB MIDI keyboard plugged in (the app offered,
ports listed, the lanes lit, the song on its sound), which needs a USB-B to USB-C cable to the
keyboard's USB TO HOST.

- **USB**: midir's Android backend lists `MidiManager`'s devices, built with the `midi` feature as
  the iOS apps are. A `USB_DEVICE_ATTACHED` filter brings the app to the front when a keyboard is
  plugged in. Checked: ports listed, MIDI in on the lanes, MIDI out to the keyboard's sound.
- **Bluetooth**: midir does not scan. The shell scans for the BLE MIDI service and opens the device
  with `MidiManager.openBluetoothDevice`, from the Sound panel's Bluetooth MIDI row, which shows
  when the shell has handed down a pairing function (`publish_bluetooth_pairing`, as on iOS). It asks
  for `BLUETOOTH_SCAN` and `BLUETOOTH_CONNECT`. Whether a device opened by the shell then shows in
  midir's list, or the shell must hand it down, is the first thing to find out.
- **The pairing screen** is a Compose dialog in the activity's window, not a second activity: a
  second activity pauses SDL, and the app pauses the song with it (KaraokeMachine's `PhoneShell`).

## 6. The full app on Android

The `machine` flavor, which needs the same shell and little else. **Done when** it starts, plays a
song and takes MIDI on the emulator's tablet and on the phone in landscape.

**The tablet done, the phone left (2026-12-07)**; what it found is in
[the Android notes](../architecture/android.md#the-full-apps-window). On an emulator's Pixel Tablet
(1,280×800 dp) it starts, plays a song, and its song list, song screen, parts panel and Settings fit
with no layout change; Settings' rows are iOS's. One departure: the song screen lay under the
status and navigation bars, which the song list's safe area had not shown, so the full app hides
them on Android (immersive full screen), as the battery decision already assumed. On the phone in
landscape it starts and plays a song, but the song list does not fit 360 dp of height (the filters
wrap and the cards lie under the footer), and the song screen lies under the camera hole; both are
left, since the full app is for tablets. **Left**: MIDI over Bluetooth on the phone (the emulator
lists no MIDI ports).

- Its library, `task build:android:machine` and `task install:android:machine`.
- **The safe area on the song list**, which the iPad never needed: done in milestone 2; to be seen on
  the tablet.
- **Checked on an emulator's 16:10 tablet** (1,280×800 dp), the shape the research said most
  Android tablets have, rather than the iPad's 4:3; anything that does not fit is a layout fix in the
  shared code, tried on the desktop in a window of that size first.
- **On the phone in landscape** only as a smoke test: the full app is for tablets, and a phone is
  Pocket's.
- Settings' rows that are iOS's today (Bluetooth MIDI, no bank Choose…, no views folder) behave the
  same on Android, from the same `cfg!` gates.

## 7. In every release

**Done when** a release carries `pianomachine-<version>-android.apk` and
`pianomachine-pocket-<version>-android.apk`, signed with the project's key
([the decision](../decisions/distribution.md#the-android-apps-are-signed-with-the-projects-key)),
and a signed APK installs over the previous release's on the phone.

**Built, and in the first release, v1.9.0 (2026-12-07)**; what it found is in
[the Android notes](../architecture/android.md#checked) and [releases](../architecture/releases.md#the-workflow).
The `android` job, `release.sh`'s `android` platform and debug-key refusal, `apk.sh` staging into
`dist/apk/android`, the CI component, and the README, guide and notes are in. Both APKs were built
release-signed here, the refusal tried on a debug-signed copy, and each installed over the
release-signed app on the phone. One departure: **`arm64-v8a` only**, a decision entry, since the
bank in each library made a two-ABI APK 85 MB. The person set the four `ANDROID_*` secrets, and a
dry run of the release workflow built both APKs on Ubuntu, signed with the release key (43 MB and
44 MB), with every other job green. v1.9.0, the first release with the APKs, installed both over
those builds on the phone (a newer version code, the same key), keeping packages and settings.
**Left**: the next release's APKs installed over v1.9.0's, the first release over a release.

- **Signing in Gradle**: done early (2026-12-07), as KaraokeMachine's `KM_ANDROID_KEYSTORE`:
  `PM_ANDROID_KEYSTORE`, `PM_ANDROID_KEYSTORE_PASSWORD`, `PM_ANDROID_KEY_ALIAS` and
  `PM_ANDROID_KEY_PASSWORD`, or a `keystore.local.properties`, sign the release build type; neither falls back to the debug key, every
  build says which key signed it, a v3 signature ([`BUILDING.md`](../../BUILDING.md)).
- **An `android` job in `release.yml`** on Ubuntu: Temurin 21, the NDK version read from
  `app/build.gradle.kts`, `cargo-ndk`, the two apps built and signed (the secrets decoded into the `PM_ANDROID_*` variables), uploaded like the `ios` job's
  `.ipa` files. It fails when the secrets `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`,
  `ANDROID_KEY_ALIAS` and `ANDROID_KEY_PASSWORD` are missing, which the person sets; and
  `tools/dist/release.sh` refuses a debug-signed APK by name.
- **CI**: `ports/machine/android` and `tools/port/machine/android` added to `changes` in `ci.yml`,
  and an `android` component in `.github/personal-rules.yml`, release-only as `ios` is, so a pull
  request does not pay for an NDK build. A dry run of the release builds the APKs too.
- **The guide and the README**: installing the APK (allowing installs from the browser), the
  packages' way in, and the install table.
- **Then**: move what the milestones found into `docs/architecture/android.md` and the decisions,
  bring [the mobile research](../research/mobile-port.md)'s Android lines up to date, and delete
  this plan.

## Not in this plan

- **Google Play**: a decision of its own, with its review rules and a store listing.
- **32-bit ARM**: KaraokeMachine needs it for televisions; few phones or tablets still run a 32-bit
  Android, and dropping it drops the `LIBC_N` workaround.
- **The API on a device** stays off, as on iOS; there is no Package Builder on a phone.
- **A foreground service** to keep playing behind another app: the app pauses when it leaves the
  screen ([the decision](../decisions/interface.md#the-screen-stays-on-while-a-song-plays)).
