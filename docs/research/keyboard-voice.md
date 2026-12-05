# Setting the keyboard's own voice to the part being learned

> A research note: findings, not commitments. See [`README.md`](README.md).

A player learning a song's Synth Strings part plays it with whatever voice the keyboard has
selected, usually a piano. This note covers whether PianoMachine could switch the keyboard's own
voice (the one the hands play) to the part's instrument over MIDI. It looks at a Yamaha
PSR-SX720 in detail. Each point says whether it was **read** in Yamaha's manuals (the PSR-SX920/SX720
Reference Manual and Data List), **read in code**, or **inferred**. Nothing here has been
**measured** on the keyboard yet.

## Why the song's own program change does not do it

- **Read in code**: with MIDI out on, PianoMachine plays the song's events through the keyboard,
  program changes included. It sends GM System On when the output opens (`pm-midi`'s
  `worker.rs`). So the song's Synth Strings part already sounds as Synth Strings on the keyboard.
- **Read**: a Yamaha arranger routes each received MIDI channel to a *part* (Reference Manual,
  MIDI Settings, Receive, p. 130). The song's channels go to the **Song** parts. The voices the hands
  play (Right 1, Right 2, Right 3, Left) are other parts and receive nothing unless a channel is routed
  to them.
- **Bearing**: a program change on the song's channel changes what the song plays, never what the
  hands play. Changing the hands' voice needs a channel routed to Right 1.

## Routing a channel to Right 1

- **Read** (Reference Manual pp. 126–130): MIDI Settings start from a preset template: All
  Parts, Keyboard & Style, Master Keyboard, Song, External Clock, MIDI Accordion 1 and 2, MIDI
  Pedal 1 and 2, or MIDI Off. The edited settings can be saved as the player's own template. The
  Receive page gives each of the 16 channels a part. The choices include Right1–3, Left, Song,
  **Keyboard** ("the received note messages control the instrument's keyboard performance") and
  **Extra Part 1–5** (reserved for MIDI data). A second page filters, per channel, which messages
  are received: Note, CC, PC, PB and AT. Over USB the keyboard takes 32 channels, 16 on each of
  two ports.
- **Read** (Data List, MIDI Channel Message table): bank select MSB and LSB and program change are
  received by Right 1. Bank select MSB 0 is the "Normal" voice bank, 8 the Mega and
  Super Articulation voices, 12 the S.Art+ voices, 104 more normal voices, and 126/127 the kits.
- **Bearing**: the player routes one channel the songs leave free (16, say) to Right 1, once,
  and saves it in a template. PianoMachine cannot do this step: it is a menu setting on the
  keyboard. The Data List's Parameter Chart might show it as a SysEx, but that was not looked for.

## Selecting the voice

- **Read** (Data List, Voice List SX720): every panel voice has a bank MSB, LSB and program,
  the program listed 1–128. In the Strings category, `SynthStrings1` is MSB 0, LSB 112, program 51,
  and `SynthStrings2` is 0/113/51. Several other voices use program 51 in bank 104 (80sDreamStrings,
  OctaveStrings, UnisonStrings and others). So the program number groups the voices by their
  General MIDI family, and the LSB picks the voice.
- So on channel 16, SynthStrings1 is:

  ```
  BF 00 00    bank select MSB 0
  BF 20 70    bank select LSB 112
  CF 32       program 51 (50 on the wire)
  ```

- **Inferred**: a song's part carries only its General MIDI program (`pm-song`'s `Part::program`,
  0–127), with no bank. Sending that program with bank 0/0 relies on the keyboard
  having a voice at MSB 0, LSB 0. That was not checked: the Voice List shows no plain GM bank for the
  panel parts. Choosing a panel voice for a GM program needs a table per keyboard model, built from
  its Data List: by the voice's name where it matches the GM name (Synth Strings 1 → SynthStrings1),
  else the voice that shares the GM program number.

## Open questions, for a measurement on the keyboard

1. **Does GM System On change how Right 1 reads bank select?** [`yamaha-keyboards.md`](yamaha-keyboards.md)
   infers that General MIDI mode ignores bank select, and PianoMachine sends GM System On when the
   output opens. If GM mode also applies to the panel parts, LSB 112 is lost and Right 1 gets
   whatever voice program 51 is in bank 0. The Data List's XG Parameter Change Table marks several
   settings "Available only for Song Parts", which hints that the panel parts sit outside that mode.
2. **What does 0/0/51 give on Right 1?** It could be a GM voice, the first voice at that program, or nothing.
3. **Is the player's voice restored?** Right 1 keeps the new voice until something changes it,
   and the player's registration is lost. [`yamaha-keyboards.md`](yamaha-keyboards.md) measured that
   the keyboard sends its bank and program on channel 1 when the voice changes. PianoMachine could
   remember the last one it read on its input and send it back when the part or song changes, or when
   it quits. When no change has been read, it has nothing to restore.
4. **Does a voice change cut off notes the player is holding?**

## The other way: the Keyboard receive part

- **Read**: a channel routed to **Keyboard** plays received notes as if played on the keys, with
  the panel voices. That is the reverse of what this note is after: the keyboard's voice stays as the
  player set it, and PianoMachine's notes come out in it. It could serve a "play the part in my voice"
  demonstration, but it does not change the voice.

## Other keyboards

- **Inferred, not checked**: many home keyboards and digital pianos that are not arrangers (Casio,
  Roland, Yamaha's own PSR-E and Clavinova) play their main voice on channel 1 and change it on a
  program change received there, with no menu step. On such a keyboard, PianoMachine's song can
  have a part on channel 1. Sending the voice there would also change that part of the song. So the
  channel has to be one the song leaves free, or the song's part has to be moved off it.

## What a feature would look like (not decided)

A setting for the channel the keyboard's voice listens on, off by default. When the player picks a
part to play, PianoMachine sends that part's voice on that channel: the bank and program from a
per-model table where one exists, else the GM program with bank 0. It would send the player's own
voice back when it stops. Before anything is built, the four open questions above need a measurement
on the PSR-SX720.

## Sources

- [PSR-SX920/SX720 Reference Manual](https://data.yamaha.com/files/download/other_assets/5/2328055/PSR-SX920_reference_manual_En_B0.pdf):
  MIDI Settings, pp. 126–131.
- PSR-SX920/SX720 Data List (Yamaha's manual library): Voice List SX720, MIDI Channel Message,
  XG Parameter Change Table.
- [`yamaha-keyboards.md`](yamaha-keyboards.md): the channels the keyboard sends on, and General
  MIDI mode.
