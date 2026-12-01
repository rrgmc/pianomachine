# Curation

> Product decisions, each with the reasoning that produced it: what the product must do, and why
> it is that way. Part of [`docs/decisions/`](README.md); how the thing is built is in
> [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md).

## Parts are required to package a song

**A song cannot be packaged without parts**, and every part must select at least one note. Which
parts can be taken over is the point of a PianoMachine package, so a curator must have defined and
tested them. The package writer (`pm-pack` today, the Builder next) refuses a part that selects no note
and a selector naming a channel or track on which the file plays no note (2026-11-30).

## The Builder suggests parts, the curator decides

**The PM Package Builder proposes one part per channel and program, merging channels that carry the
same instrument; the curator renames, merges and splits them (adding time and key ranges) and tests
them with solo and mute while listening** (2026-11-30). Suggesting first makes curation fast; the
curator's ear decides.

A channel whose program changes mid-song to another one is split by time, a part per program, and
the same program on several channels, or over several stretches, is one part (2026-11-30). The drum
channel is always a part of its own. The suggestions are built (`pm-pack spec` writes them); the
Builder app that edits them is next.

## Suitability also rates how well the parts separate

**A song's suitability is KaraokeMachine's file-quality rubric plus a part-separation component**
(2026-11-30), made of:

- **one instrument per channel**: program changes to another family mid-song are penalised;
- **selectors needed**: parts that need fewer, simpler selectors score higher;
- **playable range**: the part fits its instrument's real range and polyphony;
- **a curator's rating**, 0–10, of how cleanly it separates.

A song that is pleasant to sing along to can still be a poor one to play along to, if its
instruments are tangled across channels. Not built yet (milestone 4).
