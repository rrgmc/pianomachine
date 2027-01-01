# Distribution

> Product decisions, each with the reasoning that produced it: what the product must do, and why
> it is that way. Part of [`docs/decisions/`](README.md); how releases are built is in
> [`docs/architecture/releases.md`](../architecture/releases.md).

## A release carries KaraokeMachine's kinds of carriers

**Every release carries, for every PianoMachine program, the same kinds of files KaraokeMachine
releases** (2026-12-01):

- **Windows**: the setup program (Inno Setup) and the portable copy (a zip).
- **macOS**: a `.pkg` installing an `.app` per windowed program, notarized.
- **Linux, x86_64 and arm64**: a `.deb`, a tarball with an `install.sh` for the menus, and the
  portable copy.

They replace the plain archive of the app alone that the shared release template published. A
person picks the carrier their platform expects (a setup program, a package, a `.deb`), and the
programs arrive with their icons in the menus and their file types associated, which an archive of
one executable could not do. Copying KaraokeMachine's rather than inventing them keeps the two
products installing the same way, and lets the scripts be compared and later shared, as
[The code mirrors KaraokeMachine's](repository.md#the-code-mirrors-karaokemachines) says.

What is left out is what PianoMachine does not have: KaraokeMachine's Android and television
carriers, its carol pack, its remote's own installers, and the video libraries. The iOS and Android
carriers were added later, below.

## The iPad app is released as an unsigned .ipa

**Every release carries the iPad app as `pianomachine-<version>-ios-unsigned.ipa`, unsigned, and
the person installing it signs it with their own Apple ID** (2026-12-02), as KaraokeMachine's iOS
carrier. No signature this repository can make installs on a stranger's iPad: every export Apple
defines signs for the devices a provisioning profile names. An
unsigned `.ipa` is what sideloading tools take, and they sign it for the person's own iPad. The
release workflow's `ios` job builds it on a macOS runner with no secret; *unsigned* is in the name
so nobody mistakes it for an app that installs as it is.

*The App Store is a second way in since 2027-01-01
([below](#the-iphone-and-ipad-app-is-prepared-for-the-app-store)); this file goes on being released.*

*The next paragraph is replaced 2026-12-12 by [one app on every device](foundations.md#one-app-on-every-device-the-screen-chooses-the-orientations-and-pocket-is-retired): one `.ipa`, for the iPhone and the iPad.*

**PianoMachine Pocket's iPhone app is released the same way, beside it**, as
`pianomachine-pocket-<version>-ios-unsigned.ipa` (2026-12-06): [an app of its
own](foundations.md#pocket-on-the-iphone-is-an-app-of-its-own-pm-pocket), so a carrier of its own,
built by the same `ios` job and signed the same way by the person installing it.

## The iPhone and iPad app is prepared for the App Store

**The app meets what the App Store asks, so the same code serves it and the unsigned `.ipa`**
(2027-01-01). It was no goal while the only way in was the person's own signature; few people can do
that, and the app is ready for everybody.

- **Nothing is taken out for it.** What Apple refuses was never needed: the camera's code, which the
  app did not use, and an icon with transparent corners, which iOS rounds itself.
- **A copy from the store knows it is one**: it carries no provisioning profile, and every sideloaded
  copy does. The shell looks when the app starts, and then the app looks for no release of its own and
  Settings links to [the privacy policy](../PRIVACY.md), as in a copy from Google Play.
- **The build number comes from the version**, as Android's does, since the store refuses one it has
  had before.
- **The downloaded sound bank is left out of the device's backup**, which Apple asks of anything an app
  can download again.
- **Left out of France and mainland China**: France asks for a declaration of the encryption that the
  app carries for its downloads, and China for a license. France can be added once it is filed.

## The Android apps are signed with the project's key

*One APK since [Pocket was retired](foundations.md#one-app-on-every-device-the-screen-chooses-the-orientations-and-pocket-is-retired) (2026-12-12), `pianomachine-<version>-android.apk`, for phones and tablets; the signing holds.*

**Every release carries the full app and Pocket as `pianomachine-<version>-android.apk` and
`pianomachine-pocket-<version>-android.apk`, signed with one release key the project holds**
(2026-12-07), as KaraokeMachine's APKs are. Unlike an iPad, an Android phone installs an APK signed
by anyone, so the project's own key is enough, and it is what makes each release install over the
last: Android refuses an APK signed with another key over an installed one, and the only way past
that is an uninstall, which takes the app's settings, song lists and packages with it.

- **One key for both apps**: they share nothing that needs a signature apart, and a second key is
  a second secret to keep.
- **The key lives in the repository's secrets** (`ANDROID_KEYSTORE_BASE64`,
  `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`), which the person sets.
  A build without them uses the debug key and says so, so anyone can build an APK; the release
  refuses to publish a debug-signed one.
- **v3 signatures**, so a later change of key is a rotation rather than an uninstall for everyone.
- **64-bit ARM only** (`arm64-v8a`, 2026-12-07): every phone and tablet the apps are for. Each app's
  library carries the instrument bank, about 40 MB per ABI, so an `x86_64` library as well would
  double the download for the emulator's sake; a build from source still makes both. *Amended
  2026-12-13 by [Google TV](foundations.md#google-tv-is-a-device-the-same-app-played-with-its-remote):
  `armeabi-v7a` too, which every Google TV device loads alone, for an APK of 89 MB in place of 48;
  `x86_64` stays out.*
- **Google Play is being prepared** (2026-12-31): every release also carries the app as an App
  Bundle, the form Play takes, and a person uploads it. The app is to use this same key there
  (Play App Signing with an existing key), so a copy from Play and one from GitHub update each other.
  What Play asks for is in [the Android project's README](../../ports/machine/android/README.md#google-play).

## One carrier holds every program

*Pocket left every carrier on 2026-12-12, [retired](foundations.md#one-app-on-every-device-the-screen-chooses-the-orientations-and-pocket-is-retired); since 2026-12-13 [nothing of Pocket's is carried over](foundations.md#nothing-of-pockets-is-carried-over-no-upgrade-from-it), so an upgrade leaves an installed Pocket alone.*

**Each carrier holds every program (the app, PianoMachine Pocket, the PM Package Builder and
`pm-pack`); there is no product split** (2026-12-01; Pocket since 2026-12-06). KaraokeMachine ships its machine and its tools apart so a television
box can leave the tools out; PianoMachine has no appliance, and its programs together are smaller
than one of KaraokeMachine's. The PM Spec Editor was a fourth until it was
[retired](curation.md#the-spec-editor-is-retired) (2026-12-01); an upgrade takes it away. The
installers on Windows and macOS offer each program as a component that can be left out instead; the
`.deb` is one package. [Pocket](foundations.md#pianomachine-pocket-is-a-second-app-for-playing-along)
is a component of its own, ticked by default and left out of Windows' "Just PianoMachine": it is a
second way to play the same songs, not a part of the app, and someone who wants only one of them
says so.

## The Windows setup program installs per user

**The setup program installs for the current user, in `%LOCALAPPDATA%\Programs\PianoMachine`, with
no administrator prompt** (2026-12-01), as KaraokeMachine's does. Everything it configures beyond
the files is per user already: the associations under `HKEY_CURRENT_USER\Software\Classes`, the
PATH entry in `HKEY_CURRENT_USER\Environment`. It installs the windowed programs and not their
`-console` twins, which exist so a folder gives somebody something to type; an installed program has
a Start menu entry and a PATH entry instead. The portable copy carries both forms.

It fetches Microsoft's WebView2 bootstrapper only when the Package Builder is ticked and the
runtime is missing; a failed download is not a failed install, since it then opens its pages in the
browser.

Its last page offers to start PianoMachine, **ticked by default** (2026-12-13): whoever has just
installed the app most likely wants to open it, and the box is one click to clear. A silent install
never starts it.

The Windows carriers are not code-signed yet. KaraokeMachine signs its through SignPath when a token
is set; that is to be copied once PianoMachine has a signing project.

## macOS packages are notarized or not published

**The release's macOS package is signed with the project's Developer ID and notarized, or the
release has no macOS package from the workflow at all** (2026-12-01), KaraokeMachine's rule. A
package Gatekeeper refuses on a Mac it was downloaded to is worse than none: it looks like a broken
download, and the way round it teaches people to disable a protection.

So the release workflow's `macos` job builds and notarizes when the signing secrets are set, and
otherwise builds nothing and warns. The release notes then say the package is added from a Mac, and
a maintainer there runs `task release:macos` at the tag, which builds the notarized package with the
Developer ID identities in their keychain and adds it to the draft. There is no unsigned fallback in
a release; `task dist:macos` builds an unsigned package only to try on the Mac that built it.

## A release is a draft until somebody publishes it

**The release workflow creates the GitHub release as a draft, and a person publishes it from its
page** (2026-12-01), as KaraokeMachine's does, replacing the shared template's publishing at once. A
release is the moment a dozen files built on four kinds of runner reach the public; a draft is where
somebody looks at them first, and where the Mac adds its package when the secrets are not set. A
published release is never changed by the scripts.

The tag must still be `v` and `Cargo.toml`'s version and be on the default branch, or nothing is
built, and the notes are still the version's section of `CHANGELOG.md`.

**The release notes open with a table of the one file each platform wants, linked, and list every
file further down** (2026-12-03), as KaraokeMachine's do. A release holds ten files; somebody who
opens the page wants theirs without reading the changelog first, and the portable copies and the
arm64 tarball need a word on what they are for.

## The app says when a newer release is out

**PianoMachine and PianoMachine Pocket, on every platform, look for a newer release and offer it;
they never download or install it themselves** (2026-12-10). Every release attaches an
`update.json`, the manifest of personal-ai-rules' update-manifest schema, and both apps read it
with personal-ai-shared's `update-check`, the client the owner's other apps (TickTapDrum, favdir)
share, rather than code of their own.

- **On unless the person turns it off.** The look is one small download a day at most, carrying
  the program's name and version and nothing else, and a person who installed a release from
  GitHub has no other way of hearing of a fix. The Settings panel's **Updates** section (Pocket's
  **Updates** panel) turns automatic looks off and has **Check now**, which looks at once and says
  what it found.
- **The offer waits for the song list**, as a list over it: download, skip this version, or later.
  A song playing is never interrupted; Check now's find, made from a song, says where the offer
  waits. A failed look is logged and never shown.
- **The download is the one file everybody on a system takes, else the release page**: the setup
  program on Windows, the package on macOS, the unsigned `.ipa` on an iPhone or iPad and the `.apk`
  on Android. Linux has three carriers, so there the release page lets the person pick. The browser
  takes it from there, through the system's own checks, which is why notify-only needs no
  signature of its own.
- **`update.json` names the `.ipa` and the `.apk`** (2026-12-17). They were left out while the
  phones and tablets had two apps each; each system now has one. Programs that install a release
  on a connected device, such as rrapps, find the file and its checksum there. The `.ipa` still has
  to be signed before it installs, as the release page says.
- **App stores**: a copy that Google Play installed never looks, and has no Updates in its
  settings or menu (2026-12-31), nor does one from the App Store or TestFlight (2027-01-01). The
  store updates it, and its rules allow an app no other way. The same
  build asks Android who installed it when it starts, rather than being a build of its own, so one
  key and one version serve both ways in. A copy from GitHub keeps its look. In the About section
  of a copy from Play, a row opens [the privacy policy](../PRIVACY.md), since Play asks every app
  for that link inside the app.

## The app shows the licenses of what it carries

**Settings has an About section, in every copy, and its Licenses row opens a page with the license
text of each work in the app** (2026-12-31). Most of those licenses ask that their text goes with
every copy, and a phone's app has no folder of files to read.

- **The texts are collected, not written**: `tools/licenses/licenses.py` (`task licenses`) asks
  cargo which libraries the app links on each platform and takes the license files from their
  packages, into `crates/playback/pm-display/assets/licenses.txt`. What is no cargo package is named
  in the script: GeneralUser GS, DejaVu Sans, the code of others inside SDL and SDL_ttf, and the
  runtime libraries of the compilers. CI compares the file, so a new library cannot be left out. The
  file names no versions, so most updates leave it as it is.
- **One list for every platform**: it also names the libraries that only another platform links.
- **A library with a choice of licenses** is used under the first of the script's list, MIT first.
  The script fails on a text of the GPL.
- **The recommended sound bank** is not in the app, which downloads it. The page credits it with its
  author and the license its file states.
- **Only the app is covered**, not the Package Builder, `pm-pack` or the song library.

## Every carrier is built by CI, and a dry run builds them all

**A pushed tag builds every carrier on GitHub's runners, with the same scripts a person runs by
hand; the workflow run by hand on a branch, with no tag, is a dry run** (2026-12-01). The dry run
builds and checks every carrier and keeps them as workflow artifacts, and checks no tag and creates
or touches no release, so a change to the carriers is proven before the release that needs it.

The Linux carriers are built in a Debian 13 container, which is their compatibility floor (a binary
from a newer glibc does not start on an older one), on an x86_64 and an arm64 runner. Each is then
installed or unpacked in clean containers of Debian and Fedora with only the runtime libraries its
README names, and every program is started there. The Windows setup program is installed per user
into a scratch folder, every program is started from it, and it is uninstalled.

## The portable copy is the programs, not yet a portable mode

**The portable copy is every program in one folder to unpack anywhere and run; the programs still
keep packages, the downloaded bank and their settings in the user's data folder** (2026-12-01).
KaraokeMachine's portable copy also keeps everything it writes beside itself, through a marker file
its programs look for; PianoMachine's programs have no such mode yet, and the copy's README says
where its files go. A portable mode is a change to the programs, not to the carrier.

## File associations

**`.pmpkg` song packages open with PianoMachine, and a folder's `.pmbuild` opens with the PM Package
Builder, on every platform; MIDI and KAR files are left to the programs that already own them**
(2026-12-01).

PianoMachine invents both types, so nothing else claims them, and a double-click on one should
reach the program that made sense of it. **MIDI and KAR files are not associated anywhere** (no
installer task, no `--register` entry, no macOS document type, no Linux MIME type): they are common
files that a music player or an editor usually owns, and taking them over is not the installer's
call. The app still plays one given on its command line or dropped on its window.

How each platform records it, as KaraokeMachine's programs do:

- **Windows**: each program writes its own association under `HKEY_CURRENT_USER\Software\Classes`
  with `--register` and removes it with `--unregister`, giving an extension back the program it
  pointed at before. The setup program offers the two as tasks, **ticked by default**, and calls them
  at install and uninstall, so the values are written in one place.
- **macOS**: each bundle's `Info.plist` declares the type it opens and exports its definition.
  LaunchServices reads it when the bundle is installed; there is nothing for a command to write.
- **Linux**: the `.deb` installs each program's desktop entry, whose `MimeType=` names its type, and
  a shared-mime-info definition of the type. `--register` writes the same files under
  `~/.local/share` for the tarball and the portable copy.

*The next paragraph went with [Pocket](foundations.md#one-app-on-every-device-the-screen-chooses-the-orientations-and-pocket-is-retired) on 2026-12-12.*

**On the desktops PianoMachine Pocket claims no type** (2026-12-06): `.pmpkg` stays the full
app's, a package installed by it is listed in Pocket too (they share the data folder), and MIDI and
KAR files are left alone as above. Its `--register` and `--unregister` write and remove only its
Linux menu entry and icon, for the tarball and the portable copy, as the `.deb` installs them
system-wide. On the iPhone, where it is the only app, it declares `.pmpkg` and MIDI files as the
iPad app does below, so Open in reaches it.

**On the iPad, MIDI files are opened too, as an alternative** (2026-12-02): the app declares
`.pmpkg` as its own type and MIDI files (`public.midi-audio`) with the lowest rank, so it is offered
in Open in without taking them from another program. On a desktop a loose file reaches the app by
the command line or a drop; on an iPad Open in is the only way to play one.

## Opening a package adds it

**A `.pmpkg` given to the app (on its command line, dropped on its window, double-clicked, or chosen
with the song list's [Install](interface.md#the-song-list-is-one-list-searched-as-you-type)) is
copied into the data folder's `packages` folder and its songs listed** (2026-12-01), as
KaraokeMachine installs a double-clicked `.kmpkg`. Packages are found in that folder
([Where packages are found](packaging.md#where-packages-are-found)), so a package opened once is
there at every later start. A package already in a folder the app reads is not copied.

**Adding a newer version of a package replaces the older one** (2026-12-02), as in
KaraokeMachine. The copy is named by the package (its name folded and its id), not by the file
given, so a new version lands on the old one's name and replaces it; any other file of the same
package in the `packages` folder is then removed, since the catalog would otherwise keep reading
whichever sorts first. A file of another package, or one that will not open, is never written
over: the copy steps to `-2`, `-3`. This replaces the earlier rule that refused a different file
of the same name and asked the person to rename one, which made upgrading a package impossible
without deleting the old one by hand.

**On Android a package or a song comes in as a document** (2026-12-07): opened with the app from
Downloads, a file manager or a browser's download notification, or chosen with Install, which shows
the system's file browser. Android 11 hides an app's own files folder from file managers, so there
is no folder to copy into by hand, as the Files app gives iOS; the empty song list says to tap
Install or open a package from Downloads. Since Android has no type for `.pmpkg`, the app is
offered every unknown file, and **a file that is neither a package nor a MIDI or KAR file is refused
by its name**, before it is read, with a line saying so, on every platform. The way is
KaraokeMachine's ([the Android notes](../architecture/android.md#songs-onto-the-phone)).
