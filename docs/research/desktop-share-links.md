# Receiving share links on Windows and macOS

> A research note: findings, not commitments. See [`README.md`](README.md).

A favorites folder or a song's views can be shown as a QR code holding a `pianomachine://f/…` or
`pianomachine://v/…` link ([the decision](../decisions/interface.md#a-favorites-folder-or-a-songs-views-go-to-another-device-by-qr-code),
`pm-machine-core/src/share.rs`). Only the iPhone and iPad app receives one: iOS's camera reads the
code, offers to open the link in the app that claims the scheme, and SDL hands the link over as a
drop event, which `SongList::take_link` and `App::receive_views` take. This note weighs how the
desktop app on Windows and macOS could receive one too.

Each point says whether it was **read in code** (ours, SDL 3.4.22's or the `sdl3` 0.23 crate's),
**read in docs** (sources at the end), or **inferred**. Nothing here was tried on a Mac or with a
webcam.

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
- **Read in code**: `rqrr` is already a dev-dependency (the tests read back the codes they draw),
  and takes a grayscale image, which a camera frame converted to luma is. Decoding would run on a
  thread of its own, a frame every so often, never in the audio callback's way.
- **Read in docs**: macOS needs `NSCameraUsageDescription` in `Info.plist`, or the app is ended when
  it opens the camera; the person is asked once. Windows asks nothing per app for a desktop
  program, but Settings' camera privacy page can turn desktop apps' access off, which SDL reports
  as a denial.
- **Inferred, and the main risk**: a laptop webcam has fixed focus and 720p. QR codes are at error
  level L. A folder of 100 songs (under 2,000 digits) is a version-20 code, 97 modules across,
  and a full one of about 350 songs is version 40, 177 modules; at about three pixels a module,
  version 20 needs the code to fill a third of the frame, in focus, which a fixed-focus webcam
  does at its focus distance or not at all; version 40 is unlikely. A song's views and small
  folders (version 10 or less) should read well. To measure with a webcam before deciding.
- **Cost**: the largest by far: the FFI wrapper, a "Scan a QR code…" line in the favorites and
  Views lists, a panel showing the camera with its words in the catalogs, the permission's
  answers, the worker thread, and the plist key. It only helps someone with a webcam.

### Ready-made decoders in the systems

- **Read in docs**: Windows has a camera barcode scanner in
  `Windows.Devices.PointOfService.BarcodeScanner`: a camera paired with a software decoder that
  ships with Windows 10 1803 and later. It is a WinRT API documented for packaged (UWP) apps,
  claimed for exclusive use, with a webcam capability; whether a plain desktop program may use it
  is not documented. It would be Windows-only code replacing a portable decoder we already have.
- **Read in docs**: macOS has `AVCaptureMetadataOutput`, which reads QR codes from a capture
  session, but only from macOS 13, and the app supports 11; Vision's barcode request and Core
  Image's QR detector read a still image, which is what `rqrr` already does in every platform.
- **Inferred**: none of them removes the work of opening a camera and showing its picture, which
  is most of option 3. They would only swap `rqrr` for a decoder per platform. The ready-made thing
  that does save work is the Windows Camera app reading the code itself, which needs only option 2.

## Recommendation

1. **Build options 1 and 2 together, first**: one `receive_link` behind a paste, the drop event and
   the command line; the scheme in `Info.plist` and in `pm-register`; and a second copy on Windows
   handing its link to the running app through the API. Small, no permissions, and it covers
   a link from any source, including the Windows Camera app if it opens our scheme.
2. **Check the Windows Camera app** with the scheme registered, before deciding on option 3. If it
   opens the link, a Windows webcam already works, and a Mac is left to paste.
3. **Leave the in-app scanner (option 3) until a webcam is measured** reading the codes the app
   draws. It is the only route that works on a Mac with nothing but its webcam, but it is the most
   work, adds a camera permission, and may fail on exactly the large folders it is for.
4. **Consider a "Copy link" line** beside the code on the showing side, in a change of its own:
   it makes option 1 useful between two computers, and on a Mac with an iPhone or iPad.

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
- Apple, [`AVCaptureMetadataOutput`](https://developer.apple.com/documentation/avfoundation/avcapturemetadataoutput)
  (macOS 13.0 and later).
- MacPaw, [How to scan a QR code on a Mac](https://macpaw.com/how-to/scan-qr-code-on-macbook) (no
  built-in camera reader).
