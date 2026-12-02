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

Done by [the layout redesign](../decisions/interface.md#one-layout-for-the-mouse-and-for-touch)
(2026-12-02), which replaced the screen this section was fitting to touch: one layout for the mouse and for touch, with roles in place of the parts boxes'
mouse buttons, panels in place of the control strip, and a layout scale with 44-point targets.
Already done here, and kept by it: drag to scroll in every list (`touch.rs`) and the back button
behind a ‹ on the title (Android's BACK to be mapped to it later).

## 4. Settings and device behavior

- **Choosing a sound bank file** is still only a flag; the Settings panel shows the bank and the
  Colombo download, and MIDI thru, thin and MIDI in's channels.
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
