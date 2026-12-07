# Android

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/`](../decisions/); this file says how the thing is built.

PianoMachine Pocket on Android phones, then the full app on Android tablets, from one Gradle project
([the decision](../decisions/foundations.md#the-android-port-pocket-first-then-the-full-app)). The
work still to do is in [the Android plan](../plans/android.md). It is KaraokeMachine's Android
machine (its `docs/architecture/android.md`), copied and cut down as [the iOS port](ios.md) was: no
video, no television, no web pages, no 32-bit build.

**What stands today is the native side**: both apps' libraries and SDL, cross-compiled for
`arm64-v8a` (phones) and `x86_64` (the emulator), checked and staged where Gradle will look. There
is no Gradle project yet, so nothing has run on a device or an emulator.

## The pieces

| Where | What |
|---|---|
| `crates/machine/pm-machine-core` | what both apps and both mobile platforms share: `phone::run_on_phone`, `install_logging_as`, `androidctx`, `androidassets`, `folders::device_dirs` |
| `crates/machine/pm-machine-android` | a `cdylib`, `libpm_machine_android.so`: `JNI_OnLoad` and `SDL_main` over the full app, and nothing that thinks |
| `crates/machine/pm-pocket-android` | the same for Pocket, `libpm_pocket_android.so`, over `pm-pocket` |
| `crates/platform/pm-androidlog` | `tracing` to logcat |
| `tools/port/ndk.sh` | finding the NDK and the paths in it; shared by the two scripts below |
| `tools/port/machine/android` | `build.sh` (both libraries, both ABIs, one cargo run) and `stage.sh` (SDL's libraries found, the `readelf` checks, the copy) |

`task build:android:native` runs both scripts (`RELEASE=1` for a release build, `ARM64=1` for
`arm64-v8a` alone); [`BUILDING.md`](../../BUILDING.md) says what it needs.

## The two libraries

**A `cdylib` per app, beside the iOS `staticlib`s** and shaped like KaraokeMachine's
`km-remote-android`. Each exports two symbols, both in `src/ffi.rs`, each catching its own panic:

| Symbol | Called by | Does |
|---|---|---|
| `JNI_OnLoad` | Android's loader, on `System.loadLibrary` | keeps the `JavaVM*` (`androidctx::on_load`) and returns JNI 1.6 |
| `SDL_main` | SDL's `SDLActivity`, on its own thread | the app's `run_on_phone`, which does not return until the app stops |

**`SDL_main` is in the crate the library is built from**, for the reason the iOS notes give: a
`no_mangle` symbol in an upstream rlib need not reach the library, and SDL then finds no `SDL_main`
at launch. A shim crate rather than a third crate type on the app keeps the desktop crate as it is.
On a desktop each compiles to an empty library, since everything in it is behind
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
that names `sdl3` (`pm-ui`, `pm-staff`, `pm-display`, `pm-machine-core`, the app, Pocket) declares
the split itself under `cfg(target_os = "android")`: Cargo features add up, and one crate asking for
static SDL would undo it. `stage.sh` checks it held: `libSDL3.so` must be in each library's
`DT_NEEDED`.

## The build

`cargo-ndk` builds both libraries in one run per ABI, so SDL3 and SDL3_ttf are compiled once for
both. KaraokeMachine's four build fixes are each a comment in `build.sh`:

- **Ninja as CMake's generator**: on Windows CMake otherwise picks Visual Studio and fails inside
  MSBuild.
- **The NDK's toolchain file**: without it the `cmake` crate guesses the processor as `arm64`,
  which CMake's Android support refuses, and a host compiler on `PATH` can leak into SDL's build.
- **The API level through `-P`**: cargo-ndk's lowercase `-p` reaches cargo as `--package`.
- **No armv7**, and so none of the `LIBC_N` version map KaraokeMachine needed for it: a phone is
  arm64 and the emulator x86_64.

**No `-L` on the NDK sysroot, ever.** It puts static bionic (`libc.a`) on the search path ahead of
the shared stubs, and KaraokeMachine's first launch crashed in exactly that way: a library carrying
its own copy of bionic's internals, with no `libc.so` in `DT_NEEDED`, whose constructors fault at
`dlopen`, before `SDL_main` and before any log. `build.sh` refuses a `-L` in `RUSTFLAGS`, and
`stage.sh` fails unless `libc.so` is needed.

**`minSdk` 29 (Android 10)** for both apps: midir's Android backend uses AMidi, which starts at 29,
and cpal's AAudio needs 26. cargo-ndk's own default, 21, fails at the link (`-laaudio`). The level is
`ANDROID_PLATFORM` in `ndk.sh`, and the Gradle project's `minSdk` must say the same.

**`ndk.sh` finds the NDK** from `ANDROID_NDK_HOME` or `ANDROID_NDK_ROOT`, otherwise in the SDK
(`ANDROID_HOME`, `ANDROID_SDK_ROOT`, or Android Studio's default folder), preferring the version the
Gradle project will pin (`ndkVersion`) and otherwise the newest. Nothing committed names a path.

## The checks and the staging

**`stage.sh` reads every library with the NDK's `llvm-readelf`** and fails the staging unless:

- `JNI_OnLoad` and `SDL_main` are in its `.dynsym`;
- `libc.so` and `libSDL3.so` are in its `DT_NEEDED`;
- every library it needs is either staged beside it or one of the system's (it needs `libamidi`,
  `libaaudio`, `liblog`, `libdl`, `libm` and `libc` from the system, and SDL's two).

**Each app's libraries go to its own flavor's folder**, `ports/machine/android/app/src/<flavor>/jniLibs/<abi>/`
(`machine` and `pocket`), gitignored, rather than `src/main`: an APK then carries its own app's
library and not the other's, with SDL's two in each. ABIs the run did not build are pruned, so a
stale library cannot ride along. `libc++_shared.so` would be staged only if something needed it;
nothing does, as SDL's C++ runtime is inside `libSDL3.so`.

A debug library is about 200 MB and SDL about 12 MB, per ABI; a release build is what goes on a
device.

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

## The log

**Android points a process's standard error at nothing**, so on Android `install_logging_as` writes
`tracing` to logcat through `pm-androidlog` (`__android_log_write`, a line per entry, no colors and no
time, which logcat adds). The panic logger in `phone.rs` reports through `tracing`, so a panic
reaches logcat with its backtrace.

**The tag is the app's**, passed by its `run_on_phone`: `pianomachine` for the full app and
`pm-pocket` for Pocket, so `adb logcat -s pm-pocket` shows Pocket alone. `install_logging`, which the
desktop's `main` and the iOS shell call, keeps the full app's tag; off Android the tag is unused.

## Where things are kept

`folders::device_dirs` gives a device's two folders, which iOS is handed by `main.m` and Android
asks of SDL, as KaraokeMachine's `Paths` does:

| What | iOS | Android |
|---|---|---|
| `settings.json` (`pocket-settings.json`), `song-lists.json`, the downloaded Colombo bank | Application Support | `SDL_GetAndroidInternalStoragePath`, the app's private `files` |
| `packages`, `Views` | `Documents` | `SDL_GetAndroidExternalStoragePath`, `Android/data/<package>/files` |

**The external files folder needs no permission** on any Android, is an ordinary path rather than a
`content:` URI, and takes an `adb push` with no `run-as`; it goes with the app. When it cannot be
written (`SDL_GetAndroidExternalStorageState`), packages and views go in the private folder instead.
When SDL names no private folder, the desktop's rule answers, as on KaraokeMachine. Both are asked
before `SDL_Init`, which they do not need, and once.

The desktop is unchanged: there `device_dirs` is iOS's `ioscfg::dirs`, which nothing publishes.

## The bundled assets and the font

**Android's assets are not files**: they are inside the APK, and only the asset API reads them,
while SDL_ttf opens a font by path. So **`androidassets`** (in `pm-machine-core`, copied from
KaraokeMachine) unpacks them once into `assets` in the internal folder
(`device_dirs`' `support`), from `phone::run_on_phone`, after `androidctx::publish` and before the
app's `run` opens the window:

- **The APK carries a `MANIFEST`** at its asset root, written last by `assets.sh`: a sorted
  `size<TAB>path` line per asset (relative, forward slashes), itself not listed. Today it lists
  `fonts/DejaVuSans.ttf` and `fonts/DejaVuSans-LICENSE.txt`.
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

## Checked

**Built, not run (2026-12-07)**: `task build:android:native` builds both apps' libraries with MIDI
for `arm64-v8a` and `x86_64` on Windows, and `stage.sh`'s checks pass for all four; `ndk-context`
is one version on Android. The context, the log and the folders have not been seen on a device or
an emulator: that needs the shell, milestone 2 of [the plan](../plans/android.md).

**The bundled assets, built, not run (2026-12-07)**: `androidassets` and the Android branch of
`text.rs` cross-compile in `task build:android:native`, with `stage.sh`'s checks passing; the
manifest's parse, the departed files and the path check are tested on the desktop. Nothing has been
unpacked on a device or an emulator, and the `/system/fonts` names are not yet checked on one.
