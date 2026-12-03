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

Done (2026-12-02): the Colombo download asked for in a notice and in Settings, a bank file chosen
in Settings on a computer, the screen kept on only while a song plays, and a pause when the app
leaves the screen. Tried on the iPad the same day: the pause on going to the home screen, the
screen dimming while paused, and Settings' bank row (Colombo, no Choose…).

- **Still to check on the iPad**: the offer's Download and Not now, which shows only before Colombo
  is on the device (a fresh install, or the bank deleted).
- **A bank file on a device**: SDL has no file dialog there; a `.sf2` copied in through the Files
  app could be listed in Settings.
- **Song views' folders**: SDL's folder dialog may do nothing on iOS (to check); a fixed
  `Documents/Views` works already, and import and export would go through the document picker.

## 5. Bluetooth MIDI

Done (2026-12-02): Settings' Bluetooth MIDI row shows Apple's `CABTMIDICentralViewController` from
the shell; on the iPad the sheet opens and closes with Done. Still to check: a keyboard paired
there shows in the MIDI lists.

## 6. Distribution

Done (2026-12-02): every release carries `pianomachine-<version>-ios-unsigned.ipa`, which the
person installing it signs with their own Apple ID; see
[the decision](../decisions/distribution.md#the-ipad-app-is-released-as-an-unsigned-ipa). The
release workflow's `ios` job builds it on a macOS runner with no secret, and `task build:ios
IPA=1 RELEASE=1 DEVICE=1` packages the same file here. TestFlight and the App Store were turned
down with it.
