# PianoMachine

Learn to play songs from MIDI and KAR files, on any instrument. Notes fall toward a keyboard in time
with the music, each pitch in its own colour. Turn off the parts you want to play yourself and the
rest of the song plays along as your accompaniment.

> **Status: planning.** There is no code yet. The design is in
> [`docs/specs/pianomachine-v1.md`](docs/specs/pianomachine-v1.md).

## What the first version will do

- **Play a song with falling notes**, using a built-in SoundFont synthesizer. A small bank comes with
  it so it plays out of the box; the Colombo soundfont is recommended.
- **Turn parts on and off while the song plays.** A part is an instrument as the song's curator
  defined it, even when it is spread over several MIDI channels or moves between them. The parts you
  turn off are the ones drawn on screen, because those are the ones you play.
- **Practice aids**: slow the tempo, loop a section, transpose, and count in with a metronome.
- **Lyrics**, when the file has them, shown like a karaoke screen.
- **Curated song packages** (`.pmpkg`), each song rated for file quality and for how cleanly its
  instruments can be separated. A loose `.mid` or `.kar` file plays too, with one part per channel.
- **PM Package Builder**, a tool for curators to listen to songs, inspect their channels, and define
  and test their parts.
- **MIDI in and out**, optional at build time: play through an external synthesizer, and see the keys
  you press light up on screen.

It runs on Windows, macOS and Linux first. It is built in Rust with SDL3, following the approach of
[KaraokeMachine](https://github.com/rrgmc/karaokemachine).

## Documents

- [`docs/PLAN.md`](docs/PLAN.md): the original idea.
- [`docs/specs/`](docs/specs/): specs, starting with the first version.
- [`docs/references.md`](docs/references.md): similar apps that inspired it.
