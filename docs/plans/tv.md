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

Done on 2026-12-13: armv7 beside arm64 in the one APK, the manifest and banner, `SDL_IsTV` as
`pm_machine_core::tv::is_tv` and `--tv`, and the app run on a Google TV Streamer. What it found is
in [the Android notes](../architecture/android.md#on-a-television); what only a real remote
settles is in the checks below.

### 2. The API on the home network

Built and tried on a computer (2026-12-13): the listening choice, the code and its card, the
first routes, the live channel and Practice and View described; see [the API
notes](../architecture/api.md). The card on a television's song list came with milestone 5.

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

Done on 2026-12-13: the television's scale (`pm_machine_core::tv::scale`), the song screen's keys
and highlight with Practice and Views (`pianomachine`'s `remote` module,
`pm_display::highlight`), the song list's highlight over the search and the filters, **From a
phone** and the empty list's card, BACK one level at a time, and hints with no keys; tried on a
Google TV Streamer with `adb` keys. What it found is in [the Android
notes](../architecture/android.md#on-a-television) and [the
decision](../decisions/interface.md#on-a-television-the-remote-plays-the-song-and-reaches-practice-and-the-views);
what only a real remote settles is in the checks below.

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
- **The remote on the song screen and the song list**: OK, the arrows and BACK pressed on the
  remote itself, a long press of OK pressing once, and the television's keyboard and its voice
  raised from the search with the remote.
- **The API from the network on a television**: it starts on the home network
  (`pm_machine_core::tv::is_tv()`), and a route answers another device that gives the code.
- **The page from a phone** while the remote is in use: both at once, each change shown on the
  other.

## Not in this plan

- **The piano as a remote**: whether an arranger keyboard's Start/Stop (MIDI Start/Stop) or a
  footswitch can play and pause. Checked against the keyboard's manual first, as research.
- **Discovery** (mDNS) of an app on the network, until a tool looks for one.
- **Notes on the page**: the page never draws them, by the decision.
