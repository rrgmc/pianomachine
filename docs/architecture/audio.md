# Audio: the sequencer and the player

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/`](../decisions/); this file says how the thing is built.

## The real-time rule

**Nothing reached from the audio callback allocates, locks or does I/O.** A glitch is heard at once,
and an allocation or a lock in the callback is how one happens. So:

- songs, parts and synthesizers are built on the UI thread and **handed over** through an `rtrb`
  lock-free queue of `Command`s;
- what the player replaces (an old song, an old synthesizer, old wait points) is **handed back** on a second queue,
  `Retired`, and dropped on the UI thread by `AudioOutput::collect_retired`;
- the two threads share only atomics, in `Shared`.

## `pm-audio`'s modules

- **`sequencer`**: `Sequencer::advance(elapsed_us, &Mutes, sink)` sends the song's events that fall
  due into a `MidiSink`. It needs no device and no SoundFont, so timing, seeking and muting are
  tested on their own.
- **`mutes`**: `Mutes`, one bit per part in `[AtomicU64; 4]`, set by the UI thread and read by the
  sequencer; a `generation` counter rises on every change. `NO_PART` has a bit too (255), which the
  app sets while a part is soloed, silencing the notes in no part.
- **`player`**: `Player` joins a sequencer to a `rustysynth` synthesizer and fills audio buffers. It
  runs inside the callback.
- **`click`**: `Click`, the metronome's click, a 30 ms tone with a quick fall (1760 Hz on a bar's
  first beat, 1320 Hz on the others), generated in the callback and mixed over the synthesizer.
  `set_volume` scales the next click's level by a percent within `CLICK_VOLUME_RANGE` (10–200).
- **`midi`**: the song sent to an external MIDI port instead of the synthesizer, through a queue
  to the MIDI thread, and notes from a MIDI input played through (thru); see
  [MIDI out from the audio thread](#midi-out-from-the-audio-thread). It needs no `midir`: that is
  in `pm-midi` ([`midi.md`](midi.md)).
- **`wait`**: wait mode's parts: `Presses`, the MIDI input's key counts; `WaitPoints`, where the
  song waits; and the sequencer's gate; see [Wait mode](#wait-mode).
- **`output`**: `AudioOutput::open` opens the default output device with `cpal` and runs a player on
  it; `open_with_midi` also gives the player the MIDI queues and returns their other ends. The
  stream is opened, kept and dropped on a thread of its own (`pm-audio-output`), which waits on a
  channel that the output's `Drop` closes. On Windows that thread first joins COM's multithreaded
  apartment (`com::Mta`): left alone, cpal 0.18 joins it to the single-threaded one, meant for
  threads that pump window messages, and opening again there after Bluetooth headphones went away
  failed with "Failed to get audio client" and `RPC_E_CHANGED_MODE`. That alone did not cure it:
  for cpal's virtual default device, cpal registers for device notifications, and its callbacks
  turn Windows' thread-pool threads into single-threaded apartments; once a process has a
  multithreaded apartment, activating the virtual device runs on those threads and fails with
  `RPC_E_CHANGED_MODE` for the rest of the process
  ([RustAudio/cpal#1402](https://github.com/RustAudio/cpal/issues/1402)). So on Windows the
  thread opens the default device found by its id in `output_devices()`, which is activated
  directly and registers nothing, and while it waits it reads the default's id every 500 ms: a
  different one ends the output ("the default output device changed"), and the app opens the
  new one. Elsewhere cpal's default device is opened as it is. The thread tries to open
  three times, 250 ms apart, while the device is missing or refuses, since Windows may still be
  moving to the new default. `failure` gives the first error that ended the stream, `DeviceNotAvailable` or
  `StreamInvalidated` (what Windows reports when the default device changes); other errors, such
  as underruns, are logged and the stream carries on. `cpal`'s error callback keeps it in a
  `OnceLock`, read without a lock. An output that failed is of no more use: the app drops it and
  opens another, which starts with a new player, queues and `Shared`
  ([the app](app.md#the-audio-device-lost-and-opened-again)).

## Commands and shared state

`Command`: `Load(song, parts, number)`, `Play`, `Pause`, `Seek(us)`, `Synth(synthesizer)`, and the
practice aids' settings: `Speed(percent)`, `Loop(Option<(A, B)>)`, `Transpose(semitones)`,
`Metronome(on)`, `CountIn(on)`, `ClickVolume(percent)`; `MidiOut(on)`, which sends the song to the MIDI port or back
to the synthesizer; `Wait(Option<Arc<WaitPoints>>)`, wait mode on or off; and
`WaitOctaves(reach)`, how many octaves away a key awaited may be struck. The player keeps the
speed, the metronome, the count-in and the octave reach and gives them to every song loaded; the loop, the transpose and the wait points belong to the song.

`Shared`: `song` (the `Load` number the position belongs to), `position_us`, `playing`,
`counting_in` (the clicks a count-in has still to give), `mutes`, `midi_dropped` (messages the
MIDI queue had no room for), `output_latency_us` (what the device's timestamps give) and
`heard_lag_us`: how long after the position is stored it is heard, the time from the end of
`render` to the end of the buffer's playback (`heard_at` plus the buffer, less now; the buffer alone
without timestamps); and, for wait mode, `waiting` and the keys awaited and struck
(`awaited_keys`, `awaited_drums`, `struck_keys`, `struck_drums`, each an `AtomicKeys` of two
`AtomicU64`s; `Shared::awaited()` reads them as one `Awaited`). The
UI reads the position only when `song` matches the song it shows, so a position from the previous
song is never drawn. Its own clock (`Clock` in the app) runs on the wall clock at the song's
speed and is steered a thirty-second of the way toward the reports each frame, at most 1 ms (an eighth moved
the song 7 ms off the wall clock in one frame on an iPad, which showed), never back; a gap over
150 ms, a seek or a loop, jumps at once. **Snapping to each report made the notes jump**: a device
fills buffers in uneven bursts, an iPad's more than a desktop's. After Play it waits for the
first report rather than running ahead of the music, and it is read once per frame, at the
frame's start, so how long the events took does not move it.

**The clock's target is what is heard**: the reports less `heard_lag_us` and the person's note
timing (`display.note_timing_ms`, which below zero, for a television's picture delay, may put the
target ahead of the reports), scaled by the speed. Without it the notes reached the keys
about 40 ms before they were heard on a desktop (`task latency`: 32 ms of output latency, 42 ms of
lag at 48 kHz). After Play the clock starts where the song stopped and steering takes it behind
the reports, so nothing moves back; on pause it shows the reports again, a jump of the lag forward.

## Muting

**A muted part's note-ons are not sent; everything else is**, so programs and controllers stay
right and unmuting is seamless. Each event's part comes from `Parts::event_part`, a byte, and the
mute from one bit.

**Notes already sounding when their part is muted are ended.** The player compares `Mutes`'
generation with the one it last saw; when it changed, the sequencer's `silence_muted` sends a
note-off for every sounding note of a muted part. The sequencer keeps a fixed table of the part
sounding on each channel and key sent (`[[Option<u8>; 128]; 16]`), so this needs no allocation.

`Load` must be preceded by clearing the mutes on the UI thread, since they are read as the new
song's.

## The practice aids

**They are applied by the sequencer**, so the sound and the position the screen draws from move
together, and are tested with no device.

- **Speed**: `advance` takes the real time that passed and moves the song by that times the speed
  (`set_speed`, percent, clamped to `SPEED_RANGE`, 10–400), carrying the remainder so time does not
  drift. **The position stays in the song's microseconds**, so nothing else changes: the screen
  draws notes at the song's times, and the UI's clock carries the position forward between the
  audio thread's reports at the same speed.
- **A–B loop**: `set_loop(Some((a, b)))`, ignored unless B is after A. When an `advance` would
  reach B, the events before B are sent, then the sequencer **seeks to A**, which resets the
  synthesizer, so no note is left hanging, and puts the instruments back as the song has them at
  A; the time past B is played from A. The loop is `[A, B)`: a note starting at B is not struck.
  A new song does not loop.
- **Transpose**: `set_transpose(semitones, sink)` shifts the key of every note event (note-on,
  note-off, key pressure) outside the drum parts (`Song::drum_channels`) as it is sent, clamped to 0–127, with no
  allocation. It is the player's own, **on top of a package's default transpose**, which
  `Song::transpose` has already applied to the song. Changing it first ends every note sounding,
  since their note-offs would go to the new keys. The sounding table is kept by the key sent, so
  muting ends the right key too.
- **Metronome**: with `set_metronome(true)`, every beat of `Song::tempo_map` the position passes
  is a `MidiSink::click`, accented on a bar's first beat. The sequencer keeps the index of the next
  beat as it keeps the next event's; a seek finds it again.
- **Count-in**: `start_count_in` gives the next `advance`s a bar to click before the song moves:
  the bar at the position (`TempoMap::count_in_at`: its beats, and the length of the beat there),
  at the speed. The first click is accented; the time past the bar plays the song. The player
  starts one on `Play` when the count-in is on and the position is the start or the loop's A;
  for a loop that starts up to `LOOP_LEAD_US` ahead of its beat, the count is into the beat, and the song
  comes in that much before the bar is over (`CountIn::bar_us`);
  `Pause` and a seek cancel it. `Shared::playing` is true during it, and the UI's clock does not
  carry the position forward while `counting_in` is above 0.
- **Clicks are not MIDI**: `MidiSink::click` reaches the player's `Click`, mixed over whatever the
  synthesizer renders. So the click is the same with any bank, a song's drum kit or a muted drum
  part cannot change or silence it, and it sounds with no synthesizer at all.

## Wait mode

**The song stops at each point of the wait lane until the player strikes its keys**
([decision](../decisions/playback.md#the-song-can-wait-for-the-players-notes-on-one-lane)). The
wait is in the sequencer, so nothing overshoots the note and what sounds is not cut, as a `Pause`
from the app would.

- **`Presses`**: each key's note-on count from the MIDI input, `[AtomicU32; 128]` for melodic
  keys and as many for drums. `pm_audio::midi::queues` makes it with the queues; the player holds
  one end, `MidiQueues::presses` goes to `pm-midi`, whose input callback bumps it
  ([`midi.md`](midi.md#in)). A player with no queues has counts nothing bumps.
- **`WaitPoints::new(notes)`**, on the UI thread, from the wait lanes' note-ons as `WaitNote`s
  (`time_us`, `key`, `drum`, `bent`, the `u128` of keys its bend takes it to, from
  `Bend::keys`, and `hand`, 0 for the wait lane or 1 for the second with both hands) in song
  microseconds and untransposed keys: notes starting within `CHORD_WINDOW_US` (40 ms) of a
  point's first are one point at the first's time, whichever hand's; each point is
  `(time_us, keys, drums)`, `keys` a `[u128; HANDS]` (each hand's, a key both play in both, with
  each hand's `bass` beside it) and `drums` a `u128`, sorted, plus the range of its `(key, bent key)` pairs
  in one `Vec` beside the points (`WaitPoints::bends`). `Command::Wait(Some(points))` hands them over;
  the ones replaced go back through `Retired::Wait`, as do a song's on `Load`, which does not
  wait until told again.
- **The gate**: `Sequencer::set_wait` starts it at the first point not yet passed, with a
  snapshot of every count. When `advance`'s target reaches the next point and not every key has a
  count that differs from the snapshot, it sends what is before the point and stops the position
  on it. Melodic keys are compared transposed, as they are sent; drums never are; mutes do not
  matter. A drum key counts struck on either count, the drums' or the melodic keys': a keyboard
  read on its hands' channels (a Yamaha arranger's 1 to 4) never sends channel 10 and plays a kit
  as keys there, so a lane of drums waited for ever on it. A drum pad never counts for a key.
  A melodic key counts struck when its count, or that of a key its bend takes it to, or of either
  up to the reach's octaves away, moved (`Sequencer::set_wait_octaves`: 1 by default,
  `WAIT_OCTAVES`; 0 the key alone; `ANY_OCTAVE` any), each key struck standing for one awaited
  key only: `wait::match_keys` pairs the keys awaited with those struck (each to its own key
  moved by the chord's shift first, `chord_shift`, then augmenting paths, nearest first, the keys
  a key bends to after its own, on fixed 128-key arrays with no allocation, no deeper than the
  keys awaited), so a chord's two octaves of one note need two keys, and a bent B and a C beside
  it two keys among B and C. With both hands, `match_keys` takes each hand's keys as slots of
  their own (a key both hands await once, as the first's), with each hand's own `chord_shift`
  (the other hand's keys struck as written left out of it) and its own optional keys (`Doubles`,
  `one_note`), sharing one holder array, so a C in each hand needs two keys; `Awaited::complete`
  checks each hand. `Awaited` still names the keys as sent, which the screen lights;
  `Awaited::also` the keys bent to of those not yet struck, which it rings faintly
  (`Shared::also_keys`), and `Awaited::bent` every key bent to, which is no wrong note
  (`Shared::bent_keys`). While stopped nothing is sent, so what sounds rings on, the beats (and the metronome)
  stop, and the synthesizer renders on. While stopped, `Gate::wait_more` counts the time waited
  and how many of the point's keys are struck; when some are and none more for `CHORD_RESET_US`
  (a second of real time), it takes a new snapshot, so they must be struck again. Once every key is struck the point is passed and a new
  snapshot taken; a key struck before the position reaches its point counts, so a player ahead is
  never stopped, while a key held from before has to be struck again.
- **The lag allowance**: the sequencer runs `Shared::heard_lag_us` ahead of what is heard, so a
  player exactly in time strikes a key that long after the stop, and later still by the person's
  note timing when it is later (the app stores it in `Shared::strikes_later_us` each frame). The
  player gives the sequencer the two together each block (`set_heard_lag`), and the gate counts the real time waited from when the
  position reached the point. Keys arriving within the lag plus `LAG_TOLERANCE_US` (60 ms) move
  the song on by all of it, scaled by the speed, as though it never stopped, the events in
  between sent at once; later, it plays on from the point.
- **Seeks and the loop**: a seek (and so the loop's jump to A) finds the next point by binary
  search and takes a fresh snapshot, so the loop waits again at A's first note. Pausing clears
  `Shared::waiting`; playing on seeks to the position, which waits there afresh, a key struck
  during the pause not counting. A count-in clicks before the gate is reached.
- **Real time**: the gate allocates nothing: the points and the counts are shared (`Arc`), the
  snapshot is a fixed `[[u32; 128]; 2]` inside the sequencer, and a point's keys are walked bit
  by bit.

## Seeking

`Sequencer::seek` resets the synthesizer, then brings the instruments to where the song has them at
the new position. Notes already sounding there are not struck again. The table of sounding notes is
reset.

**A seek sends the state, not the history.** `chase::Chase` hears every program, controller,
channel pressure and pitch bend before the position and keeps the last of each per channel, in
fixed arrays inside the sequencer (filled in place: nothing allocates on the audio thread, where
the player makes a sequencer for each song loaded). Then it sends, channel by channel:

1. the channel's last drum part change (`pm_song::DRUM_PART`), if the song made one, so what follows
   finds the channel's kind set;
2. the bank (controllers 0 and 32) as it was when the program was chosen, the program, and the
   bank as it is at the position if it changed since: a synthesizer that applies the bank at the
   program change and one that applies it at the next note (`rustysynth`) both end up right;
3. every other controller's last value, by number;
4. each RPN and NRPN parameter given data (pitch-bend range, tuning, a GS drum key's pitch), in the
   order first used: its number, then its last data entry MSB (6) and LSB (38); up to
   `chase::PARAMS` (32) per channel;
5. the parameter selection as the song left it, the kind selected last sent last, so a later data
   entry goes where it would have;
6. the channel pressure and the pitch bend.

Reset All Controllers (121) makes it forget what 121 resets (modulation, expression, the four
pedals, the selection, pressure and bend), which the sink's own reset has left at the same
defaults. All Sound Off and All Notes Off are left out: nothing sounds after a reset. Data
increment and decrement (96, 97), whose result depends on the value before, and a 33rd parameter
on a channel make the seek send everything in order instead, as it did before.

Over 3,000 real MIDI and KAR files, a seek to the middle sent on average 560 messages
and at most 13,996 before; it sends 72 and at most 886 (2026-11-30).

## MIDI out from the audio thread

**The audio callback stays the clock when the song goes to a MIDI port**, so the timing, the
mutes, the practice aids and seeking are the sequencer's, unchanged, and the metronome's click
stays on the built-in audio. Only the sink changes: with `Command::MidiOut(true)`, what the
sequencer sends goes into an `rtrb` queue of `MidiEvent`s (`MIDI_QUEUE_CAPACITY`, 32 768) instead
of the synthesizer, which is no longer rendered. The callback calls no MIDI API: a thread in
`pm-midi` drains the queue and sends each message when it falls due.

- **When a message is due**: `output` reads the device's timestamps in each callback (from the
  callback to playback, at most 0.5 s) and calls `Player::set_heard_at`; each 64-frame block's
  messages are due when that block would be heard. So a note sent to the port sounds when the
  synthesizer's would have, in step with the screen; the cost is that MIDI out is
  as late as the audio output is. Reading the clock takes no lock and does no I/O.
- **Resetting a port**: a synthesizer's `reset` becomes `MidiMessage::Reset`, which the MIDI thread
  turns into messages (note-offs for what it sent, then per channel All Sound Off, All Notes Off,
  Reset All Controllers, bank 0, program 0, volume 100, pan center, bend center). A seek or the
  loop's jump to A is that reset followed, as for the synthesizer, by the instruments of the
  position ([Seeking](#seeking)): a few dozen messages per channel at most, so it goes out
  quickly even on a 31.25 kbaud DIN port. Pausing and the song's end send `NotesOff`.
- **Pausing and the end**: both end every note sounding, with the sustain (64) and sostenuto (66)
  pedals lifted on every channel first: `rustysynth`, like a MIDI device, holds a note it is told
  to end while a pedal is down, and songs do end with the pedal down. Playing on after a pause
  seeks to the position, which puts the pedals, and every other controller, back.
- **Switching**: `MidiOut(on)` resets the output left, so nothing hangs on it, and seeks to the
  position, which brings the output taken to the song's instruments there. A new synthesizer
  while the song is on MIDI is brought there when it comes back.
- **Thru**: a second queue, from the MIDI input, holds channel messages played where the song goes
  (the synthesizer or the port), every block.
- **A full queue** drops the message and counts it in `Shared::midi_dropped`; it only fills if the
  MIDI thread stops, or a seek that has to replay everything (see [Seeking](#seeking)) in a
  song with tens of thousands of controller messages.

## The synthesizer

`rustysynth` comes from a fork on a git branch, as KaraokeMachine's: it keeps SF2 modulators,
falls back to the same drum kit in bank 128 when a file names a drum bank the font lacks, and
loads banks leniently. It is unusable unoptimized, so the dev profile builds it at `opt-level = 2`;
a debug build otherwise underruns the device.

The fork's percussion channel used to be fixed at channel 10. A song's `DRUM_PART` event reaches it
as `Synthesizer::set_percussion_channel`, which makes the channel play the drum banks (its bank
select plus 128, the kit chosen by program) or the melodic ones; `reset` makes channel 10 the only
percussion channel again, which is what a seek or a new song starts with.

The bank the apps fall back on, GeneralUser GS, is the `pm-bank` crate: the `.sf2` compiled in
with `include_bytes!` and `pm_bank::load` parsing it, once, at startup. Its test checks the
embedded file has every General MIDI program and the drum kit.

The real-SoundFont test (`tests/soundfont.rs`) reads the bank from `PM_SOUNDFONT` and is skipped
without it: it checks that notes sound, and that muting, unmuting with a seek, and pausing silence
them; and that a channel made a GS drum part sounds as channel 10 does.
