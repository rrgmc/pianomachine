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
together. Not built yet.

## MIDI in and out are a build feature

**A `midi` Cargo feature, off by default, adds MIDI out (play through an external synthesizer) and
MIDI in (keys pressed light up on the screen, with no grading)** (2026-11-30). Builds without it have
no MIDI menu. A lost output port falls back to the built-in synthesizer with a notice and switches
back when the port returns. Not built yet.
