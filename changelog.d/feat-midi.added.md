- MIDI out and in, in builds with the `midi` feature (`cargo build --features midi`, or
  `task run-midi`): **O** plays the song through a MIDI output (an external synthesizer or module)
  instead of the built-in synthesizer, with the same timing, mutes, speed, loop and transpose;
  **I** picks a MIDI input whose keys, as you press them, are marked on the on-screen keyboard;
  **T** plays what you play on the input with the song (thru). `--midi-out NAME`, `--midi-in NAME`
  (a name or part of one) and `--midi-thru` set them at the start. A lost output falls back to the
  built-in synthesizer and a lost input stops marking keys, each with a notice, until the port
  returns. `task midi-ports` lists the ports.
