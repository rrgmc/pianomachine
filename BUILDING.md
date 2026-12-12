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

## Running from source

| Task | Does |
|---|---|
| `task run SONG=… [PART=1,3] [MUTE=2]` | the app, release build, playing those parts and muting those; options after `--` |
| `task run-midi SONG=… -- --midi-out NAME --midi-in NAME` | the same, built with the `midi` feature |
| `task latency` | how far behind the audio thread the sound is heard on the default output (the lag the falling notes allow for) |
| `task midi-ports` | the MIDI outputs and inputs, as `--midi-out` and `--midi-in` match them |
| `task screenshot SONG=… AT=30` | draws the screen 30 seconds into the song, into `screenshot.bmp` (`OUT=shot.png` for a PNG) |
| `task screenshots` | draws the README's pictures in `docs/images` again |
| `task run:pocket [-- --phone portrait]` | PianoMachine Pocket, release build, on the song list; `--phone portrait` or `landscape` opens it at an iPhone 15's size with the touch sizes |
| `task screenshot:pocket [PHONE=landscape] OUT=…` | draws Pocket's song list at an iPhone 15's size, portrait unless `PHONE=landscape`, into `screenshot.bmp` (`OUT=shot.png` for a PNG); with `SONG=` All parts or, `SCREEN=stage` `LANE=A:1` `LANE2=B:2` `PANEL=lanes`, the Stage and a panel |
| `task builder DIR=… -- --init` | the PM Package Builder, starting to curate a folder; `task builder` alone opens the folder opened last (`-- --pick` to choose) |
| `task pack -- spec songs.json a.kar b.mid` | `pm-pack`, the command line over specs (also `score`, `build`, `describe`) |

### MIDI

MIDI in and out is the app's optional `midi` feature. Release builds have it; a plain
`cargo run -p pianomachine` does not, and needs no MIDI library:

```sh
cargo run --release -p pianomachine --features midi -- song.kar
task run-midi SONG=song.kar -- --midi-out "Roland" --midi-in "Keystation"
```

### PianoMachine Pocket

Pocket (`crates/machine/pm-pocket`) is the second, simpler app; it is built with the workspace and
every desktop release carrier holds it, built with `midi`. `cargo run --release -p pm-pocket` (`task run:pocket`) runs it;
on Windows `pianomachine-pocket-console` is its twin with a console, for `--help` and the log. It
keeps its own settings, `pocket-settings.json` beside the app's `settings.json`, each song's lanes
in `pocket-lanes/` beside it, and reads the app's data folder. Recent and the favorites folders
are in `song-lists.json` beside both settings files, which the two apps share; `PM_SETTINGS`
moves it with the settings file it names, and set but empty keeps none. Built with `--features midi` it
plays to and from MIDI ports, as the app's `midi` feature.

**Phone-sized windows on the desktop**: both apps take `--window WxH` (points), `--touch on|off`
(a finger's sizes or the mouse's) and `--phone portrait|landscape` (an iPhone 15's 393×852 or
852×393, touched, with its safe area), for a run or with `--screenshot`, which is how a screen is
checked at a phone's size before a phone runs it. `--safe-area L,T,R,B` fakes a phone's safe area
in points (`--phone` keeps an iPhone 15's: 59 at the top and 34 at the bottom in portrait, 59 at
either side and 21 at the bottom in landscape; `--safe-area 0,0,0,0` after it takes it away). Only
Pocket's screens keep it clear so far.

Pocket opens a song given on its command line in All (`--play` plays it at once:
`task run:pocket SONG=song.kar -- --phone landscape`). A screenshot with a song draws All at
`--at` seconds, `--menu` with the menu unfolded, `--lookahead S` showing that far ahead rather
than what the lane's height asks, to compare.

The lanes are set up from the command line too, for a run or a screenshot: `--screen stage` opens
them, `--lane L:N,N` puts parts N (from 1, as the Lanes dialog lists them) on lane L (A, B or C) and
shows the lanes, `--mute N,N` mutes parts (in a lane for you to play, in none off), `--lyrics
on|off` shows the lyrics' strip under them for the run, and `--panel lanes|view|speed|
transpose|metronome|sound` opens the Lanes dialog or a panel of the menu's. `--held 60,64,67` and
`--held-drums` draw keys as held, as a MIDI keyboard lights them. The practice aids are the full
app's options: `--speed`, `--transpose`, `--loop A,B`, `--metronome`, `--no-count-in`,
`--click-volume`; with the `midi` feature, `--midi-out`, `--midi-in` and `--midi-thru`. Parts set
up for a run are kept for the song, as the Lanes dialog's are; a screenshot keeps nothing.

```sh
task screenshot:pocket PHONE=portrait OUT=pocket.png -- --search bach
task screenshot:pocket PHONE=landscape SONG=song.kar AT=40 MENU=1 OUT=all.png
task screenshot:pocket SONG=song.kar AT=40 SAFE=0,0,0,0 OUT=all-no-inset.png
task screenshot:pocket SONG=song.kar AT=40 LANE=A:1 LANE2=B:2 OUT=two-lanes.png -- --mute 2
task screenshot:pocket SONG=song.kar SCREEN=stage PANEL=lanes OUT=lanes.png
task screenshot:pocket FEATURES=midi SONG=song.kar LANE=A:1 PANEL=sound OUT=sound.png
task screenshot SONG=song.kar OUT=phone.png -- --phone landscape
```

`task all-range DIR=… LIMIT=4000` measures what All needs over a sample spread across a folder of
songs: the white keys of auto-fit's sections and how tall notes fall with each lookahead (the
numbers are in [the app's notes](docs/architecture/app.md#all-measured)).

### Trying a change

Never try a change on the default ports (7370–7379) or with your own songs and settings: see
[the decision](docs/decisions/repository.md#trial-runs-keep-off-the-persons-own-ports-and-data).
`PM_DATA=local/trial` keeps the app off your data folder (its packages and downloads), as
`PM_SETTINGS=` and `PM_VIEWS=` keep it off your settings and views; Pocket reads the same
variables. `PM_UPDATE_URL` names the `update.json` the look for a newer release reads, so a
`file://` copy with a higher version shows the offer without a release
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
page fetches nothing from another server, and the English and Portuguese pages carry the same
sections, pictures and links. `task site -- --open` opens it afterwards. It needs only Git Bash, no
Rust. A push to `master` that changes the site, its pictures or the script publishes it to
<https://rrgmc.github.io/pianomachine/> ([`pages.yml`](.github/workflows/pages.yml)); the
repository's Settings → Pages → Source must say "GitHub Actions", once.

## The iPad app, and Pocket on the iPhone

On a Mac with Xcode (not only the Command Line Tools), once:

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
brew install xcodegen
```

| Task | Does |
|---|---|
| `task build:ios SIM=1` | builds the app for the iPad simulator; the app is in `ports/machine/ios/build/dd/Build/Products/Debug-iphonesimulator` |
| `task build:ios` | the static library for the device and the simulator, the Xcode project and an unsigned device build (`RELEASE=1`, `NOAPP=1`) |
| `task build:ios RELEASE=1 DEVICE=1 IPA=1` | the release's unsigned `.ipa`, in `dist/ipa/ios` |
| `task install:ios IPAD=<id>` | builds it signed and installs and starts it on an iPad; the id is in `xcrun devicectl list devices` |
| `task build:ios:pocket SIM=1` | PianoMachine Pocket for the iPhone simulator; the app is `PianoMachinePocket.app` beside the iPad's |
| `task build:ios:pocket` | Pocket's static library, the project and an unsigned device build, as `build:ios` (`RELEASE=1`, `NOAPP=1`) |
| `task build:ios:pocket RELEASE=1 DEVICE=1 IPA=1` | Pocket's unsigned `.ipa`, in `dist/ipa/ios` |
| `task install:ios:pocket IPHONE=<id>` | builds Pocket signed and installs and starts it on an iPhone |

`xcode-select` may stay on the Command Line Tools: the scripts set `DEVELOPER_DIR` themselves (`XCODE=`
for an Xcode elsewhere). The iPad or iPhone must be paired, in developer mode and unlocked. One
project holds both apps, the `PianoMachine` and `PianoMachinePocket` targets; it is generated from
`ports/machine/ios/project.yml` on every build; edit that file, never the project in Xcode. Songs go
into the app's folder in the Files app, under `packages`, or come in with Install or Open in. How it is built is in
[`docs/architecture/ios.md`](docs/architecture/ios.md).

## The Android apps

The Android apps are under way ([the plan](docs/plans/android.md)): the build makes a debug APK
of each, PianoMachine Pocket for phones and the full app for tablets, to install over `adb`; they
are not yet published. On Windows, macOS or Linux, once:

- **The Android SDK**, from Android Studio, with SDK Platform 36. It is found through
  `ANDROID_HOME` or `ANDROID_SDK_ROOT`, else in Android Studio's default folder; no
  `local.properties` is needed.
- **An Android NDK**, the version `ndkVersion` in `ports/machine/android/app/build.gradle.kts`
  pins, from Android Studio's SDK Manager (SDK Tools, NDK (Side by side)) or
  `sdkmanager "ndk;<version>"`. It is found through `ANDROID_NDK_HOME` or `ANDROID_NDK_ROOT`, else
  in the SDK.
- **A JDK 21** (or 17) in `JAVA_HOME`, for Gradle. The one Android Studio bundles is newer, and
  Gradle refuses it; the build checks this before anything else.
- **`cargo-ndk`** and the two Android targets:

  ```sh
  cargo install cargo-ndk
  rustup target add aarch64-linux-android x86_64-linux-android
  ```

- **Ninja and CMake** on `PATH` (the SDK Manager's CMake package carries both).

| Task | Does |
|---|---|
| `task build:android` | both apps' libraries, the font, and both APKs, in `ports/machine/android/app/build/outputs/apk/<flavor>/debug` (`RELEASE=1` for a release build, `ARM64=1` for phones only) |
| `task build:android:pocket` | the same, packaging Pocket's APK alone (`app-pocket-debug.apk`) |
| `task build:android:machine` | the same, packaging the full app's APK alone (`app-machine-debug.apk`) |
| `task install:android:pocket DEVICE=<serial>` | builds Pocket, installs it over `adb` (`install -r`, which keeps its settings and songs) and starts it; the serial is in `adb devices` (an emulator's is `emulator-5554`) |
| `task install:android:machine DEVICE=<serial>` | the same for the full app |
| `task build:android:native` | both apps' libraries alone, with `libSDL3.so` and `libSDL3_ttf.so`, for `arm64-v8a` (phones) and `x86_64` (the emulator), checked and staged into `ports/machine/android/app/src/<flavor>/jniLibs` |
| `task build:android:native RELEASE=1 ARM64=1` | the same as a release build, `arm64-v8a` only |
| `task check:android` | the shell's unit tests and lint, for both apps; no native build needed |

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
`install:android:pocket` and `install:android:machine` explain): moving a device from the debug key to the release key means
uninstalling the app once, which deletes its settings and packages.

The APKs' version is `Cargo.toml`'s, which `tools/port/machine/android/apk.sh` hands to Gradle as
`-PappVersion`. To run Gradle yourself (Android Studio opens `ports/machine/android`), stage first
with `task build:android:native` and `tools/port/machine/android/assets.sh`, and pass
`-PappVersion=<version>`; without them Gradle stops and says which step is missing.
`task check:android` checks the shell itself: its unit tests and lint with warnings as errors,
SDL's vendored Java aside, for both apps; it needs no native build. `task check` does not run it,
since CI builds no Android.

The scripts are `bash`; on Windows the Taskfile runs them with Git for Windows' own. The build
checks for everything above before compiling, and says what is missing. How it is built is in
[`docs/architecture/android.md`](docs/architecture/android.md).

## Every program in one folder

```sh
task dist:bin          # dist/bin/<platform> and dist/bin-console/<platform>
task dist:bin ZIP=1    # ...and a versioned archive of each
```

builds the release and gathers the app, Pocket, the Package Builder and `pm-pack` into one folder, with
nothing to install: the instrument bank and the pages are inside them. `dist/bin` holds the ones to
double-click and `dist/bin-console` the ones to type, which print `--help` and the log to the
terminal. On Windows these are GUI-subsystem executables, which open no console beside their window,
and their `-console` twins. On macOS they are the `.app` bundles and the bare executables. `NO_MIDI=1` leaves MIDI out of the app and Pocket.

## The release carriers

The release carriers are built from those folders, with the same scripts the release workflow runs:

- `task dist:windows`: the setup program, tested by installing it into a scratch folder, and the
  portable copy; needs [Inno Setup 6](https://jrsoftware.org/isinfo.php).
- `task dist:linux`: the `.deb`, the tarball and the portable copy, built and checked in Docker.
- `task dist:macos`: the `.pkg`, unsigned, for the Mac that built it.
- `task build:ios RELEASE=1 DEVICE=1 IPA=1`: the iPad's unsigned `.ipa`, and
  `task build:ios:pocket RELEASE=1 DEVICE=1 IPA=1` the iPhone's, Pocket.
- `task build:android RELEASE=1 ARM64=1` with the release key named (above): both apps' `.apk`,
  `arm64-v8a` only as a release has them, copied to `dist/apk/android` under their release names. `tools/dist/release.sh` refuses one the debug key
  signed, and says so when no `apksigner` is found in the SDK's build-tools to check with.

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
