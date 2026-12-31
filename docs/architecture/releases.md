# How releases are built

The carriers each release holds, the scripts that build them and the workflow that runs those
scripts. Why it is this way is in [`docs/decisions/distribution.md`](../decisions/distribution.md);
everything here is copied in shape from KaraokeMachine's `tools/platform/`, `tools/dist/` and
`release.yml`, cut down to PianoMachine's three programs.

## Staging, then carriers

Every carrier starts from **`tools/dist/bin.sh`** (`task dist:bin`), which builds the release once and
gathers the three programs (the app, the Package Builder and `pm-pack`) into `dist/bin/<platform>` and `dist/bin-console/<platform>`. A program
with a window has two forms on Windows and macOS: `bin` holds the one to double-click and
`bin-console` the one to type. On Windows that is a GUI-subsystem executable and its `-console`
twin; on macOS it is the `.app`, which `bin.sh` has `app-bundle.sh --no-build` make into
`dist/macos`, and the bare executable it wraps. It decides how each is built: the app with the `midi` feature, the
Package Builder with its `desktop` window on Windows and macOS (Linux has
none: `wry` would link webkit2gtk). No carrier script builds anything else, and `--no-build` on each
packages what is staged.

| Script | Carrier | Output |
|---|---|---|
| `tools/platform/windows/installer.sh` | Inno Setup installer (`installer.iss`, `webview2.iss`, `inno.sh`) | `dist/setup/windows/pianomachine-setup-<v>-windows-x86_64.exe` |
| `tools/dist/portable.sh` | the portable copy, Windows or (from the container) Linux | `dist/portable/<os>/pianomachine-portable-<v>-<os>-<arch>.{zip,tar.gz}` |
| `tools/platform/linux/deb.sh` | the `.deb`, in Docker | `dist/deb/linux/pianomachine_<v>-1_<amd64,arm64>.deb` |
| `tools/platform/linux/deb.sh --library` | the song library's own `.deb`, its unit disabled, in Docker | `dist/deb/linux/pianomachine-library_<v>-1_<amd64,arm64>.deb` |
| `tools/platform/linux/tarball.sh` | the tarball with `install.sh`, in Docker | `dist/tarball/linux/pianomachine-<v>-<target>.tar.gz` |
| `tools/platform/linux/portable.sh` | the Linux portable copy, in Docker | `dist/portable/linux/...tar.gz` |
| `tools/platform/macos/app-bundle.sh` | an `.app` per windowed program | `dist/macos/*.app` |
| `tools/platform/macos/installer.sh` | the `.pkg` (`--notarize` for a release) | `dist/setup/macos/pianomachine-setup-<v>-macos-<arch>.pkg` |
| `tools/port/machine/ios/build.sh --release --device-only --ipa` | the iOS app, for the iPhone and the iPad, unsigned (`dist_ipa`) | `dist/ipa/ios/pianomachine-<v>-ios-unsigned.ipa` |
| `tools/port/machine/android/{build,stage}.sh --release`, then `apk.sh --release` | the Android app, for phones, tablets and televisions (`arm64-v8a` and `armeabi-v7a`), signed with the release key (`PM_ANDROID_KEYSTORE`) | `dist/apk/android/pianomachine-<v>-android.apk` |
| the same, then `apk.sh --bundle` | the same app as an App Bundle, which only Google Play takes | `dist/apk/android/pianomachine-<v>-android.aab` |
| `tools/dist/release.sh` | fills the GitHub release from `dist/` | a draft release, with `SHA256SUMS.txt` and `update.json` |

`tools/dist/common.sh` holds what they share: the version (read from `Cargo.toml`), the platform,
the list of programs and their icons, and the quiet-unless-it-fails runner. The tasks are in
`Taskfile.yml` under `dist:*`, `verify:*` and `release:*`.

## Windows

`installer.iss` names every file it installs, and `installer.sh` reads its `[Files]` back and fails
when the staged folder holds a file no entry installs (`inno_coverage_check`, KaraokeMachine's
`inno.sh` kept as it is). It installs per user (`PrivilegesRequired=lowest`), one component per
program, with tasks for the PATH entry, the two associations (run as `--register` /
`--unregister` of the installed programs) and a desktop shortcut. The Start menu entries take each
program's icon from its executable, where `build.rs` put it.

After compiling, `installer.sh` **installs the setup program silently into a scratch folder** with
every task off, starts every program from there with a PATH holding Windows alone, installs the app
alone to check the component wiring, and uninstalls both; the uninstaller is what removes the Start
menu group and the uninstall registration, and the cleanup trap runs it even when a check fails.

**It shares its AppId with the developer's own install**, since the setup it tests is the one that
ships, so to Inno the scratch install is an upgrade: it takes over the one registration key and
writes over the Start menu group, and its uninstall deletes both, leaving a real install with no row
in Installed apps and no Start menu entries. So when PianoMachine is installed on the account,
`inno_keep_install` exports the key and copies the group first, and the trap puts both back after the
scratch installs are gone (2026-12-09). Nothing else is shared: `/DIR=` keeps the files apart,
`/TASKS=""` adds and removes no association or shortcut, and the PATH edit removes the scratch
folder only.

Inno Setup is found on PATH, in `%LOCALAPPDATA%\Programs` (where `winget install
JRSoftware.InnoSetup` puts it without elevation) or in Program Files, where Chocolatey puts it on the
runner.

## Linux

`tools/platform/linux/Dockerfile` is Debian 13 with the pinned Rust (from `rust-toolchain.toml`) and
the SDL3 build dependencies from `apt-deps.sh`, the one list the image and the workflow share. The
image's tag is a hash of its three inputs and its cargo volume is named after the checkout
(`image-tag.sh`), so two checkouts never share either by accident. The containers run
`stage-in-container.sh` (`bin.sh`), then `deb-in-container.sh` or `tarball-in-container.sh` or
`portable.sh --from dist/bin/linux`, all writing into the mounted checkout's `dist/`.

The `.deb` is built with `dpkg-deb` from a staged tree rather than with cargo-deb (three programs, one
package). Its Depends are what `dpkg-shlibdeps` reads from the binaries (glibc, libgcc, ALSA) plus
what SDL opens with `dlopen` and shlibdeps cannot see (EGL, GL, DRM, udev) and the font the app looks
for; the X11 and Wayland client libraries are Recommends. It installs the desktop entries and MIME
definitions from `crates/machine/pianomachine/linux/` and `tools/cmd/pm-package-builder/linux/`,
which are also what `--register` writes per user, and the
256-pixel icons. Debian's triggers refresh the caches; there are no maintainer scripts.

**`--library` builds `pianomachine-library` instead**, from the same staging: `pm-library`, its
systemd unit installed disabled, and the maintainer scripts that make its system user (see
[the library's notes](library.md#on-linux-a-package-of-its-own-its-service-disabled)). Both
packages land in `dist/deb/linux`; `verify-deb.sh` picks each by name (`pianomachine_*`,
`pianomachine-library_*` with `--library`). The tarball and the portable copies carry `pm-library`
too, headless on Linux; `tarball-in-container.sh` fails if it links webkit, GTK or an appindicator.

`verify-deb.sh` installs the package in a clean Debian container with Depends alone, starts every
program, has the app draw one frame through SDL's dummy video driver (`--screenshot`), validates the
desktop entries, checks the two types reach shared-mime-info and the MIME cache, runs `--register`
and `--unregister` as a user, and removes the package. `verify-tarball.sh` unpacks the tarball and
the portable copy in clean Debian and Fedora containers holding only `runtime-deps.sh`'s list (the
same list the tarball's README prints) and does the same, plus `install.sh` and its `--uninstall`.

## macOS

`app-bundle.sh` makes `Piano Machine.app` and `PM Package Builder.app` from the
executables staged in `dist/bin-console/macos`, their `Info*.plist` and an `.icns` drawn from each 256-pixel PNG with `sips` and
`iconutil`, and signs them: with `PM_SIGN_IDENTITY` (a Developer ID Application identity), with the
hardened runtime and a timestamp, else ad hoc. `installer.sh` builds a component package per program
plus `pm-pack` and the always-installed docs (README, `uninstall.sh`, `Uninstall
PianoMachine.command`), with postinstall scripts that put the commands in `/usr/local/bin`, and a
distribution (`pkg/distribution.xml`) that shows them as choices. The docs' postinstall takes away
the PM Spec Editor that earlier versions installed (its bundle, command and receipt), and the
Windows setup program's
`[InstallDelete]` does the same there. It expands the result and checks
each bundle's signature and the app's and the Builder's document types. With `--notarize` it signs the package with the Developer
ID Installer identity, submits it with `notarytool` (profile `PM_NOTARY_PROFILE`, default
`pianomachine`, in `PM_NOTARY_KEYCHAIN` when set) and staples it.

A double-clicked document never reaches a macOS program in `argv`. The app gets it from SDL3, whose
Cocoa backend turns `application:openFile:` into `SDL_EVENT_DROP_FILE`, the event a dropped file
raises; the Package Builder gets it as `tao`'s `Event::Opened`. Whether the document that launches
the app arrives before SDL installs its delegate has not been checked on a Mac yet.

## File associations: pm-register

`crates/platform/pm-register` is KaraokeMachine's two `register.rs` files in one crate: a `Program`
(its id, desktop entry, MIME definition and icon) and the `FileType`s it claims, written for the
current user. The app claims `.pmpkg` (`PianoMachine.Package`) and the Package Builder `.pmbuild`
(`PianoMachine.PackageBuilder`); nothing claims MIDI or KAR files.

- **Windows**: a class under `HKCU\Software\Classes\<ProgID>` (its name, `DefaultIcon` out of the
  executable, `shell\open\command` with `"%1"`), each extension pointing at it and listing it in
  `OpenWithProgids`. A class the extension pointed at before is kept beside it and given back by
  `--unregister`, which removes any key it leaves empty. Its tests run against a scratch key.
- **Linux**: the desktop entry with every `Exec=<id>` pointing at the executable's path and a
  `TryExec=`, the MIME definition and the icon under `$XDG_DATA_HOME`, then the three caches.
- **macOS**: `lsregister -f` on the bundle the executable is in; `--unregister` says to trash it.

A console twin registers the windowed program beside it, which is the one a double-click must reach.
Each platform's half is a file of its own under `src/platform/` (`windows.rs`, `linux.rs`,
`macos.rs`, and `other.rs` for the phones), which CI's `platforms` rules read.

## The workflow

`.github/workflows/release.yml` (listed under `custom` in `.github/personal-rules.yml`, so the shared
template does not replace it) runs on a pushed `v*` tag:

1. `tag` checks the tag is `vX.Y.Z[-pre]`, is `v` + `Cargo.toml`'s version and is on the default
   branch.
   `ci` then runs `ci.yml` on the tag, every job and every platform: the release gate, since pull
   requests test on Linux only. A dry run skips it.
2. `windows`, `linux` (ubuntu), `linux-arm64` (`ubuntu-24.04-arm`), `macos`, `ios` (macOS,
   no secrets: the one `.ipa`, for the iPhone and the iPad, is unsigned) and
   `android` (ubuntu: Temurin 21, the NDK `build.gradle.kts` pins, `cargo-ndk`, the native build
   the APK and the App Bundle) build and check their carriers in parallel and upload them as artifacts.
3. `release` waits for `ci` and for every carrier, downloads the carriers back under `dist/` and runs `release.sh --upload`, which refuses a
   missing carrier, refuses an APK or App Bundle signed with the debug key (or one it has no
   `apksigner` or `keytool` to check), writes the notes, refuses a carrier they do not name, and creates the **draft** release with every file, `SHA256SUMS.txt` and `update.json`.

**`update.json`** is what the app reads to learn of a newer release
(`pm-machine-core`'s `updates`, with personal-ai-shared's `update-check`; the decision is
[The app says when a newer release is out](../decisions/distribution.md#the-app-says-when-a-newer-release-is-out)).
`release.sh` writes it with `jq`, in personal-ai-rules' update-manifest schema: the version and
tag, the changelog section as `notes`, the release page as `url`, and `assets` keyed as
`update-check` looks them up, `windows-x86_64` for the setup program, `macos-<arch>` for the
package, `ios` for the unsigned `.ipa` and `android` for the `.apk`. The `.aab` is not in it, since no device installs one. `--add` downloads the one
already on the release and adds to it, so the package a Mac adds later is offered too.
`release.sh --manifest --platforms ...` prints it, and `PM_UPDATE_URL` (a `file://` URL) points a
trial run at a copy with a higher version.

The notes are laid out as KaraokeMachine's: a line on what PianoMachine is, a **Download** table
linking the one file each platform wants, the version's `CHANGELOG.md` section as **What changed**,
an **Every file** table saying what each file is for, and **Before you install**.

The `macos` job reads these secrets, all but the optional one together; without all of them it builds nothing, warns, and `release` passes
`--elsewhere macos`, so the notes say a Mac adds the package (`task release:macos`, which runs
`release.sh --add` after building the notarized package):

| Name | What |
|---|---|
| `MACOS_CERTIFICATE_P12` | a `.p12` in base64 with the Developer ID identities: Application (signs the programs) and Installer (signs the `.pkg`), both here or one in the next |
| `MACOS_CERTIFICATES_P12_B64` | optional: a second `.p12` in base64, for an identity the first lacks (the Installer one, say) |
| `MACOS_CERTIFICATE_PASSWORD` | the password of both |
| `NOTARY_API_KEY` | an App Store Connect API key for notarytool, the `.p8` as text or in base64 |
| `NOTARY_API_KEY_ID` | that key's ID |
| `NOTARY_API_ISSUER` | its issuer ID |

They are repository secrets, under the names the owner's other repositories use for macOS releases.
The job checks that the `.p12` holds both identities, without printing their names, and fails if
one is missing.

The `android` job reads the release key from four more, and **fails without them** rather than
building with the debug key ([the decision](../decisions/distribution.md#the-android-apps-are-signed-with-the-projects-key)),
so a dry run fails there too until they are set:

| Name | What |
|---|---|
| `ANDROID_KEYSTORE_BASE64` | the keystore file in base64, decoded into the runner's temporary folder as `PM_ANDROID_KEYSTORE` |
| `ANDROID_KEYSTORE_PASSWORD` | its password, as `PM_ANDROID_KEYSTORE_PASSWORD` |
| `ANDROID_KEY_ALIAS` | the key's alias, as `PM_ANDROID_KEY_ALIAS` |
| `ANDROID_KEY_PASSWORD` | optional: the key's password, when it is not the keystore's |

**Run by hand with no tag it is a dry run**: `gh workflow run release.yml --ref <branch>` builds
and checks every carrier from that branch, keeps them as the run's artifacts (`windows`, `linux`,
`linux-arm64`, `ios`, `android`, and `macos` when the secrets are set) and skips `release`. With `-f tag=v<version>` it
builds that pushed tag again and refills its draft.
