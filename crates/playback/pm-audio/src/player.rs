//! Joins a sequencer to a synthesizer and fills audio buffers, inside the audio callback.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};

use pm_song::{Parts, Song};
use rtrb::{Consumer, Producer};
use rustysynth::Synthesizer;

use crate::click::Click;
use crate::mutes::Mutes;
use crate::sequencer::{MidiSink, Sequencer};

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
}

/// Something the player replaced, handed back so it is dropped off the audio thread.
pub enum Retired {
    /// A song no longer played, and its parts.
    Song(Arc<Song>, Arc<Parts>),
    /// A synthesizer no longer used.
    Synth(Box<Synthesizer>),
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
}

/// Plays a song through a synthesizer into audio buffers.
pub struct Player {
    commands: Consumer<Command>,
    retired: Producer<Retired>,
    shared: Arc<Shared>,
    synth: Option<Box<Synthesizer>>,
    sequencer: Option<Sequencer>,
    playing: bool,
    /// [`Mutes::generation`] when muted notes were last silenced.
    mute_generation: u64,
    sample_rate: u32,
    /// The speed, in percent, given to every song loaded.
    speed: u16,
    /// Whether the metronome clicks, for every song loaded.
    metronome: bool,
    /// Whether playing from the start or from A counts a bar in.
    count_in: bool,
    /// The metronome's click, mixed over the synthesizer.
    click: Click,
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
            synth: None,
            sequencer: None,
            playing: false,
            mute_generation: 0,
            sample_rate: sample_rate.max(1),
            speed: 100,
            metronome: false,
            count_in: false,
            click: Click::new(sample_rate),
            remainder: 0,
            left: vec![0.0; BLOCK_FRAMES],
            right: vec![0.0; BLOCK_FRAMES],
        }
    }

    /// Fills `out`, interleaved with `channels` channels.
    pub fn render(&mut self, out: &mut [f32], channels: usize) {
        let channels = channels.max(1);
        for chunk in out.chunks_mut(BLOCK_FRAMES * channels) {
            self.take_commands();
            self.silence_newly_muted();
            let frames = chunk.len() / channels;
            self.step(frames);
            let (left, right) = (&mut self.left[..frames], &mut self.right[..frames]);
            match &mut self.synth {
                Some(synth) => synth.render(left, right),
                None => {
                    left.fill(0.0);
                    right.fill(0.0);
                }
            }
            self.click.mix(left, right);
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
        let mut sink = Sink {
            synth: self.synth.as_deref_mut(),
            click: &mut self.click,
        };
        sequencer.advance(elapsed, &self.shared.mutes, &mut sink);
        self.shared
            .counting_in
            .store(sequencer.counting_in(), Ordering::Release);
        if sequencer.finished() {
            self.playing = false;
            self.shared.playing.store(false, Ordering::Release);
        }
        self.shared
            .position_us
            .store(sequencer.position_us(), Ordering::Release);
    }

    /// Ends what newly muted parts still sound, once per change of the mutes.
    fn silence_newly_muted(&mut self) {
        let generation = self.shared.mutes.generation();
        if generation == self.mute_generation {
            return;
        }
        self.mute_generation = generation;
        if let Some(sequencer) = &mut self.sequencer {
            let mut sink = Sink {
                synth: self.synth.as_deref_mut(),
                click: &mut self.click,
            };
            sequencer.silence_muted(&self.shared.mutes, &mut sink);
        }
    }

    fn take_commands(&mut self) {
        while let Ok(command) = self.commands.pop() {
            match command {
                Command::Load(song, parts, number) => {
                    let mut sequencer = Sequencer::new(song, parts);
                    sequencer.set_speed(self.speed);
                    sequencer.set_metronome(self.metronome);
                    if let Some(old) = self.sequencer.replace(sequencer) {
                        let (song, parts) = (Arc::clone(old.song()), Arc::clone(old.parts()));
                        drop(old);
                        self.retire(Retired::Song(song, parts));
                    }
                    if let Some(synth) = &mut self.synth {
                        synth.reset();
                    }
                    self.playing = false;
                    self.remainder = 0;
                    self.shared.position_us.store(0, Ordering::Release);
                    self.shared.playing.store(false, Ordering::Release);
                    self.shared.counting_in.store(0, Ordering::Release);
                    self.shared.song.store(number, Ordering::Release);
                }
                Command::Play => self.play(),
                Command::Pause => {
                    self.playing = false;
                    if let Some(sequencer) = &mut self.sequencer {
                        sequencer.cancel_count_in();
                    }
                    self.shared.counting_in.store(0, Ordering::Release);
                    self.shared.playing.store(false, Ordering::Release);
                    if let Some(synth) = &mut self.synth {
                        synth.note_off_all(false);
                    }
                }
                Command::Seek(position_us) => self.seek(position_us),
                Command::Transpose(semitones) => {
                    if let Some(sequencer) = &mut self.sequencer {
                        let mut sink = Sink {
                            synth: self.synth.as_deref_mut(),
                            click: &mut self.click,
                        };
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
                    if let Some(old) = self.synth.replace(synth) {
                        self.retire(Retired::Synth(old));
                    }
                    // Bring the new synthesizer's instruments to where the song is.
                    let position = self.sequencer.as_ref().map(Sequencer::position_us);
                    if let Some(position) = position {
                        self.seek(position);
                    }
                }
            }
        }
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
        }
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

    fn seek(&mut self, position_us: u64) {
        let Some(sequencer) = &mut self.sequencer else {
            return;
        };
        let mut sink = Sink {
            synth: self.synth.as_deref_mut(),
            click: &mut self.click,
        };
        sequencer.seek(position_us, &mut sink);
        self.shared.counting_in.store(0, Ordering::Release);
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

/// Sends MIDI into the `rustysynth` synthesizer, if there is one, and clicks into the click.
struct Sink<'a> {
    synth: Option<&'a mut Synthesizer>,
    click: &'a mut Click,
}

impl MidiSink for Sink<'_> {
    fn message(&mut self, channel: u8, command: u8, data1: u8, data2: u8) {
        if let Some(synth) = &mut self.synth {
            synth.process_midi_message(
                i32::from(channel),
                i32::from(command),
                i32::from(data1),
                i32::from(data2),
            );
        }
    }

    fn reset(&mut self) {
        if let Some(synth) = &mut self.synth {
            synth.reset();
        }
    }

    fn click(&mut self, accent: bool) {
        self.click.start(accent);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pm_song::Event;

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
}
