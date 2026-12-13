# The app on a phone: what is left to check

PianoMachine on phones is built: one bundle on iOS and one application on Android, turning to
portrait on a phone and laid out compact there
([the decision](../decisions/foundations.md#one-app-on-every-device-the-screen-chooses-the-orientations-and-pocket-is-retired),
[the compact layout](../architecture/app.md#the-compact-layout)). It replaced PianoMachine Pocket,
the second app phones ran until 2026-12-12; what Pocket's plan, the Android plan and the one-app
plan built is in the architecture notes, and this plan holds what they left to check. Each check
was open for Pocket and carries over to the app.

**Done when** a song is played along with on an iPhone and on an Android phone in both
orientations, with sound, and a MIDI keyboard over USB lights the lanes on one of them. Then this
plan is deleted, and what the checks found moves to [the iOS notes](../architecture/ios.md) and
[the Android notes](../architecture/android.md).

## On an iPhone

The iPhone build has only been compiled, by the release workflow on a macOS runner; Pocket was
checked in the iPhone simulator ([the iOS notes](../architecture/ios.md#checked)), the app has not
run there.

- **In the simulator first**: the app starts on an iPhone in portrait, compact, and turns to both
  landscapes with the safe area kept; the iPad simulator still opens it whole and landscape only.
  SDL 3.4.22's fix for the keyboard in landscape is still to be seen there.
- **Touch**: taps, drags and flings on the song list, the menu, the Lanes sheet and the other
  sheets, by a finger rather than the simulator's pointer.
- **Sound heard**, through the audio session, and **with the ringer switch off**.
- **The CJK fallback fonts**, which the simulator finds in the Mac's own fonts.
- **A keyboard over USB MIDI**, and **Bluetooth MIDI** paired from the MIDI and sound sheet.
- **The screen kept on while playing**, and allowed to sleep when paused.
- **The frame rate on a phone**, and a song played along with in both orientations.

## On an Android phone

The app was installed release-signed over the old full app and checked in portrait on 2026-12-12:
it turned to portrait, laid itself out compact, and the song list, a song in All parts and the menu
worked ([the Android notes](../architecture/android.md#checked)).

- **Landscape**, both ways, and the camera's cutout through the turns (and the keyboard in
  landscape).
- **The sound and its latency** heard against the falling notes; a call and another app's music
  pausing the song.
- **How touch feels**: the Lanes sheet's cards and lists, a tap on All parts' notes showing one
  part family.
- **A USB MIDI keyboard** plugged in: the app offered, its ports listed, the lanes lit, the song on
  its sound. Bluetooth MIDI was checked with Pocket.
- **A release over a release**: the next release's APK installed over this one's, keeping the
  packages and settings.
- **Pocket beside it**: a phone that had PM Pocket keeps it, working, until it is uninstalled.

## On a computer, by hand

The compact layout has been drawn in screenshots and run in phone-sized windows, little used with
the mouse: opening a song from the list by a click, dragging the seek bar, the menu, the Lanes
sheet and the other sheets, on Windows, macOS and Linux.

## A MIDI keyboard, on any platform

A part played from a keyboard on a compact screen's lanes has not been tried: the MIDI input is
built (`--features midi`) and held keys are drawn with `--held`, but nothing has been read from a
real port in the compact layout.
