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

- **It starts**: `SDL_main` reached, the container's folders, the font, the first frame; it fills
  the screen rather than running letterboxed (`UILaunchScreen`).
- **The safe area** around the Dynamic Island and the home indicator, in portrait and both
  landscapes, on the song list, All and the lanes, and the turn between them.
- **Sound** through the audio session.
- **The on-screen keyboard over the search**, in landscape especially, where SDL moves the view.
- **Colombo's download** on the first start, and **Install, the Files app and Open in**.
- **The iPad app unchanged** in the iPad simulator, since the iOS project now holds two targets.

## On a Mac's desktop, by hand

Pocket has been drawn in screenshots and run from the command line, never used with the mouse:
opening a song from the list by a click, dragging the seek bar, the menu, the Parts dialog and the
panels; on macOS and on Linux too, where the release checks only start it and draw a frame.

## On an iPhone

- **Touch**: taps, drags and flings on the song list, the menu, the Parts dialog and the panels.
- **Sound with the ringer switch off**.
- **A keyboard over USB MIDI**, and **Bluetooth MIDI** paired from the Sound panel's sheet.
- **The screen kept on while playing**, and allowed to sleep when paused.
- **The frame rate on a phone**, and a song played along with in both orientations.

## A MIDI keyboard, on any platform

A part played from a keyboard on the lanes screen has not been tried: the MIDI input was built
(`--features midi`) and held keys were drawn with `--held`, but nothing was read from a real port.
