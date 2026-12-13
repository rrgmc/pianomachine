# One app: the full app's compact mode, then Pocket goes

PianoMachine becomes one app again: on a small screen it lays itself out as Pocket does, and
Pocket, as a program of its own, is removed once that compact mode does what it does
([the decision](../decisions/foundations.md#one-app-laid-out-for-the-screen-it-is-on-pocket-becomes-the-full-apps-compact-mode),
[every song opening as it was left](../decisions/parts.md#every-song-opens-as-it-was-left-and-views-keep-setups-by-name),
weighed in [the research note](../research/pocket-or-one-app.md)).

**Done when** the full app on a phone-sized window and on the phone does everything Pocket does,
`pm-pocket` and its iOS and Android libraries are gone, and a person who had Pocket finds their
settings and each song's lanes in the full app. Then this plan is deleted, and what it found moves
to the architecture notes.

## Ground rules

- **Pocket keeps working until the last milestone.** Each milestone is a pull request of its own
  that leaves both programs building, released and usable; nothing of Pocket is removed before the
  full app's compact mode replaces it.
- **Chosen by the screen, never a switch.** The compact mode follows the window's size (and on a
  device, the screen's), with the threshold measured, not guessed: the point where the title row's
  five panels and three lanes stop fitting. A window dragged across it changes mode while a song
  plays, keeping the song, the lanes and the time.
- **Checked on the desktop in phone-sized windows first** (`--phone portrait`, `--phone landscape`,
  as Pocket was), in both orientations, then on the phone.

## 1. Every song opens as it was left

*Built 2026-12-12: `views::last` in the full app, Pocket's reader moved to
`pm_machine_core::pocket_lanes`; see [the views' note](../architecture/app.md#each-songs-last-setup).*

In the full app, before any layout work, since it is wanted on every screen.

- The last setup of each song (lanes, layout, each part's lane and switches, colors, drum tracks)
  kept by the song's hash on the device, written when it changes, read when the song opens; a
  file of the views' v3 form without a name, in a folder beside the views.
- *Reset* starts from the curated parts as now; picking a named view puts it back as now.
- Pocket's `pocket-lanes/<song id>.json` (version 2) read once into it, matched by the song as
  Pocket matches it today.
- Guide, the views' architecture note, a changelog fragment.

## 2. The compact layout

*Built 2026-12-12: `pm_machine_core::compact::Fit`, the compact `SongFrame` and the menu moved to
`pm_display::menu`; see [the app's note](../architecture/app.md#the-compact-layout) and
[the decision](../decisions/interface.md#the-compact-layout-keeps-pockets-menu-and-sheets).
**Left for later**: Pocket's input paths still have their own wiring (only the menu is shared), and
the compact layout has not been tried on the phone.*

- **The mode**: a `Compact` state in `pm-machine-core` decided from the window's size, with the
  threshold measured in phone-sized and tablet-sized windows; `--phone` gains the full app.
- **The title row becomes Pocket's folding menu**, and each panel (Lanes, Parts, Practice, View,
  Settings) a sheet over the notes, as Pocket's Lanes dialog is (`LanesLayout::sheet`); the other
  panels gain a sheet layout beside their side-panel one. What a sheet leaves out on a phone is
  settled panel by panel, against what Pocket's menu shows today; record it in the interface
  decisions.
- **Three lanes, shapes only**: `Lanes::with_max(3)` and the Shapes list in place of Arrange and
  the dividers; a setup of more lanes, from a larger screen, shows its first three by letter and
  keeps the rest.
- **Portrait**: the layout `turned()` in portrait, as Pocket's Stage; All parts as one lane, the
  grid off.
- Pocket's input paths that now have a twin in the full app move into it, so each control is wired
  once; `pm-pocket` calls the shared code until milestone 4.

## 3. One settings file

*Built 2026-12-12: the View sheet's Lyrics at and the compact frame's strip at the foot,
`Settings::read_taking_pocket` marked by `pocket_read`; see [the app's
note](../architecture/app.md#the-compact-layout) and
[the decision](../decisions/interface.md#the-full-app-keeps-the-compact-layouts-choices-and-takes-pockets-settings-in-once).
The window stays one rect, not one a layout.*

- The compact mode's own choices (the lyrics position, the window) become keys of `settings.json`.
- `pocket-settings.json` read once into it, where the full app has no value of its own.

## 4. The devices, and Pocket removed

- **iOS**: the full app's bundle (`com.rrgmc.pianomachine`) for the iPhone and the iPad, turning
  to portrait on a phone; the `PianoMachinePocket` target and `pm-pocket-ios` removed.
- **Android**: the full app's application (`com.rrgmc.pianomachine`) for phones and tablets,
  portrait on a phone; the Pocket flavor and `pm-pocket-android` removed. Pocket installed on a
  phone is a different application: the full app reads its settings and lanes only where both
  live in one container (the desktops); on a device, say in the release notes that Pocket can be
  uninstalled, and check what Android's backup offers before deciding more.
- **The desktops**: `pianomachine-pocket` and its console twin leave every installer; a person's
  `pocket-settings.json` and `pocket-lanes/` are read once (milestones 1 and 3) and left in place.
- `pm-pocket` removed with its catalog keys, the guide's Pocket section (folded into a section on
  small screens), the Pocket decisions marked replaced where not already, the README and the site
  saying one app, `task screenshots`' Pocket picture redrawn from the full app in the README's own
  pull request.
- [The Pocket plan](pocket.md)'s checks that are still open carry over to the full app on the
  phone, and that plan is deleted.

## Not in this plan

- A switch to choose the compact mode on a large screen.
- More than three lanes on a phone, or Arrange by touch on one.
