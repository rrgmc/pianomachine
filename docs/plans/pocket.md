# PianoMachine Pocket: what is left

A second, simpler app for playing along: the song list, the whole song in one lane, and one or two
lanes of chosen parts, on phones and on the desktops, the iPhone first
([the decision](../decisions/foundations.md#pianomachine-pocket-is-a-second-app-for-playing-along),
[its screens](../decisions/interface.md#pockets-screens-the-song-list-all-and-the-lanes)).

**Built** (2026-12-06), in five milestones: the shared crate `pm-machine-core` and Pocket's crate
`pm-pocket` ([the app's notes](../architecture/app.md#what-lives-where-pianomachine-and-pm-machine-core),
[Pocket](../architecture/app.md#pocket-pm-pocket)); the song list, All and the lanes, the Parts
dialog and the menu's panels, checked on the desktop in phone-sized windows in both orientations;
the iPhone target `PianoMachinePocket` ([the iOS notes](../architecture/ios.md#pocket-on-the-iphone));
and Pocket in every release carrier, the iPhone's unsigned `.ipa` included
([releases](../architecture/releases.md)). What was decided on the way is in the decisions, dated
2026-12-06.

What is left is checking it where it has not run yet. The iPhone app has only been compiled, by the
release workflow on a macOS runner. **Done when Pocket is installed on an iPhone and a song is
played along with in both orientations**; then this plan is deleted, and what the checks found
moves to the iOS notes.

## On a Mac, in the iOS simulator

**Checked** in the iPhone 17 simulator, iOS 27, debug build (2026-12-06); what it showed is in
[the iOS notes](../architecture/ios.md#checked). It starts full screen; the safe area holds in
portrait and both landscapes on the song list, All and the lanes, and through the turns; a song
plays (the clock runs, CoreAudio open; the simulator's sound was not listened to); the search's
keyboard leaves the search in view; Colombo downloads on the first start; Install, the Files app
and Open in work; the iPad app still lists, opens and plays a song in the iPad simulator. Two
faults were fixed on the way: the keyboard in landscape shrank the screen (SDL 3.4.14 on iOS 27,
fixed by raising SDL to 3.4.22, which is still to be run in the simulator), and Esc closed the app
on a device.

## On a Mac's desktop, by hand

Pocket has been drawn in screenshots and run from the command line, never used with the mouse:
opening a song from the list by a click, dragging the seek bar, the menu, the Parts dialog and the
panels; on macOS and on Linux too, where the release checks only start it and draw a frame.

## On an iPhone

- **Touch**: taps, drags and flings on the song list, the menu, the Parts dialog and the panels,
  by a finger rather than the simulator's pointer.
- **Sound heard**, through the audio session.
- **The CJK fallback fonts**, which the simulator finds in the Mac's own fonts.
- **Sound with the ringer switch off**.
- **A keyboard over USB MIDI**, and **Bluetooth MIDI** paired from the Sound panel's sheet.
- **The screen kept on while playing**, and allowed to sleep when paused.
- **The frame rate on a phone**, and a song played along with in both orientations.

## A MIDI keyboard, on any platform

A part played from a keyboard on the lanes screen has not been tried: the MIDI input was built
(`--features midi`) and held keys were drawn with `--held`, but nothing was read from a real port.
