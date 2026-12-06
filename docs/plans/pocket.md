# PianoMachine Pocket

A second, simpler app for playing along: the song list, the whole song in one lane, and one or two
lanes of chosen parts, on phones and on the desktops, the iPhone first
([the decision](../decisions/foundations.md#pianomachine-pocket-is-a-second-app-for-playing-along),
[its screens](../decisions/interface.md#pockets-screens-the-song-list-all-and-the-lanes)). What a
phone's screen holds was worked out in [the phone research](../research/phone.md). The names of
crates and executables were settled in milestone 1: the crate `crates/machine/pm-pocket` (library
`pm_pocket`), the executables `pianomachine-pocket` and `pianomachine-pocket-console`, the window
title "PianoMachine Pocket", the settings file `pocket-settings.json`.

Each milestone is built and checked on the desktop first, in a phone-sized window in both
orientations; the iPhone comes once the screens work there.

## 1. A shared machine, and Pocket's first window

- **Split what both apps need out of `crates/machine/pianomachine`.** Its `lib.rs` (about 11,000
  lines) holds the loop as well as what Pocket shares: settings, the bank and its download, audio,
  MIDI, opening packages and loose files, Recent and Favorites, the language, the mobile run loop.
  Move those into a crate both apps use, and leave the full app's screens where they are. The full
  app must behave the same after the split: `task check`, and the screenshots drawn again with no
  change. **Done** (2026-12-06): the crate is `crates/machine/pm-machine-core`; what it holds, and
  what is still in `pianomachine`, is in [the app's notes](../architecture/app.md#what-lives-where-pianomachine-and-pm-machine-core).
- **Pocket's crate and executable** (`crates/machine/pm-pocket`, `pianomachine-pocket`), with its
  own icon (`task icon`) and window title, and two executables on Windows as [every program with a
  window](../decisions/foundations.md#two-executables-on-windows).
- **The song list**, `pm-display`'s browser as it is, laid out for a phone's width: one column in
  portrait, more where they fit.
- **Phone-sized windows on the desktop**: a window size and the touch sizes chosen at run time
  rather than only by `ON_SCREEN_KEYBOARD`, for `--screenshot` too (the research note's first
  step), so every later screen is checked in a picture at an iPhone's size in both orientations.

**Done** (2026-12-06). The song list itself moved into `pm-machine-core` (`SongList`), with the
window's start and a frame's save, so both apps run the same one; Pocket's loop shows one `Screen`
at a time (the song list, and All as a placeholder until milestone 2). `--window`, `--touch` and
`--phone` choose the size and touch sizes in both apps
([the decision](../decisions/interface.md#a-windows-size-and-touch-sizes-can-be-chosen-for-a-run)),
`task run:pocket` and `task screenshot:pocket` run and draw Pocket, and Pocket keeps its own
settings over the app's data folder
([the decision](../decisions/interface.md#pocket-keeps-its-own-settings-and-shares-the-songs-and-banks)).
Under 600 points wide the song list's title row shows pictures alone and its margins narrow. How
it is built is in [the app's notes](../architecture/app.md#pocket-pm-pocket).

## 2. All

- **A song opens in All**: one lane with every pitched part, part colors, auto-fit's keys, the
  whole song heard. It is `pm-display`'s every lane (Show every part) with the grid off, so it is
  reused rather than drawn anew.
- **Under it**: the bar (play, the time, the seek bar), a small lyrics strip of one line, the drums'
  row of pads.
- **The folding menu** at the left, with Songs and All to begin with; folded, it leaves the screen
  to the notes.
- **Portrait and landscape**, the layout taken from the window's shape; the safe area kept clear
  (no code reads it today: `SDL_GetWindowSafeArea`), tried with a fake inset on the desktop.
- **Measure, then decide**: the range All needs over the corpus (white keys per section with
  auto-fit), to check the 12-point estimate for portrait; how a dense arrangement reads in about 200
  points of height, and whether the lookahead should follow the stage's height.

Done when songs from the corpus open in All and play in both orientations, with screenshots of
each.

**Done** (2026-12-06). A song opens in All through `pm_machine_core::prepared` (moved out of the
full app, which makes its `Loaded` from it) and plays through the shared bank and audio pieces;
the bar is the full app's (`pm_display::Bar`); the menu (Songs, All) is at the bar's left end;
the layout takes the window's shape and keeps the safe area, read with `SDL_GetWindowSafeArea` or
faked with `--safe-area`/`--phone`. Measured over the corpus, decided: the lookahead follows the
stage's height on Pocket (about 2.3 s in landscape, 3 s in portrait), and portrait's narrow keys
(11 points a white key at the median) are kept
([the decisions](../decisions/interface.md#pockets-all-the-lane-over-the-pads-the-lyrics-and-the-bar-the-menu-at-the-bars-end),
[the numbers](../architecture/app.md#all-measured)).

## 3. The lanes

- **The lanes screen**: one empty lane at first; one or two lanes, side by side in landscape and
  stacked in portrait; the small lyrics strip when wanted.
- **The Parts dialog**: each part goes in lane 1, lane 2 or no lane; a part in a lane has the switch
  that mutes it for the player to play; a part in no lane can be turned off.
- **Each song's lanes remembered on the device**, and opened with next time. Where it is kept, and
  what happens when a package's parts change, is decided here.
- **The rest of the menu**: Parts, Speed and loop, Transpose, Metronome and count-in, MIDI and
  sound, as the full app's panels' controls, sized for a phone.

Done when a part can be played from the lanes screen with a MIDI keyboard on the desktop, in both
orientations.

**Done** (2026-12-06). The lanes are `pm_pocket::lanes` over `pm-display`'s screen, the Parts
dialog `pm_pocket::parts`, and the menu's four panels `pm_display::Sheet`, the full app's own rows
laid out one panel at a time with a finger's targets
([the decision](../decisions/interface.md#pockets-lanes-the-parts-dialog-a-panel-at-a-time-each-songs-lanes-kept-on-the-device)).
Each song's lanes are kept in `pocket-lanes/<song id>.json` beside Pocket's settings, matched to
the parts by name and program. What Pocket needed of the full app moved into the shared crates
rather than being copied: the bank's changes (`pm_machine_core::bank::Banks`), which parts sound
(`audio::set_mutes`), the practice options and the parts' switches on the command line
(`Practice::option`, `pm_machine_core::args`), and the panels' pieces in `pm-display`. Checked
with `--features midi` built, held keys (`--held`) lighting the lanes in screenshots, and live runs
on the built-in sound; not yet with a keyboard plugged in, nor by touch on a device.

## 4. The iPhone

- **A second iOS target** beside the iPad app: its own bundle identifier, name and icon, the iPhone
  (`TARGETED_DEVICE_FAMILY` `"1"`), portrait and landscape, built from Pocket's crate with
  `ports/machine/ios`'s shell, and `task build:ios` and `task install:ios` for it.
- **Open file and Folder**: try SDL's file dialog on iOS; if it does nothing, songs come in through
  the Files app and Open in, as on the iPad.
- **On an iPhone**: the safe area around the Dynamic Island and the home indicator, sound, a
  keyboard over USB MIDI and Bluetooth MIDI, the screen kept on while playing, the on-screen
  keyboard over the search, and the bank's download.

Done when Pocket is installed on an iPhone and a song is played along with in both orientations.

**Written, not yet run on an iPhone** (2026-12-06). There is no Mac where it was written, so the
only build is the release workflow's dry run on a macOS runner, which compiles both apps and packs
both `.ipa` files; how it is built is in [the iOS notes](../architecture/ios.md#pocket-on-the-iphone).
What is in place: the `PianoMachinePocket` target over `pm-pocket-ios`
([the decision](../decisions/foundations.md#pocket-on-the-iphone-is-an-app-of-its-own-pm-pocket)),
`task build:ios:pocket` and `task install:ios:pocket`; songs through Install, the Files app and Open
in, since SDL's file dialog does nothing on iOS (its dummy backend), with Open file and Folder left
out as on the iPad; the song list inside the safe area; the search given to SDL as the text input
area; the screen kept on while a song plays, and the song paused when the app leaves the screen.
**Unverified**, every item needing an iPhone or its simulator:

- that it starts at all: `SDL_main` reached, the container's folders, the font, the first frame;
  and that it fills the screen rather than running letterboxed (`UILaunchScreen`);
- the safe area around the Dynamic Island and the home indicator, in portrait and both landscapes,
  on the song list, All and the lanes, and the turn between them;
- sound through the audio session, with the ringer switch off;
- a keyboard over USB MIDI, and Bluetooth MIDI paired from the Sound panel's sheet;
- the screen kept on while playing, and allowed to sleep when paused;
- the on-screen keyboard over the search, in landscape especially, where SDL moves the view;
- Colombo's download on the first start, and Install, the Files app and Open in on an iPhone;
- touch: taps, drags and flings on the song list, the menu, the Parts dialog and the panels;
- the frame rate on a phone, and a song played along with in both orientations, which is what
  finishes this milestone.

## 5. Releases

- **The desktops**: Pocket in every carrier as one more program
  ([one carrier holds every program](../decisions/distribution.md#one-carrier-holds-every-program)),
  a component of its own in the Windows and macOS installers, and in the `.deb`.
- **The iPhone**: an unsigned `.ipa` beside the iPad's, as
  [the iPad app](../decisions/distribution.md#the-ipad-app-is-released-as-an-unsigned-ipa).
- **CI**: Pocket's crate in the `changes` path rules, and the release workflow's `ios` job building
  both apps.
- **The README and the guide**: Pocket in the README's summary and install table, its screens
  in `docs/GUIDE.md`, and a screenshot drawn by `task screenshots`.

Done when a release carries Pocket on every platform; then this plan is deleted, and what it found
moves to the architecture notes and the decisions.

**The desktop half is done** (2026-12-06): `bin.sh` stages `pianomachine-pocket` (and its console
twin) with `midi`; it is a component of its own in the Windows setup program (its Start menu entry,
the icon from its executable) and the macOS package (`PianoMachine Pocket.app`, its `.icns` drawn
from its PNG, the `pianomachine-pocket` command), and in the `.deb`, the tarball and the portable
copies, with a desktop entry and icon on Linux (`--register`, which claims no type). `verify:deb`
and `verify:tarball` start it and have it draw a frame. The release workflow's desktop jobs run
those scripts and so carry it; `ci.yml`'s `changes` needed nothing, as `crates/machine/pm-pocket`
is code and runs the main jobs. The README, the guide (its own section), `docs/images/pocket.png`
and a changelog fragment announce it.

**The iPhone half is done too** (2026-12-06): the `ios` job builds both apps and packs
`pianomachine-pocket-<version>-ios-unsigned.ipa` beside the iPad's, which `release.sh` uploads and
lists, and the README's install table and the guide's Pocket section cover the iPhone.
