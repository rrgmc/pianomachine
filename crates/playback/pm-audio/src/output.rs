//! Opens the default output device and runs a [`Player`] on it.
//!
//! The stream is opened, kept and dropped on a thread of its own, never on the caller's, which
//! settles where the stream lives whether or not `cpal::Stream` is `Send` on a platform, as
//! KaraokeMachine's audio thread does.
//!
//! On Windows that thread joins COM's multithreaded apartment before cpal touches it. Left alone,
//! cpal joins it to the single-threaded one, which is only for threads that pump window messages;
//! this one never does. Activating an audio client there worked at startup but failed with
//! "cannot change thread mode" (`RPC_E_CHANGED_MODE`) when Bluetooth headphones went away and the
//! output was opened again on the computer's own device. cpal takes a thread already in the
//! multithreaded apartment as it is.
//!
//! On Windows the stream is opened on the default device found by its id, never on cpal's
//! virtual default device. For that one, cpal 0.18 registers for device notifications, and its
//! callbacks join Windows' own thread-pool threads to the single-threaded apartment; activating
//! the virtual device later runs on those threads and fails with the same `RPC_E_CHANGED_MODE`
//! for the rest of the process (RustAudio/cpal#1402). A device found by id is activated directly
//! and registers nothing. What cpal's notifications did, noticing a new default device, the
//! stream's thread does instead: it reads the default's id every [`DEFAULT_WATCH`] and ends the
//! output when it changes, and the app opens the new one.

use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::sync::{Arc, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rtrb::{Consumer, Producer, RingBuffer};
use rustysynth::{SoundFont, Synthesizer, SynthesizerSettings};

use crate::midi::MidiQueues;
use crate::player::{Command, Player, Retired, Shared};

/// How long a stream may take to start.
const ACTIVATION_TIMEOUT: Duration = Duration::from_secs(5);

/// How often the stream's thread checks whether the default device changed.
const DEFAULT_WATCH: Duration = Duration::from_millis(500);

/// What an output ended by a new default device reports.
const DEFAULT_CHANGED: &str = "the default output device changed";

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

/// Whether a stream that reported an error of this kind can never play again.
///
/// `DeviceNotAvailable` is a device that has gone. `StreamInvalidated` is what Windows reports when
/// the default device changes, as when Bluetooth headphones connect: the stream stays bound to an
/// endpoint that will never ask for audio again, and cpal rebinds nothing itself. Every other kind
/// is one the backend recovers from, an underrun the common case.
fn ends_the_stream(kind: cpal::ErrorKind) -> bool {
    matches!(
        kind,
        cpal::ErrorKind::DeviceNotAvailable | cpal::ErrorKind::StreamInvalidated
    )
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
                let _com = com::Mta::enter();
                match build_retrying(midi) {
                    Ok((stream, opened)) => {
                        let device_id = opened.device_id.clone();
                        let failure = Arc::clone(&opened.failure);
                        if opened_tx.send(Ok(opened)).is_ok() {
                            keep(&stopped, device_id.as_deref(), &failure);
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

/// Waits until the output is dropped (nothing is ever sent on `stopped`: it closes). Meanwhile,
/// for a stream on `device_id`, ends the output with [`DEFAULT_CHANGED`] once the default device
/// is another one; a moment with no default ends nothing, as the stream reports a device gone.
fn keep(stopped: &mpsc::Receiver<()>, device_id: Option<&str>, failure: &OnceLock<String>) {
    let Some(device_id) = device_id else {
        let _ = stopped.recv();
        return;
    };
    let host = cpal::default_host();
    while let Err(mpsc::RecvTimeoutError::Timeout) = stopped.recv_timeout(DEFAULT_WATCH) {
        if failure.get().is_some() {
            continue;
        }
        let now = default_id(&host);
        if default_moved(device_id, now.as_deref()) {
            tracing::info!(from = device_id, to = ?now, "default output device changed");
            let _ = failure.set(DEFAULT_CHANGED.to_owned());
        }
    }
}

/// The current default output device's id, if there is one.
fn default_id(host: &cpal::Host) -> Option<String> {
    let device = host.default_output_device()?;
    device.id().ok().map(|id| id.to_string())
}

/// Whether the default device is now one other than the stream's.
fn default_moved(stream_device: &str, default_now: Option<&str>) -> bool {
    default_now.is_some_and(|now| now != stream_device)
}

/// The device to open: on Windows the default one found by its id, with that id (see the module
/// docs); elsewhere cpal's default device as it is, with no id to watch.
fn output_device(host: &cpal::Host) -> Result<(cpal::Device, Option<String>), AudioError> {
    let default = host.default_output_device().ok_or(AudioError::NoDevice)?;
    if !cfg!(target_os = "windows") {
        return Ok((default, None));
    }
    let id = default
        .id()
        .map_err(|e| AudioError::Device(e.to_string()))?;
    let device = host
        .output_devices()
        .map_err(|e| AudioError::Device(e.to_string()))?
        .find(|device| device.id().is_ok_and(|other| other == id))
        .ok_or_else(|| AudioError::Device(format!("the default device {id} is not listed")))?;
    Ok((device, Some(id.to_string())))
}

/// [`build`], tried again a few times while the device refuses: right after the default device
/// changes, Windows may still be moving to the new one.
fn build_retrying(midi: bool) -> Result<(cpal::Stream, Opened), AudioError> {
    let mut tries = 1;
    loop {
        match build(midi) {
            Err(e) if tries < OPEN_TRIES && retried(&e) => {
                tracing::warn!(tries, "audio output did not open ({e}); trying again");
                tries += 1;
                std::thread::sleep(OPEN_RETRY_PAUSE);
            }
            result => return result,
        }
    }
}

/// How many times [`build_retrying`] tries.
const OPEN_TRIES: u32 = 3;

/// The pause between two tries.
const OPEN_RETRY_PAUSE: Duration = Duration::from_millis(250);

/// Whether opening again may succeed where this error failed: a device missing or refusing may be
/// one in the middle of a change; a sample format or a SoundFont will not change.
fn retried(error: &AudioError) -> bool {
    matches!(error, AudioError::NoDevice | AudioError::Device(_))
}

/// Opens the default device and starts a stream on it, on the thread that will keep it.
fn build(midi: bool) -> Result<(cpal::Stream, Opened), AudioError> {
    let host = cpal::default_host();
    let (device, device_id) = output_device(&host)?;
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
    let stream = match sample_format {
        cpal::SampleFormat::F32 => device.build_output_stream(
            config,
            move |data: &mut [f32], info: &cpal::OutputCallbackInfo| {
                player.set_heard_at(heard_at(info, &timing));
                player.render(data, channels);
            },
            on_error,
            Some(ACTIVATION_TIMEOUT),
        ),
        cpal::SampleFormat::I16 => converting::<i16>(&device, config, player, timing, on_error),
        cpal::SampleFormat::I32 => converting::<i32>(&device, config, player, timing, on_error),
        cpal::SampleFormat::U16 => converting::<u16>(&device, config, player, timing, on_error),
        cpal::SampleFormat::F64 => converting::<f64>(&device, config, player, timing, on_error),
        other => return Err(AudioError::SampleFormat(other)),
    }
    .map_err(|e| AudioError::Device(e.to_string()))?;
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

/// An output stream in a sample format other than `f32`, converting each sample.
fn converting<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    mut player: Player,
    timing: Arc<Shared>,
    on_error: impl FnMut(cpal::Error) + Send + 'static,
) -> Result<cpal::Stream, cpal::Error>
where
    T: cpal::SizedSample + cpal::FromSample<f32>,
{
    let channels = usize::from(config.channels);
    let mut scratch: Vec<f32> = Vec::with_capacity(8192 * channels.max(1));
    device.build_output_stream(
        config,
        move |data: &mut [T], info: &cpal::OutputCallbackInfo| {
            player.set_heard_at(heard_at(info, &timing));
            // Grows only if the device hands a larger buffer than ever before.
            scratch.resize(data.len(), 0.0);
            player.render(&mut scratch, channels);
            for (out, sample) in data.iter_mut().zip(scratch.iter()) {
                *out = T::from_sample(sample.clamp(-1.0, 1.0 - f32::EPSILON));
            }
        },
        on_error,
        Some(ACTIVATION_TIMEOUT),
    )
}

/// Joining COM's multithreaded apartment, on Windows; nothing elsewhere.
mod com {
    /// Holds the calling thread in COM's multithreaded apartment while it lives. Mirrors
    /// KaraokeMachine's `km-audio` `level::platform::Com`, held for the thread's life instead of
    /// one call.
    pub(super) struct Mta {
        /// Whether this guard's own call joined, and so has to leave.
        #[cfg(target_os = "windows")]
        joined: bool,
    }

    impl Mta {
        /// Joins the calling thread to the multithreaded apartment. A thread already joined to
        /// either apartment stays as it is, and this guard then leaves nothing on drop.
        #[cfg(target_os = "windows")]
        #[expect(
            unsafe_code,
            reason = "CoInitializeEx has no safe wrapper and must run on the calling thread"
        )]
        pub(super) fn enter() -> Self {
            use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
            // SAFETY: takes no pointer this code owns. A thread already joined answers
            // RPC_E_CHANGED_MODE or S_FALSE; the result decides whether to leave, so this pairs
            // its own call and no other.
            let result = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            if result.is_err() {
                tracing::warn!("audio thread kept its COM apartment: {result:?}");
            }
            Self {
                joined: result.is_ok(),
            }
        }

        /// Nothing to join off Windows.
        #[cfg(not(target_os = "windows"))]
        pub(super) fn enter() -> Self {
            Self {}
        }
    }

    #[cfg(target_os = "windows")]
    impl Drop for Mta {
        #[expect(
            unsafe_code,
            reason = "CoUninitialize balances the CoInitializeEx above and has no safe wrapper"
        )]
        fn drop(&mut self) {
            if self.joined {
                // SAFETY: reached only when this guard's own `CoInitializeEx` succeeded, on the
                // thread that made it (the guard is not `Send`: it lives on that thread's stack),
                // after the stream and every COM object cpal made on it have been dropped.
                unsafe { windows::Win32::System::Com::CoUninitialize() };
            }
        }
    }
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

    #[test]
    fn only_another_default_device_moves_the_stream() {
        assert!(!default_moved("speakers", Some("speakers")));
        assert!(
            default_moved("speakers", Some("headphones")),
            "headphones connected"
        );
        assert!(
            !default_moved("headphones", None),
            "no default for a moment: the stream reports the device gone itself"
        );
    }

    #[test]
    fn only_a_device_gone_or_changed_ends_the_stream() {
        assert!(ends_the_stream(cpal::ErrorKind::DeviceNotAvailable));
        assert!(
            ends_the_stream(cpal::ErrorKind::StreamInvalidated),
            "a new default device, as headphones connecting make"
        );
        assert!(
            !ends_the_stream(cpal::ErrorKind::Xrun),
            "an underrun carries on"
        );
    }
}
