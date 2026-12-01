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

## A packaged song can be played by channel instead of its curated parts

**A song from a package can be switched, from the control strip, between its curated parts (the
package's) and parts by channel (the ones [a loose file gets](#a-loose-file-gets-one-part-per-channel)),
and switching carries on from where the song was** (2026-12-01; it started again from the
beginning until the same day). A curator's parts are the
simple answer for most players, but a grouping that suits one learner can fold away the line another
wants, such as a short figure merged into a part with the sung line; by channel, every line in the
file can be picked. It also shows what the curation changed.

- **Only how the notes are grouped changes**: the song's fixes and default transpose apply in both,
  since they correct the sound, not the parts.
- **The switch reopens the song**, as opening any song does: the play, mute, solo and hide switches
  start fresh, and the screen and the keyboard fit are worked out for the new parts. Carrying them
  over would mean mapping a curated part onto channels it may only partly cover.
- **But it keeps the song's place** (2026-12-01): the position, playing or paused, the A–B loop and
  the transpose, as KaraokeMachine's SoundFont switch keeps the song and its position. Starting
  again sent the player back to the beginning just when they wanted to compare the two groupings at
  the bar they were on. The switch now sounds like a short cut: the notes sounding are released and
  the song comes in again where it was.
- **A loose file has no switch**: its parts are already by channel.
- **A song the Package Builder sends has the switch too** (2026-12-01): it carries curated parts as
  a package's song does, and the curator gets to see what the curation changed. **C** switches as
  well as the panel's button.
- **The choice is not remembered**: a song opens with its curated parts every time.
