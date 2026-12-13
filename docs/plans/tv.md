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

Done on 2026-12-13: the page at `/admin/` (`pm-api`'s `page` and `words`), a script over
documented routes only: the song list (`GET /songs`, `POST /songs/open`, the favorites folders'
routes), the bottom bar, Practice, View and Settings drawn from their descriptions, and the song's
views (save, put back, rename, delete), live over the event channel. Tried on a computer from a
browser at the home network's address beside the app; see [the API
notes](../architecture/api.md#the-admin-page). The page from a phone beside the remote is in the
checks below.

### 4. The Stage on the page

Done on 2026-12-13: the Stage as boxes above the songs (each lane where the app stands it, dragged
onto another's edge or middle, its dividers dragged, the shapes, All parts as the lanes in order),
and the Lanes and Parts tabs (a lane's I play, Solo, Hide, settings, name, letter and removal, New
lane; a part's lane, Mute, Solo and color, the grouping, the chord part and Reset), over the
documented `/stage`, `/lanes` and `/parts` routes and the `stage` event; tried on a computer with
two pages and the app's window. See [the API notes](../architecture/api.md#the-stage-the-lanes-and-the-parts).
The page from a phone beside the remote is in the checks below.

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

Done on 2026-12-13: game mode asked for by the shell (`MainActivity.askForGameMode`), and
the picture's delay made up by Settings' **Note timing** set below zero (`display.note_timing_ms`,
the API's `note-timing`; for a day a separate **Notes earlier** in View, merged into it), tried on
a computer and on a Google TV Streamer; see [the
decision](../decisions/interface.md#a-television-shows-the-tablets-layout-larger-and-asks-for-its-game-mode)
and [the Android notes](../architecture/android.md#on-a-television). Measuring the delay is in the
checks below.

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
- **The picture's delay**, by eye and ear, on a television over HDMI with a song played on the
  piano over MIDI: whether the television switches to its game mode when the app starts (its
  picture mode, or its own latency readout), the **Note timing** below zero that makes the notes
  meet the keys with game mode and without it (a different picture mode on the television), and
  that with the sound through the television instead 0 keeps sound and notes together. The values found go
  into the guide as a starting point.
- **The page from a phone** while the remote is in use: both at once, each change shown on the
  other.

## Not in this plan

- **The piano as a remote**: whether an arranger keyboard's Start/Stop (MIDI Start/Stop) or a
  footswitch can play and pause. Checked against the keyboard's manual first, as research.
- **Discovery** (mDNS) of an app on the network, until a tool looks for one.
- **Notes on the page**: the page never draws them, by the decision.
