# Android

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/`](../decisions/); this file says how the thing is built.

The app on Android phones, tablets and televisions (Google TV), one APK from one Gradle project. The port began as
PianoMachine Pocket on phones and the full app on tablets
([the decision](../decisions/foundations.md#the-android-port-pocket-first-then-the-full-app));
Pocket was removed on 2026-12-12, when the app took over its layout as its compact one. The
checks still to do on a phone are in [the phone plan](../plans/phone.md). It is KaraokeMachine's Android
machine (its `docs/architecture/android.md`), copied and cut down as [the iOS port](ios.md) was: no
video and no web pages. Its television and its 32-bit build came back on 2026-12-13
([Google TV](../decisions/foundations.md#google-tv-is-a-device-the-same-app-played-with-its-remote));
see [On a television](#on-a-television), and what is still to check with a real remote in
[Checked by hand on a television](#checked-by-hand-on-a-television).

**What stands today is the native side and the shell**: the app's library and SDL,
cross-compiled for `arm64-v8a` (phones and tablets), `armeabi-v7a` (televisions) and, when asked
for, `x86_64` (the emulator), checked and staged,
and the Gradle project that packages them with the font into the APK.

## The pieces

| Where | What |
|---|---|
| `crates/machine/pm-machine-core` | what both mobile platforms share: `phone::run_on_phone`, `install_logging_as`, `androidctx`, `androidassets`, `folders::device_dirs` |
| `crates/machine/pm-machine-android` | a `cdylib`, `libpm_machine_android.so`: `JNI_OnLoad` and `SDL_main` over the app, and nothing that thinks |
| `crates/platform/pm-androidlog` | `tracing` to logcat |
| `tools/port/ndk.sh` | finding the NDK, the SDK, adb and a JDK Gradle runs on; shared by the scripts below |
| `tools/port/font.sh` | DejaVu Sans' pin, digests and cached fetch, shared with the iOS build |
| `tools/port/libc_n.map` | the empty `LIBC_N` version node the 32-bit ARM link needs, handed to the linker by `.cargo/config.toml` |
| `tools/port/machine/android` | `build.sh` (the library, every ABI, one cargo run), `stage.sh` (SDL's libraries found, the `readelf` checks, the copy), `assets.sh` (the font and its `MANIFEST`), `apk.sh` (Gradle, with the version) and `install.sh` (adb) |
| `ports/machine/android` | the Gradle project: one `app` module, SDL's Java and `MainActivity` |

`task build:android:native` runs `build.sh` and `stage.sh` (`RELEASE=1` for a release build,
`ARM64=1` for `arm64-v8a` alone, `ARMV7=1` for `armeabi-v7a` alone, `EMULATOR=1` to add `x86_64`); `task build:android` goes on to `apk.sh`, which runs `assets.sh`
and Gradle; `task install:android DEVICE=<serial>` builds, installs and starts the app.
[`BUILDING.md`](../../BUILDING.md) says what they need.

## The library

**A `cdylib`, beside the iOS `staticlib`** and shaped like KaraokeMachine's
`km-remote-android`. It exports two symbols, both in `src/ffi.rs`, each catching its own panic:

| Symbol | Called by | Does |
|---|---|---|
| `JNI_OnLoad` | Android's loader, on `System.loadLibrary` | keeps the `JavaVM*` (`androidctx::on_load`) and returns JNI 1.6 |
| `SDL_main` | SDL's `SDLActivity`, on its own thread | the app's `run_on_phone`, which does not return until the app stops |

**`SDL_main` is in the crate the library is built from**, for the reason the iOS notes give: a
`no_mangle` symbol in an upstream rlib need not reach the library, and SDL then finds no `SDL_main`
at launch. A shim crate rather than a third crate type on the app keeps the desktop crate as it is.
On a desktop it compiles to an empty library, since everything in it is behind
`cfg(target_os = "android")`, so `task check` still builds them.

`Java_org_libsdl_app_*` are not exported, and that is right: they are `libSDL3.so`'s, which
registers its natives from its own `JNI_OnLoad`.

**Nothing is handed down from the shell**, unlike iOS's `pm_machine_configure`: Android's folders
are asked of SDL, and the Java VM arrives through `JNI_OnLoad`.

## How it starts

1. The activity loads `libSDL3.so`, `libSDL3_ttf.so` and the app's library, in that order; the
   loader calls the app's `JNI_OnLoad`, which keeps the `JavaVM*`.
2. SDL calls `SDL_main`, which calls the app's `run_on_phone`, which runs inside
   `pm_machine_core::phone::run_on_phone`:
   - the log to logcat, with the app's tag, and the panic logger;
   - **`androidctx::publish`**, before anything opens sound or MIDI;
   - **`androidassets::unpack`**, the APK's font into the internal folder, before anything opens
     the window or its text;
   - the settings, read from the internal folder;
   - the app's own `run`, with no command line.

## SDL, shared

**SDL is a shared library on Android and static everywhere else.** The APK loads `libSDL3.so`
itself, from Java, before the app's library: SDL's Java side needs its natives registered, which
its `JNI_OnLoad` does. The workspace's `sdl3` asks for `build-from-source-static`, so every crate
that names `sdl3` (`pm-ui`, `pm-staff`, `pm-display`, `pm-machine-core`, the app) declares
the split itself under `cfg(target_os = "android")`: Cargo features add up, and one crate asking for
static SDL would undo it. `stage.sh` checks it held: `libSDL3.so` must be in the library's
`DT_NEEDED`.

**SDL is built without its camera part, and with its HIDAPI part** (2027-01-01), in `pm-display`'s
`Cargo.toml`. Nothing uses either, but SDL's Java needs the second: `SDLActivity` acquires
`HIDDeviceManager` when it starts, which calls native methods that live in HIDAPI, and the app would
crash without them.

## The build

`cargo-ndk` builds the library in one run per ABI. KaraokeMachine's four build fixes are each a comment in `build.sh`:

- **Ninja as CMake's generator**: on Windows CMake otherwise picks Visual Studio and fails inside
  MSBuild.
- **The NDK's toolchain file**: without it the `cmake` crate guesses the processor as `arm64`,
  which CMake's Android support refuses, and a host compiler on `PATH` can leak into SDL's build.
- **The API level through `-P`**: cargo-ndk's lowercase `-p` reaches cargo as `--package`.
- **The `LIBC_N` version node, for armv7**, [below](#the-armv7-link-one-declared-version-node).

**Both ARM ABIs are the default**, KaraokeMachine's two, as a release carries them: `armeabi-v7a`
first, so a 32-bit surprise fails before minutes of arm64 work. `x86_64`, the emulator's, is asked
for (`--emulator`).

### The armv7 link: one declared version node

Every Google TV device runs a 32-bit system and loads `armeabi-v7a` alone, so without this ABI no
television runs the app. Its `cdylib` link fails with a dozen `symbol __aeabi_memcpy8@@LIBC_N has
undefined version LIBC_N`: Rust's `compiler_builtins` defines the ARM EABI memory helpers
unversioned, bionic's `libc.so` stub exports the same ones under `LIBC_N` from API 24, and lld
carries that version onto our definition, which then needs the node declared. `tools/port/libc_n.map`
declares it, empty, and `.cargo/config.toml` hands it to the linker for `armv7-linux-androideabi`
alone (`-Wl,--version-script`, a path relative to the workspace root, where cargo runs rustc). lld
merges it with rustc's own version script, so the exports are unchanged; `stage.sh` checks them.
The map says why `--undefined-version` and a lower API level do not help. **A `RUSTFLAGS` in the
environment would replace the configuration's flags**, dropping the map, so `build.sh` refuses one
when it builds armv7. The value is a string rather than an array because a worktree under the main
checkout reads both checkouts' configuration, and cargo joins arrays.

The NDK names 32-bit ARM's sysroot folder `arm-linux-androideabi`, not the Rust triple, so
`ndk.sh`'s `ndk_sysroot_triple` gives `stage.sh` the folder for the system's stubs.

**No `-L` on the NDK sysroot, ever.** It puts static bionic (`libc.a`) on the search path ahead of
the shared stubs, and KaraokeMachine's first launch crashed in exactly that way: a library carrying
its own copy of bionic's internals, with no `libc.so` in `DT_NEEDED`, whose constructors fault at
`dlopen`, before `SDL_main` and before any log. `build.sh` refuses a `-L` in `RUSTFLAGS`, and
`stage.sh` fails unless `libc.so` is needed.

**`minSdk` 29 (Android 10)**: midir's Android backend uses AMidi, which starts at 29,
and cpal's AAudio needs 26. cargo-ndk's own default, 21, fails at the link (`-laaudio`). The level is
`ANDROID_PLATFORM` in `ndk.sh`, and the Gradle project's `minSdk` must say the same.

**`ndk.sh` takes the NDK the Gradle project pins** (`ndkVersion`) from the SDK (`ANDROID_HOME`,
`ANDROID_SDK_ROOT`, or Android Studio's default folder), before any `ANDROID_NDK_HOME` or
`ANDROID_NDK_ROOT`. Only without it does it use those two, then the newest in the SDK, and it warns.
Nothing committed names a path.

**The pin wins because of the 16 KB pages** (2026-12-31). A device with 16 KB memory pages, and
Google Play for every app, wants the `LOAD` segments of a 64-bit library aligned to 16 KB. NDK 28
aligns them by default; NDK 27 only when asked, and SDL's CMake build does not ask. GitHub's runners
export `ANDROID_NDK_HOME` for their own NDK 27, which won over the pinned 28 that the release
workflow had installed. So the released SDL libraries, up to 1.31.0, were aligned to 4 KB, while a
build at a desk was right. The app's own library was aligned either way, by cargo-ndk.
KaraokeMachine's workflow sets `ANDROID_NDK_HOME` to the pinned NDK, so its libraries were aligned.

## The checks and the staging

**`stage.sh` reads the app's library with the NDK's `llvm-readelf`** and fails the staging unless:

- `JNI_OnLoad` and `SDL_main` are in its `.dynsym`;
- `libc.so` and `libSDL3.so` are in its `DT_NEEDED`;
- every `LOAD` segment of every 64-bit library is aligned to 16 KB or more (above);
- every library it needs is either staged beside it or one of the system's (it needs `libamidi`,
  `libaaudio`, `liblog`, `libdl`, `libm` and `libc` from the system, and SDL's two).

**The libraries go to `ports/machine/android/app/src/main/jniLibs/<abi>/`**, gitignored: the
app's and SDL's two. ABIs the run did not build are pruned, so a stale library cannot ride along. `libc++_shared.so` would be staged only if something needed it;
nothing does, as SDL's C++ runtime is inside `libSDL3.so`.

A debug library is about 200 MB and SDL about 12 MB, per ABI; a release build is what goes on a
device.

## The shell

`ports/machine/android` is KaraokeMachine's Android project in Kotlin DSL rather than Groovy, with
a version catalog, AGP 9 and its built-in Kotlin, and no library dependencies
([the decision](../decisions/repository.md#the-android-shell-is-kotlin-in-karaokemachines-layout)).
Cargo builds the native side and Gradle only packages it: there is no `externalNativeBuild`.

**One `app` module, no product flavors.** `src/main` holds it all: SDL's Java, the activity, the
manifest, the launcher icon, the font and the staged `jniLibs`. The application id is
`com.rrgmc.pianomachine`, the iOS bundle identifier, and the name PianoMachine. Until 2026-12-12 a
flavor per app built PianoMachine Pocket beside it (`com.rrgmc.pianomachine.pocket`).

**The orientation is chosen by the screen.** The manifest's `fullUser` is only what the activity
starts in: SDL narrows it when it makes the window, from the `SDL_ORIENTATIONS` hint the app sets
(`pm-machine-core`'s `window::orientations_for`). A screen whose shorter side is under 600 points,
Android's `sw600dp` line between a phone and a tablet, turns to portrait and both landscapes; from
there up it stays landscape. The window's size then picks the layout, compact or whole.

**A multicast lock while on screen** (2026-12-15): `MainActivity` takes a
`WifiManager.MulticastLock` in `onStart` and lets it go in `onStop`, so mDNS hears the network
(the remote's list finding the other apps, an app on the home network answering a remote; see
[the remote's notes](remote.md#finding-the-app)). Android drops multicast while no lock is held,
and says nothing. The manifest asks `CHANGE_WIFI_MULTICAST_STATE` and declares
`android.hardware.wifi` not required, which the permission would otherwise imply (KaraokeMachine's
Ethernet television lesson). The device's name the app announces is its model, read from the
system properties (`pm-machine-core`'s `device_name/android.rs`).

**`MainActivity`**, in Kotlin, is SDL's `SDLActivity` with `getLibraries()` naming `SDL3`,
`SDL3_ttf` and `pm_machine_android`, and the methods
Rust calls (see [Rust calling the activity](#rust-calling-the-activity)): `requestAudioFocus`,
`abandonAudioFocus`, `sendToBack`, `choosePackage`, `canPairBluetooth`, `pairBluetooth` and
`installedFromPlay` ([no look for updates in a copy from Google Play](app.md#a-newer-release)). It also
opens documents, which [Songs onto the phone](#songs-onto-the-phone) describes, and connects
Bluetooth MIDI keyboards, which [MIDI](#midi) does.

**SDL's Java is vendored verbatim** from the SDL the build compiles, `sdl3-src` 3.4.22 in
`Cargo.lock` (SDL 3.4.22), into `src/main/java/org/libsdl/app`, with its `proguard-rules.pro`; never
edited, so an SDL upgrade copies the folder again from the new `sdl3-src`'s
`SDL/android-project`. Its Java must match the `libSDL3.so` beside it, which registers natives by
name. Lint ignores it (`app/lint.xml`); everything else is linted with warnings as errors.

**The manifest** is SDL's template's activity (`singleInstance`, its `configChanges`), with
`INTERNET` for the Colombo download, `VIEW` filters for packages and songs, a `USB_DEVICE_ATTACHED`
filter for MIDI keyboards, Bluetooth's permissions, and `android.software.midi`,
`android.hardware.touchscreen`, `usb.host`, `bluetooth`, `bluetooth_le` and `location` declared but
not required. **For a television** (since 2026-12-13, KaraokeMachine's three): `android.software.leanback`
declared and not required, a second `MAIN` filter with the `LEANBACK_LAUNCHER` category beside the
`LAUNCHER` one (a television's home row lists only those activities, even after an `adb install`),
and `android:banner`. A required touch screen alone would keep the app off every television.
Nothing is required that would quietly filter devices off a listing, which
`aapt2 dump badging` shows as `uses-implied-feature`; it shows none.

**`minSdk` 29**, as `ndk.sh`'s `ANDROID_PLATFORM`. **`targetSdk` 36, `compileSdk` 36**:
Google Play asks for 36 of a new app and of an update. What it changes on Android 16 and later:

- **A fixed orientation is ignored on a large screen** (`sw600dp` and up), and on a tablet the app is
  landscape only. The activity asks for the old behavior with the property
  `android.window.PROPERTY_COMPAT_ALLOW_RESTRICTED_RESIZABILITY`. Android stops reading it at
  `targetSdk` 37: before that step the app has to work on a tablet held upright.
- **BACK is no longer sent as a key**, unless the application says
  `android:enableOnBackInvokedCallback="false"`, which it does: SDL reads the key.
- **Edge to edge has no opt-out.** The app never had one: from 35 every app is drawn under the
  status and navigation bars, and the Rust side lays out in SDL's safe area.

**The version is `Cargo.toml`'s**, passed as `-PappVersion` by `apk.sh` (as the iOS build hands
`PM_VERSION` to xcodegen); `versionCode` is `major * 10000 + minor * 100 + patch`, so 1.8.0 is
10800. Gradle stops with a message naming the fix when `appVersion` is missing or not a version,
when `jniLibs` lacks the app's library or SDL's two for any ABI (`checkNativeLibs`, before the
libraries are merged), and when the assets' `MANIFEST` is missing (`checkAssets`).

**AGP strips the libraries** with the pinned NDK as it packages them, so a debug library of about
200 MB is about 55 MB in the APK, and a debug APK with both ABIs about 120 MB. Libraries are stored
uncompressed and mapped from the APK, AGP's default from `minSdk` 23.

**The release build** is optimized native code (`RELEASE=1` reaches `build.sh` and `stage.sh`) and
not debuggable, **signed with the release key when one is named** (KaraokeMachine's
`KM_ANDROID_KEYSTORE` as `PM_ANDROID_KEYSTORE` and its three companions, or TickTapDrum's local
properties file as `keystore.local.properties`, which `apk.sh` finds in the main checkout from a
worktree), else with the debug key, since an APK that names no key does not install. The build says
which key signed it. The packager writes a v3 signature only: `minSdk` 29 reads it, so v1 and v2
are left out. **A device holding the app signed with one key refuses the other's**
(`INSTALL_FAILED_UPDATE_INCOMPATIBLE`, which `install.sh` explains): moving a device from the debug
key to the release key uninstalls the app once, with its settings and packages.

**In a release** the APK carries `arm64-v8a` and `armeabi-v7a` (until 2026-12-13 `arm64-v8a`
alone). Each library holds the compiled-in GeneralUser GS bank (`pm-bank`'s `include_bytes!`, 32.3
MB), and libraries are stored uncompressed, so the bank is in the APK once per ABI. **Measured on
2026-12-13** (1.14.0, release): arm64 alone 47.8 MB (its library 42.0 MB, SDL's two 3.2 MB); both
89.1 MB (the armv7 library 39.0 MB, SDL's two 2.3 MB). Under the 100 MB set as the line, **the bank
stays compiled in**: moving it to one APK asset both libraries read would save 32 MB, at the cost of
unpacking it into the private folder at the first start, as the font is. `apk.sh
--release` copies it to `dist/apk/android` as `pianomachine-<version>-android.apk` and has
`tools/port/apk-signer.sh` say who signed it; `tools/dist/release.sh` refuses one signed with the
debug key, or one it finds no `apksigner` to read. The release workflow's `android` job builds it
on Ubuntu from the four `ANDROID_*` secrets, and fails without them
([releases](releases.md#the-workflow)).

**The launcher icon** is the iOS app's picture (`pm-display`'s `icon.rs`), drawn by `task icon`
at each density's size into `src/main/res/mipmap-*`, rather than scaled from the 1024 px
picture. They are legacy square icons with their own margin and corners; no adaptive icon yet.
**The television's banner**, `res/drawable-xhdpi/banner.png`, 320×180 pixels (320×180 dp at
xhdpi), is drawn by `task icon` too, with `pm-display`'s `examples/banner.rs`: the same icon at
128 pixels on the icon's plate, and the name beside it in the icon's white and amber, the largest
size of DejaVu Sans (`tools/port/font.sh`) that fits. A television's launcher writes no label under
a banner, so the name is in the picture. It is drawn at xhdpi alone, as Android's television guidance
asks, so lint's `IconMissingDensityFolder` is off (`app/lint.xml`).

## The assets and the font

**One asset, the font.** `pm-bank` compiles the General MIDI bank in, and Colombo downloads, so
`assets.sh` stages only DejaVu Sans 2.37 and its license, the iOS build's (`tools/port/font.sh`: the
same pin, checksums and cache), into `app/src/main/assets`, gitignored:

```text
fonts/DejaVuSans.ttf
fonts/DejaVuSans-LICENSE.txt
MANIFEST
```

**`MANIFEST` is written last**, in KaraokeMachine's format: a `size<TAB>path` line per file, the path
relative with forward slashes, sorted, `MANIFEST` itself left out. SDL opens an asset by name but
cannot list a folder, so the manifest says what there is, and the sizes make a changed file unpack
again.

**Android's assets are not files**: they are inside the APK, and only the asset API reads them,
while SDL_ttf opens a font by path. So **`androidassets`** (in `pm-machine-core`, copied from
KaraokeMachine) unpacks them once into `assets` in the internal folder
(`device_dirs`' `support`), from `phone::run_on_phone`, after `androidctx::publish` and before the
app's `run` opens the window:

- **SDL reads the APK**: `SDL_IOFromFile` with a relative path tries the internal folder's root and
  then the APK's assets, and the `sdl3` crate's `IOStream` is a `Read`, so an asset is an
  `io::copy`. No JNI, no `unsafe`. The unpacked copies are under `assets`, so the first try never
  finds one of them in place of the APK's.
- **The installed copy of the manifest is the mark of a finished unpack**, written last: when it
  equals the APK's nothing happens; a size that does not match, or any asset that fails, leaves it
  unwritten, so the next start tries again.
- **Files that left the manifest are removed**, the ones the previous manifest listed and this one
  does not, since the private folder survives an upgrade; nothing else in the folder is touched.
- **A path that would leave the folder is refused** (`..`, a leading separator, an absolute path),
  in both manifests. That, the parse and the departed files have no SDL in them and are tested on
  the desktop.
- **A failure is logged, not fatal**: without the bundled font the text falls back to the system's
  fonts.

**`pm-ui`'s `text.rs` finds the font itself**, as on iOS it finds the bundle's beside the
executable: on Android it asks SDL for the internal folder (`SDL_GetAndroidInternalStoragePath`,
the answer `device_dirs` gets) and tries `assets/fonts/DejaVuSans.ttf` there. `pm-ui` knows nothing
of the app, so the folder is asked rather than handed down; the two sides agree on `assets` under
the internal folder.

**Behind DejaVu Sans stand the system's CJK and Thai faces**, from `/system/fonts`, in the same
fallback chain as the desktops: `NotoSansCJK-Regular.ttc` (all four CJK scripts, Japanese forms
in face 0), then `NotoSerifCJK-Regular.ttc`; `NotoSansThai-Regular.ttf`, then
`NotoSansThaiUI-Regular.ttf` and `NotoSerifThai-Regular.ttf`. These are AOSP's names; a missing file
is skipped, and which are on a real phone is milestone 3's to check.

## The Android context

cpal's AAudio backend and midir's AMidi backend both reach Java through
`ndk_context::android_context()`, a `JavaVM` and an Activity kept in a static of the `ndk-context`
crate. Something has to put them there: usually `android-activity`, which owns the Activity. Here
SDL owns it, and keeps its JNI handles to itself, so `androidctx` (in `pm-machine-core`, copied from
KaraokeMachine) does it:

- **The VM from the library's own `JNI_OnLoad`**, which the loader calls with it before `SDL_main`:
  no JNI call, no borrowed environment.
- **The Activity from `SDL_GetAndroidActivity`**, a local reference, promoted to a global one and
  never released, since `ndk-context` keeps it for the life of the process.
- **Published once**, from `phone::run_on_phone`, since `ndk-context` asserts nothing was set
  before. A failure is logged, not fatal: the app runs without sound or MIDI and says so.

Without it the first to ask, the audio thread opening the output, panics with
`android context was not initialized`; on KaraokeMachine's device that showed only as no sound.

**`ndk-context` and `jni` are pinned with `=`** in `pm-machine-core`'s `Cargo.toml`, to exactly what
cpal and midir (through its `jni-min-helper`) resolve: `ndk-context` 0.1.1 and `jni` 0.22.4. The
context is a private static, so a second `ndk-context` would be a second static, filled here and
empty where they read it. `cargo tree --target aarch64-linux-android -i ndk-context` must show one
version, read by cpal, midir, `jni-min-helper` and `pm-machine-core`; raise the pins with cpal and
midir. (`jni` 0.21 is in the lock too, for the Package Builder's window on the desktop, and is not in
the Android graph.)

`androidctx` compiles everywhere, so `task check` covers it: off Android `on_load` keeps a pointer
nothing reads and `publish` does nothing.

## Rust calling the activity

**Rust reaches Java by calling a method on the Activity**, not by finding a class:
`androidctx::call_activity` attaches the calling thread, takes the VM and the Activity that
`publish` gave `ndk-context`, and calls a no-argument `boolean` method by name. `FindClass` on a
thread the JVM did not start searches the system class loader, which knows none of the app's
classes; a method on an object asks its own class. The methods are `MainActivity`'s, so their names
and signatures are part of the contract with Rust.

**Audio focus** (`pm-machine-core`'s `audiofocus`, `AudioFocus.kt`, copied from KaraokeMachine) is
asked for while a song plays and given back when it is paused, and on leaving the screen. The app
keeps a `Focus` and settles it once a frame, with whether the song plays: it asks
(`requestAudioFocus`), gives back (`abandonAudioFocus`), and says what Android's last change means
for the song. Another player taking the sound pauses the song for good; a call pauses it and plays
it again when the call ends (the song is *owed*), unless the person played it in between; a chime
ducks it, Android lowering the volume itself (`setWillPauseWhenDucked(false)`). The listener runs on
the main thread, so it only stores the change in an atomic (`audiofocus::report`), through
`Java_com_rrgmc_pianomachine_AudioFocus_onAudioFocusChange`, exported from the app's `cdylib` for
`SDL_main`'s reason. Holding focus only while playing keeps Android's cached-app freezer working
for an app left paused in the background.

**Leaving the screen** (`Event::AppWillEnterBackground`) is handled in an **SDL event watch**, not
only in `poll_iter()`. `SDLActivity.onPause()` / `onStop()` calls `pauseNativeThread()`, which
parks the SDL thread before `poll_iter()` can read the event; a watch runs synchronously on
Android's UI thread before the park takes effect. It flips `pm_audio::Shared::pause_requested` so
the audio callback pauses and silences notes on its next block without touching the single-producer
command queue, and calls `audiofocus::abandon()` so Android drops audio focus immediately and the
cached-app freezer applies. The `poll_iter()` arm still runs on return to save the song's last setup
and sync `audio_focus`.

**BACK** arrives from SDL as the `AC Back` key, and the app reads it as Esc
(`phone::back_as_escape`), so it closes what Esc closes: a list, a panel, the song back to the
song list (Esc with no panel open goes back on a device, where a computer asks for Shift+Esc), a search. On the song list with nothing left to close, Esc (and so BACK) calls
`sendToBack`, which `moveTaskToBack`s the app, alive, as home does: the app never ends itself
([the decision](../decisions/interface.md#esc-never-ends-the-app-on-a-tablet-or-a-phone)). With the
keyboard up, BACK is the keyboard's: SDL's `SDLDummyEdit` hides it and stops SDL's text input, and
the app takes an unasked stop as the person leaving the search (`search_typing` cleared), or the
next frame would raise the keyboard again.

## Songs onto the phone

**Android 11 hides the packages folder from file managers** (`Android/data/<package>/files`, and
over MTP), so an `adb push` reaches it and nothing a person has to hand does. A package or a song
therefore comes in as a document, KaraokeMachine's route: opened in the app from Downloads, a file
manager or a browser's download notification, or chosen with **Install** in the song list.

**Opened elsewhere**: three `VIEW` filters on `content:` URIs, each its own element, since one
filter's types and schemes match in any combination: `application/x-pm-package`, which no provider
sends today; `audio/midi` and `audio/x-midi`, what Android calls `.mid`, `.midi` and `.kar`; and
`application/octet-stream`, the one that fires for a package, since Android has no MIME type for
`.pmpkg` and no way for an app to add one. That last one offers the app every unknown binary, so
`MainActivity` refuses a name that is not `.pmpkg`, `.mid`, `.midi` or `.kar` before reading a
byte, and hands the app the un-staged path, which the app refuses by name too (`opened::refusal`,
`open-not-song`) and says so.

**A QR code's `pianomachine://` link** (a favorites folder's, a song's views, or an app to
control as a remote from the address card,
[`pm-machine-core::share`](../decisions/interface.md#a-favorites-folder-or-a-songs-views-go-to-another-device-by-qr-code))
is a fourth `VIEW` filter, on the `pianomachine` scheme with `BROWSABLE`, which a camera or a browser
needs to hand a link to an app. It names no document, so `MainActivity` sends its text to
`nativeOpen` as it is, unstaged, and the main loop tries `SongList::take_link` on everything handed
before opening it as a file, as iOS does with its drop. Without the filter Android's camera says no
app is registered for the link.

**The launch intent is replaced with a bare `MAIN` before `super.onCreate`**: `SDLActivity` sends
`getIntent().getData().getPath()` as a drop itself, which for a `content:` URI is a provider id
naming nothing on disk. `onNewIntent` takes a document opened while the app runs, which
`singleInstance` sends there, and SDL overrides nothing there.

**Install** is `choosePackage`, which Rust calls (`androidctx::choose_package`, published as the
package picker by `run_on_phone`, as the iOS shell hands its own down): an `ACTION_OPEN_DOCUMENT`
on every type, several at once, under request code `0x504D`, far from the ones SDL's own file dialog
numbers from 0 and answers at the same `onActivityResult`. The picker is an activity of its own, so
the app leaves the screen and the song pauses while it is open. SDL's own file dialog answers with
`content:` URIs, which the app's paths do not take, so the song list's **Open a file** stays off on
Android (`SONG_FILE_DIALOG`).

**Each document is staged** on a thread of its own into `incoming`, beside `packages` in the external
files folder: a `.part` copy renamed when whole, under the provider's display name (separators taken
out, a numbered name for a second file of the same name). The folder is swept once before each
choice, never after: the shell made the copy, so the shell removes it, and a song played from it was
read whole when it opened. The app then copies a package into `packages` under its own name, as it
does a dropped one.

**The staged path reaches Rust through a JNI call, not SDL's drop event**:
`MainActivity.nativeOpen`, exported from the app's `cdylib` as
`Java_com_rrgmc_pianomachine_MainActivity_nativeOpen`, queues it in `opened::hand`, and the app's
main loop drains `opened::take_handed` once a frame into the same `open` a dropped file reaches: a
package added, a song played. KaraokeMachine sends a drop (`onNativeDropFile`); SDL drops an event
pushed before `SDL_Init` (its queue is not active yet), and a small `.mid` opened from a file manager
is staged in milliseconds, before the app has started. `stage.sh` checks the export is there.

**The song list's empty state** says to tap Install or open a package from Downloads
(`songs-none-install`) rather than iOS's Files-app folder, which Android does not show.

## MIDI

**midir's Android backend is the whole of USB MIDI**: it lists `MidiManager.getDevices()` and opens
a device through AMidi, and the MIDI thread looks at the lists every second, as on the desktop, so a
keyboard plugged in shows without the app doing anything. Android's MIDI service owns a USB MIDI
device itself, so the app asks for no USB permission. The app is built with the `midi` feature.

**A USB MIDI keyboard plugged in offers the app**: a `USB_DEVICE_ATTACHED` filter, with
`res/xml/usb_midi.xml` naming any device with a MIDI Streaming interface (class 1, subclass 3);
Android matches each interface as well as the device's own class, and a keyboard declares MIDI on
an interface. Nothing is read from the intent, and `MainActivity` opens only `VIEW` ones. The filter
is KaraokeMachine's, which offers its app for a game controller.

**Bluetooth MIDI needs the shell, because midir does not scan and Android lists a Bluetooth MIDI
device only while something holds it open.** iOS has a system screen for it
(`CABTMIDICentralViewController`); Android has none, so `BluetoothMidi.kt` is one:

- **Rust asks once whether the device can**: `run_on_phone` calls `canPairBluetooth` (Bluetooth LE,
  `FEATURE_MIDI` and an adapter) and, if so, publishes `androidctx::pair_bluetooth` with
  `ioscfg::publish_bluetooth_pairing`, as the iOS shell hands down its own. The Sound panel's
  Bluetooth MIDI row then shows, from the same `has_bluetooth_pairing` as on iOS, and
  **Pair…** calls `pairBluetooth`.
- **The permission first**: Nearby devices (`BLUETOOTH_SCAN`, flagged `neverForLocation`, and
  `BLUETOOTH_CONNECT`) from Android 12, Location before it, asked for only when **Pair…** is
  tapped, under request code `0x504E`; a refusal says why it is needed and offers the app's settings.
  Then Bluetooth turned on, through the system's request (`0x504F`).
- **A scan for the BLE MIDI service** (`03B80E5A-…`) while the dialog is up, stopped when it closes
  and while the app is off the screen. Each device found is a row; a tap opens it with
  `MidiManager.openBluetoothDevice`, and **the `MidiDevice` is kept open** until a second tap, the
  device going away (`onDeviceRemoved`), or the activity ending. While it is open, `getDevices` lists
  it to every client, midir among them, and it shows under MIDI out and in like a USB one; the
  shell hands Rust nothing. Rust finds it itself: **Pair…** starts `MidiState::begin_pairing`, which
  reads midir's device ports once a second for three minutes and chooses the first new one as the
  output and the input, as on iOS.
- **Android has 32 LE scanners for every app together**, and an app that registers them and never
  gives them back fills the table: the scan then fails with
  `SCAN_FAILED_APPLICATION_REGISTRATION_FAILED` (`max client reached:32` in the log) for every app,
  until Bluetooth is turned off and on. The dialog says so in those words rather than show the
  error's number; `dumpsys bluetooth_manager` lists who holds them.
- **A connected device stays listed**, since a BLE MIDI device stops advertising once connected.
  The list's rules (`PairingList.kt`: what a tap does, the order) have no Android in them and are
  the shell's unit tests (`src/test`, JUnit 4, the shell's only library, and in no APK).
- **A platform `AlertDialog` in the activity's own window**, not a second activity, which would
  pause the activity and the song with it. A dialog only takes the window's focus, and SDL pauses
  on that only without multi-window (`SDLActivity.mHasMultiWindow`, every Android from 7), so the
  song plays on under it. Not Compose, which the plan named: SDL's activity is a plain `Activity`,
  without the lifecycle owners a `ComposeView` needs, and one list was not worth the shell's first
  library dependencies. Its words are the shell's `strings.xml`, in English and Brazilian
  Portuguese, so it follows the system's language, as iOS's pairing screen does, not the app's.

## The log

**Android points a process's standard error at nothing**, so on Android `install_logging_as` writes
`tracing` to logcat through `pm-androidlog` (`__android_log_write`, a line per entry, no colors and no
time, which logcat adds). The panic logger in `phone.rs` reports through `tracing`, so a panic
reaches logcat with its backtrace.

**The tag is `pianomachine`**, passed by the app's `run_on_phone`, so `adb logcat -s
pianomachine` shows the app alone. `install_logging`, which the desktop's `main` and the iOS shell
call, keeps the same tag; off Android the tag is unused.

## Where things are kept

`folders::device_dirs` gives a device's two folders, which iOS is handed by `main.m` and Android
asks of SDL, as KaraokeMachine's `Paths` does:

| What | iOS | Android |
|---|---|---|
| `settings.json`, `codes/home-network.json`, `song-lists.json`, `library`, the downloaded Colombo bank | Application Support | `SDL_GetAndroidInternalStoragePath`, the app's private `files` |
| `packages`, `Views` | `Documents` | `SDL_GetAndroidExternalStoragePath`, `Android/data/<package>/files` |

**Android's backup leaves out `codes` and `library/tokens`**, in the cloud and to a new device
(`res/xml/data_extraction_rules.xml`, and `backup_rules.xml` for Android 11 and earlier): see
[the decision](../decisions/interface.md#the-codes-of-the-home-network-stay-out-of-androids-backup).
The cloud backup leaves out the downloaded Colombo bank too, by its file names
([the decision](../decisions/playback.md#the-built-in-synthesizer-with-a-bank-that-always-plays)).

**The external files folder needs no permission** on any Android, is an ordinary path rather than a
`content:` URI, and takes an `adb push` with no `run-as`; it goes with the app. When it cannot be
written (`SDL_GetAndroidExternalStorageState`), packages and views go in the private folder instead.
When SDL names no private folder, the desktop's rule answers, as on KaraokeMachine. Both are asked
before `SDL_Init`, which they do not need, and once.

The desktop is unchanged: there `device_dirs` is iOS's `ioscfg::dirs`, which nothing publishes.

## The full app's window

**The app hides the system's bars.** From `targetSdk` 35 Android draws every
window edge to edge, under the status and navigation bars, and SDL's borderless window does not hide
them as it hides iOS's status bar. The song list kept clear of them through the safe area, but the
song screen is laid out for a window with nothing over it, as on an iPad: its title row lay under
the status bar and its transport under the navigation bar. So the app makes its window full
screen on Android (`HIDES_SYSTEM_BARS`), which SDL turns into immersive mode
(`SYSTEM_UI_FLAG_IMMERSIVE_STICKY`): the bars hidden, a swipe in from an edge showing them for a
moment. That is what [the battery decision](../decisions/interface.md#a-tablet-or-a-phone-shows-its-battery-at-the-bottom-right)
already assumed: the app shows the battery because the system's is hidden. Android says once, the
first time, how to bring the bars back ("Viewing full screen"). On a phone the compact layout keeps
the safe area clear as well, for the camera's cutout; PianoMachine Pocket, which phones ran until
2026-12-12, kept the status bar shown instead.

**SDL's safe area on Android includes the system's gesture zones**, not only the bars and the
cutout (`SDLSurface.onApplyWindowInsets`: `systemBars`, `systemGestures`,
`mandatorySystemGestures`, `tappableElement`, `displayCutout`). With the bars hidden it still leaves
the edges where a swipe is the system's, about 30 dp at the sides and the height of the bars at the
top and bottom on a tablet with gesture navigation, so the song list keeps those margins in
immersive mode. That is deliberate on SDL's part, and the list reads well with them; the song
screen fills the window, where a tap on an edge control still reaches it and only a swipe from
the edge is the system's (from the left or right edge: BACK).

## Checked

The records up to 2026-12-07 were made while phones ran PianoMachine Pocket from a flavor of its
own; they are kept as they were seen. The one app since is in the last records.

**Built (2026-12-07)**: `task build:android:native` builds both apps' libraries with MIDI for
`arm64-v8a` and `x86_64` on Windows, and `stage.sh`'s checks pass for all four; `ndk-context` is one
version on Android. `task build:android` writes both debug APKs with JDK 21, Gradle 9.6 and AGP
9.4.1. Pocket's carries `lib/arm64-v8a` and `lib/x86_64` with `libSDL3.so`, `libSDL3_ttf.so` and
`libpm_pocket_android.so` and not the full app's library, and `assets/MANIFEST` with the font;
`aapt2 dump badging` shows its id, name, `minSdk` 29, `targetSdk` 35, version 1.8.0 (10800) and no
implied feature, and the merged manifest `fullUser` and `singleInstance` (the full app's,
`userLandscape`). Gradle's three readable failures were each seen, and lint passes for both
flavors. The manifest's parse, the departed files and the path check are tested on the desktop.

**Pocket run on an emulator (2026-12-07)**, an x86_64 phone on Android 16 (API 36), installed with
the install task of the time:

- it starts full screen; logcat shows the folders SDL names (`files` and
  `Android/data/<package>/files`), the font unpacked into `files/assets` on the first start and
  skipped on the next, and DejaVu Sans loaded with `NotoSansCJK-Regular.ttc` and
  `NotoSansThai-Regular.ttf` found as fallbacks;
- with a package pushed into the external `packages` folder (`adb push`), the song list reads it
  and lays out inside the safe area, clear of the status and navigation bars, in portrait and in
  landscape;
- a song opens and plays: AAudio opens (48 kHz, stereo, `f32`), the clock runs and the notes fall
  to the keys; Esc goes back to the list; the Colombo bank downloads, so `INTERNET` works;
- `androidctx` held: cpal and midir both found the context (midir lists no ports on the emulator).

**Pocket on a phone (2026-12-07)**, a Galaxy S23 (arm64, Android 17, 1080×2340, a 120 Hz screen)
over adb on Wi-Fi, a debug APK with release-built libraries:

- **It starts and lays out** inside the safe area in portrait, under a system status bar that stays
  shown, so Android's own battery is in view and Pocket draws none. Packages pushed into the
  external `packages` folder are read; **CJK and Thai** titles draw from `/system/fonts`' Noto
  faces. A tap opens a song once; a drag scrolls and a fling coasts to the end of the list.
- **SDL chose OpenGL ES** (`opengles2`) with no hint, the renderer iOS is set to; Vulkan was not
  tried. **Frames**: SurfaceFlinger's present times for Pocket's surface, while a song played, were
  8.3 ms apart every one, 120 a second with none missed.
- **Sound** ([below](#sound-on-a-phone)): AAudio's low-latency MMAP path, no underruns over two
  long songs.
- **Audio focus**: Android's focus stack lists Pocket (`USAGE_MEDIA`) while a song plays; its log
  shows the request on play and the abandon on pause, and nothing held after home.
- **BACK** goes from a song to the list, and on the list moves Pocket to the back; started again,
  it is the same process. With the keyboard up the first BACK hides it, the next clears the
  search. **The keyboard** leaves the search in view in portrait.
- **The screen** is held on (`mHoldScreenWindow` is Pocket's window) while a song plays, and not
  when it is paused. Leaving for home while playing pauses the song.
- **Memory**: the native heap holds about 355 MB with Colombo loaded (most of it the two banks), and
  stays there; the kernel swaps much of it to zram while it is idle. **The graphics memory grows
  while a song plays** (`GL mtrack` in `dumpsys meminfo`), about 11 MB to 57 MB over two songs and
  six minutes, slowing as it goes and still when paused: the text caches filling with each new
  string (the clock each second, every lyric line). They are bounded, 4 megapixels a size and three
  sizes, so about 48 MB of text over a base of 11 to 15 MB, and **it levels off**: the first song
  played again, its strings evicted by then and made again, held at 57 MB from start to end, and
  the total (PSS) at 445 MB. No texture per frame leaks, as KaraokeMachine's once did.

**Songs onto the phone (2026-12-07)**, the same phone, a release-signed APK, with test files in
Downloads opened through their MediaStore `content:` URIs, which carry the types a file manager
sends (`audio/midi` for a `.mid`, `application/octet-stream` for a `.pmpkg` and anything unknown):

- **A `.mid` opened with Pocket stopped** played: the shell staged it before the app had started,
  and the queue kept it (the case SDL's drop would have lost); Pocket opened on the song.
- **A `.pmpkg` opened with Pocket running** reached `onNewIntent`, was staged, added under the
  package's own name (replacing a file of the same package pushed earlier), and the notice said so;
  the sweep had removed the `.mid` staged before it.
- **An unknown file** was refused by name, never copied, with the line on the song list.
- **Install** (the **+** in Pocket's song list) showed the system's file browser; the package chosen
  there came back the same way.
- `cmd package query-activities` lists Pocket for `VIEW` on `audio/midi`, `audio/x-midi` and
  `application/octet-stream`. Opening from Samsung's My Files and a browser's download notification
  by hand is left for a person with the phone.

**MIDI (2026-12-07)**, the same phone, a release-signed Pocket: `aapt2 dump badging` lists the
Bluetooth permissions (`BLUETOOTH_SCAN` with `neverForLocation`, the three older ones up to API 30)
and every new feature as not required, with nothing implied. The Sound panel shows the Bluetooth
MIDI row; **Pair…** asks for Nearby devices, and refusing brings the shell's dialog, in the phone's
language, offering the app's settings. Allowed, the dialog opened over the song and its scan was
refused: another app on the phone held 29 of the 32 scanners, so the dialog now says to turn
Bluetooth off and on rather than give the error's number. With Bluetooth turned off and on, the
scan ran: `dumpsys bluetooth_manager` listed Pocket's scanner with its one filter, the BLE MIDI
service, and the dialog said it was looking.

**A keyboard over Bluetooth (2026-12-07)**, through Yamaha's MD-BT01 (its MIDI IN and OUT to the
keyboard's MIDI sockets): it advertised only once the computer it was connected to let it go, as a
BLE MIDI device does. The dialog then listed it by its name; a tap opened it (`openBluetoothDevice`
answered within a second, with no system pairing prompt), and `dumpsys midi` showed it to every
client as a Bluetooth device with one port each way. **midir listed it with no help from the
shell**, as `MD-BT01 –  (#0)`, under MIDI out with the "… and light the keys played on it" line;
picked, both the output and the input opened, the keyboard's Active Sensing arrived on the input,
the song played on the keyboard's own sound, and keys played on it lit on the phone, as the person
at the keyboard saw. **The song plays on under the dialog**: opened mid-song, its clock went
from 0:39 to 0:47 across the dialog, and the dialog opened again listed the adapter as connected. The name is midir's Android label, `device – port (#n)`, with the MD-BT01's port unnamed.
The shell's unit tests and lint pass for both flavors. **Not yet seen**: a keyboard plugged in over
USB (the phone saw no USB device).

**The full app on a tablet (2026-12-07)**, an emulator's Pixel Tablet (x86_64, API 36.1,
2560×1600 at 320 dpi, so 1,280×800 dp, the 16:10 shape the research found most Android tablets
have), a release build installed with the install task of the time: it starts full screen in
landscape, with the font unpacked, OpenGL ES chosen and AAudio open; Colombo downloads; a package
pushed into the external `packages` folder is read, and the song list's three columns of cards fit.
A song opens and plays, audio focus is held while it plays; the song screen's grid of lanes, the
parts panel and Settings fit the 16:10 window with no change to the shared layout. Settings shows
iOS's rows, from the same gates: Bluetooth MIDI with **Pair…**, the bank with no **Choose…**, Keep
the screen on, and no views folder or Package Builder control. BACK closes Settings, then the song,
and on the song list moves the app to the back; started again it is the same process, with the bars
still hidden. Before `HIDES_SYSTEM_BARS` the song screen's title and transport lay under the bars.

**The full app on the phone in landscape (2026-12-07)**, the same Galaxy S23, a release-signed APK,
as a smoke test: 780×360 dp is far smaller than any tablet. It starts with the bars hidden, reads
five packages (1,406 songs, CJK and Thai titles drawn), and a song opens and plays. **The song list
does not fit that height**: its filters wrap to three rows, and the first row of cards lies under the
footer and the bank's notice. The song screen fits, but fills the window, so the camera hole lies
over the left lane's edge in one landscape. Neither matters on a tablet; both are left as they are.
(Since 2026-12-12 a phone's window lays the app out compact, which has not been checked in
landscape.)

**The release carriers (2026-12-07)**, the same phone: `task build:android RELEASE=1 ARM64=1` with
the release key staged both APKs, and `release.sh --list --platforms android` read the project's
key on both; a copy re-signed with the debug key was refused by name. Each installed with
`adb install -r` over the release-signed app already on the phone (the same version, so the same
key is all that was checked), kept its `packages`, and started.
Then the first release, v1.9.0, the same day: its two APKs, downloaded from the release and
matched against `SHA256SUMS.txt`, installed with `adb install -r` over those 1.8.0 builds (a newer
version code under the same key), kept every file under `files/` and the settings (the full app
stayed in Portuguese), and started with their five packages.

**The one app on a phone in portrait (2026-12-12)**, the APK without flavors: it turned to
portrait and laid itself out compact; the song list, a song in All parts and the menu were seen
working. **Not yet seen**: the one app on a phone in landscape.

## On a television

**One APK for phones, tablets and televisions** ([the
decision](../decisions/foundations.md#google-tv-is-a-device-the-same-app-played-with-its-remote)):
the manifest's television part and the armv7 build are above. **The app tells a television apart
with SDL's `SDL_IsTV`** (on Android, SDL asks the system's UI mode and features), read once in
`pm_machine_core::window::start`, after SDL's video starts and before the orientations are chosen,
and kept in `pm-machine-core`'s `tv` module: `tv::is_tv()` is what every later piece asks (the
remote's keys, the television's layout and scale, the API's listening, the song list's button for
the address). Nothing counts touch devices, since KaraokeMachine found a Streamer reports two it
does not have. `--tv` on a desktop run (`form::Form::tv`) makes the answer true, to try a
television's behavior with a keyboard, drawn at the television's scale.

What a television changes:

- **Its window turns as a tablet's**, landscape only. A Streamer is 960×540 dp, under the 600 dp
  line `orientations_for` draws between a phone and a tablet, so the size alone would have turned
  it to portrait too.
- **Esc never ends the app** (`tv::esc_quits`): on the song list with nothing to close it moves the
  app behind the others, as BACK does on a phone; on a `--tv` desktop it does nothing.
- **Game mode is asked for** by the shell, on every device though for a television's sake
  (`MainActivity.askForGameMode`, from `onCreate`): Android 11 and up,
  `window.setPreferMinimalPostProcessing(true)`, and what the display says of it
  (`Display.isMinimalPostProcessingSupported`) logged under `PianoMachine` as `game mode: …`.
  The rest of the picture's delay is Settings' **Note timing** (`display.note_timing_ms`) set
  below zero, on every platform ([the
  decision](../decisions/interface.md#a-television-shows-the-tablets-layout-larger-and-asks-for-its-game-mode)).
- **Every key is logged as it arrives** (`a key on the television`, with the SDL key, scancode,
  modifiers and repeat), before the app reads it, so a remote's keys are known: `adb logcat -s
  pianomachine`.
- **Its own scale** (`tv::scale`, [the
  decision](../decisions/interface.md#a-television-shows-the-tablets-layout-larger-and-asks-for-its-game-mode)):
  the window's pixels over 1,280 × 720 points, the shorter way deciding, never under one, so a
  Streamer's 1920×1080 window is drawn at 1.5 pixels a point where its 320 dpi would say 2 (960 ×
  540 points), and a 4K one at 3. The app's `Scale` is a touch screen's at that factor (the
  tablet's layout and targets), the text is sized by it, and `Fit` is always `Whole`: a television
  is never compact.
- **The remote** (`pianomachine`'s `remote` module, [the
  decision](../decisions/interface.md#on-a-television-the-remote-plays-the-song-and-reaches-practice-and-the-views)):
  what a key does is worked out from where the highlight is (`remote::song_key`,
  `remote::songs_key`), and the app does it. The highlight is a hit, not an index
  (`remote::Highlight`: a `FrameHit`, the seek bar taken, or a `SideHit` in Practice; a
  `BrowserHit` above the songs), so it outlives each frame's layout; it moves with `sm-ui`'s
  `Layer::move_focus` over the buttons the remote reaches (`pm_display::highlight::step`, over a
  layer of those alone), is put on the nearest button when its own goes (`highlight::nearest`,
  the loop's Start becoming End), and is ringed by `highlight::draw` over any widget, since
  `sm-ui` draws no focus on a fill or an outline (the seek bar, the search field). A pointer that
  moves or presses hides it. The title row gains **Views** (`FrameView::views`,
  `FrameHit::Views`), the song list **From a phone** (`BrowserFrame::page`, `BrowserHit::Page`,
  `Told::Page`), and the Views list holds only the views (`views_menu::lines`).
- **An empty song list shows the card** for the page at once, once a run (`App::empty_card_shown`),
  and the hints name no keys (`words::keys_to_name`), a `--tv` desktop's included.

**On a Google TV Streamer (2026-12-13)**, Android 14, `armeabi-v7a` alone (`ro.product.cpu.abilist`
lists no 64-bit ABI), 1920×1080, the release APK of both ABIs installed with `adb install -r`:

- **On the home row**: `cmd package query-activities` lists `MainActivity` for `LEANBACK_LAUNCHER`,
  and the app is in *Your apps*. **This launcher draws no banner**: its apps row shows each app's
  icon cut to a circle, with the launcher's own label under it (KaraokeMachine's looks the same),
  so the banner shows only where an older launcher or a setting uses it. The square icon reads well
  inside the circle.
- **It starts from there** (OK on its tile), SDL loads `lib/arm/libpm_machine_android.so`, and the
  log says `tv=true sdl=true`. OpenGL ES, the font, a package pushed into the external `packages`
  folder (the demo package of `tools/dev/screenshots`), the downloaded Colombo bank and AAudio
  (48 kHz, stereo, `f32`) all open as on a phone. The song list lays out in landscape at the
  window's own 960×540 points, whole rather than compact.
- **A song opens and plays**: OK on the list opens the highlighted song; Space plays it, with audio
  focus asked for. The media play/pause key arrives (`MediaPlayPause`) and does nothing yet.
- **Which keys `adb shell input keyevent` sends**: `DPAD_CENTER` arrives as `Return`, `BACK` as
  `AcBack`, `ESCAPE` as `Escape`, `MEDIA_PLAY_PAUSE` as `MediaPlayPause`. A real remote's may differ
  (KaraokeMachine's BACK arrived as Esc), so they stay to be checked with one.
- **BACK never ends it**: from a song with a panel open, BACK closed the panel, then went back to the
  song list, then moved the app behind the launcher; started again from the home row it was the same
  process, on the song list with *Back to the song*. Esc on the list does the same.
- **Memory** with Colombo loaded and the bundled bank compiled in: 359 MB PSS, 431 MB RSS (294 MB
  native heap, 47 MB graphics), and 2.06 GB of a 32-bit process's address space, as
  KaraokeMachine's with its own bank.
- **Game mode** (the same day): the log says `game mode: asked; the display says
  it has one: true`, and `dumpsys display` shows what Android did with it. The HDMI sink there
  (an AV receiver before the television) reports no ALLM (`allmSupported false`) but the game
  content type (`gameContentTypeSupported true`), and Android asked for both
  (`mAllmRequested=true`, `mGameContentTypeRequested=true`,
  `mRequestedMinimalPostProcessing=true`). Whether the television switched its picture mode is
  only seen on it. The note timing set to −120 ms over the API (through `adb forward` to the
  app's loopback port) showed its notice on the television at once, as View's Notes earlier
  had before the two were merged.
- **Not seen**: a real remote's keys, the sound through HDMI, a MIDI keyboard, the screensaver;
  [the checks by hand](#checked-by-hand-on-a-television) hold them.

**The whole of it, end to end (2026-12-13)**, on the same Streamer: the armv7 release APK from
master installed with `adb install -r`, `adb shell input keyevent` standing in for the remote, and
the admin page in a computer's browser.

- **With the keys alone**: Up from the songs reached the search, and OK on it raised the
  television's own keyboard, with its hint to hold the microphone for a voice; the text typed
  narrowed the list to one song, and Down and OK opened it. OK played and paused, Left went back
  five seconds a press, Up reached the bottom bar, and Loop pressed twice set A and then B, the
  song going back to A. The speed button opened Practice with the highlight on its −, and OK twice
  made 90%; BACK closed the panel and gave the highlight back to its button. **Views** listed the
  view saved from the page, and OK put it back, with its notice.
- **The page**: at the home network's address it asked for the code before anything else; the
  address and the code were read from **From a phone**'s card on the television. The rest went
  through `adb forward` to the app's port from the computer's loopback address, which the guard
  lets through without the code, so a code typed into the page from another device is still
  [to check](#checked-by-hand-on-a-television).
- **From the page, each change on the television at once**: the demo package of
  `tools/dev/screenshots`, sent with the page's picker, replaced the same package there, and the
  song list said so; a part put on a new lane turned the television to the Stage with that lane; a
  second part on a second lane, its box dragged onto the first one's left edge, swapped the lanes'
  places (`B|A`); **Mute** crossed out the part's icon on its lane. A view saved from the page was
  in its list at once, and the song's views file came back to the computer (`GET /song/views`, the
  page's *Download the views*).
- **Found**: the page asks a new view's, a renamed view's and a new folder's name with the
  browser's `prompt()`, which an app's built-in browser may not offer: the button then does
  nothing. A phone's or a computer's own browser has it. And a new song opened with the Lanes
  panel, as on a tablet, whose part row under the parts cursor, lit and outlined, read as the
  highlight sitting in a panel the remote never reaches; BACK closed the panel, and the next BACK
  left the song, there being no highlight to hide. **Fixed the same day**: a television opens a
  new song with no panel (as every screen has since 2026-12-14), so the remote's way in is the bottom bar alone; BACK's
  ladder is `remote::back`, which still closes a panel a mouse or a keyboard opened before it
  hides the highlight ([the
  decision](../decisions/interface.md#on-a-television-the-remote-plays-the-song-and-reaches-practice-and-the-views)).
  Seen on the Streamer with the fix: OK on the list opened a song on its notes, no panel; Tab
  (`adb`'s `TAB`, a paired keyboard's) opened Lanes, Up put the highlight on Play and not in the
  panel, and BACK closed Lanes, then hid the highlight, then left the song. A song left with Lanes
  open (Shift+Esc), the next one opened with no panel, and one BACK left it.

## Checked by hand on a television

What only a person with a television, its own remote and a piano can settle; `adb`'s keys and an
emulator do not. Each is checked before a release says a television works, and a result found
moves up into [On a television](#on-a-television) as a dated record. Marked *(adb)* where the
check with `adb shell input keyevent` above has covered as much as it can, which leaves the real
remote's half.

- **Which keys a real remote sends**, from the log: OK, BACK (KaraokeMachine's arrived as Esc), a
  long press of OK, and the media keys of another remote or a paired keyboard. *(adb: Return,
  `AcBack`, `Escape` and `MediaPlayPause` arrive, and each key's work was seen.)*
- **The remote on the song screen and the song list**: OK, the arrows and BACK pressed on the remote
  itself; a long press of OK pressing once; the television's keyboard raised from the search with
  the remote, and a voice search. *(adb: the keyboard rose with its voice hint, and typed text
  searched.)*
- **The screensaver** (Ambient mode) while a song is paused, and the screen kept on while one
  plays.
- **The sound** through HDMI, and a song played on the piano over MIDI.
- **A MIDI keyboard**: Bluetooth MIDI paired from Settings, and USB through a hub on the device's
  USB-C port.
- **Memory** on a 32-bit system with the bundled bank and a large package. *(Measured above with
  the small demo package only.)*
- **A keyboard and a mouse** paired with the television: the desktop's keys, and the highlight
  hidden by the mouse.
- **The page from another device over the home network**, with the code typed into it: the API
  starts on the home network by itself on a first start (`pm_machine_core::tv::is_tv()`), and a
  route answers a device that gives the code. *(adb: the page at the network address served and
  asked for the code; the rest of the page was tried through `adb forward`.)*
- **The page from a phone while the remote is in use**: both at once, each change shown on the
  other, including a change made with the remote showing on the page as it is made. *(adb: a
  computer's page beside `adb` keys, the page's changes seen on the television at once; the page
  opened on the state the keys had set.)*
- **The empty song list's card**, shown at once on a television with no packages, and closed for
  the run by BACK.
- **The picture's delay**, by eye and ear, on a television over HDMI with a song played on the
  piano over MIDI: whether the television switches to its game mode when the app starts (its
  picture mode, or its own latency readout); the **Note timing** below zero that makes the notes
  meet the keys, with game mode and without it (another picture mode); and that with the sound
  through the television 0 keeps sound and notes together. The values found go into the guide as a
  starting point.

## Sound on a phone

**cpal asks AAudio for low latency only with its `realtime` feature**, which `pm-audio` turns on for
Android alone. Without it the S23 put the stream on the normal mixer (`AAudioStreamBuilder` said
`Legacy, perf = NO, burst = 1600`), with 4,800-frame buffers: `dumpsys media.audio_flinger`
reported the track's latency as about 167 ms, which a key played through the phone's sound would lag
by. With it the stream is an exclusive MMAP one (`perf = LL, burst = 96`), on 48-frame hardware
bursts with 3 ms of hardware offset, and played two long songs with Colombo without an underrun.
The falling notes do not depend on it: they are timed to when the sound is heard, from the
stream's timestamps, either way.

**Not yet seen**: the sound heard and its latency against the notes, a call or another app's music
pausing a song, the landscapes and the cutout through the turns, touch as it feels, and a MIDI
keyboard over USB or Bluetooth; [the phone plan](../plans/phone.md) holds what is still open.
