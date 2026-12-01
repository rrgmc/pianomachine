//! PianoMachine: plays a MIDI or KAR file as falling notes over a keyboard.
//!
//! ```text
//! pianomachine [--soundfont BANK.sf2] [--play] [SONG.mid]
//! pianomachine --screenshot OUT.bmp [--at SECONDS] SONG.mid
//! ```
//!
//! The SoundFont comes from `--soundfont`, else from the `PM_SOUNDFONT` environment variable. A
//! song can also be dropped onto the window. `--play` starts it at once. `--screenshot` draws the
//! screen at one moment of the song into a BMP and exits, with no sound.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use pm_audio::{AudioOutput, Command};
use pm_display::{Overlay, Screen};
use pm_song::{Parts, Song};
use rustysynth::SoundFont;
use sdl3::event::Event;
use sdl3::keyboard::Keycode;

/// How far the arrow keys move.
const SEEK_STEP_US: u64 = 5_000_000;

const HELP: &str =
    "Space play/pause  Left/Right 5s  Home start  Esc quit  Drop a .mid/.kar to open";

const USAGE: &str = "usage: pianomachine [--soundfont BANK.sf2] [--play] [SONG.mid]\n       \
                     pianomachine --screenshot OUT.bmp [--at SECONDS] SONG.mid";

struct Args {
    soundfont: Option<PathBuf>,
    song: Option<PathBuf>,
    play: bool,
    screenshot: Option<PathBuf>,
    at_us: u64,
}

fn parse_args() -> Result<Args> {
    let mut args = Args {
        soundfont: std::env::var_os("PM_SOUNDFONT")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from),
        song: None,
        play: false,
        screenshot: None,
        at_us: 0,
    };
    let mut it = std::env::args_os().skip(1);
    while let Some(arg) = it.next() {
        match arg.to_str() {
            Some("--soundfont") => {
                args.soundfont = Some(it.next().context("--soundfont needs a path")?.into());
            }
            Some("--play") => args.play = true,
            Some("--screenshot") => {
                args.screenshot = Some(it.next().context("--screenshot needs a path")?.into());
            }
            Some("--at") => {
                let seconds: f64 = it
                    .next()
                    .and_then(|s| s.to_str()?.parse().ok())
                    .context("--at needs a number of seconds")?;
                args.at_us = (seconds.max(0.0) * 1_000_000.0) as u64;
            }
            Some("-h" | "--help") => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            Some(s) if s.starts_with("--") => bail!("unknown option {s}"),
            _ if args.song.is_none() => args.song = Some(arg.into()),
            _ => bail!("only one song can be given"),
        }
    }
    Ok(args)
}

/// The playing position, smoothed between the audio thread's updates.
#[derive(Default)]
struct Clock {
    reported_us: u64,
    at: Option<Instant>,
}

impl Clock {
    /// The audio thread reports once per buffer; between reports, time is carried forward from
    /// the last one, never more than a buffer's worth.
    fn now(&mut self, reported_us: u64, playing: bool) -> u64 {
        if reported_us != self.reported_us || self.at.is_none() {
            self.reported_us = reported_us;
            self.at = Some(Instant::now());
        }
        if !playing {
            return reported_us;
        }
        let since = self.at.map_or(0, |at| at.elapsed().as_micros() as u64);
        reported_us + since.min(50_000)
    }
}

struct App {
    audio: Option<AudioOutput>,
    song: Option<Arc<Song>>,
    song_number: u64,
    title: String,
    screen: Screen,
    clock: Clock,
    /// Problems to show until a song is loaded.
    problems: Vec<String>,
}

impl App {
    fn load(&mut self, path: &Path) {
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into(),
        );
        match Song::load(path) {
            Ok(song) => {
                let song = Arc::new(song);
                tracing::info!(
                    file = %path.display(),
                    notes = song.notes.len(),
                    seconds = song.duration_us / 1_000_000,
                    discarded = song.discarded_events,
                    "song loaded"
                );
                self.song_number += 1;
                self.screen = Screen::for_song(&song);
                let parts = Arc::new(Parts::automatic(&song));
                if let Some(audio) = &mut self.audio {
                    audio.shared().mutes.clear();
                    audio.send(Command::Load(Arc::clone(&song), parts, self.song_number));
                }
                self.song = Some(song);
                self.title = name;
                self.clock = Clock::default();
                self.problems.retain(|p| !p.starts_with("Cannot play"));
            }
            Err(e) => {
                tracing::warn!(file = %path.display(), "cannot play: {e}");
                self.problems.retain(|p| !p.starts_with("Cannot play"));
                self.problems.push(format!("Cannot play {name}: {e}"));
            }
        }
    }

    /// Position and whether it is playing, for the song shown.
    fn position(&mut self) -> (u64, bool) {
        let Some(audio) = &self.audio else {
            return (0, false);
        };
        let shared = audio.shared();
        if shared.song.load(Ordering::Acquire) != self.song_number {
            return (0, false);
        }
        let playing = shared.playing.load(Ordering::Acquire);
        let reported = shared.position_us.load(Ordering::Acquire);
        (self.clock.now(reported, playing), playing)
    }

    fn send(&mut self, command: Command) {
        if let Some(audio) = &mut self.audio {
            audio.send(command);
        }
    }

    fn overlay(&mut self) -> Overlay {
        let (now, playing) = self.position();
        let mut message = self.problems.clone();
        let status = match &self.song {
            Some(song) => {
                if !playing && now == 0 && message.is_empty() {
                    message.push("Press Space to play".into());
                }
                format!(
                    "{}{} / {}",
                    if playing { "" } else { "Paused  " },
                    clock_time(now),
                    clock_time(song.duration_us)
                )
            }
            None => {
                if message.is_empty() {
                    message.push("Drop a MIDI or KAR file here".into());
                }
                String::new()
            }
        };
        Overlay {
            title: if self.title.is_empty() {
                "PianoMachine".into()
            } else {
                self.title.clone()
            },
            status,
            message,
            help: HELP.into(),
        }
    }
}

fn clock_time(us: u64) -> String {
    let s = us / 1_000_000;
    format!("{}:{:02}", s / 60, s % 60)
}

fn load_soundfont(path: &Path) -> Result<Arc<SoundFont>> {
    let mut file = std::fs::File::open(path)?;
    let soundfont = SoundFont::new(&mut file).map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(Arc::new(soundfont))
}

/// Draws the screen at `--at` into a BMP, with no sound, and returns.
fn screenshot(canvas: &mut sdl3::render::WindowCanvas, args: &Args, out: &Path) -> Result<()> {
    let path = args.song.as_deref().context("--screenshot needs a song")?;
    let song = Song::load(path).with_context(|| format!("reading {}", path.display()))?;
    let screen = Screen::for_song(&song);
    let overlay = Overlay {
        title: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        status: format!(
            "{} / {}",
            clock_time(args.at_us),
            clock_time(song.duration_us)
        ),
        message: Vec::new(),
        help: HELP.into(),
    };
    screen
        .draw(canvas, Some(&song), args.at_us, &overlay)
        .context("drawing")?;
    let surface = canvas.read_pixels(None).context("reading the frame")?;
    surface
        .save_bmp(out)
        .with_context(|| format!("writing {}", out.display()))?;
    tracing::info!(file = %out.display(), "screenshot written");
    Ok(())
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with_writer(std::io::stderr)
        .init();
    let args = parse_args()?;

    let sdl = sdl3::init().context("starting SDL")?;
    let video = sdl.video().context("starting SDL video")?;
    sdl3::hint::set("SDL_RENDER_VSYNC", "1");
    let window = video
        .window("PianoMachine", 1280, 720)
        .resizable()
        .high_pixel_density()
        .build()
        .context("opening the window")?;
    let mut canvas = window.into_canvas();
    let mut events = sdl.event_pump().context("SDL events")?;

    if let Some(out) = &args.screenshot {
        return screenshot(&mut canvas, &args, out);
    }

    let mut app = App {
        audio: None,
        song: None,
        song_number: 0,
        title: String::new(),
        screen: Screen::default(),
        clock: Clock::default(),
        problems: Vec::new(),
    };

    match AudioOutput::open() {
        Ok(audio) => app.audio = Some(audio),
        Err(e) => {
            tracing::error!("no audio: {e}");
            app.problems.push(format!("No sound: {e}"));
        }
    }
    match &args.soundfont {
        None => app
            .problems
            .push("No SoundFont: pass --soundfont BANK.sf2 or set PM_SOUNDFONT".into()),
        Some(path) => match load_soundfont(path) {
            Ok(soundfont) => {
                if let Some(audio) = &mut app.audio
                    && let Err(e) = audio.set_soundfont(&soundfont)
                {
                    app.problems.push(format!("SoundFont refused: {e}"));
                }
            }
            Err(e) => {
                tracing::error!(path = %path.display(), "SoundFont: {e}");
                app.problems
                    .push(format!("Cannot load SoundFont {}: {e}", path.display()));
            }
        },
    }
    if let Some(song) = &args.song {
        app.load(song);
        if args.play && app.song.is_some() {
            app.send(Command::Play);
        }
    }

    let mut audio_failure_shown = false;
    'running: loop {
        for event in events.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                Event::KeyDown {
                    keycode: Some(key), ..
                } if app.song.is_some() => {
                    let (now, playing) = app.position();
                    match key {
                        Keycode::Space => {
                            app.send(if playing {
                                Command::Pause
                            } else {
                                Command::Play
                            });
                        }
                        Keycode::Left => app.send(Command::Seek(now.saturating_sub(SEEK_STEP_US))),
                        Keycode::Right => app.send(Command::Seek(now + SEEK_STEP_US)),
                        Keycode::Home => app.send(Command::Seek(0)),
                        _ => {}
                    }
                }
                Event::DropFile { filename, .. } => app.load(Path::new(&filename)),
                _ => {}
            }
        }

        if let Some(audio) = &mut app.audio {
            audio.collect_retired();
            if audio.failed() && !audio_failure_shown {
                audio_failure_shown = true;
                app.problems
                    .push("The audio device stopped; restart to play again".into());
            }
        }

        let overlay = app.overlay();
        let (now, _) = app.position();
        app.screen
            .draw(&mut canvas, app.song.as_deref(), now, &overlay)
            .context("drawing")?;
        if !canvas.present() {
            // Without vsync, keep the loop from spinning.
            std::thread::sleep(Duration::from_millis(8));
        }
    }
    Ok(())
}
