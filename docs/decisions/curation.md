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
instruments are tangled across channels.

**The components, each scored 0 to 2, and the score from them** (2026-11-30, built in
`pm-suitability`; the Builder app that shows it comes next):

- **arrangement** (KaraokeMachine's file-quality half; PianoMachine has no lyrics to rate): a point
  for at least three instrument channels, or two and drums, and a point for at least 60 s with at
  least 60 notes a minute;
- **one instrument per channel**: 2 when no channel plays notes in more than one GM family, 1 when
  one channel does, 0 when more do. A change within a family (one piano to another) is free;
- **selectors needed**: 2 when every part is whole channels, 1 when at most half the parts need a
  track, time or key range, 0 otherwise;
- **playable range**: each melodic part is checked against its GM family's keys and the notes it can
  sound at once (a first-guess table, such as a guitar's 40–88 and six strings, a bass's 28–67 and
  two). 2 when every part fits, 1 when the worst misses by a little (at most 5% of its notes out of
  range, polyphony over by one), 0 otherwise. Drums are not checked;
- **a curator's rating**: round(rating / 5).

The score is the sum scaled to 0–10, out of 10 with a rating and out of 8 without, so an unrated
song is not capped at 8; it carries the warning "not rated by a curator". Every score stores its
breakdown, its warnings and the rubric's revision, so a low score explains itself and packages can
be rescored when the rubric changes. Ratings and the default transpose count: the range is checked
on the keys as they will play.
