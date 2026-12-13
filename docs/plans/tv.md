# PianoMachine on Google TV

The app on a Google TV Streamer or a Chromecast with Google TV, used with the television's remote
alone ([the decision](../decisions/foundations.md#google-tv-is-a-device-the-same-app-driven-by-its-remote)),
and the API on the home network that brings it songs, favorites and views
([the decision](../decisions/interface.md#the-app-has-an-api-on-the-home-network-on-every-platform)).
How the remote drives it is [its own entry](../decisions/interface.md#on-a-television-the-remotes-arrows-play-the-song-and-up-reaches-the-controls),
and so is [the layout](../decisions/interface.md#a-television-shows-the-tablets-layout-larger-and-asks-for-its-game-mode).

Most of it is a copy. KaraokeMachine runs on both devices from the same stack, and its notes say
what a real remote taught it: `docs/architecture/android.md` (the armv7 link, the remote as a
keyboard, BACK as Esc), `docs/decisions/interface.md` (the number pad, the media keys) and
`docs/plans/native-interface.md` (D-pad focus in panels). `sm-ui` already has its focus
(`Layer::move_focus`, the theme's `focus` color), and `pm-display` draws with `sm-ui`'s widgets.
Every copy is listed in [`from-karaokemachine.md`](../architecture/from-karaokemachine.md) in the
change that makes it.

**Done when**, with the remote alone on a Google TV device: a package is sent to it from a phone's
browser, a song is found and opened, played, paused, rewound and looped, a part is put on a lane
and muted, and the song's views are sent back to a computer. Then this plan is deleted, and what it
found moves to [the Android notes](../architecture/android.md), [the API
notes](../architecture/api.md) and the decisions.

## Milestones

Milestone 4 touches `pm-api` and a page, and the others the shell and the screen, so it can go
beside them. Each milestone updates [the guide](../GUIDE.md) for what a person would notice.

### 1. The shell on a television

- **32-bit ARM** (`armv7-linux-androideabi`) beside arm64 in the one APK, with KaraokeMachine's
  `LIBC_N` version-node fix for the `cdylib`'s link. **Measure the APK's size**: the 31 MB bank is
  `include_bytes!` in the library, so a second library carries it again. If that is too much, the
  bank moves to an asset both read; decide on the number.
- **The manifest**: `android.software.leanback` and `android.hardware.touchscreen` not required,
  the leanback launcher's category, and a banner (KaraokeMachine's manifest shows all three).
- **Telling a television apart**: `SDL_IsTV`, read once at the start, beside the phone/tablet
  test in `pm-machine-core`; nothing counts touch devices.
- **On the device**: the app starts from the home row, plays a package pushed with `adb` (a test
  convenience, not how songs arrive), and BACK arrives as Esc and does not end it. Log which key
  OK arrives as.

### 2. The layout and the remote on the song screen

- **The scale**: the tablet layout, landscape, at a scale that makes the window about 1,280×720
  points on a 1080p or 4K television; never compact.
- **The song screen's keys** on a television: OK plays or pauses, Left/Right seek, Up shows the
  highlight; Up/Down never transpose there, Enter never works the parts cursor.
- **The highlight** over the bottom bar and the title row with `sm-ui`'s focus; OK presses, Down
  past the bottom bar hides it; larger steps on the seek bar. A tab's panel takes the highlight
  until it closes, then gives it back to the tab. A mouse or a touch hides it.
- **BACK, one level at a time**: a list or panel, the highlight, the song, the search, then behind
  the other apps.
- **The hints** name no keyboard keys on a television.
- Tried first on a computer with the arrows, Enter and Esc, in a window at the television's scale
  (a run option, as `--phone` is), then with the remote.

### 3. The song list, and the parts and lanes, by remote

- **The song list**: Up from the first row to the filters and search; OK on the search raises the
  television's keyboard (`SDL_StartTextInput`; KaraokeMachine's plan lists this as unproven on a
  television, so it is the first thing to try); Right on a row to its **⋯** menu; a column of
  letters down the edge.
- **The Lanes panel's part rows**: buttons for on a lane, mute, solo and the next lane, each
  reachable by the highlight.
- **Placing a lane without dragging**: Arrange has no remote form. Decide between the compact
  layout's Shape list brought to the television and moving a lane with the arrows while Arrange
  is on; record the choice in the decisions.
- **Every panel reachable**: Practice (speed, loop, transpose, metronome), View and Settings, each
  control pressed with OK; a choice of values opens its list as now.

### 4. The API on the home network

On every platform, built and tried on a computer first.

- **Listening**: *Playing from outside* becomes off, this device only, or the home network; on a
  television it starts on the home network. Port 7370 as now. Trial runs use this checkout's
  hundred and bind the loopback unless the network is what is being tried.
- **The code**: six digits made at the first start, kept in the settings, shown with the address
  and its QR code (`sm-qr`) in Settings and on a television's empty song list. The page asks for
  it once in each browser; every request from the network needs it, none from this device does.
- **The routes**, `km-api`'s paths where it has the route: packages and MIDI/KAR files in (through
  the same path as an opened package); favorites out (the exported file) and in (adding only, the
  folder chosen on the page); the open song's views out and in (replacing views of the same name);
  what the page shows (name, version, packages, folders, the open song). The Builder's ▶ keeps
  working.
- **The page**: Songs, Favorites and This song's views, in the app's language, from
  `songmachine-lib`'s web crates. Its words are catalog keys, as the Builder's are.
- **On the television**: a package sent from a phone's browser lands in the song list; favorites
  and a song's views go to a computer and come back.

### 5. The picture's delay

- **Game mode**: `setPreferMinimalPostProcessing` on the activity's window, Android 11 and up.
- **Notes drawn earlier**: a setting in milliseconds, 0 at first, on every platform; the falling
  notes, the lit keys and the lanes move by it, and the sound does not.
- **Measured** on a television with a song played on the piano over MIDI: the delay with and
  without game mode, and the setting that makes notes meet the keys.

## Checks on a television

Only a real remote settles these; an emulator does not.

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

## Not in this plan

- **The piano as a remote**: whether an arranger keyboard's Start/Stop (MIDI Start/Stop) or a
  footswitch can play and pause. Checked against the keyboard's manual first, as research.
- **Discovery** (mDNS) of an app on the network, until a tool looks for one.
