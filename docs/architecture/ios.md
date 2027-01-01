# iOS

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/`](../decisions/); this file says how the thing is built.

The app as one iOS application, for the iPad and the iPhone
([On the iPhone](#on-the-iphone), below). The decision is
[The iPad port runs the whole app](../decisions/foundations.md#the-ipad-port-runs-the-whole-app-and-starts-now);
the work still to do is in [the iPad plan](../plans/ipad.md). It is KaraokeMachine's machine on iOS
(its `docs/architecture/ios.md`), copied and cut down: no video decoder, no web pages, no menu over
the screen.

## The pieces

| Where | What |
|---|---|
| `crates/machine/pianomachine` | the app, with what every mobile platform shares: `run_on_phone`, `install_logging`, the panic log, `ioscfg` (the container's folders), the on-screen keyboard rule, `opened::dropped_path` |
| `crates/machine/pm-machine-ios` | a `staticlib`: `pm_machine_configure`, `pm_machine_set_bluetooth_pairing`, `pm_machine_set_package_picker`, `pm_machine_installed_by_store`, `pm_machine_open_package` and `SDL_main`, in C, and nothing that thinks |
| `ports/machine/ios` | `project.yml` (XcodeGen; one target, `PianoMachine`), `PianoMachine/main.m`, the asset catalog, the privacy manifest |
| `tools/port/machine/ios` | `build.sh` (the library, the xcframework, the project, the app), `assets.sh` (the font and the sample songs), `install.sh` (signed, onto an iPhone or an iPad) |

`task build:ios` and `task install:ios DEVICE=<id>` run the scripts; [`BUILDING.md`](../../BUILDING.md)
says how.

## How it starts

1. **`main.m`** creates `Library/Application Support/PianoMachine` and `Documents/packages`, sets
   the audio session to playback, and calls `pm_machine_configure` with the two folders.
2. **`pm_machine_configure`** starts the log and publishes the folders (`pm_machine_core::ioscfg::publish`), and
   **`pm_machine_set_bluetooth_pairing`** hands down `main.m`'s function that shows Apple's
   Bluetooth MIDI pairing (`ioscfg::publish_bluetooth_pairing`). With it handed down, the Settings
   panel has a Bluetooth MIDI row (`MidiSettings::bluetooth`) whose Pair… calls it. It presents
   `CABTMIDICentralViewController` in a form sheet with a Done button over SDL's view controller,
   queued on the main queue; `CoreAudioKit` is linked for it. A device paired there is a CoreMIDI
   port, which midir lists as any other. Pair… also starts `MidiState::begin_pairing`, which
   reads midir's device ports once a second for three minutes and chooses the first new one as the
   output and, by the same name, the input: the shell tells Rust nothing of what was paired.
   **`pm_machine_installed_by_store`** is called only for a copy with no `embedded.mobileprovision`
   in its bundle, which is what the App Store and TestFlight install; the simulator never counts as
   one. `androidctx::installed_from_store` answers from it, so no update checker is made and the
   About section has the privacy policy's row.
3. **`SDL_RunApp`** starts UIKit with SDL's own delegate and calls `SDL_main` on its thread.
4. **`SDL_main`**, defined in `pm-machine-ios`, calls `pianomachine::run_on_phone`, which runs
   inside `pm_machine_core::phone::run_on_phone` (the log, the panic logger, the settings loaded),
   takes the switches from the settings (there is no command line), turns the API off and runs the
   same `run` as the desktop's `main`.

**`SDL_main` is in the iOS crate, not the app's**: a `no_mangle` symbol in an upstream rlib need not
reach a `staticlib` that never references it, and Xcode then reports `_SDL_main` undefined. Every
export catches its own panic, since a panic across `extern "C"` aborts the process with nothing
logged. `tests/header_matches.rs` keeps the hand-written `pm_machine.h` and `src/ffi.rs` agreeing.

## Where things are kept

`directories` has no iOS answer of its own: it gives a macOS path outside the container. So the
folders come from `main.m`:

| What | Where |
|---|---|
| `settings.json`, `codes/home-network.json`, `song-lists.json` (Recent and the favorites), the downloaded Colombo bank | `Library/Application Support/PianoMachine` |
| packages | `Documents/packages`, shown in the Files app (`UIFileSharingEnabled`) |
| song views | `Documents/Views` |
| the font | `PianoMachine.app/assets/fonts/DejaVuSans.ttf`, in the bundle |
| the sample songs | `PianoMachine.app/assets/samples/sample-songs.pmpkg`, in the bundle; copied to `packages` when asked for |

**`soundfonts` is left out of the device's backup** (`NSURLIsExcludedFromBackupKey`, set by `main.m`
at each start, before the bank is there): the bank is some 240 MB, and it can be downloaded again.

**The font is bundled**: `pm-ui` finds the desktop's by path, and iOS keeps its own at paths it
does not document. `assets.sh` fetches DejaVu Sans 2.37, the face KaraokeMachine's iPad app carries,
checks the archive and the file by SHA-256, caches it in `~/.cache/pianomachine`, and stages it with
its license. `project.yml` adds the `assets` folder as a folder reference, so Xcode copies it whole
beside the executable. In the simulator the CJK fallbacks are found too, since the simulator reads
the Mac's `/System/Library/Fonts`; on a device they are not (not yet checked).

**The General MIDI bank needs no staging**: `pm-bank` compiles it into the app. The Colombo download
goes into Application Support and starts at the first start, as on the desktop; Settings offers it
again while it is missing. Settings has no Choose… for a bank file on a device, as SDL has no file
dialog there.

**The app pauses on `SDL_EVENT_WILL_ENTER_BACKGROUND`**, and the main loop turns SDL's screen saver
off as Settings' **Keep the screen on** chooses (`App::screen_on`: never, while a song plays, or
always); on iOS that is `idleTimerDisabled`.

## The build

- **SDL3 and SDL3_ttf build from source for `aarch64-apple-ios` and `-sim` with no patch**, as
  KaraokeMachine found, and so does every other crate the app links, `midir`'s CoreMIDI backend
  included. Nothing needed a change to build (2026-12-02).
- **SDL must be 3.4.18 or later for iOS 27** (`sdl3` 0.23, `sdl3-sys` 0.7, SDL 3.4.22 since
  2026-12-06). Before it, `UIKit_ComputeViewFrame` sized the view from `statusBarOrientation`,
  which iOS 27 no longer answers: raising the on-screen keyboard in landscape shrank the view to a
  portrait-wide strip until the app restarted (libsdl-org/SDL#16355). Until SDL was raised,
  PianoMachine Pocket, the iPhone app then, held the orientation it was in while text input was
  on (`SDL_ORIENTATIONS` and `setNeedsUpdateOfSupportedInterfaceOrientations`); that workaround
  is gone, so the phone turns while typing again.
- **`DEVELOPER_DIR` and `CMAKE_POLICY_VERSION_MINIMUM` are set by the script**: `xcode-select` often
  points at the Command Line Tools, which have no iOS SDK, and CMake 4 refuses the FreeType inside
  SDL3_ttf without the second.
- **`IPHONEOS_DEPLOYMENT_TARGET` must match `project.yml`'s 15.0**, or the link fails inside Xcode.
- **The bundle's version is Cargo.toml's, with no copy in `project.yml`**: `build.sh` exports
  `PM_VERSION` and xcodegen expands `${PM_VERSION}` into `CFBundleShortVersionString`, then the
  built app is checked to say the same. A copy written by hand fell behind at two releases, 0.9.0 and
  0.10.0, each found only when the release's iOS job failed (2026-12-03).
- **The build number is made from the version too** (`PM_BUILD`, `major * 10000 + minor * 100 +
  patch`, as Android's `versionCode`): App Store Connect refuses a number it has had for a version.
- **The icon has no alpha channel** (`pm_display::icon::square_rgba`), and `build.sh` refuses one that
  has: App Store Connect refuses it too, but only after the upload.
- **`PrivacyInfo.xcprivacy`** says that the app collects nothing, and why it calls the functions that
  Apple asks a reason for. `nm -u` on the built app lists them.
- **The App Store page** (texts, pictures and suggested answers) is in
  [`ports/machine/ios/app-store/`](../../ports/machine/ios/app-store/README.md).
- **The release is built on GitHub's `xcode-27` image** (2027-01-01), since from April 2027 the App
  Store takes only apps built with Xcode 27.
- **The xcframework holds the two archives as two `-library` arguments**, never one fat archive,
  since both are arm64.
- **The frameworks are asked of rustc** (`--print native-static-libs`) and listed in
  `OTHER_LDFLAGS`: SDL's, `AVFAudio` (cpal), `CoreMIDI` (midir) and `-liconv`. `CoreBluetooth` is no
  longer in rustc's answer (next point); it stays listed for the Bluetooth MIDI pairing.
- **SDL is built without its camera and HIDAPI parts** (2027-01-01), in `pm-display`'s `Cargo.toml`.
  App Store Connect refuses an app whose code can reach the camera without an
  `NSCameraUsageDescription` (error 90683), even when nothing calls that code, and Apple's validation
  before the upload does not find it. The app on iOS never opens the camera: the system's Camera app
  reads the QR codes. HIDAPI on iOS is only the Steam Controller over Bluetooth. `build.sh` fails
  when the compiled app names `AVCaptureDevice` and `Info.plist` has no such text. On a computer SDL
  keeps its camera part, which **Scan a QR code** uses.
- **`build.sh` compiles the app, unsigned**, because generating a project is not compiling it.
  `install.sh` builds again, signed with the development team in `project.yml`
  (`-allowProvisioningUpdates` makes the profile the first time), and installs with `devicectl`.
- **A debug static library is about 350 MB**; the release one is far smaller and is what goes on a
  device.

## The home network

**No mDNS** (2026-12-15): raw multicast needs `com.apple.developer.networking.multicast`, which
Apple grants only after a review, and without it the packets are dropped without a word. So
`pm-api`'s `discover/ios.rs` says `MULTICAST` false: the app neither announces itself nor browses.
The remote's list finds the other apps by its sweep of the network's addresses, and an app on an
iPad listening on the home network is found by theirs, through `GET /api/v1/discover` ([the
remote's notes](remote.md#finding-the-app)). `project.yml` gives `NSLocalNetworkUsageDescription`,
the words of the prompt iOS shows before the app first reaches another device on the network.
Neither is tried on a device yet.

## What the screen needed

- **A tap is a left click already**: SDL makes a mouse event from each touch, so the song list, the
  song frame, the side panels, the Parts panel and the seek bar work by touch unchanged.
- **A drag scrolls** (`touch.rs`, in the shared crate): a press SDL made from a touch (`which` is
  `SDL_TOUCH_MOUSEID`) waits, except on the seek bar. Moved ten points it scrolls an open list
  a line per line moved, and the song list and the open panel a pixel per pixel; lifted before that
  it is the click it would have been. A panel once moved a wheel's step at a time too (24 points
  in Pocket, a line of text in the app, 72 pixels and more on a phone), so a quick drag jumped
  along behind the finger and read as lag, playing or not (2026-12-07). A mouse press still clicks at once. Let go while it still moves, a drag flings
  (`touch::Fling`): `Press` keeps the finger's speed, smoothed over its last moves, and the app
  steps the fling once a frame, scrolling what the finger scrolled until the speed falls under
  20 points a second; it keeps 13.5% of its speed a second, near iOS's own. A new press stops it.
- **Only the finger moves its own press** (`Press::moved` takes the motion's `which`): SDL also
  reports other pointers while a finger is down, with ids of their own: a mouse resting on the
  window (Windows sends its place, with `which` 0, in the middle of a touch), a trackpad's hover on
  an iPad (`SDL_GLOBAL_MOUSE_ID`), a pencil's (`SDL_PEN_MOUSEID`). Taken for the finger, a pointer
  ten points away made the tap a drag, which clicks nothing, so the tap was lost. Reproduced on
  Windows by injecting touches with the cursor resting elsewhere on the window (2026-12-06); the
  likely cause of a tap on Parts lost once in the iPad simulator, not confirmed there.
- **A touch by the top or bottom edge waits, and never scrolls** (`touch::in_system_edge`): it may
  be the system's swipe, so moved it clicks nothing, but lifted where it came down it taps. Ignored
  outright (2026-12-13 to 12-14), it took about 20 points off the foot of Play and Pause on an
  iPad, whose whole layout runs to the window's edges under the home indicator's inset.
- **An iPad on a cable reports phantom fingers**: while a real finger is down, short touches of 8 to
  25 ms at the same height and another x, under other finger ids (an iPad 6th generation on iOS
  17.7, logged on 2026-12-14: 114 finger downs for 53 taps). SDL's touch mouse follows the first
  finger down, so a phantom down first (at the same instant) took the tap to its own x, which was
  "speed down opened Parts": the stage there picks a part. And a phantom's `FINGER_CANCELED`
  dropped the real finger's press, so the tap did nothing. So the app turns SDL's touch mouse off
  (`SDL_TOUCH_MOUSE_EVENTS`) and makes its own from the fingers (`touch::Fingers`): a finger leads
  only once it has stayed 40 ms, and only its own cancel ends the press. SDL's touch mouse also let
  go of a cancelled finger before the cancel; the app's sends no let go then.
- **A finger lifted lights nothing** (`touch::Hover`): SDL leaves the
  mouse where the finger lifted, so the button last tapped stayed lit as if hovered, and a lit
  Pin or Timelines no longer said whether it was on. The pointer is where the mouse last moved,
  or where a finger is while it is down, so a press still lights what it is on; a left button
  let go by `SDL_TOUCH_MOUSEID` takes it away, as the mouse leaving the window does. A mouse
  plugged into an iPad has an id of its own, and still lights what it rests on.
- **Install shows the system's document picker**, which SDL has none of on iOS: `main.m` hands
  `pm_show_package_picker` down through `pm_machine_set_package_picker`, and the song list offers
  Install only once it has (`ioscfg::has_package_picker`). It presents
  `UIDocumentPickerViewController` on the `.pmpkg` type, as a copy, several at once, queued on the
  main queue as the pairing sheet is. Each file chosen goes to `pm_machine_open_package`, which
  queues it in `opened::open_package`; the main loop drains the queue each frame into
  `App::add_package`, the same as a drop. The picker's delegate is kept alive as the picker's
  associated object, since the picker holds it weakly. `UniformTypeIdentifiers` is linked for
  `UTType`. Not yet tried on a device (2026-12-05).
- **The empty song list points to the Files app**, where packages are copied in, on a device
  (`ON_SCREEN_KEYBOARD`); a computer says to click Install or drop a file, and names no folder.
- **A tap on the title goes back to the song list**, behind a ‹, as Esc does.
- **Text input is on only while typing is wanted** (`App::wants_text`, `ON_SCREEN_KEYBOARD`), since
  on a device it raises the on-screen keyboard: the search box once tapped
  (`BrowserHit::Search`), a lane's name, a view's name.
- **The window is borderless on a device**, which is what makes SDL's UIKit view controller hide
  the status bar over the title.
- **The battery is read from SDL** (`SDL_GetPowerInfo`, in `pm_display::battery`, which has no
  safe wrapper in `sdl3` 0.23), every 30 seconds (`BATTERY_EVERY`), on a device only
  (`SHOWS_BATTERY`). iOS gives the level in 5% steps. **Never in the simulator**
  (`target_env = "sim"`): it has no battery (the level is unknown, so nothing shows), and it
  ignores `UIDevice.batteryMonitoringEnabled = YES`. SDL turns monitoring on at each read
  (`src/power/uikit/SDL_syspower.m:65` in SDL 3.4.22) and, three seconds later from the frame's
  swap, asserts it is still on before turning it off (`:40`); in a debug build that raised a modal
  "Assertion Failed" alert some seconds after launch, and again after each 30-second read once
  dismissed with Ignore, which swallowed every touch while up. SDL removed both assertions in that
  file on `main` and `release-3.4.x` on 2026-12-07 (libsdl-org/SDL#16913), after 3.4.22, the
  newest release then. Once SDL is raised past it the alert can no longer come; the simulator can
  keep skipping the read, since it has no battery to show either way.
- **The renderer is OpenGL ES, not Metal** (`SDL_RENDER_DRIVER`, set in `run` on iOS). Profiled
  on the iPad with Instruments, about 70% of the main thread was in SDL's Metal renderer, which
  makes a new buffer (a call into the kernel) each time a frame goes from shapes to text or back:
  hundreds of times a frame, a note and its name, a key and its name. It dropped about two frames
  a second and the falling notes jumped; on OpenGL ES the frame rate holds at sixty. Apple
  deprecates OpenGL ES but still ships it. The stage now draws its notes and keys before their names
  (see [the display notes](display.md)), but the panels still mix shapes and text. **Metal tried
  again after that (2026-12-05) is still worse**: the frame rate held at sixty and the notes fell
  evenly, but with one song and the Parts panel open `SDL_RenderPresent` took about twice
  OpenGL ES's samples (170 a second against 80) and the main thread about half as many again (300
  against 190), and the Parts list scrolled unevenly. What is left is each panel's buttons drawing
  their shape and then their words, every string its own texture, a new buffer each time on Metal.
  The panels have since drawn their shapes before their words too (2026-12-05), which took
  `SDL_RenderPresent` from about 86 samples a second to about 63 on OpenGL ES; Metal has not been
  measured since.
  `SDL_RENDER_DRIVER=metal` in the environment (`devicectl device process launch -e`) tries it
  with no new build.
- **The song's time on screen** waits for the audio's first report after Play (half a second on
  the iPad) and is read once per frame, at its start; see the app's `Clock` in
  [the audio notes](audio.md). `RUST_LOG=info,pianomachine::frames=debug` logs how evenly frames
  come every five seconds, and `pianomachine::clock=trace` the clock for two seconds after Play.
  `devicectl device process launch --console -e '{"RUST_LOG": ...}'` streams the log to the Mac.
- **Where the power goes** (Instruments' Time Profiler, the iPad (6th generation), a song
  playing, 2026-12-05): about 15–20% of a core, nearly all the main thread; the audio thread is
  about 3%. Half the main thread is `SDL_RenderPresent` running the OpenGL ES driver, much of it
  switching between shapes and text; most of the rest is drawing. A new triangle buffer for each
  button and picture was a tenth of it: `pm-ui`'s `shapes::kept_vertices` keeps one. Instruments loses the iPad
  after about a second each recording (`--all-processes` still records that second), and wants a
  `devicectl` call just before it to see the iPad at all; `atos` with the app's load address
  (in the trace's `binary` element) names the app's frames.
  Drawing the stage's names after its shapes (2026-12-05) took the driver's part down by about a
  third and the main thread by about a tenth, measured on one song with the Parts panel open. A
  single second's samples vary by a fifth with what the song plays, so compare builds over several
  recordings of the same scene.
- **Landscape only on an iPad, portrait and both landscapes on an iPhone**: `SDL_ORIENTATIONS`,
  which the app sets from the screen's shorter side (`pm-machine-core`'s
  `window::orientations_for`: under 600 points is a phone's), and the `Info.plist`'s lists
  (`UISupportedInterfaceOrientations` and its `~ipad`), since SDL overrules them when it makes
  the window.
- **A file opened in the app arrives as a drop event carrying a `file://` URL**, percent-encoded;
  `opened::dropped_path` turns it into the path.
- **A `pianomachine://` link arrives the same way**: the app's `Info.plist` claims the scheme
  (`CFBundleURLTypes` in `project.yml`), and SDL's scene delegate sends any URL it is opened with,
  at launch or later, as a drop event with the URL's text. The app tries `SongList::take_link`
  before treating a drop as a file, so a QR code's link
  ([`pm-machine-core::share`](../decisions/interface.md#a-favorites-folder-or-a-songs-views-go-to-another-device-by-qr-code))
  is received and never opened as a path. **Not yet run on an
  iPad** (2026-12-09): the codes are read back by a real decoder (`rqrr`) in the tests, and the
  drop path is SDL 3.4.22's as read in its source.

## On the iPhone

**The one target is for both families** (`TARGETED_DEVICE_FAMILY` `"1,2"`, on the target, since
XcodeGen writes `"1,2"` into every iOS application target and that overrides a project-level
setting). On an iPhone the window is small enough that the app lays itself out compact. Until
2026-12-12 the iPhone had PianoMachine Pocket instead, a second target (`PianoMachinePocket`,
`com.rrgmc.pianomachine.pocket`) over an archive of its own, `pm-pocket-ios`; the app took its
layout over and the target went. What the iPhone needed, found for Pocket, is the app's now:

- **`UILaunchScreen`, empty**: without a launch screen iOS runs an iPhone app letterboxed at an old
  phone's size.
- **The package type is exported**, as one app can: it declares the type for Open in and for the
  document picker's `UTType`. (Pocket imported it, since two apps exporting one identifier is a
  conflict.)
- **Songs come in as on the iPad.** SDL 3.4's file dialog has no UIKit backend: its CMake build
  takes `src/dialog/dummy` on iOS, whose every call answers "unsupported". So `SONG_FILE_DIALOG`
  leaves Open file and Folder out on a device; Install shows `main.m`'s document picker; the Files
  app shows `Documents` (`UIFileSharingEnabled`, `LSSupportsOpeningDocumentsInPlace`), packages
  going into `Documents/packages`; and Open in reaches the app as a drop event.
- **The song list and the compact layout keep the safe area clear**: the song list is laid out in
  the window less the safe area and drawn there through SDL's viewport (`App::songs_rect`), and the
  compact layout lays out in that room too. The whole layout's song screen does not, which an iPad
  without a notch has not needed.
- **The on-screen keyboard leaves the search in view**: the song list gives SDL the search field as
  the text input area (`SDL_SetTextInputArea`) before the keyboard rises, and SDL's UIKit view
  controller moves the view up when the keyboard would cover it (`updateKeyboard`).
- **Sound, MIDI, the bank and the screen kept on are the iPad's**: `main.m` sets the audio session
  to playback; midir's CoreMIDI backend reaches a USB MIDI keyboard, and the Sound panel's
  Bluetooth MIDI row (from `ioscfg::has_bluetooth_pairing`) shows `main.m`'s pairing sheet; Colombo
  downloads into Application Support when the person asks for it.

**Not yet run on an iPhone, nor in its simulator, as one app** (2026-12-12): Pocket ran in the
iPhone 17 simulator (see [Checked](#checked)); the app's compact layout has been seen on the desktop
at an iPhone's size and on an Android phone.

## Checked

**In the iPad Air 11-inch (M4) simulator, iOS 27.0, debug build (2026-12-02)**: the app starts in
about two seconds, finds the container's folders, loads the bundled font, opens CoreAudio at
48 kHz, lists CoreMIDI's ports (none), downloads Colombo on the first start and loads it on the next,
lists a package copied into `Documents/packages`, opens a song by a tap, and plays it by a tap on the
play button, the notes falling. The search box raises the keyboard on a tap, and typing filters the
list.

**On an iPad (6th generation, A10), release build (2026-12-02)**: a song plays with clean sound.
A USB MIDI piano works for MIDI in and out. Scrolling has small, regular slowdowns
([the plan](../plans/ipad.md#2-on-the-ipad-itself) has what was found). After the text cache, the
clock and OpenGL ES (2026-12-02): sixty frames a second while a song plays, Colombo loaded.

**Pocket, the iPhone app then, in the iPhone 17 simulator, iOS 27, debug build (2026-12-06)**: it builds and links with
no change, starts full screen, and keeps the safe area in portrait and both landscapes. Install,
the Files app and Open in (a package and a MIDI file) work; Colombo downloads on the first start
and from the panel; the search keyboard leaves the search in view, with the orientation then held
while typing (since SDL 3.4.22 it is not, which has not yet been run in the simulator). Xcode 27
has no Simulator app: Device Hub shows the simulator and turns it (Controls, Rotate Left and Right),
and AXe (`brew install cameroncooke/axe/axe`) taps and types into it without the Mac's mouse.
**The iPad app in the iPad Air 11-inch (M4) simulator** the same day still lists, opens and plays
a song; in a debug build SDL then asserted in `SDL_UIKit_UpdateBatteryMonitoring`, until the
simulator stopped reading the battery (see the battery above).
