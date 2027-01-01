# Foundations

> Product decisions, each with the reasoning that produced it: what the product must do, and why
> it is that way. Part of [`docs/decisions/`](README.md); how the thing is built is in
> [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md).

## What PianoMachine is

**An app that plays MIDI and KAR songs as a falling-notes practice screen, for any instrument, not
only piano.** Notes fall toward a keyboard in time with the music. The player picks the parts they
will play, which are drawn, and mutes whichever parts they want silent; the rest of the song is their
accompaniment. It is in the spirit of Synthesia, and follows
[KaraokeMachine](https://github.com/rrgmc/karaokemachine)'s model: curated song packages made with a
Package Builder.

**It is for two uses: one player practicing, and a band rehearsing** (2026-12-23, the person's; the
band was a reason to build it from the start, and was not written down until now). In a rehearsal
one screen serves everyone: a lane for each player, drawn as that player reads, while the app plays
the parts of whoever is missing.

- **The name says piano, so the texts say otherwise near the top**: the README, the website and the
  guide name the other instruments and what each one reads.
- **Learning a song comes first** in the README, on the website and in the one-line description the
  installers carry, which names the band rehearsal after it. The band has a section of its own in
  the README, on the website and in the [guide](../GUIDE.md#rehearsing-with-a-band).
- **It is one screen, not one a player.** Nothing keeps two PianoMachines playing in time with each
  other, so no text may promise it; the other devices are remotes.

## What the first version does, and does not

**v1 is playback and parts**: falling notes, parts the player takes over, transport, practice aids,
lyrics, curated packages and the Builder that makes them, and optional MIDI in and out. Curation and
packages come before anything that listens to the player (2026-11-30).

Not in v1:

- ~~**MIDI-input practice** (a wait mode that holds the song until the right key is pressed).~~
  Taken up on 2026-12-14: [the song can wait for the player's notes on one
  lane](playback.md#the-song-can-wait-for-the-players-notes-on-one-lane).
- **Instrument views** other than the piano roll and the drum tracks: a fretboard, a pitch track and
  chord boxes come next; see
  [After v1, a fretboard, a pitch track and chord boxes](display.md#after-v1-a-fretboard-a-pitch-track-and-chord-boxes).
- **A headset port**. The iPad, Android and Google TV ports go beside v1
  ([the iPad](#the-ipad-port-runs-the-whole-app-and-starts-now),
  [Android](#the-android-port-pocket-first-then-the-full-app),
  [Google TV](#google-tv-is-a-device-the-same-app-played-with-its-remote)).
- **Importing favorites or user ratings** from KaraokeMachine's Package Builder (a later version).
- **A crate repository shared with KaraokeMachine**; see
  [Code from KaraokeMachine is copied](#code-from-karaokemachine-is-copied-not-shared).

Not in any version: **a phone remote** for a practice screen within reach, which does not need
one; see [There is no phone remote](interface.md#there-is-no-phone-remote). A screen across the
room, a television's, is set up from [the admin
page](interface.md#an-admin-page-on-the-home-network-sets-up-everything-but-the-notes) (2026-12-13),
and from the app on a phone or a tablet, [as its own
remote](interface.md#the-app-is-its-own-remote-the-same-screen-with-no-notes) (2026-12-14).

## Language and toolkit

**Rust, with SDL3 for the window and drawing and `rustysynth` for sound**, as KaraokeMachine. The two
projects share a toolchain, a layout and code, and KaraokeMachine has already proved SDL3 and
`rustysynth` on every desktop.

## Desktop first

**v1 runs on Windows, macOS and Linux** (2026-11-30). The core is proved on desktops before any port;
KaraokeMachine's carriers (installers, bundles, packages) are copied when distribution starts.

## The iPad is the first device, Android after it

**When PianoMachine leaves the desktop, the first device is the iPad; Android tablets and phones come
after it** (2026-12-02). This sets the order of a port and does not end [Desktop first](#desktop-first);
when the port starts is a decision of its own.

- **The iPad is the device the app is wanted on**: on a piano's music stand, with the piano over MIDI.
- **There is no Android tablet to try it on, only an emulator**, which cannot show what needs a
  device: MIDI from a piano over USB or Bluetooth, audio latency, and how touch targets and
  scrolling feel. Android first would pay for a second shell without feedback from a real device.
- **The work that matters is shared code, done on the desktop**: touch, the layout scale, settings on
  the screen and the playing-only mode, tried in a window of an iPad's size and shape (about
  1,180×820 points, near 4:3, not the 16:10 of most Android tablets).
- **The Mac builds the iPad shell and little else**, since it is slower than the Windows machine the
  code is written on. KaraokeMachine has already put the same stack on an iPad, so the shell is
  mostly a copy.
- **Android follows when phones or Android users become a goal**; it builds on Windows, and a phone
  is enough to try its shell, audio and USB MIDI on a real device.

What a port involves is in [the mobile research](../research/mobile-port.md). The Android port's
order is [its own entry](#the-android-port-pocket-first-then-the-full-app) (2026-12-07).

**Phones come as [PianoMachine Pocket](#pianomachine-pocket-is-a-second-app-for-playing-along), the
iPhone first** (2026-12-06). The order above stays for the full app: the iPad, then Android
tablets.

## The iPad port runs the whole app, and starts now

**The iPad port has started, and it is the whole app: the same song list, screen, parts list,
control strip and Settings as the desktop, made usable by touch** (2026-12-02). It answers the
question [the iPad entry](#the-ipad-is-the-first-device-android-after-it) left open (when the port
starts) and the research note's (a playing-only mode or the full screen): a playing-only mode is not
a step on the way, and the iPad opens on the same screen as the desktop.

- **The shell comes first, then touch.** The app as it is already runs on an iPad, since SDL turns
  a tap into a left click; building the shell first puts every later touch change on a device at
  once, rather than designing touch blind on the desktop. The order is in
  [the iPad plan](../plans/ipad.md).
- **iPadOS 15 and up, iPad only, landscape only, to begin with**: 15 is KaraokeMachine's minimum, so
  its shell and build settings copy over unchanged; phones come after the tablet, and the screen is
  laid out for a wide window.
- **MIDI is on in the iPad app**, where it is off by default on the desktop: a piano over MIDI is
  what the iPad is for.
- **The API is off on the iPad**: it serves a Package Builder on the same computer, and an iPad has
  none. Packages arrive through the Files app instead (`Documents/packages`), or by Open in.
- **It is built and signed on the Mac, with the person's own development team, and installed with
  `devicectl`**, as KaraokeMachine's iPad app is; the App Store came [later](distribution.md#the-iphone-and-ipad-app-is-prepared-for-the-app-store).
- **What every mobile platform shares lives in the app's own crate**, laid out as KaraokeMachine's
  (`run_on_phone`, the panic log, the on-screen keyboard, the landscape lock); the iOS crate and
  shell hold only what is iOS's own. Since Pocket (2026-12-06) the part both apps use, the run on a
  device and the panic log among it, is in `pm-machine-core`, which both apps' crates depend on. So Android, when it comes, adds a shell and not a second app.

This does not end [Desktop first](#desktop-first) for v1: the desktops stay where the app is built,
checked and released.

## PianoMachine Pocket is a second app, for playing along

*Replaced by [one app laid out for its screen](#one-app-laid-out-for-the-screen-it-is-on-pocket-becomes-the-full-apps-compact-mode) (2026-12-12): Pocket becomes the full app's compact mode, and goes as a program of its own once that mode does what it does. Its reasoning about what a phone is for holds, as the compact mode's.*

**PianoMachine Pocket is a second, simpler app, for picking a song and playing along at once: the
song list, the whole song in one lane, and one or two lanes of parts the player chooses. It runs on
phones and on the desktops, the iPhone first** (2026-12-06). It answers what [the phone
research](../research/phone.md) asked a phone to be for, and takes the place of the compact layout
of the full app it proposed. Its screens are in [the interface](interface.md#pockets-screens-the-song-list-all-and-the-lanes);
it was built by a plan of its own, deleted on 2026-12-12 with its open checks moved to [the phone plan](../plans/phone.md).

- **The full app is for setting a song up, and a phone is not.** Up to nine lanes, roles, lane
  types, song views and a grid of every part are worth having on a desktop or an iPad. On a phone
  the height runs out (about 200 points for the falling notes in landscape): one or two lanes fit,
  the grid does not, and the setup is cramped. A compact layout of the full app would have kept its
  panels and settings, cut down; Pocket starts from the little a phone does well, and leaves the
  rest out.
- **A second app, not a mode of the full one.** [One layout for the mouse and for
  touch](interface.md#one-layout-for-the-mouse-and-for-touch) keeps one interface in the full app;
  a simple mode inside it would be the second interface that entry turned down. Two apps each keep
  one layout, and the full app, on the iPad too, does not change.
- **Released on the desktops as well**, as a simpler player for anyone who wants one. It is built
  and checked on the desktop in a phone-sized window, as everything else is, before a phone.
- **The iPhone first, since the iOS shell exists**: it adds the iPhone, the safe area and portrait.
  Android comes with the Android port, which keeps its place
  [after the iPad](#the-ipad-is-the-first-device-android-after-it).
- **The same packages and the same shared code**: it reads `.pmpkg` packages and loose MIDI and
  KAR files as the full app does, and its song list, playback and lanes are the shared crates' own,
  not copies.
- **Its own name and icon**, as [every program](#every-program-has-its-own-icon).
- **No song views and no Package Builder.** Pocket remembers each song's lanes on the device
  instead; a song's parts are still curated on a desktop. A view Pocket gains later [keeps files
  of its own](interface.md#pocket-keeps-its-own-settings-and-shares-the-songs-banks-recent-and-favorites).

## Pocket on the iPhone is an app of its own, "PM Pocket"

*Replaced by [one app laid out for its screen](#one-app-laid-out-for-the-screen-it-is-on-pocket-becomes-the-full-apps-compact-mode) (2026-12-12): one bundle, *PianoMachine*, on the iPhone and the iPad.*

**On iOS, Pocket is a second app beside the iPad's: its own bundle identifier
(`com.rrgmc.pianomachine.pocket`), for the iPhone only, turning to portrait and both landscapes,
named "PM Pocket" under its icon** (2026-12-06).

- **The iPhone only.** The iPad has the full app, which [does not
  change](#pianomachine-pocket-is-a-second-app-for-playing-along); Pocket is laid out for a phone's
  screen. The iPad app stays the iPad's alone, as before.
- **"PM Pocket"**, as KaraokeMachine's phone remote is "KM Remote": a home screen cuts a name past
  about twelve characters, so "PianoMachine Pocket" would read "PianoMachin…", and a bundle's short
  name is capped at fifteen. The whole name stays where there is room: the release notes, the
  Bluetooth prompt and the desktops' window title.
- **One shell for both apps.** The two are targets of one Xcode project with one `main.m`; what
  differs is the Rust library each links, its icon and its `Info.plist`.
- **Songs come in as on the iPad**: SDL has no file dialog on iOS, so Open file and Folder are left
  out, and songs arrive through Install (the system's document picker), the Files app (the app's
  `Documents/packages`) and Open in. On the iPhone, Pocket's songs, settings and banks are in its own
  container: it shares them with nothing, as there is no full app beside it there.

## The Android port: Pocket first, then the full app

*Its two applications become one by [one app laid out for its screen](#one-app-laid-out-for-the-screen-it-is-on-pocket-becomes-the-full-apps-compact-mode) (2026-12-12): *PianoMachine*, portrait on a phone, landscape on a tablet; the rest holds. "64-bit ARM only" is amended by [Google TV](#google-tv-is-a-device-the-same-app-played-with-its-remote) (2026-12-13): the application carries 32-bit ARM too, for televisions.*

**The Android port is planned, and it brings both apps: PianoMachine Pocket for Android phones
first, then the full app for Android tablets, from one Gradle project and one shell** (2026-12-07).
It is the step [the iPad entry](#the-ipad-is-the-first-device-android-after-it) put after the iPad,
taken now that the iPad app and Pocket on the iPhone are built. Its plan was done and deleted on
2026-12-12; what it found is in [the Android notes](../architecture/android.md).

- **Pocket first, because the device is a phone.** There is an Android phone to try it on and no
  Android tablet. A phone shows what an emulator cannot (sound, latency, USB MIDI, how touch
  feels), and Pocket is the app made for a phone; the full app follows on the same shell, checked on
  an emulator's tablet and on the phone in landscape.
- **The same split as iOS**: Pocket for phones, the full app for tablets, each its own application
  (`com.rrgmc.pianomachine.pocket` and `com.rrgmc.pianomachine`, the iOS identifiers), from two
  flavors of one project, as [Pocket on the iPhone](#pocket-on-the-iphone-is-an-app-of-its-own-pm-pocket)
  is a second target of one Xcode project. Pocket turns to portrait; the full app is landscape only.
- **Android 10 and up, 64-bit ARM only** (with x86_64 for the emulator): Android 10 is where the
  NDK's MIDI API starts, which midir uses, and MIDI is what the apps are for on a device. 32-bit
  phones and tablets are few; KaraokeMachine builds 32-bit for televisions, which PianoMachine has
  none of.
- **MIDI is on, and the API is off**, as on iOS.

## One app, laid out for the screen it is on: Pocket becomes the full app's compact mode

**PianoMachine is one app again. On a small screen (a phone, or a window as small as one) it lays
itself out as Pocket does: a folding menu in place of the title row of panels, every panel a sheet
over the notes, up to three lanes in a shape picked from a list, portrait as well as landscape.
On a larger screen it is the whole app, as now. Pocket, as a program of its own, goes once the
compact mode does what it does** (2026-12-12; replaces [Pocket as a second
app](#pianomachine-pocket-is-a-second-app-for-playing-along), [Pocket on the iPhone as an app of
its own](#pocket-on-the-iphone-is-an-app-of-its-own-pm-pocket) and the two apps of [the Android
port](#the-android-port-pocket-first-then-the-full-app); weighed in [the research
note](../research/pocket-or-one-app.md); built in four milestones, recorded in [the app's
notes](../architecture/app.md#the-compact-layout)).

- **Why**: once [Pocket's lanes followed the full
  app's](interface.md#pockets-lanes-follow-the-full-apps-one-lanes-dialog-up-to-three-lanes-in-a-shape),
  every difference left between the two was a limit or a layout of the same pieces, and what two
  apps cost was the input wired twice: every change to how the lanes are played had to be made in
  both, and Pocket held the shared code back until it caught up. The reason for a second app was
  one interface; Pocket had become a second layout of that interface anyway, in a second program.
- **Chosen by the screen, not by the person**: there is no switch. What a phone shows is what fits
  a phone; the same app on a tablet or a computer shows everything. The compact mode keeps
  Pocket's limits for the same reasons: the height runs out, so three lanes and no dragging.
- **What a beginner sees on a phone stays small**: the compact mode leaves out what does not fit,
  as Pocket did, rather than shrinking every panel; what it holds is settled in the plan.
- **One listing on each store**: *PianoMachine*, on phones and tablets alike, one bundle on iOS
  (the iPhone and the iPad) and one application on Android (portrait on a phone). The *PM Pocket*
  listings are retired.
- **One settings file**: two existed because two programs could be open at once on one computer;
  one program removes that reason.
- **A song's setup is kept the same way everywhere**: [every song remembers its last
  setup](parts.md#every-song-opens-as-it-was-left-and-views-keep-setups-by-name), and named views
  stay for setups to keep or share.

## One app on every device: the screen chooses the orientations, and Pocket is retired

**The app is one bundle on iOS and one application on Android, for phones and tablets alike. When
it makes its window it reads the screen: one whose shorter side is under 600 points is a phone,
and turns to portrait and both landscapes (never upside down); from 600 up it is a tablet, and
stays in landscape. Pocket leaves every carrier; on a computer an upgrade takes it away, and on a
phone it stays, another application, until the person uninstalls it** (2026-12-12; the last step
of [one app laid out for its screen](#one-app-laid-out-for-the-screen-it-is-on-pocket-becomes-the-full-apps-compact-mode)).

- **The size, not the kind of device.** Android does not say whether it is a phone, and the
  window's size already chooses the layout; 600 points is Android's `sw600dp` line between a phone
  and a tablet, under the smallest iPad (744) and over the largest iPhone (about 440). The screen
  is read once, at the start: SDL takes the orientations only when it makes the window.
- **A tablet stays landscape**, as the whole app always was there: its layout is made for a wide
  stage, and a tablet held upright is a compact layout no one asked for. On iOS the `~ipad` keys
  of `Info.plist` say the same. Android's `targetSdk` stayed 35, since from 36 Android ignores a
  fixed orientation on large screens. *Since 2026-12-31 it is 36, which Google Play asks for, and the
  activity keeps the tablet in landscape with a property that Android reads until `targetSdk` 37
  ([the Android notes](../architecture/android.md)).*
- *The next two points are replaced 2026-12-13 by [nothing of Pocket's is carried
  over](#nothing-of-pockets-is-carried-over-no-upgrade-from-it).*
- **A computer's upgrade takes Pocket away**: the Windows setup program deletes its executable and
  its Start menu link, the macOS package's postinstall removes its bundle, its command and its
  receipt (as it does the retired Spec Editor's), and the `.deb` no longer holds it. Its settings
  and each song's lanes are [read into the app's
  once](interface.md#the-full-app-keeps-the-compact-layouts-choices-and-takes-pockets-settings-in-once)
  and left in place.
- **A phone's Pocket is left alone.** It is another application (`com.rrgmc.pianomachine.pocket`)
  with a container of its own, which the app cannot read, and Android's backup restores only into
  the application that made it, so nothing of Pocket's carries over on a phone: the release notes
  say to add the packages to the app and uninstall Pocket. Uninstalling it for the person is not
  the app's to do.
- **What Pocket did that the app lacked comes over**: showing one part family alone on All parts
  (**F**, or a tap on its notes on a compact screen), and fitting how far ahead the lanes show to a
  short stage. Its desktop rotation key does not: on a computer the window's shape is the
  orientation, and `--phone portrait|landscape` picks one for a run.

## Nothing of Pocket's is carried over: no upgrade from it

**The app reads nothing Pocket kept and the carriers take nothing of Pocket's away: no
`pocket-settings.json` read into `settings.json`, no `pocket-lanes/` read into a song's last
setup, no installer step that removes an installed Pocket, and no word of Pocket in the release
notes, the README or the guide** (2026-12-13; replaces the upgrade parts of [one app on every
device](#one-app-on-every-device-the-screen-chooses-the-orientations-and-pocket-is-retired) and
[the reading of Pocket's settings](interface.md#the-full-app-keeps-the-compact-layouts-choices-and-takes-pockets-settings-in-once)).

- **Why**: Pocket was never in anyone's hands but its maintainer's, who kept no setup in it worth
  carrying over. An upgrade path no one takes is code, tests and pages that only have to be kept
  working and explained.
- **What stays**: the compact layout's own choices (the lyrics' place, kept as
  `display.lyrics_position`), and Recent and the favorites moving from `settings.json` into
  `song-lists.json`, which the full app's own older files need. A `settings.json` that still holds
  `pocket_read` reads as before: an unknown key is ignored.
- **The code's words follow**: comments and tests say *the compact layout* where they said
  *Pocket's*, and keep Pocket's name only where they record where something came from.

## Google TV is a device: the same app, played with its remote

**PianoMachine runs on Google TV (a Google TV Streamer or a Chromecast with Google TV) as the same
Android application as on phones and tablets, listed on the television's home screen, played with
the television's remote and set up from a phone's, a tablet's or a computer's browser**
(2026-12-13; built the same day, see [the Android notes](../architecture/android.md#on-a-television);
at first the remote alone was to do everything, amended the same day). A television is a practice
screen too: on the wall over a piano, or across the room from one, larger than a tablet on the
music stand and already in the room.

- **The same application, not a third one**: the screen chooses the layout on a phone and a tablet
  ([one app on every device](#one-app-on-every-device-the-screen-chooses-the-orientations-and-pocket-is-retired)),
  and a television is one more screen. It is told apart by SDL's `SDL_IsTV`, the only test that
  works there: KaraokeMachine found a Streamer reports two touch devices it does not have.
- **32-bit ARM as well as 64-bit**, in the one APK. Both Google TV devices run a 32-bit system and
  load only `armeabi-v7a`, so no television can run an arm64-only build (measured by
  KaraokeMachine on a Streamer). This amends [the Android port](#the-android-port-pocket-first-then-the-full-app)'s
  64-bit only; KaraokeMachine's linker fix for armv7 is copied. **The bundled bank stays compiled into each
  library** (amended 2026-12-13, measured): the release APK is 89.1 MB with both ABIs against 47.8
  MB with arm64 alone, under the 100 MB set as the line beyond which the 32 MB bank would have moved
  to one asset both libraries read. A download of 90 MB, once, is not worth an asset to unpack at
  the first start and a second way to load the bank.
- **On the home row**: the manifest declares the leanback launcher and a banner, and neither a
  touch screen nor leanback is required, so one APK still installs on a phone and on a television.
- **The remote plays, the page sets up**: with no second device a song is found, opened, played,
  paused, rewound and looped, its Practice set and a saved view put back, as [its own
  entry](interface.md#on-a-television-the-remote-plays-the-song-and-reaches-practice-and-the-views)
  says. The parts, the lanes, the views' making and Settings are set from [the admin
  page](interface.md#an-admin-page-on-the-home-network-sets-up-everything-but-the-notes), whose
  address and QR code the television shows, or, since 2026-12-14, from the app on a phone or a
  tablet [as its own remote](interface.md#the-app-is-its-own-remote-the-same-screen-with-no-notes).
  A keyboard and a mouse paired with the television work as on a computer.
- **Songs, favorites and views come over the home network**, since a television has no file
  manager and no camera to read a QR code with: through [the app's
  API](interface.md#the-app-has-an-api-on-the-home-network-on-every-platform) and the admin page,
  which a television turns on by itself.
- **Any Google TV device, tried on whichever is at hand.** Only a real remote pressed on a real
  television settles how a key arrives; KaraokeMachine's BACK arriving as Esc, not as `AC_BACK`,
  was found no other way.
- **Not part of it, for now: the piano as a remote.** An arranger keyboard's Start/Stop button or a
  footswitch could play and pause over MIDI; whether the person's keyboard sends either is checked
  first, apart from this port.

## A folder with everything in it

**The first carrier is KaraokeMachine's one-folder one: `dist/bin/<platform>` holds every program,
and `dist/bin-console/<platform>` the same with each program's console form** (2026-12-01), staged by
`task dist:bin` (`tools/dist/bin.sh`), with `ZIP=1` for a versioned archive of each. It is what
somebody trying the programs asks for, one folder rather than one per product, and the programs need
nothing beside them: the bank, the pages and SDL are inside. The folders carry no version; the
archives do. Every release carrier starts from these folders; the carriers themselves are in
[Distribution](distribution.md) (2026-12-01).

**On macOS, `dist/bin/macos` holds each windowed program as its `.app`, and `dist/bin-console/macos`
the bare executable** (2026-12-03), as KaraokeMachine's folder does. The folder is for somebody
trying the programs, who double-clicks: a bare executable opens a Terminal window and has no Dock
icon of its own. The bare executable stays in `bin-console` for `--help` and the log.

## Two executables on Windows

**On Windows, every program with a window is two executables: `<program>.exe`, GUI-subsystem, and
`<program>-console.exe`, the same program with a console** (2026-12-01), as KaraokeMachine's
`Two executables on Windows`. A console-subsystem program is given a console by Explorer before it
runs, so a double-click opened a black window beside the app; only the subsystem stops that, and it
also stops `--help` and the log printing to a terminal, which the twin restores. The app and Pocket always
have one; the Package Builder only with its `desktop` window. `pm-pack` has no
window and is one executable. Elsewhere there is no subsystem, and the twin is not staged.

## Every program has its own icon

**Each executable and each window shows its program's own icon, never the system's default**
(2026-12-01). The app's, Pocket's (2026-12-06) and `pm-pack`'s are temporary drawings (`task icon`, into `icon/`) until
designed ones replace them; the Package Builder keeps its own.

## Under its icon the app is "Piano Machine"

**`PianoMachine`, one word, wherever a person reads it except under the app's icon, where it is two
words, `Piano Machine`** (2026-12-13), as KaraokeMachine's machine is `Karaoke Machine` there. A
launcher that cannot fit twelve characters on one line cuts or wraps a single word wherever the width
runs out, and `PianoMac` over `hine` reads as neither word; a space gives it the one break that reads.

- **The surfaces** are the Android activity label (`app_name_launcher`), the iOS
  `CFBundleDisplayName` and `CFBundleName`, the macOS bundle, `Piano Machine.app`, and both its plist
  fields (the Dock and Launchpad label a bundle by its folder's name), the Linux `.desktop` `Name`,
  and the Windows Start menu folder, its shortcut and the desktop shortcut.
- **Everything else keeps the one word**: the Android application label (Settings, the task
  switcher), the window title, the installers' `AppName`, the data folders, the file type's
  description, the guide, the README and the release notes.
- **An upgrade takes the one-word copies away**: the Windows installer deletes the old shortcuts,
  and the macOS package the old `PianoMachine.app`, only when its identifier is the app's. A Windows
  upgrade keeps the Start menu folder the first install chose.
- The PM Package Builder is already two words and keeps its name.

## The phone apps carry sample songs

**With no songs, the song list on an iPhone, an iPad and an Android phone or tablet offers Add sample
songs, and one press installs a small package of 18 public-domain tunes** (2027-01-01). Somebody who
gets the app from a store has no song at hand, and an empty list shows nothing of what the app does;
Apple's and Google's reviewers see the same.

- **Nothing is installed unasked**: the list starts empty, as on every other system.
- **They are the tunes of the README's pictures**, written for this repository, so there is one set to
  keep and no license to follow.
- **Settings' About section takes them away**, because a phone has no other way to delete a package
  (on Android the folder is out of a file manager's reach). The empty list then offers them again.
- **Not on a television**, whose empty list shows how to send it songs, **nor on a computer**, where
  files are at hand.

## Code from KaraokeMachine is copied, not shared

**Code taken from KaraokeMachine is copied into `pm-*` crates and renamed**, not depended on
(2026-11-30). A shared crate repository would couple two products still changing fast; it may come
later, once the shared parts settle. MIDI in and out are taken the same way from TickTapDrum.

## No grading of the player

**Nothing rates how the player plays**, in v1 or probably ever (2026-11-30). Keys pressed on a MIDI
instrument light up on the screen, and that is all. The 0–10 number in a package is a song file's
**suitability**, never a score of the player.
