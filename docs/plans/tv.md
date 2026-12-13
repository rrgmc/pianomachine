# PianoMachine on Google TV

The app on a Google TV Streamer or a Chromecast with Google TV, played with the television's
remote ([the decision](../decisions/foundations.md#google-tv-is-a-device-the-same-app-played-with-its-remote)),
and set up from [the admin page](../decisions/interface.md#an-admin-page-on-the-home-network-sets-up-everything-but-the-notes)
on a phone, a tablet or a computer, over [the API on the home
network](../decisions/interface.md#the-app-has-an-api-on-the-home-network-on-every-platform).
What the remote does is [its own entry](../decisions/interface.md#on-a-television-the-remote-plays-the-song-and-reaches-practice-and-the-views),
and so is [the layout](../decisions/interface.md#a-television-shows-the-tablets-layout-larger-and-asks-for-its-game-mode).

Much of it is a copy. KaraokeMachine runs on both devices from the same stack, and its notes say
what a real remote taught it: `docs/architecture/android.md` (the armv7 link, the remote as a
keyboard, BACK as Esc), `docs/decisions/interface.md` (the number pad, the media keys) and
`docs/plans/native-interface.md` (D-pad focus in panels). Its API (`km-api`: the PIN, the upload
route, the pages) is the admin page's starting point. `sm-ui` already has its focus
(`Layer::move_focus`, the theme's `focus` color), and `pm-display` draws with `sm-ui`'s widgets.
Every copy is listed in [`from-karaokemachine.md`](../architecture/from-karaokemachine.md) in the
change that makes it.

**Done when**, on a Google TV device: a package is sent to it from a phone's browser; with the
remote alone a song is found and opened, played, paused, rewound and looped, its speed changed
and a saved view put back; from the phone's page a part is put on a lane, the lane moved and the
part muted, and the television shows each change at once; and the song's views are sent back to
a computer. Then this plan is deleted, and what it found moves to [the Android
notes](../architecture/android.md), [the API notes](../architecture/api.md) and the decisions.

## Milestones

Milestones 1 and 2 can go side by side: the first is the Android shell, the second `pm-api` and
the settings. Milestone 3 follows 2, and 4 follows 3; milestone 5 follows 1 and can go beside 3
and 4; milestone 6 follows 1. Each milestone updates [the guide](../GUIDE.md) for what a person
would notice.

### 1. The shell on a television

- **32-bit ARM** (`armv7-linux-androideabi`) beside arm64 in the one APK, with KaraokeMachine's
  `LIBC_N` version-node fix for the `cdylib`'s link, in the build scripts and the release
  workflow. **Measure the APK's size**: the 31 MB bank is `include_bytes!` in the library, so a
  second library carries it again. If that is too much, the bank moves to an asset both read;
  decide on the number.
- **The manifest**: `android.software.leanback` and `android.hardware.touchscreen` not required,
  the leanback launcher's category, and a banner (KaraokeMachine's manifest shows all three).
- **Telling a television apart**: `SDL_IsTV`, read once at the start, beside the phone/tablet
  test in `pm-machine-core`; nothing counts touch devices. A desktop run option, `--tv`, marks a
  run as a television, as `--phone` marks a phone.
- **On the device**: the app starts from the home row, plays a package pushed with `adb` (a test
  convenience, not how songs arrive), and BACK arrives as Esc and does not end it. Log which key
  OK arrives as. `adb shell input keyevent` stands in for the remote's keys and `adb exec-out
  screencap` for looking; a real remote settles what they cannot (see the checks below).

### 2. The API on the home network

On every platform, built and tried on a computer first.

- **Listening**: *Playing from outside* becomes off, this device only, or the home network; old
  settings read as before. On a television it starts on the home network. Port 7370 as now. Trial
  runs use this checkout's hundred and bind the loopback unless the network is what is being
  tried.
- **The code**: six digits made at the first start, kept in the settings, shown with the address
  and its QR code (`sm-qr`) in Settings, on a television's empty song list and behind the song
  list's button for it. Every request from the network needs it, none from this device does, and
  the Host/Origin checks stay for this device's callers, so the Builder's ▶ keeps working.
- **The first routes**, `km-api`'s paths where it has the route: packages and MIDI/KAR files in
  (through the same path as an opened package); favorites out (the exported file) and in (adding
  only, into a folder chosen); the open song's views out and in (replacing views of the same
  name); the app's name, version, packages, folders and the open song.
- **The live channel**: server-sent events carrying what changed in the app (the song opened,
  playing or paused, the time, a setting, a lane or a part), each with a version number, so a page
  that missed one asks for the whole state again. Changes come in as commands that the app applies
  on its own frame, as a key or a click would.
- **The panels described**: a route that gives each panel's description (sections, controls with
  their kind, value, range or choices, and their words in the app's language), made from the same
  code that draws the panel in the app, so the two cannot drift. Start with Practice and View;
  the rest come in milestone 3.

### 3. The admin page

- **The page**, served by the app with `songmachine-lib`'s web crates, in the app's language; its
  own words are catalog keys, as the Builder's are. It asks for the code once in each browser.
  Laid out as the app: title row, panels, bottom bar; at a phone's width the panels stack.
- **The song list**: search, the filters, favorites and their folders, starring, renaming and
  deleting; a tap opens the song on the app's screen. Packages and MIDI/KAR files dropped or
  picked on it go in.
- **The bottom bar**: Restart, Play/Pause, the time and the seek bar (live from the channel),
  Loop and the speed.
- **The panels drawn from their descriptions**: Practice, View and Settings, each control working
  the app live, and a change made in the app or with the remote showing on the page at once.
- **Favorites and views out and in**, as the first routes carry them.
- Tried on a computer with the page in a browser beside the app, then from a phone over the
  network.

### 4. The Stage on the page

- **The Stage as boxes**: each lane a box with its letter, name and what it shows; dragged to move
  and resized at its edges, as Arrange does; All parts as its lanes in order. No notes.
- **The Lanes and Parts panels**: a part's lane, mute, solo and color; a lane's I play, Solo, Hide
  and settings; adding and removing a lane; curated or by channel; the chord part.
- **The song's views**: save, put back, rename and delete.
- Tried as milestone 3 was, with two pages open at once to see the last change win.

### 5. The television's layout and its remote

- **The scale**: the tablet layout, landscape, at a scale that makes the window about 1,280×720
  points on a 1080p or 4K television; never compact. A Google TV Streamer reports a 1920×1080
  display at 320 dpi, which Android calls 960×540 dp, so the app's scale is its own, not the
  system's.
- **The song screen's keys** on a television: OK plays or pauses, Left/Right seek, Up shows the
  highlight; Up/Down never transpose there, Enter never works the parts cursor.
- **The highlight** with `sm-ui`'s focus: the bottom bar, then ‹ Songs, Practice and Views on the
  title row, the other tabs passed over; OK presses, Down past the bottom bar hides it; larger
  steps on the seek bar. Practice keeps the highlight until it closes, then gives it back to its
  tab. Views lists the song's views and OK puts one back. A mouse or a touch hides the highlight.
- **The song list**: Up from the first row to the filters and search; OK on the search raises the
  television's keyboard (`SDL_StartTextInput`; KaraokeMachine's plan lists this as unproven on a
  television, so it is the first thing to try). A button that shows the page's address, its QR
  code and the code.
- **BACK, one level at a time**: a list or panel, the highlight, the song, the search, then behind
  the other apps.
- **The hints** name no keyboard keys on a television.
- Tried first on a computer with the arrows, Enter and Esc, with `--tv` drawing the window at the
  television's scale, then on the television with `adb` keys, then with the remote.

### 6. The picture's delay

- **Game mode**: `setPreferMinimalPostProcessing` on the activity's window, Android 11 and up.
- **Notes drawn earlier**: a setting in milliseconds, 0 at first, on every platform; the falling
  notes, the lit keys and the lanes move by it, and the sound does not. It is in View, so the
  admin page sets it too.
- **Measured** on a television with a song played on the piano over MIDI: the delay with and
  without game mode, and the setting that makes notes meet the keys.

## Checks on a television

Only a real remote settles these; `adb` and an emulator do not.

- **Which keys the remote sends**, logged: OK, BACK, a long press of OK, and the media keys of
  another remote or a paired keyboard.
- **The screensaver** (Ambient mode) while a song is paused, and the screen kept on while one
  plays.
- **The sound** through HDMI, and a song played on the piano over MIDI.
- **A MIDI keyboard**: Bluetooth MIDI paired from Settings, and USB through a hub on the
  device's USB-C port.
- **Memory** on a 32-bit system with the bundled bank and a large package.
- **A keyboard and a mouse** paired with the television: the desktop's keys, the highlight hidden
  by the mouse.
- **The page from a phone** while the remote is in use: both at once, each change shown on the
  other.

## Not in this plan

- **The piano as a remote**: whether an arranger keyboard's Start/Stop (MIDI Start/Stop) or a
  footswitch can play and pause. Checked against the keyboard's manual first, as research.
- **Discovery** (mDNS) of an app on the network, until a tool looks for one.
- **Notes on the page**: the page never draws them, by the decision.
