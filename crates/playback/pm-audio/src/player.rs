//! Joins a sequencer to a synthesizer and fills audio buffers, inside the audio callback.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use pm_song::{DRUM_PART, Parts, Song};
use rtrb::{Consumer, Producer};
use rustysynth::Synthesizer;

use crate::click::{CLICK_NOTES, Click, DRUM_CHANNEL};
use crate::midi::{MidiEvent, MidiMessage, PlayerQueues};
use crate::mutes::Mutes;
use crate::sequencer::{MidiSink, Sequencer};
use crate::wait::{AtomicKeys, Awaited, Doubles, Presses, WaitPoints};

/// Frames rendered between two looks at the sequencer: events land at most this late.
const BLOCK_FRAMES: usize = 64;

/// An order from the UI thread to the player.
pub enum Command {
    /// Replace the song and its parts, stopped at the start. The number tells the position apart
    /// from the previous song's in [`Shared`]. Clear [`Shared::mutes`] first: they are read as
    /// the new song's.
    Load(Arc<Song>, Arc<Parts>, u64),
    /// Start or resume.
    Play,
    /// Pause, silencing what sounds.
    Pause,
    /// Jump to a position, in microseconds.
    Seek(u64),
    /// Replace the synthesizer.
    Synth(Box<Synthesizer>),
    /// Play at this percent of the song's tempo; kept for the songs loaded after.
    Speed(u16),
    /// Loop the song from A to B, `(A, B)` in microseconds, or stop looping. A new song does not
    /// loop.
    Loop(Option<(u64, u64)>),
    /// Shift melodic keys by this many semitones, on top of what the song was loaded with. A new
    /// song starts at 0.
    Transpose(i8),
    /// Click on every beat while playing, or stop; kept for the songs loaded after.
    Metronome(bool),
    /// Count a bar in when playing from the start or from the loop's A; kept for the songs
    /// loaded after.
    CountIn(bool),
    /// Play the metronome's and the count-in's clicks at this percent of their own level
    /// ([`crate::CLICK_VOLUME_RANGE`]).
    ClickVolume(u16),
    /// Send the song to the MIDI queue instead of the synthesizer, or back. The output left is
    /// silenced and the one taken is brought to the song's position as a seek does. Ignored by
    /// a player with no MIDI queue ([`Player::with_midi`]).
    MidiOut(bool),
    /// Wait at these points for the MIDI input's keys ([`crate::wait`]), or with `None` stop
    /// waiting. The points replaced are handed back. A new song does not wait: send its own.
    Wait(Option<Arc<WaitPoints>>),
    /// Let a melodic key awaited be struck up to this many octaves away from its own
    /// ([`crate::WAIT_OCTAVES`]; [`crate::ANY_OCTAVE`] any); kept for the songs loaded after.
    WaitOctaves(u8),
    /// Give the keys of a chord awaited this long apart, in real microseconds, before those
    /// struck are forgotten ([`crate::CHORD_RESET_US`] at first); kept for the songs loaded
    /// after.
    WaitChordTime(u64),
    /// Which keys of a note a point has in more than one octave it may go on without
    /// ([`crate::Doubles`]); kept for the songs loaded after.
    WaitDoubles(Doubles),
}

/// Something the player replaced, handed back so it is dropped off the audio thread.
pub enum Retired {
    /// A song no longer played, and its parts.
    Song(Arc<Song>, Arc<Parts>),
    /// A synthesizer no longer used.
    Synth(Box<Synthesizer>),
    /// Wait points no longer waited at.
    Wait(Arc<WaitPoints>),
}

/// What the player tells the UI thread, without locks.
#[derive(Debug, Default)]
pub struct Shared {
    /// The [`Command::Load`] number of the song the position belongs to.
    pub song: AtomicU64,
    /// Microseconds from the start of the song.
    pub position_us: AtomicU64,
    /// Whether the song is playing. It is during a count-in, though the position does not move.
    pub playing: AtomicBool,
    /// The clicks a count-in under way has still to give; 0 when there is none.
    pub counting_in: AtomicU8,
    /// The parts not played, set by the UI thread.
    pub mutes: Mutes,
    /// Messages for the MIDI port dropped because its queue was full, since the player started.
    pub midi_dropped: AtomicU64,
    /// The output latency the device reported in the last callback, in microseconds: how far
    /// ahead of being heard the audio is rendered, and so how far ahead MIDI messages are due.
    pub output_latency_us: AtomicU64,
    /// How long after [`Shared::position_us`] is stored the position it gives is heard, in
    /// microseconds of the wall clock: what is left of the buffer just rendered, plus the output
    /// latency. The screen runs this far behind the reports to show what is heard.
    pub heard_lag_us: AtomicU64,
    /// How much later than [`Shared::heard_lag_us`] a player in time strikes, in microseconds,
    /// set by the UI thread: the person's note timing when it is later (above zero), for what
    /// the device does not report. Wait mode allows for it as for the lag
    /// ([`crate::Sequencer::set_heard_lag`]).
    pub strikes_later_us: AtomicU64,
    /// Set from outside the UI thread (SDL's background event watch) to pause the player on its
    /// next block without touching the single-producer command queue. Cleared when taken.
    pub pause_requested: AtomicBool,
    /// Whether the song is stopped at a wait point for the player's keys ([`Command::Wait`]).
    /// The position does not move meanwhile. False while paused.
    pub waiting: AtomicBool,
    /// While waiting: the first hand's melodic keys awaited, transposed as the song sends them.
    pub awaited_keys: AtomicKeys,
    /// While waiting: the second hand's melodic keys awaited, when the song waits for both hands.
    pub second_keys: AtomicKeys,
    /// While waiting: the drum keys awaited.
    pub awaited_drums: AtomicKeys,
    /// While waiting: the melodic keys awaited that have been struck since the song stopped.
    pub struck_keys: AtomicKeys,
    /// While waiting: the drum keys awaited that have been struck.
    pub struck_drums: AtomicKeys,
    /// While waiting: the first hand's melodic keys awaited that the song may go on without.
    pub optional_keys: AtomicKeys,
    /// While waiting: the second hand's melodic keys awaited that the song may go on without.
    pub second_optional: AtomicKeys,
    /// While waiting: the keys that pass for a melodic key not struck yet besides its own, those
    /// its bend takes it to ([`Awaited::also`]).
    pub also_keys: AtomicKeys,
    /// While waiting: every key a bend takes a melodic key awaited to ([`Awaited::bent`]).
    pub bent_keys: AtomicKeys,
}

impl Shared {
    /// Asks the audio thread to pause on its next block without touching the command queue.
    ///
    /// Used by SDL's background event watch on Android and iOS, which runs on the UI thread while
    /// the app's own thread is being parked.
    pub fn request_pause(&self) {
        self.pause_requested.store(true, Ordering::Release);
    }

    /// While the song waits for the player's keys, the keys awaited and those struck.
    pub fn awaited(&self) -> Option<Awaited> {
        self.waiting.load(Ordering::Acquire).then(|| {
            let hands = [self.awaited_keys.load(), self.second_keys.load()];
            Awaited {
                keys: hands[0] | hands[1],
                hands,
                drums: self.awaited_drums.load(),
                struck_keys: self.struck_keys.load(),
                struck_drums: self.struck_drums.load(),
                optional: [self.optional_keys.load(), self.second_optional.load()],
                also: self.also_keys.load(),
                bent: self.bent_keys.load(),
            }
        })
    }

    /// Says whether the song waits, and for what.
    fn store_awaited(&self, awaited: Option<Awaited>) {
        let a = awaited.unwrap_or_default();
        self.awaited_keys.store(a.hands[0]);
        self.second_keys.store(a.hands[1]);
        self.awaited_drums.store(a.drums);
        self.struck_keys.store(a.struck_keys);
        self.struck_drums.store(a.struck_drums);
        self.optional_keys.store(a.optional[0]);
        self.second_optional.store(a.optional[1]);
        self.also_keys.store(a.also);
        self.bent_keys.store(a.bent);
        self.waiting.store(awaited.is_some(), Ordering::Release);
    }
}

/// Plays a song through a synthesizer into audio buffers.
pub struct Player {
    commands: Consumer<Command>,
    retired: Producer<Retired>,
    shared: Arc<Shared>,
    /// Where the song's MIDI goes, the synthesizer or the MIDI queue; and the click.
    out: Out,
    sequencer: Option<Sequencer>,
    playing: bool,
    /// Whether pausing lifted the pedals, so playing on must bring the instruments back first.
    lifted: bool,
    /// [`Mutes::generation`] when muted notes were last silenced.
    mute_generation: u64,
    sample_rate: u32,
    /// The speed, in percent, given to every song loaded.
    speed: u16,
    /// Whether the metronome clicks, for every song loaded.
    metronome: bool,
    /// Whether playing from the start or from A counts a bar in.
    count_in: bool,
    /// How many octaves away a key awaited may be struck, for every song loaded.
    wait_octaves: u8,
    /// How long apart a chord's keys awaited may be struck, for every song loaded.
    wait_chord_us: u64,
    /// Which keys of a note doubled in a point may be left out, for every song loaded.
    wait_doubles: Doubles,
    /// When the first frame of the next [`Player::render`] will be heard, if the output said.
    heard_at: Option<Instant>,
    /// The MIDI input's key presses, which wait mode waits for: the queues' ([`Player::with_midi`]),
    /// or counts nothing bumps.
    presses: Arc<Presses>,
    /// Sub-microsecond remainder carried between blocks, so time does not drift.
    remainder: u64,
    left: Vec<f32>,
    right: Vec<f32>,
}

impl Player {
    /// A player with no song and no synthesizer, at `sample_rate`.
    pub fn new(
        sample_rate: u32,
        commands: Consumer<Command>,
        retired: Producer<Retired>,
        shared: Arc<Shared>,
    ) -> Self {
        Self {
            commands,
            retired,
            shared,
            out: Out {
                synth: None,
                click: Click::new(sample_rate),
                midi: None,
            },
            sequencer: None,
            playing: false,
            lifted: false,
            mute_generation: 0,
            sample_rate: sample_rate.max(1),
            speed: 100,
            metronome: false,
            count_in: false,
            wait_octaves: crate::WAIT_OCTAVES,
            wait_chord_us: crate::CHORD_RESET_US,
            wait_doubles: Doubles::All,
            heard_at: None,
            presses: Arc::new(Presses::default()),
            remainder: 0,
            left: vec![0.0; BLOCK_FRAMES],
            right: vec![0.0; BLOCK_FRAMES],
        }
    }

    /// Gives the player the queues to the MIDI thread and from the MIDI input, made by
    /// [`crate::midi::queues`]. Until [`Command::MidiOut`] turns it on the song still goes to the
    /// synthesizer; notes from the thru queue are played either way, where the song goes.
    pub fn with_midi(mut self, queues: PlayerQueues) -> Self {
        self.out.midi = Some(MidiPort {
            events: queues.events,
            thru: queues.thru,
            active: false,
            due: Instant::now(),
        });
        self.presses = queues.presses;
        self
    }

    /// Says when the first frame of the next [`Player::render`] will be heard, so messages for
    /// the MIDI port are due when the audio they stand for would be. Without it they are due as
    /// the block is rendered.
    pub fn set_heard_at(&mut self, at: Instant) {
        self.heard_at = Some(at);
    }

    /// Fills `out`, interleaved with `channels` channels.
    pub fn render(&mut self, out: &mut [f32], channels: usize) {
        let channels = channels.max(1);
        let heard_at = self.heard_at.take();
        let mut frames_done = 0u64;
        for chunk in out.chunks_mut(BLOCK_FRAMES * channels) {
            if let Some(midi) = &mut self.out.midi {
                midi.due = match heard_at {
                    Some(at) => {
                        let nanos = frames_done * 1_000_000_000 / u64::from(self.sample_rate);
                        at + Duration::from_nanos(nanos)
                    }
                    None => Instant::now(),
                };
            }
            self.take_commands();
            if self.shared.pause_requested.swap(false, Ordering::AcqRel) && self.playing {
                self.pause();
            }
            self.take_thru();
            self.silence_newly_muted();
            let frames = chunk.len() / channels;
            frames_done += frames as u64;
            self.step(frames);
            let to_midi = self.out.to_midi();
            let (left, right) = (&mut self.left[..frames], &mut self.right[..frames]);
            match &mut self.out.synth {
                // While the song goes to MIDI the synthesizer has nothing to play; not rendering
                // it saves the time.
                Some(synth) if !to_midi => synth.render(left, right),
                _ => {
                    left.fill(0.0);
                    right.fill(0.0);
                }
            }
            self.out.click.mix(left, right);
            for (frame, (l, r)) in chunk
                .chunks_mut(channels)
                .zip(left.iter().zip(right.iter()))
            {
                // A bad bank can diverge; never hand the device more than full scale.
                let (l, r) = (l.clamp(-1.0, 1.0), r.clamp(-1.0, 1.0));
                if channels == 1 {
                    frame[0] = (l + r) * 0.5;
                } else {
                    frame[0] = l;
                    frame[1] = r;
                    frame[2..].fill(0.0);
                }
            }
        }
        // The buffer's last frame, where the position now is, is heard at its end.
        let rendered =
            Duration::from_nanos(frames_done * 1_000_000_000 / u64::from(self.sample_rate));
        let lag = match heard_at {
            Some(at) => (at + rendered).saturating_duration_since(Instant::now()),
            None => rendered,
        };
        self.shared
            .heard_lag_us
            .store(lag.as_micros() as u64, Ordering::Relaxed);
    }

    /// Advances the song by `frames` frames of time, sending what falls due.
    fn step(&mut self, frames: usize) {
        if !self.playing {
            return;
        }
        let Some(sequencer) = &mut self.sequencer else {
            return;
        };
        let scaled = frames as u64 * 1_000_000 + self.remainder;
        let sample_rate = u64::from(self.sample_rate);
        self.remainder = scaled % sample_rate;
        let elapsed = scaled / sample_rate;
        let mut sink = self.out.sink(&self.shared);
        // A player in time strikes when the note is heard, and later still by the note timing
        // the person set for what the device does not report.
        let lag = self.shared.heard_lag_us.load(Ordering::Relaxed);
        let late = self.shared.strikes_later_us.load(Ordering::Relaxed);
        sequencer.set_heard_lag(lag.saturating_add(late));
        sequencer.advance(elapsed, &self.shared.mutes, &mut sink);
        self.shared.store_awaited(sequencer.waiting());
        self.shared
            .counting_in
            .store(sequencer.counting_in(), Ordering::Release);
        let finished = sequencer.finished();
        self.shared
            .position_us
            .store(sequencer.position_us(), Ordering::Release);
        if finished {
            // A song can end with a pedal down, or with notes the file never ends.
            self.playing = false;
            self.shared.playing.store(false, Ordering::Release);
            self.shared.store_awaited(None);
            self.out.notes_off(&self.shared);
        }
    }

    /// Ends what newly muted parts still sound, once per change of the mutes.
    fn silence_newly_muted(&mut self) {
        let generation = self.shared.mutes.generation();
        if generation == self.mute_generation {
            return;
        }
        self.mute_generation = generation;
        if let Some(sequencer) = &mut self.sequencer {
            let mut sink = self.out.sink(&self.shared);
            sequencer.silence_muted(&self.shared.mutes, &mut sink);
        }
    }

    /// Plays what the MIDI input sent for thru, where the song goes.
    fn take_thru(&mut self) {
        loop {
            let Some(midi) = &mut self.out.midi else {
                return;
            };
            let Ok([status, data1, data2]) = midi.thru.pop() else {
                return;
            };
            self.out
                .sink(&self.shared)
                .message(status & 0x0F, status & 0xF0, data1, data2);
        }
    }

    fn pause(&mut self) {
        self.playing = false;
        if let Some(sequencer) = &mut self.sequencer {
            sequencer.cancel_count_in();
        }
        self.shared.counting_in.store(0, Ordering::Release);
        self.shared.playing.store(false, Ordering::Release);
        // Playing on seeks where the song is, which waits at the point afresh.
        self.shared.store_awaited(None);
        self.out.notes_off(&self.shared);
        self.lifted = true;
    }

    fn take_commands(&mut self) {
        while let Ok(command) = self.commands.pop() {
            match command {
                Command::Load(song, parts, number) => {
                    let mut sequencer = Sequencer::new(song, parts);
                    sequencer.set_speed(self.speed);
                    sequencer.set_metronome(self.metronome);
                    sequencer.set_wait_octaves(self.wait_octaves);
                    sequencer.set_wait_chord_time(self.wait_chord_us);
                    sequencer.set_wait_doubles(self.wait_doubles);
                    if let Some(mut old) = self.sequencer.replace(sequencer) {
                        let (song, parts) = (Arc::clone(old.song()), Arc::clone(old.parts()));
                        let wait = old.take_wait();
                        drop(old);
                        self.retire(Retired::Song(song, parts));
                        if let Some(points) = wait {
                            self.retire(Retired::Wait(points));
                        }
                    }
                    self.shared.store_awaited(None);
                    self.out.sink(&self.shared).song_reset();
                    self.playing = false;
                    self.lifted = false;
                    self.remainder = 0;
                    self.shared.position_us.store(0, Ordering::Release);
                    self.shared.playing.store(false, Ordering::Release);
                    self.shared.counting_in.store(0, Ordering::Release);
                    self.shared.song.store(number, Ordering::Release);
                }
                Command::Play => self.play(),
                Command::Pause => self.pause(),
                Command::Seek(position_us) => self.seek(position_us),
                Command::Transpose(semitones) => {
                    if let Some(sequencer) = &mut self.sequencer {
                        let mut sink = self.out.sink(&self.shared);
                        sequencer.set_transpose(semitones, &mut sink);
                    }
                }
                Command::Metronome(on) => {
                    self.metronome = on;
                    if let Some(sequencer) = &mut self.sequencer {
                        sequencer.set_metronome(on);
                    }
                }
                Command::CountIn(on) => self.count_in = on,
                Command::ClickVolume(percent) => self.out.click.set_volume(percent),
                Command::Loop(loop_us) => {
                    if let Some(sequencer) = &mut self.sequencer {
                        sequencer.set_loop(loop_us);
                    }
                }
                Command::Speed(percent) => {
                    self.speed = percent;
                    if let Some(sequencer) = &mut self.sequencer {
                        sequencer.set_speed(percent);
                    }
                }
                Command::Synth(synth) => {
                    if let Some(old) = self.out.synth.replace(synth) {
                        self.retire(Retired::Synth(old));
                    }
                    // Bring the new synthesizer's instruments to where the song is; while the
                    // song goes to MIDI, that is done when it comes back.
                    if !self.out.to_midi() {
                        self.seek_here();
                    }
                }
                Command::MidiOut(on) => self.midi_out(on),
                Command::Wait(points) => self.wait(points),
                Command::WaitOctaves(octaves) => {
                    self.wait_octaves = octaves;
                    if let Some(sequencer) = &mut self.sequencer {
                        sequencer.set_wait_octaves(octaves);
                    }
                }
                Command::WaitChordTime(chord_us) => {
                    self.wait_chord_us = chord_us;
                    if let Some(sequencer) = &mut self.sequencer {
                        sequencer.set_wait_chord_time(chord_us);
                    }
                }
                Command::WaitDoubles(doubles) => {
                    self.wait_doubles = doubles;
                    if let Some(sequencer) = &mut self.sequencer {
                        sequencer.set_wait_doubles(doubles);
                    }
                }
            }
        }
    }

    /// Waits at `points` from now on, or stops waiting.
    fn wait(&mut self, points: Option<Arc<WaitPoints>>) {
        let old = match &mut self.sequencer {
            Some(sequencer) => sequencer.set_wait(points, &self.presses),
            // No song: nothing to wait in; a song loaded after waits only when told.
            None => points,
        };
        if let Some(old) = old {
            self.retire(Retired::Wait(old));
        }
        let awaited = self.sequencer.as_ref().and_then(Sequencer::waiting);
        self.shared.store_awaited(awaited.filter(|_| self.playing));
    }

    /// Starts or resumes playing, counting a bar in from the start or the loop's A.
    fn play(&mut self) {
        if self.playing {
            return;
        }
        let Some(sequencer) = &mut self.sequencer else {
            return;
        };
        if sequencer.finished() {
            self.seek(0);
        } else if self.lifted {
            // Pausing lifted the pedals; seeking where the song is puts them back down.
            self.seek_here();
        }
        self.lifted = false;
        let Some(sequencer) = &mut self.sequencer else {
            return;
        };
        let position = sequencer.position_us();
        let at_a = sequencer.loop_us().is_some_and(|(a, _)| a == position);
        if self.count_in && (position == 0 || at_a) {
            sequencer.start_count_in();
            self.shared
                .counting_in
                .store(sequencer.counting_in(), Ordering::Release);
        }
        self.playing = true;
        self.shared.playing.store(true, Ordering::Release);
    }

    /// Sends the song to the MIDI queue or back to the synthesizer. The output left is reset, so
    /// nothing hangs on it; the one taken is brought to the position as a seek does.
    fn midi_out(&mut self, on: bool) {
        match &self.out.midi {
            Some(midi) if midi.active != on => {}
            _ => return,
        }
        self.out.sink(&self.shared).reset();
        if let Some(midi) = &mut self.out.midi {
            midi.active = on;
        }
        self.seek_here();
    }

    /// Seeks to where the song is, which brings an output's instruments there.
    fn seek_here(&mut self) {
        let position = self.sequencer.as_ref().map(Sequencer::position_us);
        if let Some(position) = position {
            self.seek(position);
        }
    }

    fn seek(&mut self, position_us: u64) {
        let Some(sequencer) = &mut self.sequencer else {
            return;
        };
        let mut sink = self.out.sink(&self.shared);
        sequencer.seek(position_us, &mut sink);
        self.lifted = false;
        self.shared.counting_in.store(0, Ordering::Release);
        self.shared.store_awaited(None);
        self.remainder = 0;
        self.shared
            .position_us
            .store(sequencer.position_us(), Ordering::Release);
    }

    fn retire(&mut self, item: Retired) {
        // The queue is drained every frame; if it is ever full the item is dropped here, which is
        // a rare deallocation on the audio thread rather than a leak.
        let _ = self.retired.push(item);
    }
}

/// The sustain and sostenuto pedals, which hold notes past their note-offs.
const PEDALS: [u8; 2] = [64, 66];

/// Where the player's sound goes: the synthesizer, or the MIDI queue; and the click, which
/// follows the song (the built-in tone, or a drum note on the MIDI queue).
struct Out {
    synth: Option<Box<Synthesizer>>,
    click: Click,
    midi: Option<MidiPort>,
}

/// The player's ends of the MIDI queues, and whether the song goes to the port.
struct MidiPort {
    events: Producer<MidiEvent>,
    thru: Consumer<[u8; 3]>,
    /// Whether the song goes to the port rather than the synthesizer.
    active: bool,
    /// When the block being rendered will be heard: the moment its messages are due.
    due: Instant,
}

impl Out {
    /// Whether the song goes to the MIDI queue.
    fn to_midi(&self) -> bool {
        self.midi.as_ref().is_some_and(|m| m.active)
    }

    fn sink<'a>(&'a mut self, shared: &'a Shared) -> Sink<'a> {
        Sink { out: self, shared }
    }

    /// Ends every note sounding, as pausing and the song's end do. The sustain and sostenuto
    /// pedals are lifted first: while one is down the synthesizer holds what it was told to end.
    fn notes_off(&mut self, shared: &Shared) {
        if let Some(synth) = &mut self.synth {
            for channel in 0..16 {
                for pedal in PEDALS {
                    synth.process_midi_message(channel, 0xB0, i32::from(pedal), 0);
                }
            }
            synth.note_off_all(false);
        }
        self.sink(shared).push(MidiMessage::NotesOff);
    }
}

/// Sends MIDI into the `rustysynth` synthesizer, if there is one, or into the MIDI queue while
/// the song goes there; and clicks into the click.
struct Sink<'a> {
    out: &'a mut Out,
    shared: &'a Shared,
}

impl Sink<'_> {
    /// Queues `message` for the port if the song goes there; returns whether it does. A full
    /// queue drops the message and counts it.
    fn push(&mut self, message: MidiMessage) -> bool {
        let Some(midi) = self.out.midi.as_mut().filter(|m| m.active) else {
            return false;
        };
        let event = MidiEvent {
            at: midi.due,
            message,
        };
        if midi.events.push(event).is_err() {
            self.shared.midi_dropped.fetch_add(1, Ordering::Relaxed);
        }
        true
    }

    /// Resets for a new song: [`MidiMessage::SongReset`] on the port, which puts back more than
    /// a seek's reset does; the synthesizer's own reset already puts back everything.
    fn song_reset(&mut self) {
        if self.push(MidiMessage::SongReset) {
            return;
        }
        if let Some(synth) = &mut self.out.synth {
            synth.reset();
        }
    }
}

impl MidiSink for Sink<'_> {
    fn message(&mut self, channel: u8, command: u8, data1: u8, data2: u8) {
        if command == DRUM_PART {
            let message = MidiMessage::DrumPart {
                channel,
                map: data1,
            };
            if !self.push(message)
                && let Some(synth) = &mut self.out.synth
            {
                synth.set_percussion_channel(i32::from(channel), data1 != 0);
            }
            return;
        }
        if self.push(MidiMessage::channel(channel, command, data1, data2)) {
            return;
        }
        if let Some(synth) = &mut self.out.synth {
            synth.process_midi_message(
                i32::from(channel),
                i32::from(command),
                i32::from(data1),
                i32::from(data2),
            );
        }
    }

    fn reset(&mut self) {
        if self.push(MidiMessage::Reset) {
            return;
        }
        if let Some(synth) = &mut self.out.synth {
            synth.reset();
        }
    }

    /// Starts the built-in click, or, while the song goes to the MIDI port, sends it there as a
    /// drum note, so it sounds from the same instrument as the song. The note's end follows at
    /// once: a drum sound plays out whatever its note-off.
    fn click(&mut self, accent: bool) {
        if self.out.to_midi() {
            let note = if accent { CLICK_NOTES.0 } else { CLICK_NOTES.1 };
            let velocity = self.out.click.velocity(accent);
            self.push(MidiMessage::channel(DRUM_CHANNEL, 0x90, note, velocity));
            self.push(MidiMessage::channel(DRUM_CHANNEL, 0x80, note, 0));
            return;
        }
        self.out.click.start(accent);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::midi::{MidiEvents, MidiQueues, Thru};
    use crate::wait::{Presses, WaitPoints};
    use pm_song::{Event, Part, Selector};

    fn load(song: Arc<Song>, number: u64) -> Command {
        let parts = Arc::new(Parts::automatic(&song));
        Command::Load(song, parts, number)
    }

    fn song() -> Arc<Song> {
        let event = |time_us, command, data2| Event {
            time_us,
            channel: 0,
            command,
            data1: 60,
            data2,
            track: 0,
        };
        Arc::new(Song {
            events: vec![event(0, 0x90, 100), event(500_000, 0x80, 0)],
            notes: Vec::new(),
            duration_us: 500_000,
            longest_note_us: 500_000,
            discarded_events: 0,
            ..Song::default()
        })
    }

    fn player() -> (Player, Producer<Command>, Consumer<Retired>, Arc<Shared>) {
        let (commands, command_rx) = rtrb::RingBuffer::new(8);
        let (retired_tx, retired) = rtrb::RingBuffer::new(8);
        let shared = Arc::new(Shared::default());
        let player = Player::new(48_000, command_rx, retired_tx, Arc::clone(&shared));
        (player, commands, retired, shared)
    }

    /// A player with MIDI queues, sending to the port.
    fn midi_player() -> (Player, Producer<Command>, MidiEvents, Thru) {
        let (mut player, mut commands, _retired, _shared) = player();
        let (ours, MidiQueues { events, thru, .. }) = crate::midi::queues();
        player = player.with_midi(ours);
        commands.push(Command::MidiOut(true)).ok();
        (player, commands, events, thru)
    }

    fn sent(events: &mut MidiEvents) -> Vec<MidiMessage> {
        std::iter::from_fn(|| events.pop().ok())
            .map(|e| e.message)
            .collect()
    }

    fn channel(bytes: [u8; 3]) -> MidiMessage {
        MidiMessage::Channel(bytes)
    }

    #[test]
    fn keeps_time_without_a_synthesizer_and_stops_at_the_end() {
        let (mut player, mut commands, _retired, shared) = player();
        commands.push(load(song(), 7)).ok();
        commands.push(Command::Play).ok();
        let mut out = vec![0.0; 4_800 * 2];
        player.render(&mut out, 2);
        assert_eq!(shared.song.load(Ordering::Acquire), 7);
        assert_eq!(shared.position_us.load(Ordering::Acquire), 100_000);
        assert!(shared.playing.load(Ordering::Acquire));
        for _ in 0..5 {
            player.render(&mut out, 2);
        }
        assert!(!shared.playing.load(Ordering::Acquire));
        assert!(out.iter().all(|s| *s == 0.0));
    }

    #[test]
    fn a_replaced_song_is_handed_back() {
        let (mut player, mut commands, mut retired, _shared) = player();
        commands.push(load(song(), 1)).ok();
        commands.push(load(song(), 2)).ok();
        player.render(&mut [0.0; 128], 2);
        assert!(matches!(retired.pop(), Ok(Retired::Song(..))));
    }

    #[test]
    fn play_after_the_end_starts_again() {
        let (mut player, mut commands, _retired, shared) = player();
        commands.push(load(song(), 1)).ok();
        commands.push(Command::Seek(500_000)).ok();
        commands.push(Command::Play).ok();
        player.render(&mut [0.0; 128], 2);
        assert!(shared.position_us.load(Ordering::Acquire) < 10_000);
    }

    #[test]
    fn a_count_in_clicks_before_the_song_moves_even_without_a_synthesizer() {
        let (mut player, mut commands, _retired, shared) = player();
        commands.push(load(song(), 1)).ok();
        commands.push(Command::CountIn(true)).ok();
        commands.push(Command::Play).ok();
        let mut out = vec![0.0; 4_800 * 2];
        player.render(&mut out, 2);
        assert!(out.iter().any(|s| *s != 0.0), "the first click");
        assert_eq!(shared.counting_in.load(Ordering::Acquire), 3);
        assert_eq!(shared.position_us.load(Ordering::Acquire), 0);
        // Four beats of half a second: 2 s, 20 renders of 0.1 s.
        for _ in 0..20 {
            player.render(&mut out, 2);
        }
        assert_eq!(shared.counting_in.load(Ordering::Acquire), 0);
        assert!(shared.position_us.load(Ordering::Acquire) > 0);
    }

    #[test]
    fn pausing_stops_a_count_in() {
        let (mut player, mut commands, _retired, shared) = player();
        commands.push(load(song(), 1)).ok();
        commands.push(Command::CountIn(true)).ok();
        commands.push(Command::Play).ok();
        player.render(&mut [0.0; 128], 2);
        commands.push(Command::Pause).ok();
        player.render(&mut [0.0; 128], 2);
        assert_eq!(shared.counting_in.load(Ordering::Acquire), 0);
    }

    #[test]
    fn on_midi_out_the_count_in_clicks_on_the_port_and_not_the_built_in_audio() {
        let (mut player, mut commands, mut events, _thru) = midi_player();
        commands.push(load(song(), 1)).ok();
        commands.push(Command::CountIn(true)).ok();
        commands.push(Command::Play).ok();
        let mut out = vec![0.0; 4_800 * 2];
        player.render(&mut out, 2);
        assert!(out.iter().all(|s| *s == 0.0), "no built-in click");
        assert_eq!(
            sent(&mut events),
            vec![
                MidiMessage::SongReset,
                channel([0x99, 76, 90]),
                channel([0x89, 76, 0]),
            ],
            "the accented first beat, as a high wood block on the drum channel"
        );
        for _ in 0..5 {
            player.render(&mut out, 2);
        }
        assert_eq!(
            sent(&mut events),
            vec![channel([0x99, 77, 60]), channel([0x89, 77, 0])],
            "the second beat, lower and softer"
        );
    }

    #[test]
    fn without_midi_out_nothing_goes_to_the_queue() {
        let (player, mut commands, _retired, _shared) = player();
        let (ours, mut queues) = crate::midi::queues();
        let mut player = player.with_midi(ours);
        commands.push(load(song(), 1)).ok();
        commands.push(Command::Play).ok();
        player.render(&mut [0.0; 256], 2);
        assert!(sent(&mut queues.events).is_empty());
    }

    #[test]
    fn midi_out_sends_the_song_in_order_and_pauses_with_notes_off() {
        let (mut player, mut commands, mut events, _thru) = midi_player();
        commands.push(load(song(), 1)).ok();
        commands.push(Command::Play).ok();
        player.render(&mut [0.0; 256], 2);
        assert_eq!(
            sent(&mut events),
            vec![MidiMessage::SongReset, channel([0x90, 60, 100])],
            "the load resets the port for a new song, then the note-on at 0"
        );
        commands.push(Command::Pause).ok();
        player.render(&mut [0.0; 256], 2);
        assert_eq!(sent(&mut events), vec![MidiMessage::NotesOff]);
    }

    #[test]
    fn midi_out_sends_a_drum_part_as_such_and_a_seek_sends_it_again() {
        let (mut player, mut commands, mut events, _thru) = midi_player();
        let event = |time_us, command, data1, data2| Event {
            time_us,
            channel: 10,
            command,
            data1,
            data2,
            track: 0,
        };
        let song = Arc::new(Song {
            events: vec![
                event(0, DRUM_PART, 1, 0),
                event(0, 0x90, 36, 100),
                event(200_000, 0x80, 36, 0),
            ],
            duration_us: 300_000,
            ..Song::default()
        });
        commands.push(load(song, 1)).ok();
        commands.push(Command::Play).ok();
        player.render(&mut [0.0; 256], 2);
        let drum_part = MidiMessage::DrumPart {
            channel: 10,
            map: 1,
        };
        assert_eq!(
            sent(&mut events),
            vec![MidiMessage::SongReset, drum_part, channel([0x9A, 36, 100])]
        );
        commands.push(Command::Seek(100_000)).ok();
        player.render(&mut [0.0; 256], 2);
        assert_eq!(sent(&mut events)[..2], [MidiMessage::Reset, drum_part]);
    }

    /// A song holding the sustain pedal down from its start to its end.
    fn pedaled_song() -> Arc<Song> {
        let event = |time_us, command, data1, data2| Event {
            time_us,
            channel: 0,
            command,
            data1,
            data2,
            track: 0,
        };
        Arc::new(Song {
            events: vec![
                event(0, 0xB0, 64, 127),
                event(0, 0x90, 60, 100),
                event(100_000, 0x80, 60, 0),
            ],
            duration_us: 200_000,
            ..Song::default()
        })
    }

    #[test]
    fn the_end_of_the_song_ends_every_note() {
        let (mut player, mut commands, mut events, _thru) = midi_player();
        commands.push(load(pedaled_song(), 1)).ok();
        commands.push(Command::Play).ok();
        // 0.25 s, past the end.
        player.render(&mut [0.0; 24_000], 2);
        let sent = sent(&mut events);
        assert_eq!(sent.last(), Some(&MidiMessage::NotesOff), "{sent:?}");
        assert_eq!(
            sent.iter().filter(|m| **m == MidiMessage::NotesOff).count(),
            1,
            "once"
        );
    }

    #[test]
    fn playing_on_after_a_pause_puts_the_pedal_back_down() {
        let (mut player, mut commands, mut events, _thru) = midi_player();
        commands.push(load(pedaled_song(), 1)).ok();
        commands.push(Command::Play).ok();
        player.render(&mut [0.0; 256], 2);
        commands.push(Command::Pause).ok();
        player.render(&mut [0.0; 256], 2);
        sent(&mut events);
        commands.push(Command::Play).ok();
        player.render(&mut [0.0; 256], 2);
        let sent = sent(&mut events);
        assert_eq!(sent.first(), Some(&MidiMessage::Reset), "{sent:?}");
        assert!(sent.contains(&channel([0xB0, 64, 127])), "{sent:?}");
        assert!(
            !sent.contains(&channel([0x90, 60, 100])),
            "the note is not struck again: {sent:?}"
        );
    }

    #[test]
    fn a_seek_on_midi_resets_the_port_then_restores_the_instruments() {
        let event = |time_us, command, data1, data2| Event {
            time_us,
            channel: 2,
            command,
            data1,
            data2,
            track: 0,
        };
        let song = Arc::new(Song {
            events: vec![
                event(0, 0xC0, 40, 0),
                event(0, 0xB0, 7, 90),
                event(0, 0x90, 60, 100),
                event(1_000_000, 0xE0, 0, 80),
                event(1_000_000, 0x80, 60, 0),
                event(2_000_000, 0x90, 62, 100),
            ],
            duration_us: 3_000_000,
            ..Song::default()
        });
        let (mut player, mut commands, mut events, _thru) = midi_player();
        commands.push(load(song, 1)).ok();
        commands.push(Command::Seek(1_500_000)).ok();
        player.render(&mut [0.0; 256], 2);
        assert_eq!(
            sent(&mut events),
            vec![
                MidiMessage::SongReset,
                MidiMessage::Reset,
                channel([0xC2, 40, 0]),
                channel([0xB2, 7, 90]),
                channel([0xE2, 0, 80]),
            ],
            "load, then seek: reset, then program, controller and bend, and no note"
        );
    }

    #[test]
    fn muting_on_midi_ends_the_sounding_note_and_skips_the_next() {
        let event = |time_us, channel, command, data1| Event {
            time_us,
            channel,
            command,
            data1,
            data2: if command == 0x90 { 100 } else { 0 },
            track: 0,
        };
        let song = Arc::new(Song {
            events: vec![
                event(0, 0, 0x90, 60),
                event(0, 1, 0x90, 40),
                event(500_000, 0, 0x80, 60),
                event(500_000, 1, 0x80, 40),
                event(500_000, 0, 0x90, 62),
            ],
            duration_us: 1_000_000,
            ..Song::default()
        });
        let part = |channel| Part {
            name: String::new(),
            program: None,
            selectors: vec![Selector::channel(channel)],
        };
        let parts = Arc::new(Parts::new(&song, vec![part(0), part(1)]));
        let (mut player, mut commands, mut events, _thru) = midi_player();
        let shared = Arc::clone(&player.shared);
        commands.push(Command::Load(song, parts, 1)).ok();
        commands.push(Command::Play).ok();
        player.render(&mut [0.0; 256], 2);
        sent(&mut events);
        shared.mutes.set(0, true);
        player.render(&mut [0.0; 256], 2);
        assert_eq!(sent(&mut events), vec![channel([0x80, 60, 0])]);
        // On to 0.5 s: the note-offs go as the song has them, harmless for the note already
        // ended; part 0's next note is not struck.
        let mut out = vec![0.0; 24_000 * 2];
        player.render(&mut out, 2);
        assert_eq!(
            sent(&mut events),
            vec![channel([0x80, 60, 0]), channel([0x81, 40, 0])]
        );
    }

    #[test]
    fn switching_output_resets_the_one_left_and_brings_the_other_to_the_position() {
        let (mut player, mut commands, mut events, _thru) = midi_player();
        commands.push(load(song(), 1)).ok();
        commands.push(Command::Play).ok();
        player.render(&mut [0.0; 256], 2);
        sent(&mut events);
        commands.push(Command::MidiOut(false)).ok();
        player.render(&mut [0.0; 256], 2);
        assert_eq!(
            sent(&mut events),
            vec![MidiMessage::Reset],
            "the port is reset"
        );
        commands.push(Command::MidiOut(true)).ok();
        player.render(&mut [0.0; 256], 2);
        assert_eq!(
            sent(&mut events),
            vec![MidiMessage::Reset],
            "the seek resets the port again; the note at 0 is not struck again"
        );
    }

    #[test]
    fn messages_are_due_when_their_block_is_heard() {
        let (mut player, mut commands, mut events, _thru) = midi_player();
        let event = |time_us, data1| Event {
            time_us,
            channel: 0,
            command: 0xB0,
            data1,
            data2: 0,
            track: 0,
        };
        let song = Arc::new(Song {
            events: vec![event(0, 1), event(5_000, 2)],
            duration_us: 1_000_000,
            ..Song::default()
        });
        commands.push(load(song, 1)).ok();
        commands.push(Command::Play).ok();
        let heard = Instant::now() + Duration::from_millis(40);
        player.set_heard_at(heard);
        // 480 frames at 48 kHz: 10 ms, in blocks of 64 frames.
        player.render(&mut [0.0; 960], 2);
        let due: Vec<_> = std::iter::from_fn(|| events.pop().ok())
            .map(|e| e.at)
            .collect();
        assert_eq!(due.len(), 3, "the reset, then the two controllers");
        assert_eq!(due[0], heard);
        assert_eq!(due[1], heard);
        // The controller at 5 ms falls in the block from frame 192 (4 ms) to 256 (5.33 ms):
        // it is sent as that block starts, so due when the block is heard.
        assert_eq!(due[2], heard + Duration::from_millis(4));
    }

    #[test]
    fn the_lag_to_the_sound_counts_the_buffer_and_the_output() {
        let (mut player, _commands, _retired, shared) = player();
        player.set_heard_at(Instant::now() + Duration::from_millis(40));
        // 480 frames at 48 kHz: 10 ms, whose last is heard 50 ms from now.
        player.render(&mut [0.0; 960], 2);
        let lag = shared.heard_lag_us.load(Ordering::Relaxed);
        assert!((45_000..=50_000).contains(&lag), "{lag}");
        // Without the device's timestamps, only the buffer is known.
        player.render(&mut [0.0; 960], 2);
        assert_eq!(shared.heard_lag_us.load(Ordering::Relaxed), 10_000);
    }

    #[test]
    fn thru_plays_where_the_song_goes() {
        let (mut player, mut commands, mut events, mut thru) = midi_player();
        player.render(&mut [0.0; 128], 2);
        thru.push([0x91, 64, 90]).ok();
        player.render(&mut [0.0; 128], 2);
        assert_eq!(sent(&mut events), vec![channel([0x91, 64, 90])]);
        commands.push(Command::MidiOut(false)).ok();
        thru.push([0x81, 64, 0]).ok();
        player.render(&mut [0.0; 128], 2);
        assert_eq!(
            sent(&mut events),
            vec![MidiMessage::Reset],
            "back on the synthesizer, thru goes there"
        );
    }

    #[test]
    fn request_pause_stops_a_playing_song_on_the_next_block() {
        let (mut player, mut commands, _retired, shared) = player();
        let song = Arc::new(Song {
            duration_us: 1_000_000,
            ..Song::default()
        });
        commands.push(load(song, 1)).ok();
        commands.push(Command::Play).ok();
        player.render(&mut [0.0; 128], 2);
        assert!(shared.playing.load(Ordering::Acquire));

        shared.request_pause();
        player.render(&mut [0.0; 128], 2);
        assert!(!shared.playing.load(Ordering::Acquire));
        assert_eq!(shared.counting_in.load(Ordering::Acquire), 0);
        let paused_at = shared.position_us.load(Ordering::Acquire);
        player.render(&mut [0.0; 128], 2);
        assert_eq!(
            shared.position_us.load(Ordering::Acquire),
            paused_at,
            "the position does not move once paused"
        );
    }

    #[test]
    fn request_pause_while_stopped_does_not_block_a_later_play() {
        let (mut player, mut commands, _retired, shared) = player();
        let song = Arc::new(Song {
            duration_us: 1_000_000,
            ..Song::default()
        });
        commands.push(load(song, 1)).ok();
        shared.request_pause();
        player.render(&mut [0.0; 128], 2);
        assert!(!shared.playing.load(Ordering::Acquire));

        commands.push(Command::Play).ok();
        player.render(&mut [0.0; 128], 2);
        assert!(shared.playing.load(Ordering::Acquire));
    }

    /// A player whose song waits for 60 at 0.2 s, with MIDI queues for the presses, and those
    /// presses. The song is a note of 60 at 0.2 s on a second long song.
    fn waiting_player() -> (
        Player,
        Producer<Command>,
        Consumer<Retired>,
        Arc<Shared>,
        Arc<Presses>,
    ) {
        let (player, mut commands, retired, shared) = player();
        let (ours, queues) = crate::midi::queues();
        let player = player.with_midi(ours);
        let event = |time_us, command, data2| Event {
            time_us,
            channel: 0,
            command,
            data1: 60,
            data2,
            track: 0,
        };
        let song = Arc::new(Song {
            events: vec![event(200_000, 0x90, 100), event(300_000, 0x80, 0)],
            duration_us: 1_000_000,
            ..Song::default()
        });
        commands.push(load(song, 1)).ok();
        let points = WaitPoints::new([(200_000, 60, false)]);
        commands.push(Command::Wait(Some(Arc::new(points)))).ok();
        (player, commands, retired, shared, queues.presses)
    }

    /// Renders `ms` milliseconds at 48 kHz.
    fn render_ms(player: &mut Player, ms: usize) {
        player.render(&mut vec![0.0; 48 * ms * 2], 2);
    }

    #[test]
    fn the_song_waits_for_the_keys_and_says_so() {
        let (mut player, mut commands, _retired, shared, presses) = waiting_player();
        commands.push(Command::Play).ok();
        render_ms(&mut player, 300);
        assert_eq!(shared.position_us.load(Ordering::Acquire), 200_000);
        let awaited = shared.awaited().expect("waiting");
        assert_eq!(awaited.keys, 1 << 60);
        assert_eq!(awaited.struck_keys, 0);
        assert!(
            shared.playing.load(Ordering::Acquire),
            "waiting is still playing"
        );
        presses.press(60, false);
        render_ms(&mut player, 10);
        assert!(shared.awaited().is_none());
        assert!(!shared.waiting.load(Ordering::Acquire));
        assert!(shared.position_us.load(Ordering::Acquire) > 200_000);
    }

    #[test]
    fn pausing_while_waiting_waits_again_on_playing() {
        let (mut player, mut commands, _retired, shared, presses) = waiting_player();
        commands.push(Command::Play).ok();
        render_ms(&mut player, 300);
        assert!(shared.awaited().is_some());
        commands.push(Command::Pause).ok();
        render_ms(&mut player, 10);
        assert!(shared.awaited().is_none(), "paused, not waiting");
        // A key struck during the pause does not count: playing on counts afresh.
        presses.press(60, false);
        commands.push(Command::Play).ok();
        render_ms(&mut player, 10);
        assert_eq!(shared.position_us.load(Ordering::Acquire), 200_000);
        assert!(shared.awaited().is_some());
        presses.press(60, false);
        render_ms(&mut player, 10);
        assert!(shared.awaited().is_none());
    }

    #[test]
    fn wait_off_mid_wait_lets_the_song_go_on_and_hands_the_points_back() {
        let (mut player, mut commands, mut retired, shared, _presses) = waiting_player();
        commands.push(Command::Play).ok();
        render_ms(&mut player, 300);
        assert!(shared.awaited().is_some());
        commands.push(Command::Wait(None)).ok();
        render_ms(&mut player, 10);
        assert!(shared.awaited().is_none());
        assert!(shared.position_us.load(Ordering::Acquire) > 200_000);
        assert!(matches!(retired.pop(), Ok(Retired::Wait(_))));
    }

    #[test]
    fn a_new_song_does_not_wait_and_hands_the_points_back() {
        let (mut player, mut commands, mut retired, shared, _presses) = waiting_player();
        commands.push(Command::Play).ok();
        render_ms(&mut player, 300);
        commands.push(load(song(), 2)).ok();
        commands.push(Command::Play).ok();
        render_ms(&mut player, 10);
        assert!(shared.awaited().is_none());
        assert!(matches!(retired.pop(), Ok(Retired::Song(..))));
        assert!(matches!(retired.pop(), Ok(Retired::Wait(_))));
        render_ms(&mut player, 300);
        assert!(shared.position_us.load(Ordering::Acquire) > 300_000);
    }

    #[test]
    fn a_count_in_clicks_before_the_song_waits() {
        let (mut player, mut commands, _retired, shared, presses) = waiting_player();
        commands.push(Command::CountIn(true)).ok();
        commands.push(Command::Play).ok();
        // Four beats of half a second, then 0.2 s to the point.
        render_ms(&mut player, 2_000);
        assert!(shared.awaited().is_none());
        render_ms(&mut player, 300);
        assert_eq!(shared.counting_in.load(Ordering::Acquire), 0);
        assert_eq!(shared.position_us.load(Ordering::Acquire), 200_000);
        assert!(shared.awaited().is_some());
        presses.press(60, false);
        render_ms(&mut player, 10);
        assert!(shared.awaited().is_none());
    }

    #[test]
    fn the_heard_lag_lets_a_key_in_time_lose_nothing() {
        let (mut player, mut commands, _retired, shared, presses) = waiting_player();
        commands.push(Command::Play).ok();
        // Without the device's timestamps the lag is the buffer: 10 ms renders, 10 ms of lag.
        for _ in 0..21 {
            render_ms(&mut player, 10);
        }
        assert_eq!(shared.position_us.load(Ordering::Acquire), 200_000);
        presses.press(60, false);
        render_ms(&mut player, 10);
        assert_eq!(
            shared.position_us.load(Ordering::Acquire),
            220_000,
            "on time, as though it never stopped"
        );
    }
}
