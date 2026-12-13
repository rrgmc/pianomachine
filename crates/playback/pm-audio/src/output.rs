//! Opens the default output device and runs a [`Player`] on it.
//!
//! The stream is opened, kept and dropped on a thread of its own, never on the caller's, which
//! settles where the stream lives whether or not `cpal::Stream` is `Send` on a platform.
//!
//! Shared `cpal` output mechanics — COM MTA entry on Windows ([`Mta`]), opening the default device
//! by id to avoid `RustAudio/cpal#1402` ([`default_output_device`]), retrying transient open
//! failures ([`retry_open`]), watching for default-device switches ([`watch_until_stopped`]), and
//! sample-format conversion ([`build_f32_stream`]) — come from `sm-audio-out`.

use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::sync::{Arc, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, StreamTrait};
use rtrb::{Consumer, Producer, RingBuffer};
use rustysynth::{SoundFont, Synthesizer, SynthesizerSettings};
use sm_audio_out::{
    ACTIVATION_TIMEOUT, Mta, OutputError, build_f32_stream, default_output_device, ends_the_stream,
    retry_open, watch_until_stopped,
};

use crate::midi::MidiQueues;
use crate::player::{Command, Player, Retired, Shared};

/// The longest output latency believed from the device's timestamps; past it they are ignored.
const MAX_LATENCY: Duration = Duration::from_millis(500);

/// Why the audio output could not be used.
#[derive(Debug, thiserror::Error)]
pub enum AudioError {
    /// The system has no output device.
    #[error("no audio output device")]
    NoDevice,
    /// The device or its stream refused.
    #[error("audio device: {0}")]
    Device(String),
    /// The device asks for a sample format that carries no samples.
    #[error("unsupported sample format {0}")]
    SampleFormat(cpal::SampleFormat),
    /// The synthesizer refused the SoundFont.
    #[error("synthesizer: {0}")]
    Synth(String),
}

impl From<OutputError> for AudioError {
    fn from(error: OutputError) -> Self {
        match error {
            OutputError::NoDevice => Self::NoDevice,
            OutputError::Device(msg) | OutputError::Stream(msg) => Self::Device(msg),
            OutputError::SampleFormat(fmt) => Self::SampleFormat(fmt),
        }
    }
}

/// A running output stream and the queues to its player.
pub struct AudioOutput {
    /// The thread holding the stream: dropping the sender ends it, and the stream with it.
    keeper: Option<(mpsc::Sender<()>, JoinHandle<()>)>,
    sample_rate: u32,
    commands: Producer<Command>,
    retired: Consumer<Retired>,
    shared: Arc<Shared>,
    /// The first error that ended the stream, set by `cpal`'s error callback (not the audio
    /// callback).
    failure: Arc<OnceLock<String>>,
}

impl Drop for AudioOutput {
    fn drop(&mut self) {
        if let Some((stop, keeper)) = self.keeper.take() {
            drop(stop);
            let _ = keeper.join();
        }
    }
}

/// What the stream's thread hands back once the stream plays.
struct Opened {
    sample_rate: u32,
    commands: Producer<Command>,
    retired: Consumer<Retired>,
    shared: Arc<Shared>,
    failure: Arc<OnceLock<String>>,
    queues: Option<MidiQueues>,
    /// The id of the device the stream plays on, when it was found by id and so has to be
    /// watched for a new default.
    device_id: Option<String>,
}

impl AudioOutput {
    /// Opens the default output device and starts a player on it, silent until it has a song.
    pub fn open() -> Result<Self, AudioError> {
        Self::open_inner(false).map(|(output, _)| output)
    }

    /// [`AudioOutput::open`], with a player that can send the song to a MIDI port instead of
    /// the synthesizer ([`Command::MidiOut`]). The queues returned go to the MIDI thread and the
    /// MIDI input.
    pub fn open_with_midi() -> Result<(Self, MidiQueues), AudioError> {
        let (output, queues) = Self::open_inner(true)?;
        let queues = queues.ok_or_else(|| AudioError::Device("no MIDI queues".into()))?;
        Ok((output, queues))
    }

    fn open_inner(midi: bool) -> Result<(Self, Option<MidiQueues>), AudioError> {
        let (opened_tx, opened_rx) = mpsc::sync_channel(1);
        let (stop, stopped) = mpsc::channel::<()>();
        let keeper = std::thread::Builder::new()
            .name("pm-audio-output".into())
            .spawn(move || {
                // First in, last out: COM stays joined until the stream is dropped below.
                let _com = Mta::enter();
                match retry_open(retried, || build(midi)) {
                    Ok((stream, opened)) => {
                        let device_id = opened.device_id.clone();
                        let failure = Arc::clone(&opened.failure);
                        if opened_tx.send(Ok(opened)).is_ok() {
                            watch_until_stopped(&stopped, device_id.as_deref(), &failure);
                        }
                        drop(stream);
                    }
                    Err(e) => {
                        let _ = opened_tx.send(Err(e));
                    }
                }
            })
            .map_err(|e| AudioError::Device(format!("no thread for the stream: {e}")))?;
        let opened = opened_rx
            .recv()
            .unwrap_or_else(|_| Err(AudioError::Device("the stream's thread stopped".into())));
        let opened = match opened {
            Ok(opened) => opened,
            Err(e) => {
                let _ = keeper.join();
                return Err(e);
            }
        };
        Ok((
            Self {
                keeper: Some((stop, keeper)),
                sample_rate: opened.sample_rate,
                commands: opened.commands,
                retired: opened.retired,
                shared: opened.shared,
                failure: opened.failure,
            },
            opened.queues,
        ))
    }

    /// The device's sample rate.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
}

/// Whether opening again may succeed where this error failed: a device missing or refusing may be
/// one in the middle of a change; a sample format or a SoundFont will not change.
fn retried(error: &AudioError) -> bool {
    matches!(error, AudioError::NoDevice | AudioError::Device(_))
}

/// Opens the default device and starts a stream on it, on the thread that will keep it.
fn build(midi: bool) -> Result<(cpal::Stream, Opened), AudioError> {
    let host = cpal::default_host();
    let (device, device_id) = default_output_device(&host)?;
    let supported = device
        .default_output_config()
        .map_err(|e| AudioError::Device(e.to_string()))?;
    let sample_format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let channels = usize::from(config.channels);
    let sample_rate = config.sample_rate;

    let (commands, command_rx) = RingBuffer::new(64);
    let (retired_tx, retired) = RingBuffer::new(64);
    let shared = Arc::new(Shared::default());
    let mut player = Player::new(sample_rate, command_rx, retired_tx, Arc::clone(&shared));
    let mut queues = None;
    if midi {
        let (ours, theirs) = crate::midi::queues();
        player = player.with_midi(ours);
        queues = Some(theirs);
    }
    let failure = Arc::new(OnceLock::new());
    let on_error = {
        let failure = Arc::clone(&failure);
        move |e: cpal::Error| {
            if ends_the_stream(e.kind()) {
                tracing::error!("audio stream ended: {e}");
                // Only the first is kept: it is the one that stopped the stream.
                let _ = failure.set(e.to_string());
            } else {
                tracing::warn!("audio stream: {e}; it carries on");
            }
        }
    };

    let timing = Arc::clone(&shared);
    let stream = build_f32_stream(
        &device,
        config,
        sample_format,
        move |data: &mut [f32], info: &cpal::OutputCallbackInfo| {
            player.set_heard_at(heard_at(info, &timing));
            player.render(data, channels);
        },
        on_error,
        Some(ACTIVATION_TIMEOUT),
    )?;
    stream
        .play()
        .map_err(|e| AudioError::Device(e.to_string()))?;
    tracing::info!(sample_rate, channels, ?sample_format, "audio output open");

    Ok((
        stream,
        Opened {
            sample_rate,
            commands,
            retired,
            shared,
            failure,
            queues,
            device_id,
        },
    ))
}

impl AudioOutput {
    /// What the player reports.
    pub fn shared(&self) -> &Shared {
        &self.shared
    }

    /// A handle to what the player reports, shareable with another thread (such as SDL's
    /// background event watch).
    pub fn shared_handle(&self) -> Arc<Shared> {
        Arc::clone(&self.shared)
    }

    /// Whether the stream reported an error since it opened. The output is then of no more use:
    /// drop it and open another ([`AudioOutput::open`]) to play again.
    pub fn failed(&self) -> bool {
        self.failure.get().is_some()
    }

    /// The first error the stream reported since it opened, if any.
    pub fn failure(&self) -> Option<&str> {
        self.failure.get().map(String::as_str)
    }

    /// Sends an order to the player. Returns `false` if the queue is full.
    pub fn send(&mut self, command: Command) -> bool {
        self.commands.push(command).is_ok()
    }

    /// Builds a synthesizer for this output's sample rate and hands it to the player.
    pub fn set_soundfont(&mut self, soundfont: &Arc<SoundFont>) -> Result<(), AudioError> {
        let settings = SynthesizerSettings::new(self.sample_rate as i32);
        let synth =
            Synthesizer::new(soundfont, &settings).map_err(|e| AudioError::Synth(e.to_string()))?;
        self.send(Command::Synth(Box::new(synth)));
        Ok(())
    }

    /// Drops, here, what the player handed back.
    pub fn collect_retired(&mut self) {
        while self.retired.pop().is_ok() {}
    }
}

/// When the first frame of a callback's buffer will be heard: now, plus the time from the
/// callback to playback that the device's timestamps give. Reading the clock takes no lock.
fn heard_at(info: &cpal::OutputCallbackInfo, shared: &Shared) -> Instant {
    let timestamp = info.timestamp();
    let latency = timestamp
        .playback
        .duration_since(timestamp.callback)
        .min(MAX_LATENCY);
    shared
        .output_latency_us
        .store(latency.as_micros() as u64, Ordering::Relaxed);
    Instant::now() + latency
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_device_refusing_is_tried_again_and_a_sample_format_is_not() {
        assert!(retried(&AudioError::NoDevice));
        assert!(retried(&AudioError::Device(
            "Failed to get audio client".into()
        )));
        assert!(!retried(&AudioError::SampleFormat(cpal::SampleFormat::U8)));
        assert!(!retried(&AudioError::Synth("bad bank".into())));
    }
}
