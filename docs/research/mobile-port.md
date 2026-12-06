# A mobile port: tablets first, phones after

> A research note: findings, not commitments. See [`README.md`](README.md).

What it would take to run PianoMachine on tablets (iPad as the target, Android tablets first) and,
later, on phones, and whether a simpler playing-only mode belongs there. It bears on
[Desktop first](../decisions/foundations.md#desktop-first), which a port would end.

Each point says whether it was **read** in this repository's code or in KaraokeMachine's and
TickTapDrum's notes, **measured** there on a device (by those projects, not by PianoMachine), or
**inferred**. Screen sizes are from memory and were not checked. Nothing was built or run for this
note (2026-12-02). It was first written that morning and brought up to date the same afternoon, after
the Settings list, song views, the two-row control strip and the new right- and middle-clicks landed.
[The iPad comes first](../decisions/foundations.md#the-ipad-is-the-first-device-android-after-it)
is now a decision, and so is [the port of the whole app](../decisions/foundations.md#the-ipad-port-runs-the-whole-app-and-starts-now),
which started with the shell ([the plan](../plans/ipad.md)); this note was not rewritten for it.

## The answer, short

- **The engine ports; the screen is the work.** KaraokeMachine has already put the same stack
  (Rust, SDL3 built from source, `cpal`, the `rustysynth` fork, `midir`) on Android phones,
  televisions and an iPad, and every crate PianoMachine would ship was among the ones that built
  with no change. What PianoMachine lacks is touch: its input is a keyboard and three mouse
  buttons, its options are command-line flags, and its sizes are desktop pixels.
- **A tablet in landscape is a small desktop window, so the desktop layout carries over.** An
  iPad is about 1,130 to 1,370 points wide, an Android tablet about 1,280 dp; the app's default
  window is 1,280×720. The layout needs touch, larger targets and a menu in place of the keys,
  not a new design.
- **A phone needs a different screen**, and a playing-only mode is the natural one. Its
  landscape height (about 390 to 430 points) cannot hold a title, the control strip, falling notes,
  the keyboard and a parts column.
- **The iPad is the first device, decided** (this note first said Android). Everything that
  matters to the person (touch, layout, settings, playing-only) is shared Rust code built and tried
  on the desktop, so the platform shell is the only part tied to a device. Android builds on Windows,
  but there is no Android tablet to try it on, only an emulator, which cannot show MIDI from a piano,
  audio latency or how touch feels; the iPad is the device the app is for, and its shell is mostly a
  copy of KaraokeMachine's, built on the Mac.

## What carries over from KaraokeMachine

**Read** in KaraokeMachine's `docs/architecture/android.md` and `ios.md`:

- **Every crate cross-compiled for `aarch64-linux-android` and `armv7-linux-androideabi`**, six of
  seven with no change; the fixes were build plumbing (Ninja for CMake, the NDK's toolchain file,
  API level 26 for AAudio, a version node for armv7), each a comment in its build script.
- **SDL is shared on Android and static on iOS**, and the split has to be declared in both the
  display crate and the app crate, since Cargo features add up.
- **`sdl3-sys` builds SDL3 and SDL3_ttf for `aarch64-apple-ios` with no patch.** The app is a
  static library with an Objective-C `main.m` that calls `SDL_RunApp`; the crate exporting
  `SDL_main` must be the one built as the static library.
- **Measured there: AAudio and CoreAudio play through `cpal`**, once two gaps were filled. On
  Android `cpal` reads the JavaVM and Activity from `ndk-context`, which nothing fills when SDL
  owns the activity; KaraokeMachine fills it from its own `JNI_OnLoad` and
  `SDL_GetAndroidActivity`. On iOS `cpal` sets no `AVAudioSession`, so the app must set the
  `playback` category itself or the ringer switch silences it.
- **Measured there: an iPad 6th generation ran it** (Metal, 2048×1536 at density 2.0, the 31 MB
  GeneralUser GS bank from the bundle), and a Galaxy S23 and a Google TV Streamer on Android.
- **Logs need a route** (`__android_log_write`), and **a panic needs a hook that logs**, or a
  device fails silently.
- **A tap arrives twice**, as a `FingerDown` and as a mouse event SDL synthesizes from it; the
  synthetic one carries a touch id and must be ignored.
- **Assets are not files on Android**: KaraokeMachine unpacks them on first run, through
  `SDL_IOFromFile`, against a manifest written last. iOS keeps them as a folder in the bundle.
- **A package arrives as a document**: `ACTION_VIEW`/`ACTION_OPEN_DOCUMENT` staged to a file on
  Android, `application:openURL:` (a `file:` URL, percent-encoded) on iOS, both through SDL's drop
  event, which PianoMachine already handles (`Event::DropFile`).
- **Leaving the screen pauses**: iOS suspends the app and its sockets; Samsung kills a background
  Android app in seconds.

So PianoMachine's port is mostly copying KaraokeMachine's `ports/machine/{android,ios}` shells and
build scripts, which [the mirroring decision](../decisions/repository.md#the-code-mirrors-karaokemachines)
asks for anyway, listed in [`from-karaokemachine.md`](../architecture/from-karaokemachine.md).

## The crates, one by one

| Crate | On a tablet | Work |
|---|---|---|
| `pm-song`, `pm-suitability`, `pm-pkg` | as is | none (read: pure Rust, no I/O beyond files) |
| `pm-audio` | as is | the `ndk-context` fill and the iOS audio session live in the shells, not here |
| `pm-bank` | as is | the 31 MB bank is `include_bytes!`, so no asset unpacking is needed for it |
| `pm-midi` | builds | port listing differs; see [MIDI](#midi-is-the-reason-to-have-it-on-a-tablet) |
| `pm-display` | builds | touch, sizes, fonts; the bulk of the work |
| `pianomachine` | builds | an entry point other than `main`, a data folder, settings in place of flags |
| `pm-api` | builds | off on a tablet to begin with; see [songs](#how-songs-reach-the-tablet) |
| `pm-register` | not needed | the app declares its document type in its manifest or `Info.plist` |
| `pm-curation`, `pm-package-builder`, `pm-pack`, `pm-locale` | not ported | the Package Builder stays a desktop tool |

**Read** in the code:

- **The data folder comes from `directories`**, which has no answer on Android (**inferred**: it
  knows no app context); KaraokeMachine's `Paths` takes the folder from the shell
  (`getFilesDir`, `getExternalFilesDir`) and an iOS container.
- **Text uses system fonts found by path** (`pm-display/src/text.rs`), with candidates for
  Windows, macOS and Linux only. On iOS the paths are undocumented and on Android none are listed,
  so the app would fall back to SDL's ASCII debug font. KaraokeMachine bundles a pinned DejaVu Sans
  for this; Android's `/system/fonts/Roboto-Regular.ttf` is readable (**inferred**).
- **The window is 1,280×720, resizable, high pixel density**; on a device SDL makes it full screen.
  Fonts scale with the display (`TEXT_PT * scale`), but the layout's paddings and gaps
  (`PAD`, `GAP`, `GROUP_GAP`, `ROLL_GAP` and others) are constants in pixels, so on a
  density-2 or 3 screen the text grows and the space around it does not. (The drum tracks' narrowest
  width was one of these; it now follows the small size's line height.)
- **Most options now have a place on the screen**: the Settings list (opened from the strip) holds
  the language, names, auto-fit, colors, drums, the parts list's lights and timelines, count-in, the
  click's volume, the views folder and the experimental chords and beat lines, and the strip opens
  the MIDI port lists (in an app built with MIDI). **Still only a flag or a key**: the bank
  (`--soundfont`), MIDI thru, MIDI thin, MIDI in's channels and the packages folder; `SDL_main` gets
  no argument vector on a device, so these need Settings lines too.
- **Song views choose folders through the system's folder dialog** (the views folder, export and
  import). iPadOS and Android give no free folder browsing: a folder is picked through the document
  picker and kept as a security-scoped bookmark on iOS or a persisted tree URI on Android, not as a
  plain path (**inferred**). A fixed `views` folder in the app's own documents, shown in the Files
  app, is the simple start.
- **The Colombo download is 274 MB** (`fetch.rs`). On a tablet's Wi-Fi it is fine with a prompt;
  KaraokeMachine **measured** a 274 MB bank taking two thirds of a 32-bit Android address space,
  which matters only for 32-bit devices, few of them tablets.
- **Text textures**: KaraokeMachine leaked one texture per string per frame through the
  `unsafe_textures` feature and only Android's memory limit showed it. PianoMachine does not turn
  that feature on (read), so the same leak cannot happen the same way; worth watching memory on
  the first device run anyway.

## The screen on a tablet

**What changes, read off the current input code** (`pianomachine/src/lib.rs`, the event loop):

1. **Three mouse buttons on the parts boxes.** Left toggles the box, right makes it the only one,
   middle sets a second switch with it
   ([the decision](../decisions/interface.md#the-keys-for-parts)). A finger has one button.
   Options: a tap is the left button and a long press opens a small menu on the box with the other
   two ("Only this part", "Play and mute"); or a long press is the right button and a two-finger
   tap the middle. **The menu is discoverable and the gestures are not**, so the menu is the safer
   first answer. **Since the note was first written the other buttons carry more**: Shift with a
   click on the Play box moves its part to the next roll, and with a right-click puts it alone on a
   new roll (there is no Roll box since 2026-12-02); Play
   all's right-click starts the mode without coloring by part; a part name's right-click plays it
   alone; and a right-click steps back on the Settings list's lines and the roll chords button. They
   are of two kinds: **a second action on a box** (the menu, one per box) and **stepping back
   through a choice** (a long press on a stepping control, or the choice opened as a short list).
   Each new right- or middle-click adds to what a touch screen has to offer another way.
2. **The keys.** Tab's four views of the parts list, Esc back to the list, the keys sheet, the
   number keys, `O`/`I`/`T` for MIDI. Every practice aid has a button in the control strip, which now
   also holds Views (song views), Settings, the chords, drum tracks, beat lines, rotating the rolls
   and MIDI in and out. What still has no button: the parts list's views (Tab, and Ctrl+Tab to hide
   it), going back to the song list, thru, thin and the input channels. Settings lines can take the
   last three; a back button in the title row takes Esc, which Android's BACK also maps to.
3. **The song list's search is typed.** SDL's text input raises the on-screen keyboard on both
   platforms (**inferred** from SDL's documented behavior), and that keyboard covers about half a
   landscape tablet, so the list has to lay out above it. Scrolling is the mouse wheel today, in the
   song list, the parts list and every open list (Settings, Views, language, MIDI ports, where it
   moves the selection); a finger needs drag-to-scroll with a fling in each.
4. **The seek bar's drag** is a mouse drag today and maps to a finger drag directly.
5. **Target size.** Apple asks for 44 points and Android for 48 dp. The parts boxes and the strip's
   buttons are sized around their text plus a few unscaled pixels; a layout scale factor (points
   to pixels, with a touch minimum) has to reach every layout constant.
6. **The control strip is two rows of about thirty buttons now**, sized for a mouse. Grown to touch
   size they may not fit 1,180 points in two rows (not measured: to be tried with `--screenshot` at
   iPad size once a layout scale exists). The strip already leaves its experimental buttons off in a
   narrow window; on a tablet more may have to move into Settings, or behind a "More" button. The
   playing-only mode avoids the question, as it keeps only a few.
7. **Hover and drop** have no meaning; the "drop a file here" wording goes (KaraokeMachine's
   `DRAG_AND_DROP` constant), and the keys hints go (`KEY_HINTS`).

**What does not change**: the falling notes, the keyboard, the drum tracks, the timeline, the
colors, the lyrics, the chords and beat lines on the rolls, the rolls' names and pictures. A tablet's
landscape width is the desktop window's. The last chord named in the rolls' corner and Reset's
second click already suit a tablet read from a music stand.

**Portrait** gives a tall, narrow falling area (about 820 points wide on a 10-inch iPad), where
the parts column takes a large share; landscape-only is the simple start, and the
[narrow-roll warning](../decisions/display.md#busy-parts-can-fall-on-lanes-of-their-own)
already exists for the rest.

**The parts list may belong at the top on a tablet, as a setting** (an idea, 2026-12-02). A column at
the right takes width the rolls need, and on a tablet the list's boxes have to grow to touch size, so
the column only gets wider: on a 916-pixel desktop window two rolls were already too narrow beside
it. Laid out across the top instead, the parts could be a row or two of chips (number, kind picture,
name, lit when played), a tap opening that part's switches, so the rolls keep the whole width and
pay in height. Height is cheap in portrait and dear in landscape, which is why it would be a setting
(side or top), perhaps defaulting by orientation, rather than one place. Which layout fits better
is to be tried with `--screenshot` at tablet sizes before deciding. The columns of boxes already
take pictures for headings and are as wide as a box
([the decision](../decisions/interface.md#the-keys-for-parts)); making the boxes and the font smaller
too was left, as it works against the touch sizes above.

**It can be developed on the desktop.** SDL3's `SDL_HINT_MOUSE_TOUCH_EVENTS` makes the mouse send
touch events (**inferred** from SDL's documentation), and a window sized to a tablet's points, with
`--screenshot` for checking layouts, covers most of the work before a device is needed. The size to
check is the iPad's (about 1,180×820 points, near 4:3), not the 16:10 of most Android tablets.

## Phones

> Brought up to date for the redesigned screen, with the sizes worked out from its layout code,
> in [the phone note](phone.md) (2026-12-06).

**Inferred** from the sizes: a phone in landscape is about 840 to 930 points wide and 390 to 430
high. Take away the title row and the control strip and roughly 300 points are left for falling
notes and the keyboard, with the parts column eating into the width. Auto-fit (the keys follow the
song's range) keeps the white keys wide enough for most parts, so **the playing screen itself fits;
the managing around it does not**. Portrait is worse: 390 points across a keyboard.

So a phone wants **fewer things on the screen at once, not smaller ones**, which is the
playing-only mode below. Its other limits are the tablet's, smaller: a USB-C phone takes a USB MIDI
cable as a tablet does, and Bluetooth MIDI the same way.

## A playing-only mode

The person asked whether mobile devices should have a simpler mode that only plays.

**What it would be**: the song list, then one screen with the falling notes and the keyboard for the
part being played, and a bar with play/pause, the seek bar and the speed. Choosing the part happens
once, before playing, in a short list (the part's instrument icon and name, the sung line marked);
picking one is the "take it over" action, which today is the middle-click on Play (played and
muted). No parts column, no timeline, no Mute and Solo boxes, no views to step through; the loop,
transpose, metronome and colors behind one "More" sheet.

**Why it fits a phone**:

- It needs the screen for one thing at a time, and that is what a phone has.
- It needs one tap per action, so the three-button question above disappears.
- It is most of what someone does with a song once it is set up, and curated packages already
  carry the setup: [parts are curated](../decisions/parts.md#a-part-is-a-list-of-selectors) in the
  Package Builder on the desktop, so the phone only picks which one to play.

**Why it is worth having on the tablet too**, as a switch rather than the only mode: a tablet on a
piano's music stand is read from a distance and touched rarely, and a screen with only notes and
keys reads better there. The full screen stays for setting a song up, which is a desk activity.

**Why it belongs on the desktop as well** (the person suggested it, 2026-12-02): the same reasons
hold there in a smaller way. A laptop on a piano's stand, or a desktop screen across the room from
the instrument, is read more than clicked; a player who has set a song up wants the notes and keys
large and nothing else; and a newcomer gets one obvious way to play before meeting the parts list's
three switches. Having it on the desktop also means it is built and tried first where development
happens, with the mouse standing in for a finger, and that the mobile builds add no screen the
desktop lacks, so the two never drift apart. On the desktop it is one switch away from the full
screen, a key and a button, as Tab's views are.

**What it costs**: the drawing is the existing screen with the parts list hidden (Tab's fourth view
already does that) and the strip trimmed, so it is a layout and a part picker, not a new renderer.
The risk is two interfaces to keep in step; keeping playing-only a *view* of the one app state, as
Tab's views are, avoids two sets of rules.

**Where it falls short**: loose MIDI files get one part per channel, often a dozen named "Channel
3"; a picker of those is a guess, and the full screen is better for them. The playing-only picker
could show the suitability score's best guesses first. **Song views fit it better** (added since the
note was first written): a saved view already says which parts are played and muted, so the picker
can offer a song's views first, by name, and its parts after them.

**Recommendation (inferred, not decided)**: build playing-only as a mode of the one app, available
on every platform: the default on phones, and a switch on tablets and the desktop. Build it
before the tablet touch work, because it is the smaller surface to make touch-ready, it alone
makes phones possible, and it gives a first mobile build something complete to do.

## MIDI is the reason to have it on a tablet

A tablet on a digital piano's stand, with the piano's keys lighting the screen and the song playing
through the piano's own sound, is the use the tablet is for. So the `midi` feature, off by default
on the desktop, would be on in the mobile builds.

- **Read**: `midir` 0.11 has a CoreMIDI backend for iOS and an Android backend over NDK AMidi
  (API 29 and up). PianoMachine pins 0.11.1, which has both.
- **Read** in TickTapDrum's design notes: on iOS, USB MIDI (through the camera adapter or USB-C) and
  network MIDI appear in CoreMIDI with no extra work; **Bluetooth MIDI must first be paired through
  Apple's `CABTMIDICentralViewController`**, which the shell would show. TickTapDrum played to a
  keyboard from an iPad over a cable.
- **Read** in `midir`'s Android backend: it lists `MidiManager.getDevices()`, which covers USB.
  A Bluetooth LE MIDI device needs a scan and `MidiManager.openBluetoothDevice`, with Bluetooth
  permissions, which `midir` does not do (**inferred** from the code: no Bluetooth call in it); the
  shell would do it in Kotlin or Java.
- **Inferred**: API 29 means Android 10 as the minimum with MIDI, above KaraokeMachine's 26. That
  excludes few tablets still in use.
- The [Bluetooth findings](bluetooth-midi-adapters.md) (busy songs drag, `--midi-thin` helps) apply
  as they do on the desktop; `--midi-thin` becomes a setting.
- **Latency matters only for thru** (a controller keyboard with no sound of its own), since there is
  no grading. AAudio and CoreAudio are both low-latency paths; not measured for this.

## How songs reach the tablet

- **A `.pmpkg` opened from Files, a download or a share sheet**, the route KaraokeMachine built on
  both platforms; the Package Builder stays on the desktop and makes the packages.
- **The app's packages folder**: Android's external files folder takes an `adb push` and is hidden
  from file managers since Android 11; iOS's `Documents/packages` shows in the Files app if the
  `Info.plist` allows it (`UIFileSharingEnabled`, `LSSupportsOpeningDocumentsInPlace`).
- **Loose MIDI files opened the same way**, played as the desktop plays one dropped on the window.
- **Later, the Package Builder sending to a tablet** on the network ("Play on the tablet"), as
  KaraokeMachine's builder sends to its machine. That needs the API off the loopback with a password
  and discovery, which [the API decision](../decisions/interface.md#the-app-has-a-control-api-on-the-loopback-address-only)
  defers until there is a reason; a tablet would be that reason. Until then the API is off on
  mobile.

## What else a device needs

- **Keep the screen on while a song plays**, and let it sleep otherwise (SDL's screen saver calls;
  **inferred** to reach iOS's idle timer and Android's keep-screen-on flag).
- **Pause when leaving the screen**, and take Android's audio focus as KaraokeMachine does.
- **Landscape lock** to begin with.
- **Store distribution**: KaraokeMachine's [iOS carrier is unsigned](../decisions/distribution.md)
  in its own repository's decisions and the person installing signs it; the App Store or Play Store
  would each be a decision of their own, with their review rules. Not looked into here.

## A possible order

Rewritten once [the iPad was chosen first](../decisions/foundations.md#the-ipad-is-the-first-device-android-after-it):

1. **Playing-only mode on the desktop**, touch-ready (one-tap actions, a part picker that offers
   song views first, larger targets), tested with the mouse sending touch events in an iPad-sized
   window.
2. **The rest of the settings on the screen**: Settings lines for the bank, thru, thin and MIDI
   in's channels, and a back button for Esc.
3. **The iPad shell**, on the Mac, copied from KaraokeMachine's: `main.m`, static SDL, the audio
   session, the bundled font, the data folder in the app's container, opening a package, a fixed
   views folder. First playing-only, with a piano over USB MIDI.
4. **The full screen with touch**: the long-press menu on the parts boxes, stepping back,
   drag-scrolling, the on-screen keyboard for search, a layout scale, the strip's fit.
5. **Bluetooth MIDI on the iPad**, paired through `CABTMIDICentralViewController` in the shell.
6. **Android**, when phones or Android users become a goal: `cargo-ndk`, the Gradle project,
   `ndk-context`, logging, assets, USB MIDI, then Bluetooth pairing; tried on a phone.
7. **Phones**, playing-only by default, once the tablet is settled.

## Questions for decisions

- Does PianoMachine end [Desktop first](../decisions/foundations.md#desktop-first) now? (The first
  device is decided: [the iPad](../decisions/foundations.md#the-ipad-is-the-first-device-android-after-it).)
- Playing-only on every platform, desktop included, as the person suggested: which parts of the
  control strip it keeps, and whether it is where the app opens on a tablet.
- On a tablet, which is the default: playing-only or the full screen?
- Does a tablet stay a player only, or does the Package Builder (or a part of it, such as choosing
  the parts) ever come to it?
- Is the network API with a password (Builder to tablet) in scope for the first mobile version?
- Which minimum versions: which iPadOS, and later Android 10 (for MIDI)?
- On a tablet, which strip buttons stay and which move into Settings or behind a "More" button?
