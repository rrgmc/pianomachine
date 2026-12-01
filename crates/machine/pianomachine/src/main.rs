//! PianoMachine: plays a MIDI or KAR file as falling notes over a keyboard.
//!
//! ```text
//! pianomachine [--soundfont BANK.sf2] [--play] [--part N,N] [--mute N,N] [SONG.mid]
//! pianomachine --screenshot OUT.bmp [--at SECONDS] [--part N,N] [--mute N,N] SONG.mid
//! ```
//!
//! The SoundFont comes from `--soundfont`, else from the `PM_SOUNDFONT` environment variable. A
//! song can also be dropped onto the window. `--play` starts it at once. `--screenshot` draws the
//! screen at one moment of the song into a BMP and exits, with no sound.
//!
//! A song opened on its own gets one part per channel. Each part has two switches: **play** (the
//! player plays it, so its notes are drawn) and **mute** (it is silent). A number key, or a click
//! on the part's name or Play box, toggles play; Shift with the number, or a click on the Mute
//! box, toggles mute. `--part` and `--mute` set them by part number, from 1, at the start.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use pm_audio::{AudioOutput, Command};
use pm_display::{Overlay, PanelHit, PartLine, Screen, Shown};
use pm_song::{Parts, Song};
use rustysynth::SoundFont;
use sdl3::event::Event;
use sdl3::keyboard::{Keycode, Mod};
use sdl3::mouse::MouseButton;

/// How far the arrow keys move.
const SEEK_STEP_US: u64 = 5_000_000;

const HELP: &str = "Space play/pause  Left/Right 5s  Home start  1-9 play a part  Shift+1-9 mute \
                    it  0 play none  Shift+0 unmute all  Tab parts list  Esc quit";

const USAGE: &str = "usage: pianomachine [--soundfont BANK.sf2] [--play] [--part N,N] [--mute N,N] \
                     [SONG.mid]\n       \
                     pianomachine --screenshot OUT.bmp [--at SECONDS] [--part N,N] [--mute N,N] \
                     SONG.mid";

struct Args {
    soundfont: Option<PathBuf>,
    song: Option<PathBuf>,
    play: bool,
    screenshot: Option<PathBuf>,
    at_us: u64,
    /// Parts the player plays at the start, numbered from 0.
    part: Vec<usize>,
    /// Parts muted at the start, numbered from 0.
    mute: Vec<usize>,
}

/// Part numbers from a `--part` or `--mute` list such as `1,3`, numbered from 0.
fn part_numbers(option: &str, list: Option<std::ffi::OsString>) -> Result<Vec<usize>> {
    let list = list.with_context(|| format!("{option} needs part numbers"))?;
    list.to_string_lossy()
        .split(',')
        .filter(|n| !n.is_empty())
        .map(|n| {
            n.trim()
                .parse::<usize>()
                .ok()
                .filter(|n| *n >= 1)
                .map(|n| n - 1)
                .with_context(|| format!("{option}: {n} is not a part number"))
        })
        .collect()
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
        part: Vec::new(),
        mute: Vec::new(),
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
            Some("--part") => args.part = part_numbers("--part", it.next())?,
            Some("--mute") => args.mute = part_numbers("--mute", it.next())?,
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

/// A song ready to play: its notes, its parts, and each part's switches.
struct Loaded {
    song: Arc<Song>,
    parts: Arc<Parts>,
    /// Whether the player plays each part, by part number: its notes are drawn.
    played: Vec<bool>,
    /// Whether each part is silent, by part number. The UI's copy; the audio thread reads
    /// [`pm_audio::Shared::mutes`].
    muted: Vec<bool>,
}

impl Loaded {
    fn new(song: Song) -> Self {
        let parts = Parts::automatic(&song);
        let count = parts.parts.len();
        Self {
            song: Arc::new(song),
            parts: Arc::new(parts),
            played: vec![false; count],
            muted: vec![false; count],
        }
    }

    fn shown(&self) -> Shown<'_> {
        Shown {
            song: &self.song,
            parts: &self.parts,
            played: &self.played,
        }
    }

    fn part_lines(&self) -> Vec<PartLine> {
        self.parts
            .parts
            .iter()
            .enumerate()
            .map(|(i, part)| PartLine {
                name: part.name.clone(),
                key: char::from_digit(i as u32 + 1, 10).filter(|_| i < 9),
                played: self.played[i],
                muted: self.muted[i],
            })
            .collect()
    }
}

struct App {
    audio: Option<AudioOutput>,
    loaded: Option<Loaded>,
    song_number: u64,
    title: String,
    screen: Screen,
    clock: Clock,
    show_parts: bool,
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
                let loaded = Loaded::new(song);
                tracing::info!(
                    file = %path.display(),
                    notes = loaded.song.notes.len(),
                    parts = loaded.parts.parts.len(),
                    seconds = loaded.song.duration_us / 1_000_000,
                    discarded = loaded.song.discarded_events,
                    "song loaded"
                );
                self.song_number += 1;
                self.screen = Screen::for_song(&loaded.song, &loaded.parts);
                if let Some(audio) = &mut self.audio {
                    audio.shared().mutes.clear();
                    audio.send(Command::Load(
                        Arc::clone(&loaded.song),
                        Arc::clone(&loaded.parts),
                        self.song_number,
                    ));
                }
                self.loaded = Some(loaded);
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

    /// Whether the player plays `part`: its notes are drawn. It still sounds unless muted.
    fn set_played(&mut self, part: usize, played: bool) {
        if let Some(slot) = self.loaded.as_mut().and_then(|l| l.played.get_mut(part)) {
            *slot = played;
        }
    }

    fn toggle_played(&mut self, part: usize) {
        let played = self
            .loaded
            .as_ref()
            .and_then(|l| l.played.get(part).copied());
        if let Some(played) = played {
            self.set_played(part, !played);
        }
    }

    fn play_none(&mut self) {
        if let Some(loaded) = &mut self.loaded {
            loaded.played.fill(false);
        }
    }

    /// Mutes or unmutes `part`.
    fn set_muted(&mut self, part: usize, muted: bool) {
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        let Some(slot) = loaded.muted.get_mut(part) else {
            return;
        };
        *slot = muted;
        if let Some(audio) = &self.audio {
            // Part numbers fit in a byte: `Parts` holds at most `MAX_PARTS`.
            audio.shared().mutes.set(part as u8, muted);
        }
    }

    fn toggle_muted(&mut self, part: usize) {
        let muted = self
            .loaded
            .as_ref()
            .and_then(|l| l.muted.get(part).copied());
        if let Some(muted) = muted {
            self.set_muted(part, !muted);
        }
    }

    fn unmute_all(&mut self) {
        let count = self.loaded.as_ref().map_or(0, |l| l.muted.len());
        for part in 0..count {
            self.set_muted(part, false);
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
        let status = match &self.loaded {
            Some(loaded) => {
                if !playing && now == 0 && message.is_empty() {
                    message.push("Press Space to play".into());
                }
                format!(
                    "{}{} / {}",
                    if playing { "" } else { "Paused  " },
                    clock_time(now),
                    clock_time(loaded.song.duration_us)
                )
            }
            None => {
                if message.is_empty() {
                    message.push("Drop a MIDI or KAR file here".into());
                }
                String::new()
            }
        };
        let parts = match &self.loaded {
            Some(loaded) if self.show_parts => loaded.part_lines(),
            _ => Vec::new(),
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
            parts,
        }
    }
}

/// The part a number key stands for: 1 is the first part.
fn part_key(key: Keycode) -> Option<usize> {
    let n = match key {
        Keycode::_1 | Keycode::Kp1 => 1,
        Keycode::_2 | Keycode::Kp2 => 2,
        Keycode::_3 | Keycode::Kp3 => 3,
        Keycode::_4 | Keycode::Kp4 => 4,
        Keycode::_5 | Keycode::Kp5 => 5,
        Keycode::_6 | Keycode::Kp6 => 6,
        Keycode::_7 | Keycode::Kp7 => 7,
        Keycode::_8 | Keycode::Kp8 => 8,
        Keycode::_9 | Keycode::Kp9 => 9,
        _ => return None,
    };
    Some(n - 1)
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
    let mut loaded = Loaded::new(song);
    for &part in &args.part {
        if let Some(slot) = loaded.played.get_mut(part) {
            *slot = true;
        }
    }
    for &part in &args.mute {
        if let Some(slot) = loaded.muted.get_mut(part) {
            *slot = true;
        }
    }
    let screen = Screen::for_song(&loaded.song, &loaded.parts);
    let overlay = Overlay {
        title: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        status: format!(
            "{} / {}",
            clock_time(args.at_us),
            clock_time(loaded.song.duration_us)
        ),
        message: Vec::new(),
        help: HELP.into(),
        parts: loaded.part_lines(),
    };
    screen
        .draw(canvas, Some(loaded.shown()), args.at_us, &overlay)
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
        loaded: None,
        song_number: 0,
        title: String::new(),
        screen: Screen::default(),
        clock: Clock::default(),
        show_parts: true,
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
        for &part in &args.part {
            app.set_played(part, true);
        }
        for &part in &args.mute {
            app.set_muted(part, true);
        }
        if args.play && app.loaded.is_some() {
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
                    keycode: Some(key),
                    keymod,
                    ..
                } if app.loaded.is_some() => {
                    let shift = keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD);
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
                        Keycode::_0 | Keycode::Kp0 if shift => app.unmute_all(),
                        Keycode::_0 | Keycode::Kp0 => app.play_none(),
                        Keycode::Tab => app.show_parts = !app.show_parts,
                        key => match part_key(key) {
                            Some(part) if shift => app.toggle_muted(part),
                            Some(part) => app.toggle_played(part),
                            None => {}
                        },
                    }
                }
                Event::MouseButtonDown {
                    mouse_btn: MouseButton::Left,
                    x,
                    y,
                    ..
                } => {
                    // Mouse positions are in window points; the screen lays out in pixels.
                    let (points_w, _) = canvas.window().size();
                    let (pixels_w, _) = canvas.output_size().unwrap_or((points_w, 0));
                    let scale = pixels_w as f32 / points_w.max(1) as f32;
                    let overlay = app.overlay();
                    match app
                        .screen
                        .panel_hit(pixels_w as f32, &overlay, x * scale, y * scale)
                    {
                        Some(PanelHit::Play(part)) => app.toggle_played(part),
                        Some(PanelHit::Mute(part)) => app.toggle_muted(part),
                        None => {}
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
            .draw(
                &mut canvas,
                app.loaded.as_ref().map(Loaded::shown),
                now,
                &overlay,
            )
            .context("drawing")?;
        if !canvas.present() {
            // Without vsync, keep the loop from spinning.
            std::thread::sleep(Duration::from_millis(8));
        }
    }
    Ok(())
}
