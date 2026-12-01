# Playback

> Product decisions, each with the reasoning that produced it: what the product must do, and why
> it is that way. Part of [`docs/decisions/`](README.md); how the thing is built is in
> [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md).

## The built-in synthesizer, with a bank that always plays

**Songs play through `rustysynth` and a General MIDI SoundFont; Colombo is the recommended bank.**
**A small free GM bank comes with the app**, and plays when none is set or the chosen one fails to
load, with a notice saying why and how to set Colombo (2026-11-30). The app should make sound out of
the box. Not built yet: today a missing bank is reported and nothing sounds.

## Practice aids

**v1 has tempo slow-down, an A–B loop, transpose, and a count-in with a metronome** derived from the
song's tempo map (2026-11-30). They are applied by the sequencer, so the screen and the sound stay
together.

- **Speed is 25%–150% in 5% steps** (2026-11-30): slow enough to learn a fast passage, a little
  fast to push one. The pitch does not change: the synthesizer simply plays the notes later.
- **The loop is `[A, B)`, and reaching B jumps to A as a seek does** (2026-11-30): what sounds is
  silenced, so no note hangs across the jump, and the instruments are put back as the song has them
  at A. A with no B does not loop.
- **The transpose is the player's, up to an octave either way, on top of a package's default**
  (2026-11-30). Drums are not transposed. A loose file, and every song opened, starts at 0.
- **The count-in is one bar, on by default; the metronome is off by default** (2026-11-30). The
  count-in plays before playing from the start or from the loop's A, which is when a player needs
  to find the tempo; elsewhere, resuming mid-song, it would only be in the way. A bar is the bar at
  that point of the song, at its beat and at the speed set.
- **Beats are the time signature's lower note**: 3/4 clicks three quarter notes a bar, 6/8 six
  eighths (2026-11-30). It is what the file says; a file with no time signature is 4/4.
- **The click is a short tone the player generates, not a drum note** (2026-11-30). A note on the
  drum channel would depend on the bank's kit, on what the song does to that channel's volume and
  program, and on whether the drum part is muted; a generated click is the same everywhere, cannot
  be muted by a part's switch, and needs no synthesizer. A bar's first beat is higher and louder.

## MIDI in and out are a build feature

**A `midi` Cargo feature, off by default, adds MIDI out (play through an external synthesizer) and
MIDI in (keys pressed light up on the screen, with no grading)** (2026-11-30). Builds without it have
no MIDI menu. A lost output port falls back to the built-in synthesizer with a notice and switches
back when the port returns. Not built yet.
