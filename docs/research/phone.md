# A phone: what fits on the screen, and what a phone is for

> A research note: findings, not commitments. See [`README.md`](README.md).

> **Decided otherwise** (2026-12-06): a phone gets [PianoMachine
> Pocket](../decisions/foundations.md#pianomachine-pocket-is-a-second-app-for-playing-along), a
> second and simpler app, rather than the compact layout of the full app proposed below. The
> measurements of the screen still hold, and the app's [compact layout](../architecture/app.md#the-compact-layout), which took Pocket's place on 2026-12-12, uses them.

Whether PianoMachine makes sense on a phone, now that the
[layout redesign](../decisions/interface.md#one-layout-for-the-mouse-and-for-touch) has put the
whole app on an iPad, and whether a phone could only show one lane or two because editing would be
too hard there. It brings the [mobile research](mobile-port.md)'s section on phones up to date: that
section was written before the redesign, for the screen of two rows of buttons.

Each point says whether it was **read** in this repository's code or notes, or **inferred**. Nothing
was built or run for this note (2026-12-06). **No phone-sized screen was drawn**: `--screenshot`
draws at 1,280×720 with the desktop's sizes (it uses `Settings::default()` and the touch sizes are
chosen at compile time, `ON_SCREEN_KEYBOARD`), so the sizes below are worked out from the layout
code, not seen. Device sizes are from memory and were not checked.

## The answer, short

- **Yes as a player, no as a place to set songs up.** The screen while a song plays fits a phone;
  setting up a song's lanes does not fit well, and pays off little where only one or two lanes fit.
- **Height runs out, not width.** In landscape a phone is about as wide as an iPad in portrait, so
  two lanes side by side fit; what is short is the height left for the falling notes once the
  title row, the bottom bar and the keys are taken away.
- **So "one lane, or two" is right, for a different reason than editing**: height in landscape and
  width in portrait. Lanes stacked in rows, and the All parts grid, do not fit.
- **Not a separate playing-only mode**, but a compact layout taken by the window's height, which a
  desktop window made small gets too.

## The space, from the layout code

**Read** in the code:

- On a touch screen the title row is the 44-point touch target plus 16 points, **60 points**, and
  the bottom bar the 56-point play button plus 16, **72 points** (`SongFrame::title_h`,
  `SongFrame::bar_h` in `pm-display/src/frame.rs`; `Scale::TOUCH_TARGET` in `pm-ui`).
- A stage 600 points tall or shorter gives **11% of its height to the keys**, a tall one 18%
  (`KEYS_SHARE_SHORT`, `KEYS_SHORT_PT` in `pm-display/src/screen.rs`).
- **The stage always shows 3 seconds of notes** (`lookahead_us: 3_000_000`), whatever its height:
  a shorter stage packs the same time into fewer points.
- A white key narrower than 12 points is warned about (`NARROW_WHITE`).
- **Nothing reads the window's safe area** (no `SDL_GetWindowSafeArea` call in the code). An iPad
  has no notch, so it has not mattered.

**Inferred** from those and the screens' sizes, in landscape:

| | iPad (6th generation) | iPhone 15, inside the safe area | an Android phone of the Galaxy S23's class |
|---|---|---|---|
| Screen, in points | 1,024×768 | about 734×372 of 852×393 | 780×360 |
| Stage, under the title and over the bar | about 636 | about 240 | about 228 |
| Left for the falling notes, the keys taken | about 566 | about 215 | about 200 |
| A sixteenth note at 120 bpm (125 ms of 3 s) | about 24 points tall | about 9 | about 8 |

- **The title row and the bar take about 36% of a phone's height**, against 17% of an iPad's.
- **The notes get about a third of the iPad's height for the same 3 seconds**, so a busy passage's
  notes are a third as tall and close together: the screen still works, but fast parts are hard to
  read.
- **Width is fine.** About 730 points across holds **two lanes side by side** of about 360 points
  each: two octaves are 15 white keys, about 24 points each. **One lane with both hands** fits as
  well: four octaves are 29 white keys, about 25 points each, the hands told apart by the colors by
  part. Auto-fit keeps most parts' ranges within that.
- **Stacking does not fit**: lanes in rows halve a stage already about 215 points tall, and the
  All parts grid's boxes ask for six lines of text each (`GRID_BOX_MIN_LINES`), so only one row of
  boxes fits and a song of many parts becomes a row of slivers.

**Portrait suits one lane better than expected.** About 393 points across holds a lane of up to
about two and a half octaves (18 white keys, about 21 points each; past about 32 the keys pass the
12-point warning), and the falling area is about 600 points tall, more than an iPad has in
landscape. That suits a single line, such as a melody, a voice, a bass or a lane of chords, rather
than two-handed piano, which wants landscape. The iPad app is landscape only
([the decision](../decisions/foundations.md#the-ipad-port-runs-the-whole-app-and-starts-now)); a
phone would want both.

## What else is in the way

- **The title row and the bar.** On a short screen they could become one row (back, play, the
  seek bar, the panel buttons), or the title row could hide while a song plays and come back on a
  tap.
- **The lyrics row** is text at 1.6 times the size (`LYRICS_SCALE`), about 44 points more, nearly a
  fifth of the stage; two-line lyrics more again.
- **The safe area.** In landscape an iPhone's Dynamic Island cuts into one side (about 59 points
  each side are kept clear) and the home indicator lies over the bottom (about 21 points), over the
  bar. The layout has to be inset by the safe area; on Android, a punch-hole camera does the same
  on a smaller scale.
- **The panels.** The slim Parts panel is 340 points wide on a touch screen, about 45% of a
  phone's width, so on a phone the panels lie over the notes and are never pinned beside them
  ([the pin](../decisions/interface.md#one-layout-for-the-mouse-and-for-touch) is a remembered
  setting today, pinned on the first run). About five 44-point rows show under its header before it
  scrolls. Practice, View and Settings scroll the same way: usable, cramped.
- **How far ahead the notes show.** Three seconds over about 200 points packs the notes; the
  lookahead could follow the stage's height (about 2 seconds on a phone), so notes keep their size
  and the player sees less ahead.
- **Search.** The on-screen keyboard covers about half the screen in landscape, which leaves about
  150 points for the title row and the results. The song list suits portrait better.
- **Distance.** A phone on a music stand is read from about an arm's length. The falling notes and
  the keys are large shapes and read well; note names, chord names and the panels' words do not.

## Editing, in three kinds

"Editing" covers three things of very different size:

1. **Curating a song's parts** (the parts and their selectors) is the Package Builder's, on a
   desktop. It never comes to a phone, nor to the iPad.
2. **Setting a song up**: the roles, the lanes, the lanes' shape on the grid picker, the lane
   types, renaming lanes, saving views. Choosing roles is taps in a list and works in a panel over
   the notes. The rest is awkward on a phone, and worth little where only one or two lanes fit.
3. **Changes while playing**: a part's role, Solo, the speed, the loop, transpose. These must work,
   and mostly already do, from the bottom bar and the Practice panel.

So a phone plays setups made elsewhere, which are [song
views](../decisions/parts.md#a-songs-parts-can-be-saved-as-views-kept-by-the-player). **That is the real gap**: views are kept in a folder on each device,
the phone's not configurable, and move only by import and export through a folder picker. Getting
views made on a desktop onto a phone easily (carried inside a package, or a folder synced by a cloud
drive) is a product decision to make before a phone is worth having.

## A compact layout, rather than a playing-only mode

The [mobile research](mobile-port.md#a-playing-only-mode) proposed a playing-only mode as the
phone's screen. **The redesign has since done most of it**: with the panels closed the screen is
already the notes, the keys and a bar, and everything else is behind four buttons. A second mode
would be the two interfaces [one layout](../decisions/interface.md#one-layout-for-the-mouse-and-for-touch)
was decided to avoid.

**Inferred, not decided**: a compact layout, taken by the window's height rather than by the
device, so a small desktop window gets it too and it is built and checked on the desktop:

- the title row folded into the bar, or hidden while a song plays;
- the panels over the notes, never pinned;
- at most two lanes, side by side, never in rows; the All parts grid as a list of names, or not
  offered;
- the keys and the lookahead fitted to a short stage; the lyrics on one line;
- portrait allowed, for one lane;
- the layout inset by the safe area.

Setting a song up stays possible but is not made for the phone; song views are offered first.

## Which phone

- **An iPhone is the smaller step**: the iOS shell exists. It needs the iPhone in
  `TARGETED_DEVICE_FAMILY` (it is `"2"`, iPad only, in `ports/machine/ios/project.yml`), the safe
  area, and portrait in the orientations.
- **An Android phone is the Android port**, which [comes after the
  iPad](../decisions/foundations.md#the-ipad-is-the-first-device-android-after-it) and has no shell
  yet: `cargo-ndk`, the Gradle project, `ndk-context`, logging, assets, then USB MIDI (API 29 and
  up). KaraokeMachine has run the same stack on a Galaxy S23, so it is a copy more than a design.
- **MIDI works the same way on both**: a USB-C phone takes a USB MIDI cable to a keyboard, as a
  tablet does, and Bluetooth MIDI after pairing.

## A first step

> **Done** (2026-12-06): `--window`, `--touch` and `--phone` ([the
> decision](../decisions/interface.md#a-windows-size-and-touch-sizes-can-be-chosen-for-a-run)).

**Let `--screenshot` draw at a given size with the touch sizes**, so the phone screen can be looked
at, on the desktop, before anything is built for it: a window size, and the touch scale chosen at
run time rather than only by `ON_SCREEN_KEYBOARD`. Every size in this note is then checked in a
picture rather than worked out.

> **Measured** (2026-12-06): the range All needs, how dense notes read in about 200 points and
> the lookahead were measured for Pocket and decided
> ([the decision](../decisions/display.md#pockets-all-keeps-its-notes-tall-and-its-keys-narrow-in-portrait)):
> the lookahead follows the stage's height on Pocket. The safe area is read
> (`SDL_GetWindowSafeArea`) by Pocket's All.

## Questions for decisions

- Is a phone a goal, and which first: an iPhone (the iOS shell exists) or Android (the port not
  started)?
- A compact layout taken by height, on every platform, rather than a playing-only mode?
- Portrait on a phone, for one lane, while the iPad stays landscape only?
- How do song views made on a desktop reach a phone: inside packages, or through a synced folder?
- Should the lookahead follow the stage's height, on every screen?
