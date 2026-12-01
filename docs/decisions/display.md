# The screen

> Product decisions, each with the reasoning that produced it: what the product must do, and why
> it is that way. Part of [`docs/decisions/`](README.md); how the thing is built is in
> [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md).

## Only the parts being played are drawn

**The notes of the parts the player plays fall; the accompaniment is heard but not drawn**
(2026-11-30). Drawing everything would bury the player's notes under the rest of the song. Muting
does not change what is drawn; see
[Playing a part and muting it are separate switches](parts.md#playing-a-part-and-muting-it-are-separate-switches).

## With no part played, every note is drawn dimmed

**When the player plays no part, every note of the song falls, dimmed: watch mode** (2026-11-30).
Otherwise a song just opened would show an empty screen.

## A piano roll for every part, behind a view per part

**Every part is drawn as a piano roll in v1: notes falling over a keyboard**, whatever the instrument
(2026-11-30). The renderer draws each part through a per-part view, so instrument views (a fretboard,
drum lanes) can plug in later without changing the screen. Drum parts are not drawn yet.

## A note's colour is its pitch class

**Each pitch class has a fixed colour, the same in every octave**: every C one colour, every F
another (2026-11-30). Keys and falling notes are labelled with the note name; sharps where the key
or note is wide enough.

Selectable schemes come with the practice aids: pitch class (the default), pitch class shaded by
octave, a colour per part, and a colour per hand or key range.

## Lyrics are shown as KaraokeMachine shows them

**When a file has lyrics, they are drawn as KaraokeMachine draws them, at the top or the middle of
the screen** (2026-11-30). Not built yet.
