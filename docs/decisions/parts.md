# Parts

> Product decisions, each with the reasoning that produced it: what the product must do, and why
> it is that way. Part of [`docs/decisions/`](README.md); how the thing is built is in
> [`docs/ARCHITECTURE.md`](../ARCHITECTURE.md).

## A part is a list of selectors

**A part is a named, curated slice of a song that the player takes over as one unit, and it is a
list of selectors, each `(track?, channel, time range?, key range?)`** (2026-11-30). A note belongs to
the part if any selector matches it.

A part cannot simply be a channel, because real files do not keep one instrument per channel:

- one instrument may be spread over **several channels**: a selector per channel;
- an instrument may **move between channels** during the song: time ranges follow it;
- one channel may carry **two hands** of a piano: key ranges split it, such as left and right hand;
- a format-1 file may put two instruments on one channel in **different tracks**: the track splits
  them.

A note-off belongs to the part of the note-on it ends, so a range that ends mid-note cannot leave a
note hanging.

## Playing a part and muting it are separate switches

**Each part has two switches: play (the player plays it, so its notes are drawn) and mute (it is
silent).** They are independent (changed in milestone 2, 2026-11-30). A part being played can stay
audible as a guide, or be muted so the player carries it alone; a part not being played can be muted
to thin the accompaniment.

The first design had one switch, where muting a part meant playing it. Trying it showed that learning
a part wants the original still sounding at first, so the two were separated.

Notes covered by no part sound unless a part is soloed, and are drawn only in watch mode. A right-click
on the Mute box mutes a part and hides it too; see
[A part can be muted and hidden at once](display.md#a-part-can-be-muted-and-hidden-at-once).

## A part can be soloed

**Each part has a third switch, solo: while any part is soloed, only the soloed parts sound; the
others and the notes in no part are silent** (2026-12-01). It is the quick way to hear one part on
its own, to learn how it goes, without muting every other part one by one and unmuting them after.
Several parts can be soloed at once, to hear two hands or a section together. Solo and mute are
separate switches as in a mixer: a soloed part that is muted stays silent, and unsoloing gives back
the mutes as they were. Solo changes only what sounds, never what is drawn.

## Parts never overlap

**No note may belong to two parts.** The Builder refuses to package parts that share a note, naming
the notes, and a package that has them anyway is refused when its song is opened (2026-11-30). The
player never has to work out which of two parts a note is in.

## A loose file gets one part per channel

**A MIDI or KAR file opened outside a package plays with automatic parts: one per channel**, named by
the General MIDI program the channel has when its first note plays; the drum channel is "Drums"
(2026-11-30). Repeated names get " 2", " 3". It makes any file playable at once.

**Per channel, not per track and channel** (found in milestone 2, 2026-11-30): many files put each
drum on its own track, which gave six parts called "Drums". Channels are also what the synthesizer
hears, so ports that share a channel share a part; a package's selectors can still split them by
track.
