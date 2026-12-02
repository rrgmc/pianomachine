# The iPad app

The whole app on an iPad, made usable by touch
([the decision](../decisions/foundations.md#the-ipad-port-runs-the-whole-app-and-starts-now)). What
is built so far is in [`architecture/ios.md`](../architecture/ios.md); what a port involves was
surveyed in [the mobile research](../research/mobile-port.md). Anything here that every mobile
platform needs goes in the shared app crate, so Android adds only a shell.

## 1. The shell (done, 2026-12-02)

`pm-machine-ios`, the Xcode project, `main.m`, the container's folders, the bundled font, the audio
session, `task build:ios` and `task install:ios`. Touch works as the left button. Text input only
when typing is wanted; no status bar; landscape. Checked in the simulator.

## 2. On the iPad itself

- Install on the iPad (6th generation, iPadOS 17) with `task install:ios`, and play a song.
- A piano over USB MIDI: the keys light the screen, and the song plays through the piano.
- Audio latency and the synthesizer's load with Colombo on an A10 chip; whether Colombo's 237 MB is
  too much memory for a 2 GB iPad.
- Which fonts draw CJK and Thai words on a device, where the Mac's fonts are not there.

## 3. Touch for the whole screen

The research's list (`The screen on a tablet`), each item in the shared crate:

- **A second action on a box**: a long press opens a small menu with what the right and middle
  buttons do (the parts boxes, the Roll box, Play all, a part's name).
- **Stepping back through a choice** (a right-click today on Settings lines and Roll chords): a long
  press, or the choice as a short list.
- **Drag to scroll with a fling** in the song list, the parts list and every open list, where the
  mouse wheel scrolls today.
- **A back button in the title row** for Esc (song to list), and Android's BACK mapped to it later.
- **A layout scale with touch-sized targets** (44 points): the paddings in `pm-display` are pixels
  today; then the control strip's fit at iPad width, and what moves into Settings or behind "More".
- **The words**: no keys hints or "H: keys" on a touch screen, no "drop a file"; the empty song list
  says to copy packages into PianoMachine's folder in the Files app rather than naming a path.

## 4. Settings and device behavior

- Settings lines for what is still only a flag: the bank, MIDI thru, MIDI thin, MIDI in's channels.
- **Ask before the Colombo download** on a device (237 MB), rather than starting it on the first run.
- **Keep the screen on while a song plays**, and pause when the app leaves the screen.
- **Song views' folders**: SDL's folder dialog may do nothing on iOS (to check); a fixed
  `Documents/Views` works already, and import and export would go through the document picker.

## 5. Bluetooth MIDI

Pairing through Apple's `CABTMIDICentralViewController`, shown by the shell; once paired the port
appears in CoreMIDI and the MIDI lists as any other.

## 6. Distribution

How the app reaches someone other than its developer: an unsigned `.ipa` as KaraokeMachine's, or
TestFlight and the App Store. A decision of its own.
