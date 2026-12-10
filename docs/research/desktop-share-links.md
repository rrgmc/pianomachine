# Receiving share links on Windows and macOS

> A research note: findings, not commitments. See [`README.md`](README.md).

A favorites folder or a song's views can be shown as a QR code holding a `pianomachine://f/…` or
`pianomachine://v/…` link ([the decision](../decisions/interface.md#a-favorites-folder-or-a-songs-views-go-to-another-device-by-qr-code),
`pm-machine-core/src/share.rs`). Only the iPhone and iPad app receives one: iOS's camera reads the
code, offers to open the link in the app that claims the scheme, and SDL hands the link over as a
drop event, which `SongList::take_link` and `App::receive_views` take. This note weighs how the
desktop app on Windows and macOS could receive one too.

Each point says whether it was **read in code** (ours, SDL 3.4.22's or the `sdl3` 0.23 crate's),
**read in docs** (sources at the end), **measured** (on Windows 11 with a Logitech C920 webcam,
through the spike `task qr-camera`), or **inferred**. Nothing here was tried on a Mac.

## What a link must reach

- **Read in code**: everything after the link is shared. `share::read_link` takes the text,
  `take_link` receives a folder and gives back a song's views for `receive_views`; both only add or
  replace, and say what changed. A desktop route only has to get the link's text to that call.
- **Inferred**: so every route below is a way to get one string into the app, and the routes can be
  added one at a time behind one function (call it `receive_link`), which the drop event, a paste
  and the command line all call.

## The ways in

### 1. Paste the link: Ctrl+V, Cmd+V on a Mac

- **Read in code**: the `sdl3` crate wraps the clipboard (`ClipboardUtil::clipboard_text`), so this
  is a key and a call to `receive_link`, on any screen that has no text field taking the paste.
- **Inferred**: it needs a link to paste, which the person gets by copying it somewhere: from a
  phone's camera (iOS's code banner offers Copy), sent to themself in a chat, or carried by
  Universal Clipboard from an iPhone or iPad to a Mac. The showing side has no "Copy link" today;
  adding one beside the code would make this route work without any camera at all.
- **Cost**: small, on every desktop platform at once, Linux included. No permission, no packaging.

### 2. Claim the scheme, so a clicked or scanned link opens the app

**macOS.**

- **Read in code**: SDL's Cocoa backend already registers for the "get URL" Apple event
  (`handleURLEvent:withReplyEvent:` in `SDL_cocoaevents.m`) when it is the application delegate,
  as it is here, and sends the URL as a drop: the very event iOS uses. So the app's drop handler
  takes it unchanged.
- **Read in code**: what is missing is the claim: `tools/platform/macos/Info.plist` declares
  `.pmpkg` but no `CFBundleURLTypes`. Adding one with the `pianomachine` scheme is the whole
  change on a Mac. LaunchServices sends the event to the running app, so there is never a second
  copy.
- **Open, as for `.pmpkg`**: whether the event that *launches* the app arrives after SDL installs
  its delegate; the plist's own comment leaves the same question for a double-clicked package.

**Windows.**

- **Read in code**: `pm-register` writes `HKEY_CURRENT_USER\Software\Classes` for `--register`,
  which the installer runs and a portable copy can run by hand. A URL scheme is the same shape as a
  file type: a `pianomachine` key with an empty `URL Protocol` value and a
  `shell\open\command` of `"<exe>" "%1"`. `--unregister` removes it.
- **Read in code**: the link then arrives as the command line, where the app today takes a song to
  open. **A second copy of the app starts** when one is already running; nothing forwards to it.
  Received in that second copy, a folder lands in the favorites file the running app shares
  (`take_link` reloads the lists first, since the app and Pocket share them) and views land on
  disk, but the running app does not see them until it reloads, and the person now has two windows.
- **Inferred**: the second copy should hand the link to the running one and quit. The loopback API
  (`pm-api`, on by default at port 7370) is already the way in: a route taking a link, which the
  second copy tries before opening a window, and which falls back to receiving itself when nothing
  answers (`--no-api`, or another port). This is the largest piece of the Windows work.

**What opens the link, once it is claimed.**

- **Read in docs**: Windows 11's Camera app has a Barcode mode that reads QR codes and shows a
  code's link to select. **Not checked**: whether it offers a link of a scheme other than
  `http(s)`; if it does, a webcam already reads the codes with nothing of ours. To try on a real
  machine before counting on it.
- **Read in docs**: macOS has no camera app that reads QR codes.
- **Inferred**: a link opened anywhere else also works: clicked in a chat or a mail, or typed in
  Run (Win+R) or a browser's address bar.

### 3. Scan with the webcam, in the app

- **Read in code**: SDL 3 has a camera API (Media Foundation on Windows, AVFoundation on macOS,
  V4L2 and PipeWire on Linux), and `sdl3-sys` declares all of it (`SDL_GetCameras`,
  `SDL_OpenCamera`, `SDL_AcquireCameraFrame`). **The `sdl3` crate only starts the subsystem**
  (`Sdl::camera`): no safe wrapper for a camera or a frame, so this means writing one over the
  raw calls. SDL reports the permission answer as `SDL_EVENT_CAMERA_DEVICE_APPROVED` or `…_DENIED`.
- **Read in docs**: macOS needs `NSCameraUsageDescription` in `Info.plist`, or the app is ended when
  it opens the camera; the person is asked once. Windows asks nothing per app for a desktop
  program, but Settings' camera privacy page can turn desktop apps' access off, which SDL reports
  as a denial.
- **Measured**: SDL's camera works. `task qr-camera` (the spike,
  `pm-machine-core/examples/qr_camera.rs`) opens the C920 through Media Foundation at 1920×1080
  and 30 fps, asking SDL for XRGB8888, which SDL converts to from the camera's NV12, YUY2 or MJPG;
  the first frame comes 0.2 s after opening, and the window shows the picture as a streaming
  texture. Its larger sizes (2304×1536) come at 2 fps only, so the largest size is not the best.
- **Measured: the decoder matters more than the camera.** `rqrr`, already a dev-dependency for
  `share`'s tests, misses often: drawn into 1080p frames with a 3×3 blur, at four placements a
  quarter pixel apart (`task qr-camera -- --bench`), it reads a version-9 code only at 6 pixels a
  module and the version-30 and 40 codes at no size. `rxing`, ZXing's Rust port, reads every test
  code at 3 pixels a module and all but one placement of the version-40 code at 2.5, in 3 to 5 ms a
  1080p frame against `rqrr`'s 12 to 20 ms. quirc's other port, `quircs`, sat in between. `rxing`
  with only `qrcode`, `decoders` and `encoding_rs` pulls in about 35 crates.

  | Test code | QR version | `rxing` reads from | `rqrr` |
  |---|---|---|---|
  | Folder of 5 songs | 4 | 2.5 px a module | 4 px, half the time |
  | Folder of 20 songs | 9 | 2.5 px | 6 px |
  | Folder of 100 songs | 20 | 2.5 px | 6 px, half the time |
  | Folder of 350 songs | 40 | 3 px | never |
- **Measured, with real codes**: a folder of 20 songs, one of 100, and a song's three views, each
  shown full-screen on a phone held to the C920, read at once, each in about 5 ms. The folder of
  350 songs did not: fitted to a phone's screen its modules are the smallest, and the webcam
  cannot resolve them. A tablet's or a laptop's larger screen may; not tried.
- **Inferred**: a fixed-focus laptop webcam at 720p will do worse than the C920, which focuses
  itself and gives 1080p. Small folders and views are the common case and read easily; a very
  large folder may need a large screen, and the code can say so beside itself.
- **Cost**: the largest of the three, though smaller than feared: a small safe wrapper over SDL's
  camera calls (the spike's is about a hundred lines), `rxing` as a dependency, a "Scan a QR
  code…" line in the favorites and Views lists, a panel showing the camera with its words in the
  catalogs, the permission's answers, the worker thread, and the plist key. It only helps someone
  with a webcam.

### Ready-made decoders in the systems

- **Read in docs**: Windows has a camera barcode scanner in
  `Windows.Devices.PointOfService.BarcodeScanner`: a camera paired with a software decoder that
  ships with Windows 10 1803 and later. It is a WinRT API documented for packaged (UWP) apps,
  claimed for exclusive use, with a webcam capability; whether a plain desktop program may use it
  is not documented. It would be Windows-only code replacing a portable decoder we already have.
- **Read in docs**: macOS has `AVCaptureMetadataOutput`, which reads QR codes from a capture
  session, but only from macOS 13, and the app supports 11; Vision's barcode request and Core
  Image's QR detector read a still image, which is what `rxing` does in every platform.
- **Inferred**: none of them removes the work of opening a camera and showing its picture, which
  is most of option 3. They would only swap a portable decoder for one per platform. The ready-made thing
  that does save work is the Windows Camera app reading the code itself, which needs only option 2.

## Recommendation

**Built** (2026-12-09): option 3, as below; see
[the decision](../decisions/interface.md#a-favorites-folder-or-a-songs-views-go-to-another-device-by-qr-code).
The spike `task qr-camera` the measurements came from was removed once the app scanned; commit 335c68a holds it,
with its decoder bench.

1. **Build the in-app scanner (option 3) with SDL's camera and `rxing`.** The first draft of this
   note put options 1 and 2 first; the person found the Windows half of option 2 too complicated
   and asked to try the camera instead. Measured on Windows,
   it reads the codes the app draws at once, up to folders of 100 songs from a phone's screen. It
   is the only route that needs nothing but the computer's own webcam, on Windows and on a Mac
   alike, and keeps everything inside the app: no installer, no registry, no second copy.
2. **Read a received link through one function**, the one the iOS drop already reaches
   (`SongList::take_link`, then `App::receive_views` for views), so the scanner adds nothing to
   what receiving does: it only adds or replaces, and says what changed.
3. **Try it on a Mac** before it ships there: the camera permission's first-run dialog, and
   whether SDL's AVFoundation backend gives frames as the Windows one does.
4. **Leave options 1 and 2 for later**: paste is cheap and could come with a "Copy link" line on
   the showing side; claiming the scheme on Windows needs the second-copy hand-over, which is the
   part judged too complicated.

If this goes ahead, the decision's line "The app on an iPhone or an iPad receives them" changes, in
the same change, to name the desktop and how.

## Sources

- SDL 3.4.22, `src/video/cocoa/SDL_cocoaevents.m` (`handleURLEvent:withReplyEvent:`), and
  `src/camera/` (the backends).
- `sdl3` 0.23.0, `src/sdl3/sdl.rs` (`camera`) and `src/sdl3/clipboard.rs`; `sdl3-sys` 0.7.4,
  `src/generated/camera.rs`.
- Microsoft, [How to use the Windows Camera app](https://support.microsoft.com/en-us/windows/ea40b69f-be6a-840e-9c8c-1fd6eea97c22)
  (Barcode mode).
- Microsoft, [Camera barcode scanner](https://learn.microsoft.com/en-us/windows/uwp/devices-sensors/pos-camerabarcode)
  and [`BarcodeScanner` class](https://learn.microsoft.com/en-us/uwp/api/windows.devices.pointofservice.barcodescanner).
- Raymond Chen, [What are the requirements for the built-in Windows 10 camera-based barcode
  scanner?](https://devblogs.microsoft.com/oldnewthing/20201130-00/?p=104495)
- [`rxing`](https://github.com/rxing-core/rxing), ZXing's Rust port, 0.9.4; [`rqrr`](https://github.com/WanzenBug/rqrr)
  0.10.1 and [`quircs`](https://github.com/dignifiedquire/quircs) 0.10.3, ports of quirc.
- Apple, [`AVCaptureMetadataOutput`](https://developer.apple.com/documentation/avfoundation/avcapturemetadataoutput)
  (macOS 13.0 and later).
- MacPaw, [How to scan a QR code on a Mac](https://macpaw.com/how-to/scan-qr-code-on-macbook) (no
  built-in camera reader).
