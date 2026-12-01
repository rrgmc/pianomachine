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
- **Importing favourites or user ratings** from KaraokeMachine's Package Builder (a later version).
- **A crate repository shared with KaraokeMachine**; see
  [Code from KaraokeMachine is copied](#code-from-karaokemachine-is-copied-not-shared).

## Language and toolkit

**Rust, with SDL3 for the window and drawing and `rustysynth` for sound**, as KaraokeMachine. The two
projects share a toolchain, a layout and code, and KaraokeMachine has already proved SDL3 and
`rustysynth` on every desktop.

## Desktop first

**v1 runs on Windows, macOS and Linux** (2026-11-30). The core is proved on desktops before any port;
KaraokeMachine's carriers (installers, bundles, packages) are copied when distribution starts.

## Code from KaraokeMachine is copied, not shared

**Code taken from KaraokeMachine is copied into `pm-*` crates and renamed**, not depended on
(2026-11-30). A shared crate repository would couple two products still changing fast; it may come
later, once the shared parts settle. MIDI in and out are taken the same way from TickTapDrum.

## No grading of the player

**Nothing rates how the player plays**, in v1 or probably ever (2026-11-30). Keys pressed on a MIDI
instrument light up on the screen, and that is all. The 0–10 number in a package is a song file's
**suitability**, never a score of the player.
