# Foundations

> Product decisions, each with the reasoning that produced it: what the product must do, and why
> it is that way. Part of [`docs/decisions/`](README.md); how the thing is built is in
> [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md).

## What PianoMachine is

**An app that plays MIDI and KAR songs as a falling-notes practice screen, for any instrument, not
only piano.** Notes fall toward a keyboard in time with the music. The player picks the parts they
will play, which are drawn, and mutes whichever parts they want silent; the rest of the song is their
accompaniment. It is in the spirit of Synthesia, and follows
[KaraokeMachine](https://github.com/rrgmc/karaokemachine)'s model: curated song packages made with a
Package Builder. The original brief is [`docs/PLAN.md`](../PLAN.md).

## What the first version does, and does not

**v1 is playback and parts**: falling notes, parts the player takes over, transport, practice aids,
lyrics, curated packages and the Builder that makes them, and optional MIDI in and out. Curation and
packages come before anything that listens to the player (2026-11-30).

Not in v1:

- **MIDI-input practice** (a wait mode that holds the song until the right key is pressed).
- **Instrument views** other than the piano roll and the drum lanes (a fretboard); see
  [A piano roll for every melodic part](display.md#a-piano-roll-for-every-melodic-part-behind-a-view-per-part).
- **A phone remote**, and Android, iOS, TV and headset ports.
- **Importing favorites or user ratings** from KaraokeMachine's Package Builder (a later version).
- **A crate repository shared with KaraokeMachine**; see
  [Code from KaraokeMachine is copied](#code-from-karaokemachine-is-copied-not-shared).

## Language and toolkit

**Rust, with SDL3 for the window and drawing and `rustysynth` for sound**, as KaraokeMachine. The two
projects share a toolchain, a layout and code, and KaraokeMachine has already proved SDL3 and
`rustysynth` on every desktop.

## Desktop first

**v1 runs on Windows, macOS and Linux** (2026-11-30). The core is proved on desktops before any port;
KaraokeMachine's carriers (installers, bundles, packages) are copied when distribution starts.

## A folder with everything in it

**The first carrier is KaraokeMachine's one-folder one: `dist/bin/<platform>` holds every program,
and `dist/bin-console/<platform>` the same with each program's console form** (2026-12-01), staged by
`task dist:bin` (`tools/dist/bin.sh`), with `ZIP=1` for a versioned archive of each. It is what
somebody trying the programs asks for, one folder rather than one per product, and the programs need
nothing beside them: the bank, the pages and SDL are inside. The folders carry no version; the
archives do. Every release carrier starts from these folders; the carriers themselves are in
[Distribution](distribution.md) (2026-12-01).

## Two executables on Windows

**On Windows, every program with a window is two executables: `<program>.exe`, GUI-subsystem, and
`<program>-console.exe`, the same program with a console** (2026-12-01), as KaraokeMachine's
`Two executables on Windows`. A console-subsystem program is given a console by Explorer before it
runs, so a double-click opened a black window beside the app; only the subsystem stops that, and it
also stops `--help` and the log printing to a terminal, which the twin restores. The app always has
one; the Package Builder and the Spec Editor only with their `desktop` window. `pm-pack` has no
window and is one executable. Elsewhere there is no subsystem, and the twin is not staged.

## Every program has its own icon

**Each executable and each window shows its program's own icon, never the system's default**
(2026-12-01). The app's and `pm-pack`'s are temporary drawings (`task icon`, into `icon/`) until
designed ones replace them; the Package Builder and the Spec Editor keep their own.

## Code from KaraokeMachine is copied, not shared

**Code taken from KaraokeMachine is copied into `pm-*` crates and renamed**, not depended on
(2026-11-30). A shared crate repository would couple two products still changing fast; it may come
later, once the shared parts settle. MIDI in and out are taken the same way from TickTapDrum.

## No grading of the player

**Nothing rates how the player plays**, in v1 or probably ever (2026-11-30). Keys pressed on a MIDI
instrument light up on the screen, and that is all. The 0–10 number in a package is a song file's
**suitability**, never a score of the player.
