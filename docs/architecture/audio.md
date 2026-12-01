# Audio: the sequencer and the player

> Part of the [architecture notes](../ARCHITECTURE.md). Product decisions live in
> [`docs/decisions/`](../decisions/); this file says how the thing is built.

## The real-time rule

**Nothing reached from the audio callback allocates, locks or does I/O.** A glitch is heard at once,
and an allocation or a lock in the callback is how one happens. So:

- songs, parts and synthesizers are built on the UI thread and **handed over** through an `rtrb`
  lock-free queue of `Command`s;
- what the player replaces (an old song, an old synthesizer) is **handed back** on a second queue,
  `Retired`, and dropped on the UI thread by `AudioOutput::collect_retired`;
- the two threads share only atomics, in `Shared`.

## `pm-audio`'s modules

- **`sequencer`**: `Sequencer::advance(elapsed_us, &Mutes, sink)` sends the song's events that fall
  due into a `MidiSink`. It needs no device and no SoundFont, so timing, seeking and muting are
  tested on their own.
- **`mutes`**: `Mutes`, one bit per part in `[AtomicU64; 4]`, set by the UI thread and read by the
  sequencer; a `generation` counter rises on every change.
- **`player`**: `Player` joins a sequencer to a `rustysynth` synthesizer and fills audio buffers. It
  runs inside the callback.
- **`click`**: `Click`, the metronome's click, a 30 ms tone with a quick fall (1760 Hz on a bar's
  first beat, 1320 Hz on the others), generated in the callback and mixed over the synthesizer.
- **`output`**: `AudioOutput::open` opens the default output device with `cpal` and runs a player on
  it.

## Commands and shared state

`Command`: `Load(song, parts, number)`, `Play`, `Pause`, `Seek(us)`, `Synth(synthesizer)`, and the
practice aids' settings: `Speed(percent)`, `Loop(Option<(A, B)>)`, `Transpose(semitones)`,
`Metronome(on)`, `CountIn(on)`. The player keeps the speed, the metronome and the count-in and gives them to every
song loaded; the loop and the transpose belong to the song.

`Shared`: `song` (the `Load` number the position belongs to), `position_us`, `playing`,
`counting_in` (the clicks a count-in has still to give), `mutes`. The
UI reads the position only when `song` matches the song it shows, so a position from the previous
song is never drawn. It smooths the position between buffer reports with its own clock, never by
more than a buffer's worth.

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
  note-off, key pressure) outside the drum channel as it is sent, clamped to 0–127, with no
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
  `Pause` and a seek cancel it. `Shared::playing` is true during it, and the UI's clock does not
  carry the position forward while `counting_in` is above 0.
- **Clicks are not MIDI**: `MidiSink::click` reaches the player's `Click`, mixed over whatever the
  synthesizer renders. So the click is the same with any bank, a song's drum kit or a muted drum
  part cannot change or silence it, and it sounds with no synthesizer at all.

## Seeking

`Sequencer::seek` resets the synthesizer, then sends again every program, controller and pitch bend
before the new position, so the instruments are the ones the song has there. Notes already sounding
at the new position are not struck again. The table of sounding notes is reset.

## The synthesizer

`rustysynth` comes from a fork on a git branch, as KaraokeMachine's: it keeps SF2 modulators and
loads banks leniently. It is unusable unoptimised, so the dev profile builds it at `opt-level = 2`;
a debug build otherwise underruns the device.

The real-SoundFont test (`tests/soundfont.rs`) reads the bank from `PM_SOUNDFONT` and is skipped
without it: it checks that notes sound, and that muting, unmuting with a seek, and pausing silence
them.
