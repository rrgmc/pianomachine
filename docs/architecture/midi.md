# MIDI: out to a synthesizer, in from an instrument

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/`](../decisions/); this file says how the thing is built.

MIDI is the app's optional `midi` Cargo feature
([decision](../decisions/playback.md#midi-in-and-out-are-a-build-feature)). Two crates take part:

- **`pm-audio`** routes the song to a MIDI queue instead of the synthesizer, with no `midir`; see
  [MIDI out from the audio thread](audio.md#midi-out-from-the-audio-thread). It is the same crate
  in every build.
- **`pm-midi`** owns the ports through `midir`. Only the app's `midi` feature depends on it, so a
  build without the feature compiles no `midir`. It is a workspace member, so `task check` builds,
  lints and tests it either way; `task check-midi` covers the app's own code behind the feature.

Its code is copied from TickTapDrum's `dm-midi` and renamed, not shared
([decision](../decisions/foundations.md#code-from-karaokemachine-is-copied-not-shared)), and cut
down: no virtual port, no Active Sensing watch, no style transfer.

## The thread

`Midi::start(queues)` takes the ends of `pm-audio`'s queues (`AudioOutput::open_with_midi`) and runs
one thread, `midi`, which owns both connections. It takes requests on an `mpsc` channel
(`select_output`, `select_input`, stop on drop) and reports through `Status` (`Off`,
`Connected(name)`, `Missing`, `Failed(reason)`) behind a mutex the app reads each frame. The audio
thread never touches either.

When the audio output fails and the app opens another, `Midi::replace_queues` hands the thread
the new player's queue (what the old one held is sent first) and swaps the thru queue's producer
under the mutex the input's callback uses; the ports stay open. `Midi::notes_off`, sent when the
old output is dropped, ends what the dead player left sounding on the port, as a pause does.

Each turn it: takes requests; every second looks at the port lists; drains the audio thread's
queue into a pending list (or drops it while no output is open); sends what is due; and sleeps
until the next message is due, at most 1 ms with an output open (10 ms without).

## Out

- **Order**: `Pending` keeps messages in the order the player sent them, and sends each once it
  and everything before it are due, so a reset can never overtake the notes before it, however the
  callback's latency estimate wavers.
- **Late messages**: a note-on more than 50 ms late is dropped, so a stall does not burst stale
  notes; everything else goes however late, since programs and controllers are the instruments'
  state and note-offs end notes.
- **Reset and pause**: `Sounding` keeps which notes the port has sounding. `NotesOff` (a pause)
  (also the song's end) sends a note-off for each, then on every channel the sustain and
  sostenuto pedals lifted and All Notes Off; `Reset` (a seek, the loop's jump,
  a new song, leaving the port) sends that, then per channel All Sound Off, Reset All Controllers,
  bank 0, program 0, volume 100, pan center and bend center, as `rustysynth`'s `reset` leaves a
  channel. The sequencer then sends the instruments of the new position, as for the synthesizer.
- **Choosing another output** silences the old one (note-offs) before closing it.

### Latency

Messages are due when the audio they stand for would be heard: the callback's time plus the
output latency the device reports (see [audio.md](audio.md#midi-out-from-the-audio-thread)). So
**MIDI out adds the audio output's latency**, which keeps it in step with the built-in click and
with the screen, which leads the sound by the same amount on the built-in synthesizer. Measured
on Windows (WASAPI shared mode, 48 kHz) with `pm-midi`'s `play` example on 2026-11-30:

| | |
|---|---|
| Output latency the device reports | about 32 ms |
| Lateness of sending, from due to handed to the system | mean 1.4–1.5 ms, max 2.7–3.1 ms, all within 5 ms (358–390 messages, to the Microsoft GS Wavetable Synth and to the Windows MIDI Services loopback) |

What the receiving synthesizer adds is its own and was not measured (the GS Wavetable Synth is
known for a large one). The lateness of sending is the thread's sleep; spinning the last
millisecond would cut it, at a core's cost.

## In

- **The callback** (on `midir`'s thread) keeps a `HeldKeys` per connection: note-on with a
  velocity sets a key, note-off or note-on with velocity 0 clears it, All Notes Off and All Sound
  Off clear the channel, System Reset clears all. The sustain pedal is not a key held. The union
  over the channels other than the drum channel goes into two `AtomicU64`s that `Midi::held`
  reads each frame with no lock; the drum channel's keys into two more, read by
  `Midi::held_drums`, which mark the drum pads.
- **Connections are numbered**; the callback of one being closed is ignored, and closing clears
  the keys, so a lost input never leaves keys lit.
- **Thru**: `ThruFilter` lets note-ons and the sustain pedal through while thru is on, and
  whatever ends a note or pedal it let through even after thru is off, so nothing hangs. They go
  into `pm-audio`'s thru queue, which the player plays where the song goes. The queue's producer
  and the filter share one mutex (`ThruOut`), locked by the callback for each message, by the
  thread when it closes the input, and by `replace_queues`; never by the audio thread. The input
  ignores SysEx, clock and Active Sensing.
- **An input closed** (lost, or another chosen) ends what thru let through and is still down:
  `ThruFilter::release` gives a note-off for each key and the pedal up for each channel, pushed
  into the thru queue, so a note held when the cable is pulled does not sound on.

## Ports coming and going

- **Names**: `pm-midi` lists ports by the system's name, with a name the system repeats (two of
  the same device; Windows MIDI Services' loopback pair) numbered from the second, `NAME #2`, in
  the system's order (`unique_names`), so each port has a name to choose it by, and a name finds
  its port again.
- **Matching**: `--midi-out NAME` and `--midi-in NAME` are patterns: the port named exactly so,
  else the first whose name equals it or contains it ignoring case (`find_port`). The keys cycle
  "none, then each port" (`next_choice`), and the app's port list picks from the same names;
  both choose exact names.
- **Checks**: every second `Link::check` compares the list with the choice: a matching port not
  open is opened; an open one no longer listed is lost (closed, `Missing`, looked for again); a
  failed send loses the output at once. Windows' MIDI API notices an unplugged device only by its
  absence from the list or a failed send.
- **The app follows the status** with `Follow`, one per direction: when the output's status turns
  connected or not, it sends `Command::MidiOut` (the fallback to the built-in synthesizer and the
  switch back) and shows the notice; `status_tag` gives the status line's "Out: …" and "In: …".

## Tests without devices

The pure parts are tested on their own: port matching, numbering and cycling (`ports`), the
open/keep/lost decisions over fake port lists (`link`), the fallback and its notices (`follow`),
ordering, late drops, reset and pause messages (`schedule`), held keys and thru (`held`), and in
`pm-audio` the order of what the player queues on a seek, a mute, a pause and a switch. The thread
is tested against a port that is not there. The `play` example checks the rest on real ports: with
`--in` on a loopback port it checks MIDI in end to end.
