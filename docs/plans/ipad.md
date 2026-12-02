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

Installed on the iPad (6th generation) with `task install:ios` on 2026-12-02. Found:

- **Sound**: clean, with no crackles or lag.
- **A piano over USB MIDI**: MIDI in and out both work.
- **The screen stutters a little**: scrolling has small, regular slowdowns. The likely cause was
  that `Text::draw` rendered and uploaded a new texture for every string on every frame, which
  KaraokeMachine measured as the larger cost on its appliance. `Text` now keeps the textures, as
  KaraokeMachine's `TextCache` does; to check again on the iPad.
- **The title ran under the MIDI status**, which is long on a narrow screen with a port missing.
  The title is now cut short with an ellipsis.
- **No way back to the song list without Esc**: a tap on the title now goes back, behind a ‹.
- **Lists did not scroll by dragging**: a drag now scrolls them.
- **The falling notes jumped a little, constantly**, still with the text cache. Measured with a
  frame log: the song's time wandered up to 7 ms a frame, since it was read after the events and
  steered hard toward the audio's uneven reports; and about two frames a second were dropped,
  which a profile put in SDL's Metal renderer. Fixed by reading the time at each frame's start,
  steering at most 1 ms a frame, and OpenGL ES on iOS. Smoother on the iPad.
- **The notes jumped up and down for the first half second**: the audio sent no report for half a
  second after Play, and the clock ran ahead and snapped back. It now waits for the first report.
- **Too small to touch, and no right or middle click**: both as expected, and both are section 3.

Still to check:

- Colombo's 237 MB loads and plays on the iPad; its memory use over a long session is not
  measured.
- Which fonts draw CJK and Thai words on a device, where the Mac's fonts are not there.

## 3. Touch for the whole screen

The research's list (`The screen on a tablet`), each item in the shared crate:

- **A second action on a box**: a long press opens a small menu with what the right and middle
  buttons do (the parts boxes, the Roll box, Play all, a part's name).
- **Stepping back through a choice** (a right-click today on Settings lines and Roll chords): a long
  press, or the choice as a short list.
- **Drag to scroll** in the song list, the parts list and every open list: done, a line for every
  line the finger moves (`touch.rs`). A fling, which keeps scrolling after the finger lifts, is
  still to do.
- **A back button in the title row** for Esc (song to list): a tap on the title, behind a ‹,
  done; Android's BACK mapped to it later.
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
