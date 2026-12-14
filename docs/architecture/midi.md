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
down: no virtual port, no style transfer. The Active Sensing watch (`liveness`) came over on
2026-12-01. The output level (`level`) is this app's own.

## The thread

`Midi::start(queues)` takes the ends of `pm-audio`'s queues (`AudioOutput::open_with_midi`) and runs
one thread, `midi`, which owns both connections. It takes requests on an `mpsc` channel
(`select_output`, `select_input`, stop on drop) and reports through `Status` (`Off`,
`Connected(name)`, `Missing`, `Failed(reason)`) behind a mutex the app reads each frame. The audio
thread never touches either.

When the audio output fails and the app opens another, `Midi::replace_queues` hands the thread
the new player's queue (what the old one held is sent first) and swaps the thru queue's producer
and the key presses under the mutex the input's callback uses; the ports stay open. `Midi::notes_off`, sent when the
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
- **Reset and pause**: `Sounding` keeps which notes the port has sounding, and which channels
  the song has sent to since the last reset (*touched*). `NotesOff` (a pause, also the song's
  end) sends a note-off for each note, then on every touched channel the sustain and sostenuto
  pedals lifted and All Notes Off; `Reset` (a seek, the loop's jump, leaving the port) sends
  that, then per touched channel All Sound Off, Reset All Controllers, bank 0, program 0, volume
  100, pan center and bend center, as `rustysynth`'s `reset` leaves a channel, and leaves no
  channel touched. The sequencer then sends the instruments of the new position, as for the
  synthesizer.
- **A new song** (`SongReset`, from the player's song load) sends the note-offs, then GM System
  On and the same 100 ms pause as a port just opened, and leaves no channel touched and every
  drum part as General MIDI has it. That also puts back what `Reset` leaves: the RPN settings
  and the reverb and chorus sends, which Reset All Controllers keeps, and channel 10's bank. A
  port that refuses the SysEx gets `Reset` instead.
- **Drum parts**: a song's `DRUM_PART` event reaches the port as `MidiMessage::DrumPart` and goes
  out as the GS "Use for Rhythm Part" SysEx (`pm_song::drum_part_sysex`, device 10h). The worker
  keeps which channels it has told the device are drums; a `Reset` first sends the SysEx that puts
  each changed one back as General MIDI has it, so the reset's bank and program reach a channel of
  the right kind, and a seek's chase then sends the drum parts of the new position.
- **Only touched channels**: a port just opened counts all sixteen as touched, since another
  program may have left any of them changed, so the first reset is the full 176 messages. Later
  ones cover only the song's channels. A full reset at every seek held up the notes after it:
  over a Bluetooth MIDI adapter, 176 messages take 2.5 to 6 ms to hand over, and the first
  notes waited behind them. The batch's own messages are not passed to `Sounding::track`, which
  would mark every channel touched again.
- **A repeated note-on ends the earlier note first**: a note-on for a key `Sounding` has
  sounding on its channel goes out after that key's note-off (`Sounding::end_first`), as the
  song's own note pairing reads a repeat. Songs have overlapping notes on one key, and drum
  tracks that send no note-offs; TickTapDrum found that an arranger keyboard given note-ons it
  never saw end went silent about 20 seconds into a beat, probably out of voices.
- **The level**: `level::Level` is a percentage, 10 to 100, full at the start
  ([decision](../decisions/playback.md#midi-in-and-out-are-a-build-feature)). Every message on
  its way to the port goes through `Level::apply`, which scales the value of a channel volume
  (controller 7) and leaves everything else as it is, the reset's volume 100 included. `Sounding`
  keeps the volume the song last set on each channel, as the song wrote it, and `Midi::set_level`
  has the worker send those again, scaled, so a change is heard without waiting for the song's
  next volume message; they go past the `Thinner`, which knows what the song set and not what the
  level made of it. The level is the only thing that makes MIDI out differ from the built-in
  synthesizer, which never sees it.
- **Choosing another output** silences the old one (note-offs) before closing it.
- **General MIDI mode**: a port just opened gets GM System On, then the thread sleeps 100 ms
  (`GM_SYSTEM_ON_PAUSE`) before anything else; a port that refuses the SysEx is used as it is.
  The Active Sensing watch counts the reset as heard (`Watch::excuse`), so a keyboard that pauses
  it while resetting is not taken for switched off.
  Without it a Yamaha keyboard played channel 10 as a piano whenever a bank select 0 reached it
  ([decision](../decisions/playback.md#midi-in-and-out-are-a-build-feature)). The reset leaves
  bank select out on channel 10 (`DRUM_CHANNEL`) for the same reason. TickTapDrum never met this:
  it sends the drum channel a program change and never a bank select.

### Latency

Messages are due when the audio they stand for would be heard: the callback's time plus the
output latency the device reports (see [audio.md](audio.md#midi-out-from-the-audio-thread)). So
**MIDI out adds the audio output's latency**, which keeps it in step with the screen (and with the click, which goes
to the port with the song), which leads the sound by the same amount on the built-in synthesizer. Measured
on Windows (WASAPI shared mode, 48 kHz) with `pm-midi`'s `play` example on 2026-11-30:

| | |
|---|---|
| Output latency the device reports | about 32 ms |
| Lateness of the song's messages, from due to handed to the system (2026-12-01) | mean 0.39–0.44 ms; a song of 912 messages all within 2 ms (worst 1.9 ms), a scale's 100 within 5 ms, to a keyboard through a Yamaha MD-BT01 Bluetooth adapter |

`Lateness` counts only the song's own messages. A reset or pause batch goes out back to back, so
counting it measured the time the batch took, not the thread: the 2026-11-30 figures (mean
1.4–1.5 ms, max about 3 ms, to the GS Wavetable Synth and the Windows MIDI Services loopback)
were mostly that. TickTapDrum's `engine` example, run on the same PC to the same adapter the same
day, gave a median of 0.38 ms and a worst of 0.70 ms, so the thread's sleep is not the limit. The
worst cases left are the first notes after the full reset on opening a port.

**On macOS (Apple silicon, 2026-12-01)** the `play` example ran to a keyboard through the same
MD-BT01 Bluetooth adapter, which Core MIDI lists as one output and one input of the same name.
The device reported about 15 ms of output latency at 44.1 kHz. A scale's 84 messages all went out
within 1 ms (mean 0.14 ms, worst 0.27 ms), and the person heard it on the keyboard. With `--in`,
the app counted 173 key presses played on the keyboard in 30 seconds, at most 4 held at once and
none left held at the end.

What the receiving synthesizer adds is its own and was not measured (the GS Wavetable Synth is
known for a large one), nor was the Bluetooth radio's time after sending.

**Bluetooth drags in busy passages; USB does not (2026-12-01).** The same keyboard, played the
same song (about 110 messages a second on average, 82 in its busiest 100 ms, 3,846 pitch bends)
by USB and through the Bluetooth adapter, back to back: the person heard USB tight and Bluetooth
dragging a little in the busy parts, while a sparse scale sounded even over Bluetooth. `Lateness`
was the same both ways (every message within about 5 ms), so the delay is added after the
message leaves the app, in Windows MIDI Services' Bluetooth transport (a preview) or the radio.
The 5-pin cable behind a DIN adapter is part of it: 31,250 baud carries about 1,000 three-byte
messages a second, so the song's busiest 100 ms fill about 80% of it before the radio. The
thinning below, in the same passage, left out 1,440 of 3,634 messages and sounded tighter; USB
needs none. A keyboard that plays dense songs is best connected by USB.

### Thinning for a slow link

`--midi-thin` ([decision](../decisions/playback.md#midi-in-and-out-are-a-build-feature)) or
the `W` key, `Midi::set_thin`, off by default. `thin::Thinner` keeps the last controller values and pitch bend
per channel and leaves out a song message that repeats one; controllers whose repeat means
something always go (`always_sent`: bank select, data entry, its increments, RPN/NRPN numbers,
channel mode), and Reset All Controllers forgets its channel. A reset, a pause or a port opened
forgets everything. A pitch bend is also left out when `Pending::bend_waits` finds a newer bend
on its channel due within `BEND_WINDOW` (5 ms): the player queues a callback ahead, so the newer
one is usually already waiting. Left-out messages count in `Lateness::thinned`, not as sent.

On that PC the keyboard's USB port first did not appear: an old vendor USB-MIDI driver (2015)
had taken it and failed to load (Device Manager's Code 39). Removing that driver package
(`pnputil /delete-driver <oemN.inf> /uninstall`) let Windows' own class driver take it, and it
was listed as "Digital Keyboard".

## In

- **The callback** (on `midir`'s thread) keeps a `HeldKeys` per connection: note-on with a
  velocity sets a key, note-off or note-on with velocity 0 clears it, All Notes Off and All Sound
  Off clear the channel, System Reset clears all. The sustain pedal is not a key held. The union
  over the channels other than the drum channels (10, unless the input sends a GS "Use for Rhythm
  Part" SysEx, or a reset, of its own) goes into two `AtomicU64`s that `Midi::held`
  reads each frame with no lock; the drum channels' keys into two more, read by
  `Midi::held_drums`, which mark the drum pads.
- **Key presses**: each note-on with a velocity, on a channel read, bumps the key's count in
  `pm-audio`'s `Presses`, the drum channels' (by the `HeldKeys` rule above) apart, for
  [wait mode](audio.md#wait-mode). A key sounding on several channels at once (an arranger's
  layered voices) counts once per channel, which the gate takes as one strike; a note-off
  counts nothing.
- **Connections are numbered**; the callback of one being closed is ignored, and closing clears
  the keys, so a lost input never leaves keys lit.
- **Channels read** (`channels`): `Tap::hear` drops what `passes` refuses for the channels
  read, `effective(chosen, yamaha)`: those of `--midi-in-channels` (`Midi::set_input_channels`),
  else 1 to 4 once the input sent a SysEx starting `F0 43` (Yamaha), else all. A refused
  channel's note-offs, pedal up and All Notes Off still go through. The input now lets SysEx in
  (`Ignore::Time` only) to see Yamaha's; the flag is cleared when another input opens.
- **Thru held back**: each turn the thread sets `Tap::thru_held` when the input open is the
  output open (`thru_held_back`, by name); the callback then counts thru as off, so the filter
  still ends what it let through before. `Midi::thru_held` gives the app its tag and notice.
- **Thru**: `ThruFilter` lets note-ons and the sustain pedal through while thru is on, and
  whatever ends a note or pedal it let through even after thru is off, so nothing hangs. They go
  into `pm-audio`'s thru queue, which the player plays where the song goes. The queue's producer,
  the filter and the presses share one mutex (`ToPlayer`), locked by the callback for each
  message, by the thread when it closes the input, and by `replace_queues`; never by the audio
  thread, which reads the presses' atomics. The input
  ignores SysEx and clock; Active Sensing goes to the watch below and nowhere else.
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
  "none, then each device's port" (`next_choice` over `device_ports`, which leaves out what
  `is_software_port` names the system's own: GS Wavetable, General MIDI Synth, loopbacks, IAC,
  Midi Through), and the app's port list picks from every name; both choose exact names.
- **Checks**: every second `Link::check` compares the list with the choice: a matching port not
  open is opened; an open one no longer listed is lost (closed, `Missing`, looked for again); a
  failed send loses the output at once. Windows' MIDI API notices an unplugged device only by its
  absence from the list or a failed send.
- **A keyboard switched off but still listed**: some keyboards send Active Sensing (`FE`)
  about 5 times a second, and when one is switched off the messages stop at once, but Windows
  (and the Bluetooth adapter) may keep the port listed, and sends to it keep "working", for half
  a minute or more; after that the old connections may stay dead even once it is back. So the
  thread watches the Active Sensing of the output's own device (`liveness::Watch`, copied from
  TickTapDrum): heard on the chosen input when that is the same port, or else on a *listener*,
  an input opened on the output's name only for it (a port takes one connection, so the
  listener gives way when the same port is chosen as the input). Once Active Sensing has been
  heard, a second without it drops the output (`Missing`, so the app falls back to the built-in
  synthesizer), and at each check the input that hears it is opened afresh until Active Sensing
  returns; only then is the output opened again. A device that never sends Active Sensing is
  never judged this way. The listener holds the output device's input while an output is chosen,
  so another program cannot open that input meanwhile.
- **The app follows the status** with `Follow`, one per direction: when the output's status turns
  connected or not, it sends `Command::MidiOut` (the fallback to the built-in synthesizer and the
  switch back) and shows the notice; `status_tag` gives the title row's "Out: …" and "In: …".
  Both are values (`Notice`, `Tag`), worded by the app in the language it speaks; its
  `MidiState::tags` pairs each tag with the direction a click on it lists the ports of.

## Tests without devices

The pure parts are tested on their own: port matching, numbering and cycling (`ports`), the
open/keep/lost decisions over fake port lists (`link`), the Active Sensing verdicts over
fake times (`liveness`), the fallback and its notices (`follow`),
ordering, late drops, reset and pause messages (`schedule`), the level's scaling (`level`),
held keys, thru and the presses counted (`held`, `worker`), and in
`pm-audio` the order of what the player queues on a seek, a mute, a pause and a switch. The thread
is tested against a port that is not there. The `play` example checks the rest on real ports: with
`--in` on a loopback port it checks MIDI in end to end.
