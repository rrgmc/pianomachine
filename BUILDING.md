# Building PianoMachine

Everything about compiling, testing, running from source and packaging. If you only want to *use*
PianoMachine, the [README](README.md) is the document you want; this one assumes you are going to
build it.

## Quick start

It needs a Rust toolchain (the version is pinned in `rust-toolchain.toml`), CMake and a C compiler:
SDL3 is built from source, so the first build takes a few minutes. With [Task](https://taskfile.dev)
installed:

```sh
git clone https://github.com/rrgmc/pianomachine
cd pianomachine
task run SONG=/path/to/song.kar
```

or `cargo run --release -p pianomachine -- song.kar`. Without `SONG` it opens on the song list.

**`Taskfile.yml` is the list of everything that can be run**; `task` lists it with a line on each.

## The instrument bank

A build plays out of the box with the bundled General MIDI bank, GeneralUser GS. Any General MIDI
`.sf2` can be given instead, with `--soundfont bank.sf2` or the `PM_SOUNDFONT` variable, which
`task run` and the real-bank test read:

```sh
export PM_SOUNDFONT=/path/to/bank.sf2   # optional
task run SONG=/path/to/song.kar
```

Never commit a path to a bank.

## Building and testing

| Task | Does |
|---|---|
| `task build` | builds the workspace |
| `task test` | runs the tests |
| `task lint` | clippy with `-D warnings` |
| `task fmt` | formats the code |
| `task check` | what CI runs: formatting, clippy and the tests, then clippy and the tests of the app with the `midi` feature |

**Run `task check` before committing.**

Tests never listen beyond the loopback address, so no desktop firewall asks about a test binary: a
device of the home network is simulated (`pm_api::Server::start_seen_from`, in
[the API's notes](docs/architecture/api.md#testing)). The one test that listens on every address
is ignored, and Linux CI runs it with `--ignored`.

No mDNS socket is opened by a checkout's runs and tests either: `.cargo/config.toml` sets
`PM_NO_MDNS=1`, since Windows asks its firewall about every new build. `task test-mdns` announces
an app and finds it over this machine's network (it may ask the firewall once); `PM_NO_MDNS=0`
asks for mDNS in a run, to try the remote's list finding a trial app. The list's sweep of the
network is plain TCP and runs either way, at the remote's own API port, so trial runs on
`--api-port 7570` find each other and never the apps on 7370.

## Running from source

| Task | Does |
|---|---|
| `task run SONG=… [PART=1,3] [MUTE=2]` | the app, release build, playing those parts and muting those; options after `--` |
| `task run-midi SONG=… -- --midi-out NAME --midi-in NAME` | the same, built with the `midi` feature |
| `task latency` | how far behind the audio thread the sound is heard on the default output (the lag the falling notes allow for) |
| `task midi-ports` | the MIDI outputs and inputs, as `--midi-out` and `--midi-in` match them |
| `task screenshot SONG=… AT=30` | draws the screen 30 seconds into the song, into `screenshot.bmp` (`OUT=shot.png` for a PNG) |
| `task screenshots` | draws the README's pictures in `docs/images` again |
| `task run -- --phone portrait` | the app at an iPhone 15's size with the touch sizes, in its compact layout; `landscape` for the other way |
| `task screenshot:phone [PHONE=landscape] OUT=…` | draws the song list in the compact layout at an iPhone 15's size, portrait unless `PHONE=landscape`, into `screenshot.bmp` (`OUT=shot.png` for a PNG); with `SONG=` the song `AT=` seconds in, and `LANE=A:1` `LANE2=B:2` `PANEL=lanes` `MENU=1` its lanes, a sheet and the menu |
| `task builder DIR=… -- --init` | the PM Package Builder, starting to curate a folder; `task builder` alone opens the folder opened last (`-- --pick` to choose) |
| `task pack -- spec songs.json a.kar b.mid` | `pm-pack`, the command line over specs (also `score`, `build`, `describe`) |
| `task library -- --port N --data-dir DIR` | `pm-library`, the [song library](#the-song-library), headless |
| `task library:desktop -- --port N --data-dir DIR` | the same with the `desktop` feature: its icon in the bar and its page in a window (Windows, macOS) |

### The song library

`pm-library` is the song library ([the guide](docs/GUIDE.md#a-song-library-for-the-house),
[the decisions](docs/decisions/library.md)): no sound, a page and the routes devices copy from. It
prints its page's address and its code at start, listens on 7372 unless `--port` says otherwise, and
keeps its settings, packages and log in `--data-dir`, else in the system's data folder
(`PianoMachine Library`, or `pianomachine-library` on Linux). To try it, keep it off the default port
and your own library, as below, then choose it on a trial app's page by its address:

```sh
task library -- --port 7572 --data-dir local/trial-library
task library:desktop -- --port 7572 --data-dir local/trial-library   # with its icon and window
```

**The `desktop` feature** (off in cargo, on in the Windows and macOS carriers, which `tools/dist/bin.sh`
stages with it) gives it an icon in the bar (`pm-tray`) and its page in a window (`tao`, `wry`,
`sm-webshell`), as the Package Builder's window. With it there are two executables on Windows:
`pm-library`, GUI-subsystem, and `pm-library-console`, the one to type at; on macOS the carriers wrap
it in `PM Library.app`. Never on Linux, where `wry` and `tray-icon` link libraries at load time.

**Starting at sign-in** is `pm-library --autostart on|off`, which writes or removes the current
user's `Run` value (`PianoMachine Library`) on Windows and the app's login item (`SMAppService`, from
the bundle only) on macOS, with the `--data-dir` and `--port` given beside it. **Never leave a trial
run registered**: `--autostart off` afterwards, and on Windows check that
`reg query HKCU\Software\Microsoft\Windows\CurrentVersion\Run /v "PianoMachine Library"` finds
nothing. The tests read the registration and never change it.

### MIDI

MIDI in and out is the app's optional `midi` feature. Release builds have it; a plain
`cargo run -p pianomachine` does not, and needs no MIDI library:

```sh
cargo run --release -p pianomachine --features midi -- song.kar
task run-midi SONG=song.kar -- --midi-out "Roland" --midi-in "Keystation"
```

### Phone-sized windows on the desktop

The app takes `--window WxH` (points), `--touch on|off` (a finger's sizes or the mouse's) and
`--phone portrait|landscape` (an iPhone 15's 393×852 or 852×393, touched, with its safe area), for
a run or with `--screenshot`, which is how a screen is checked at a phone's size before a phone
runs it. A window that small lays the app out compact: a folding menu, every panel a sheet over
the notes, up to three lanes. `--safe-area L,T,R,B` fakes a phone's safe area in points
(`--phone` keeps an iPhone 15's: 59 at the top and 34 at the bottom in portrait, 59 at either side
and 21 at the bottom in landscape; `--safe-area 0,0,0,0` after it takes it away). The song list
and the compact layout keep it clear so far. `--tv` makes a run a television's, as SDL's
`SDL_IsTV` does on a Google TV device (`pm_machine_core::tv::is_tv`): Esc on the song list no
longer quits, and every key pressed is logged as it arrives. It does not yet scale the window.

`--play` plays a song given on the command line at once (`task run SONG=song.kar -- --phone
landscape` plays it at a phone's size). A screenshot with a song draws it at `--at` seconds,
`--menu` with the compact layout's menu unfolded.

The lanes and the sheets are set up from the command line too, for a run or a screenshot: `--lane
L:N,N` puts parts N (from 1, as the Lanes sheet lists them) on lane L, `--mute N,N` mutes parts,
`--lyrics on|off` shows the lyrics or not, and `--panel lanes|view|speed|transpose|metronome|sound`
opens the Lanes sheet or a sheet of the menu's. `--held 60,64,67` and `--held-drums` draw keys as
held, as a MIDI keyboard lights them; with `--wait`, `--awaited 60,64,67` draws them as the keys
the song waits for, and `--struck 64` some of them as struck. `--help` lists the rest.

```sh
task screenshot:phone OUT=list.png -- --search bach
task screenshot:phone PHONE=landscape SONG=song.kar AT=40 MENU=1 OUT=menu.png
task screenshot:phone SONG=song.kar AT=40 SAFE=0,0,0,0 OUT=no-inset.png
task screenshot:phone SONG=song.kar AT=40 LANE=A:1 LANE2=B:2 OUT=two-lanes.png -- --mute 2
task screenshot:phone SONG=song.kar LANE=A:1 PANEL=lanes OUT=lanes.png
task screenshot:phone FEATURES=midi SONG=song.kar LANE=A:1 PANEL=sound OUT=sound.png
task screenshot SONG=song.kar OUT=phone.png -- --phone landscape
```

`task all-range DIR=… LIMIT=4000` measures what All needs over a sample spread across a folder of
songs: the white keys of auto-fit's sections and how tall notes fall with each lookahead (the
numbers are in [the app's notes](docs/architecture/app.md#all-measured)).

### Trying a change

Never try a change on the default ports (7370–7379) or with your own songs and settings: see
[the decision](docs/decisions/repository.md#trial-runs-keep-off-the-persons-own-ports-and-data).
`PM_DATA=local/trial` keeps the app off your data folder (its packages and downloads) and off
your documents (the views and the songs' last setups go in `Views` and `Last` in it), as
`PM_SETTINGS=` keeps it off your settings; `PM_VIEWS=` keeps no views at all. `PM_UPDATE_URL` names the
`update.json` the look for a newer release reads, so a `file://` copy with a higher version shows the offer without a release
(`tools/dist/release.sh --manifest` prints one; the release script needs `jq`).

### The README's screenshots

`task screenshots` draws the pictures in `docs/images` again, on any machine:
[`tools/dev/screenshots.sh`](tools/dev/screenshots.sh) builds the app and `pm-pack`, makes the
"Demo: Classics" package from [`tools/dev/screenshots/`](tools/dev/screenshots/) (public-domain
tunes written for the pictures, and the spec that packs them), and draws each picture with
`--screenshot` into a trial data folder under `target/`, with no packages, settings or views of
yours, the bundled bank and `--locale en`. Each picture's options (the time, the parts, the
lanes, the panel) are in the script.

The PNGs are the same bytes for the same screen, so `git status` afterwards shows only the
pictures whose look changed: look at those, and commit them. `task screenshots -- OUT_DIR` draws
somewhere else instead, to compare, which is how a feature checks its look without touching
`docs/images`.

Redraw them in a pull request of their own, never in a feature's: a PNG cannot be merged, so two
features that each redrew a picture would conflict on it
([the decision](docs/decisions/repository.md#the-readme-is-for-the-people-who-use-it)).

### The website

`task site` stages the website from [`site/`](site/README.md) into `dist/site`, with the
screenshots and icons it shows, and checks it: every relative link lands, no path is absolute, the
page fetches nothing from another server but the directory badge, and the English and Portuguese pages carry the same
sections, pictures and links. `task site -- --open` opens it afterwards. It needs only Git Bash, no
Rust. A push to `master` that changes the site, its pictures or the script publishes it to
<https://rrgmc.github.io/pianomachine/> ([`pages.yml`](.github/workflows/pages.yml)); the
repository's Settings → Pages → Source must say "GitHub Actions", once.

## The iOS app, for the iPhone and the iPad

On a Mac with Xcode (not only the Command Line Tools), once:

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
brew install xcodegen
```

| Task | Does |
|---|---|
| `task build:ios SIM=1` | builds the app for the simulator (an iPhone's or an iPad's); the app is in `ports/machine/ios/build/dd/Build/Products/Debug-iphonesimulator` |
| `task build:ios` | the static library for the device and the simulator, the Xcode project and an unsigned device build (`RELEASE=1`, `NOAPP=1`) |
| `task build:ios RELEASE=1 DEVICE=1 IPA=1` | the release's unsigned `.ipa`, for the iPhone and the iPad, in `dist/ipa/ios` |
| `task install:ios DEVICE=<id>` | builds it signed and installs and starts it on an iPhone or an iPad; the id is in `xcrun devicectl list devices` |

`xcode-select` may stay on the Command Line Tools: the scripts set `DEVELOPER_DIR` themselves (`XCODE=`
for an Xcode elsewhere). The iPad or iPhone must be paired, in developer mode and unlocked. The
project has one target, `PianoMachine`, for both; it is generated from
`ports/machine/ios/project.yml` on every build; edit that file, never the project in Xcode. Songs go
into the app's folder in the Files app, under `packages`, or come in with Install or Open in. How it is built is in
[`docs/architecture/ios.md`](docs/architecture/ios.md).

## The Android app

The Android app is built, with checks on a phone left ([the plan](docs/plans/phone.md)): the build makes one APK, for
phones, tablets and televisions (Google TV), to install over `adb`. On Windows, macOS or Linux, once:

- **The Android SDK**, from Android Studio, with SDK Platform 36. It is found through
  `ANDROID_HOME` or `ANDROID_SDK_ROOT`, else in Android Studio's default folder; no
  `local.properties` is needed.
- **An Android NDK**, the version `ndkVersion` in `ports/machine/android/app/build.gradle.kts`
  pins, from Android Studio's SDK Manager (SDK Tools, NDK (Side by side)) or
  `sdkmanager "ndk;<version>"`. That version in the SDK is always used. Without it, the build uses
  `ANDROID_NDK_HOME` or `ANDROID_NDK_ROOT`, else the newest NDK in the SDK, and warns.
- **A JDK 21** (or 17) in `JAVA_HOME`, for Gradle. The one Android Studio bundles is newer, and
  Gradle refuses it; the build checks this before anything else.
- **`cargo-ndk`** and the Android targets: 64-bit ARM for phones and tablets, 32-bit ARM for
  televisions (every Google TV device loads only that one), and `x86_64` for the emulator:

  ```sh
  cargo install cargo-ndk
  rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
  ```

- **Ninja and CMake** on `PATH` (the SDK Manager's CMake package carries both).

| Task | Does |
|---|---|
| `task build:android` | the app's library, the font, and the APK, `ports/machine/android/app/build/outputs/apk/debug/app-debug.apk` (`RELEASE=1` for a release build; `ARM64=1` for phones and tablets only, `ARMV7=1` for televisions only, `EMULATOR=1` to add the emulator's `x86_64`) |
| `task bundle:android` | the release as an App Bundle, `dist/apk/android/pianomachine-<version>-android.aab`, the form Google Play takes; see [Google Play](ports/machine/android/README.md#google-play) |
| `task install:android DEVICE=<serial>` | builds the app, installs it over `adb` (`install -r`, which keeps its settings and songs) and starts it; the serial is in `adb devices` (an emulator's is `emulator-5554`, a television's on the network its address and port, after `adb connect`) |
| `task build:android:native` | the app's library alone, with `libSDL3.so` and `libSDL3_ttf.so`, for `arm64-v8a` (phones and tablets) and `armeabi-v7a` (televisions), checked and staged into `ports/machine/android/app/src/main/jniLibs` |
| `task build:android:native RELEASE=1 ARM64=1` | the same as a release build, `arm64-v8a` only (`ARMV7=1` for `armeabi-v7a` only) |
| `task check:android` | the shell's unit tests and lint; no native build needed |
| `task lint:ios` | on a Mac: clippy over the iOS static library for the device, warnings as errors, as CI's `ios` job |
| `task lint:android` | clippy over the app's native library for both ABIs, warnings as errors, as CI's `android` job (`ARM64=1` or `ARMV7=1` for one) |

The first build downloads Gradle and the Android Gradle plugin, and the DejaVu Sans font (once, into
`~/.cache/pianomachine`). A debug APK is about 120 MB, with both ABIs and unoptimized code; a phone
wants `RELEASE=1`.

**A release APK is signed with the release key when one is named**, and with the debug key
otherwise; the build says which. Name it in the environment Gradle runs in:

| Variable | Is |
|---|---|
| `PM_ANDROID_KEYSTORE` | the keystore's path |
| `PM_ANDROID_KEYSTORE_PASSWORD` | its password |
| `PM_ANDROID_KEY_ALIAS` | the key's alias in it |
| `PM_ANDROID_KEY_PASSWORD` | the key's password, when it is not the keystore's |

or, when `PM_ANDROID_KEYSTORE` is unset, in `ports/machine/android/keystore.local.properties`, which
git ignores, with the keys `storeFile` (an absolute path), `storePassword`, `keyAlias` and
`keyPassword`. A worktree with none uses the main checkout's.

A keystore named but missing, or without its password or alias, stops the build. Android will not
install an APK over one signed with another key (`INSTALL_FAILED_UPDATE_INCOMPATIBLE`, which
`install:android` explains): moving a device from the debug key to the release key means
uninstalling the app once, which deletes its settings and packages.

The APK's version is `Cargo.toml`'s, which `tools/port/machine/android/apk.sh` hands to Gradle as
`-PappVersion`. To run Gradle yourself (Android Studio opens `ports/machine/android`), stage first
with `task build:android:native` and `tools/port/machine/android/assets.sh`, and pass
`-PappVersion=<version>`; without them Gradle stops and says which step is missing.
`task check:android` checks the shell itself: its unit tests and lint with warnings as errors,
SDL's vendored Java aside; it needs no native build. `task check` does not run it,
since CI builds no Android.

The scripts are `bash`; on Windows the Taskfile runs them with Git for Windows' own. The build
checks for everything above before compiling, and says what is missing. How it is built is in
[`docs/architecture/android.md`](docs/architecture/android.md).

## Every program in one folder

```sh
task dist:bin          # dist/bin/<platform> and dist/bin-console/<platform>
task dist:bin ZIP=1    # ...and a versioned archive of each
```

builds the release and gathers the app, the Package Builder, the song library and `pm-pack` into one
folder, with nothing to install: the instrument bank and the pages are inside them. The Windows setup
program and the macOS package carry the song library as a component of its own (`PM Library`); the
portable copies and the Linux tarball carry it beside the other programs, and on Debian it is a
package of its own (below). `dist/bin` holds the ones to
double-click and `dist/bin-console` the ones to type, which print `--help` and the log to the
terminal. On Windows these are GUI-subsystem executables, which open no console beside their window,
and their `-console` twins. On macOS they are the `.app` bundles and the bare executables. `NO_MIDI=1` leaves MIDI out of the app.

## The release carriers

The release carriers are built from those folders, with the same scripts the release workflow runs:

- `task dist:windows`: the setup program, tested by installing it into a scratch folder, and the
  portable copy; needs [Inno Setup 6](https://jrsoftware.org/isinfo.php).
- `task dist:linux`: the two `.deb`s, the tarball and the portable copy, built and checked in
  Docker. `task dist:deb:library` (`tools/platform/linux/deb.sh --library`) builds the song
  library's own package, `pianomachine-library`, alone: `pm-library` without the `desktop` feature,
  its systemd unit (`crates/machine/pm-library/linux/pm-library.service`) installed **disabled**,
  and maintainer scripts (`crates/machine/pm-library/debian`) that make the `pm-library` system
  user. `task verify:deb:library` installs it alone in a clean Debian container and checks the
  account, that the unit is linked into no target, that `--autostart` refuses, and that the library
  serves as its user; the container has no systemd, so starting the unit itself is left to a real
  machine.
- `task dist:macos`: the `.pkg`, unsigned, for the Mac that built it.
- `task build:ios RELEASE=1 DEVICE=1 IPA=1`: the unsigned `.ipa`, for the iPhone and the iPad.
- `task build:android RELEASE=1` with the release key named (above): the `.apk`, with
  `arm64-v8a` and `armeabi-v7a` as a release has them, copied to `dist/apk/android` under its release name.
- `task bundle:android` with the same key: the `.aab`, with the same libraries, beside it.
  `tools/dist/release.sh` needs both files and refuses either when the debug key signed it. It says so
  when it finds no `apksigner` in the SDK's build-tools, or no `keytool`, to check with.

The release workflow's `android` job reads the key from four repository secrets:
`ANDROID_KEYSTORE_BASE64` (the keystore file in base64), `ANDROID_KEYSTORE_PASSWORD`,
`ANDROID_KEY_ALIAS` and `ANDROID_KEY_PASSWORD` (when the key's password differs). Without them it
fails, and so does the release.

See [`docs/architecture/releases.md`](docs/architecture/releases.md).

## Where it has been checked

**macOS** (Apple silicon, macOS 27, 2026-12-01): `task check` passes, the app opens its window,
plays a MIDI file with sound through the bundled bank, and `--screenshot` draws the screen. MIDI out
and in work through a Bluetooth MIDI adapter: a keyboard played what the app sent, and the keys
played on it reached the app.
