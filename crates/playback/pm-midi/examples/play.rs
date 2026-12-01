//! Plays a song through a MIDI output the way the app does (the audio output's player, its MIDI
//! queue and the MIDI thread), seeks and pauses on the way, and reports how late the messages
//! went out. With no song, plays a two-octave scale.
//!
//! `cargo run --release -p pm-midi --example play -- [--in INPUT] [--velocity N] [--thin]
//! [--from SECONDS] PORT [SONG.mid] [SECONDS]`
//!
//! PORT is a name or part of one, as `--midi-out` takes it. On Windows, "GS Wavetable" is the
//! system's own synthesizer. `--in` also opens an input and counts the keys it sees held, which
//! with a loopback port (an output that comes back as an input) checks MIDI in end to end.
//! `--velocity` plays the scale that loud (1 is all but silent). `--thin` thins the song's
//! messages as the app's `--midi-thin` does. `--from` starts that far into the song, and the
//! seek halfway goes back there, so a busy passage can be played twice.

use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use pm_audio::{AudioOutput, Command};
use pm_midi::{Midi, Status};
use pm_song::{Event, Parts, Song};

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    let mut input = None;
    let mut velocity = 96;
    let mut thin = false;
    let mut from_us = 0u64;
    let mut positional = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--in" => input = Some(args.next().context("--in needs a port")?),
            "--velocity" => velocity = args.next().context("--velocity needs a number")?.parse()?,
            "--thin" => thin = true,
            "--from" => {
                let seconds: f64 = args.next().context("--from needs seconds")?.parse()?;
                from_us = (seconds * 1e6) as u64;
            }
            _ => positional.push(arg),
        }
    }
    let mut positional = positional.into_iter();
    let port = positional.next().context(
        "usage: play [--in INPUT] [--velocity N] [--thin] [--from SECONDS] PORT [SONG.mid] \
             [SECONDS]",
    )?;
    let song = match positional.next().filter(|p| p != "-") {
        Some(path) => Song::load(path.as_ref()).with_context(|| format!("reading {path}"))?,
        None => scale(velocity),
    };
    let seconds: u64 = positional.next().map_or(Ok(10), |s| s.parse())?;

    let (mut audio, queues) = AudioOutput::open_with_midi()?;
    let midi = Midi::start(queues);
    midi.set_thin(thin);
    midi.select_output(Some(port.clone()));
    let deadline = Instant::now() + Duration::from_secs(5);
    let name = loop {
        match midi.output_status() {
            Status::Connected(name) => break name,
            Status::Missing => bail!("no output matches {port:?}: {:?}", Midi::outputs()),
            Status::Failed(reason) => bail!("cannot open {port:?}: {reason}"),
            Status::Off if Instant::now() > deadline => bail!("the MIDI thread did not answer"),
            Status::Off => std::thread::sleep(Duration::from_millis(10)),
        }
    };
    println!("playing through {name}");
    if let Some(input) = &input {
        midi.select_input(Some(input.clone()));
    }

    let song = Arc::new(song);
    let parts = Arc::new(Parts::automatic(&song));
    audio.send(Command::MidiOut(true));
    audio.send(Command::Load(Arc::clone(&song), parts, 1));
    if from_us > 0 {
        audio.send(Command::Seek(from_us));
    }
    audio.send(Command::Play);
    let half = Duration::from_secs(seconds) / 2;
    let mut keys = Keys::default();
    keys.watch(&midi, half);
    // A seek back, as the arrows and the loop do: the port is reset and the instruments sent again.
    audio.send(Command::Seek(from_us));
    keys.watch(&midi, half);
    audio.send(Command::Pause);
    keys.watch(&midi, Duration::from_millis(300));
    if input.is_some() {
        println!(
            "input {:?}: {} key presses seen, at most {} keys held at once, {} held at the end",
            midi.input_status(),
            keys.presses,
            keys.most,
            midi.held().count_ones()
        );
    }

    let lateness = midi.lateness();
    let dropped = audio
        .shared()
        .midi_dropped
        .load(std::sync::atomic::Ordering::Relaxed);
    let latency = audio
        .shared()
        .output_latency_us
        .load(std::sync::atomic::Ordering::Relaxed);
    println!("audio output latency {latency} us: messages are due that long after the callback");
    println!(
        "sent {} messages: mean {} us late, max {} us; within 1 ms {}, 2 ms {}, 5 ms {}; \
         {} late note-ons dropped, {} thinned, {} dropped for a full queue; status {:?}",
        lateness.sent,
        lateness.mean_us(),
        lateness.max_us,
        lateness.within_1ms,
        lateness.within_2ms,
        lateness.within_5ms,
        lateness.dropped,
        lateness.thinned,
        dropped,
        midi.output_status(),
    );
    Ok(())
}

/// What the input's held keys did while watched.
#[derive(Default)]
struct Keys {
    last: u128,
    presses: u32,
    most: u32,
}

impl Keys {
    /// Looks at the keys held every millisecond for `time`.
    fn watch(&mut self, midi: &Midi, time: Duration) {
        let until = Instant::now() + time;
        while Instant::now() < until {
            let held = midi.held();
            self.presses += (held & !self.last).count_ones();
            self.most = self.most.max(held.count_ones());
            self.last = held;
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

/// Two octaves up from middle C on a piano, eighth notes at 120 bpm, a few times over.
fn scale(velocity: u8) -> Song {
    let event = |time_us, command, data1, data2| Event {
        time_us,
        channel: 0,
        command,
        data1,
        data2,
        track: 0,
    };
    let mut events = vec![event(0, 0xC0, 0, 0)];
    let steps = [0u8, 2, 4, 5, 7, 9, 11, 12, 14, 16, 17, 19, 21, 23, 24];
    let mut t = 0;
    for _ in 0..8 {
        for step in steps {
            events.push(event(t, 0x90, 60 + step, velocity));
            events.push(event(t + 200_000, 0x80, 60 + step, 0));
            t += 250_000;
        }
    }
    Song {
        events,
        duration_us: t,
        ..Song::default()
    }
}
