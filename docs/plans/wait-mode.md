# Plan: wait mode

**What**: the song stops at each note of the wait lane until the player strikes it on a MIDI
instrument. Why, and what is settled, is [the
decision](../decisions/playback.md#the-song-can-wait-for-the-players-notes-on-one-lane); this file
is how it will be built, and is deleted when it is.

## How it works

**The wait is in the sequencer, on the audio thread**, beside the other practice aids. Having the
app send `Pause` and `Play` was turned down: a pause ends every note sounding, the app looks only
once a frame, and the song would overshoot the note by up to a buffer.

- **Wait points**: a sorted list of `(time_us, keys)` for the wait lane's parts, built on the UI
  thread from the song, its parts and the lanes. Note-ons of those parts starting within a short
  window (about 40 ms, to be measured on recorded files) of the first are one point, at the
  first's time. Melodic keys and drum keys are kept apart, as the input keeps them
  (`Midi::held` and `Midi::held_drums`). It is rebuilt when the wait lane or its parts change, and
  sent as `Command::Wait(Option<Arc<WaitPoints>>)`, the old list handed back through `Retired`
  to be dropped off the audio thread, as a song is.
- **Presses, not held keys**: the input today gives only which keys are held, read once a frame,
  which loses a quick tap and cannot tell a repeated note from a held one. The input's callback
  will also count each key's note-ons in atomics (`[AtomicU32; 128]` for melodic keys and as many
  for drums), on the channels read, after the same filter as the held keys. The type lives in
  `pm-audio`, which has no `midir`, and is handed to `pm-midi` with the queues, as the thru queue is.
  Nothing locks or allocates.
- **The gate**: in `Sequencer::advance`, when the target passes the next wait point and its keys
  have not all been struck since the last point cleared (each key's count differs from the
  snapshot taken then), the sequencer sends what is before the point, stops its position on it and
  reports waiting. The synthesizer keeps rendering, so what sounds rings on; the beats, and so the
  metronome, stop with the position. Once every key is struck it takes a new snapshot and goes on.
  Transpose: the point's keys are compared transposed, as they are sent.
- **The lag allowance**: the sequencer runs ahead of what is heard by `Shared::heard_lag_us` (30 to
  40 ms on a desktop). Stopped exactly at the point, it waits that long even for a player exactly
  in time. So when the keys come within the lag (plus a small tolerance) of the stop, the
  sequencer moves on by the time it waited, as though it never stopped; the events at the point go
  out at once, heard one output latency after the key, as thru's are. A key struck before the
  sequencer reaches the point already counts, so it never stops at all.
- **Telling the app**: `Shared::waiting` (an `AtomicBool`) and the keys awaited (two `AtomicU64`s
  each, melodic and drums). The app's clock (`pm-machine-core/src/clock.rs`) stops carrying the
  position forward while waiting, as it does during a count-in, or the falling notes would run
  past the point and jump back.
- **Seeks and the loop**: a seek finds the next point by binary search and takes a fresh snapshot,
  so the loop's jump to A waits again at A's first note.

## The lanes

- **`Lanes` keeps the wait lane** as an `Option<Letter>`, holding the invariant itself: some while
  a lane of notes or of drums exists, the first such lane made taking it, the lowest letter taking
  over when it goes. A lane coming back from `gone` does not take it back. It is saved in the song's
  last setup and in views with the lanes; a view saved before has none, and takes the lowest letter.
- **Wait mode itself** is kept per song in the last setup beside the speed (`practice.rs`), not in
  views.
- **The hourglass** is drawn beside the letter badge on every lane that can wait, while wait mode
  is on: lit on the wait lane, dim on the others, a click on a dim one moving it. In the Lanes
  panel's lane headers, on the stage's lanes, and in the compact layout.

## Milestones

1. **The engine** (*done* 2026-12-14): the press counts, `WaitPoints`, the gate, the lag allowance, `Shared::waiting`
   and the keys awaited; `pm-audio` and `pm-midi` tests with no device (a chord, a repeated key,
   a held key struck again, an early key, a key within the lag, a seek, the loop, transpose,
   drums). The `play` example's `--in` checks it end to end on a loopback port.
2. **The app** (*done* 2026-12-14): the wait lane in `Lanes` and the saved setups, the switch in the Practice panel
   (greyed with its hint while no input is connected), `Shift+W` and `--wait`, the hourglass, the
   clock stopping, the awaited keys shown on the screen's keyboard, the notice and the pause when
   the input is lost, the catalog keys for every locale, and the switch on the admin page through
   `pm-api`. Updates [`GUIDE.md`](../GUIDE.md) and the architecture notes, adds a changelog
   fragment.
3. **On a device**: played with a keyboard on the desktop over USB and Bluetooth MIDI, and on the
   iPad, to set the chord window and the lag tolerance by feel.

## Settled while planning

- **A simplified lane waits for what it draws** (2026-12-14): the wait points are built from the
  lane's simplified notes (the same merge `pm-display` draws, so the two cannot disagree) when its
  Simplify is on, rebuilt when the setting changes.
- **The keys awaited** light on the screen's keyboard in the lane's color, pulsing, each turning
  solid once struck (2026-12-14). The keys struck since the stop come with the keys awaited in
  `Shared`, so the screen needs no counts of its own.
