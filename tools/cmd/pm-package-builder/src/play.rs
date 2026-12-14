//! Test play: a thread that owns the audio output and plays the song being edited.
//!
//! A `cpal` stream may not be moved between threads, so the output is opened on a thread of its own
//! and driven over a channel; the server reads the position and whether it plays from atomics the
//! thread keeps up to date. With no SoundFont set, or one that does not load, the bundled
//! GeneralUser GS plays and [`Player::notice`] says why. **Audio is optional**: with no device,
//! [`Player`] says why and every request to it is refused with that reason, while the rest of the
//! Builder works.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use pm_audio::{AudioOutput, Command};
use pm_pkg::LoadedSong;
use pm_song::{NO_PART, Part, Parts, Song};
use rustysynth::SoundFont;

/// How often the thread copies the position for the server, and drops what the player retired.
const TICK: Duration = Duration::from_millis(30);

/// What the server asks of the audio thread.
enum Order {
    /// Play this song from now on; keep the position and the playing state when `keep` is set.
    Load {
        song: Arc<Song>,
        parts: Arc<Parts>,
        keep: bool,
    },
    Play,
    Pause,
    Seek(u64),
    /// Which parts are muted, by position.
    Mutes(Vec<bool>),
}

/// What the page is told about playing.
#[derive(Debug, Default)]
pub struct Status {
    /// Microseconds from the start of the loaded song.
    pub position_us: AtomicU64,
    /// Whether it plays.
    pub playing: AtomicBool,
}

/// The audio thread, or why there is none.
pub struct Player {
    orders: Option<Sender<Order>>,
    status: Arc<Status>,
    /// Why there is no sound, when there is none.
    problem: Option<String>,
    /// Why the bundled bank plays rather than one set, when it does.
    notice: Option<String>,
}

impl Player {
    /// A player that cannot play, for `reason`.
    pub fn none(reason: impl Into<String>) -> Self {
        Self {
            orders: None,
            status: Arc::default(),
            problem: Some(reason.into()),
            notice: None,
        }
    }

    /// Opens the default output device on a thread of its own with the SoundFont at `soundfont`,
    /// else the bundled one. Never fails: what went wrong is kept as [`Player::problem`], and why
    /// the bundled bank plays as [`Player::notice`].
    pub fn start(soundfont: Option<PathBuf>) -> Self {
        let status = Arc::new(Status::default());
        let (orders, receive) = std::sync::mpsc::channel();
        let (opened, wait) = std::sync::mpsc::channel();
        let thread_status = Arc::clone(&status);
        let spawned = std::thread::Builder::new()
            .name("audio".to_owned())
            .spawn(move || {
                let mut output = match open(soundfont.as_deref()) {
                    Ok((output, notice)) => {
                        let _ = opened.send(Ok(notice));
                        output
                    }
                    Err(why) => {
                        let _ = opened.send(Err(why));
                        return;
                    }
                };
                serve(&mut output, &receive, &thread_status);
            });
        let opened = match spawned {
            Err(e) => Err(format!("No sound: cannot start the audio thread: {e}")),
            Ok(_) => wait
                .recv()
                .unwrap_or_else(|_| Err("No sound: the audio thread stopped".to_owned())),
        };
        let (problem, notice) = match opened {
            Ok(notice) => (None, notice),
            Err(problem) => {
                tracing::error!("{problem}");
                (Some(problem), None)
            }
        };
        Self {
            orders: problem.is_none().then_some(orders),
            status,
            problem,
            notice,
        }
    }

    /// Why the bundled bank plays rather than one set, when it does.
    pub fn notice(&self) -> Option<&str> {
        self.notice.as_deref()
    }

    /// Why there is no sound, when there is none.
    pub fn problem(&self) -> Option<&str> {
        self.problem.as_deref()
    }

    /// The position, in microseconds, and whether it plays.
    pub fn status(&self) -> (u64, bool) {
        (
            self.status.position_us.load(Ordering::Acquire),
            self.status.playing.load(Ordering::Acquire),
        )
    }

    /// Loads a song prepared as a package plays it, with an extra last part for the notes in no
    /// part so they can be muted too. With `keep`, the position and the playing state carry over.
    pub fn load(&self, loaded: LoadedSong, keep: bool) -> Result<(), String> {
        let LoadedSong { song, parts } = loaded;
        let parts = with_unassigned(&song, parts);
        self.send(Order::Load {
            song: Arc::new(song),
            parts: Arc::new(parts),
            keep,
        })
    }

    /// Starts or resumes.
    pub fn play(&self) -> Result<(), String> {
        self.send(Order::Play)
    }

    /// Pauses.
    pub fn pause(&self) -> Result<(), String> {
        self.send(Order::Pause)
    }

    /// Jumps to `us` microseconds.
    pub fn seek(&self, us: u64) -> Result<(), String> {
        self.send(Order::Seek(us))
    }

    /// Mutes the parts set in `muted`, by position; the last is the notes in no part.
    pub fn mutes(&self, muted: Vec<bool>) -> Result<(), String> {
        self.send(Order::Mutes(muted))
    }

    fn send(&self, order: Order) -> Result<(), String> {
        let Some(orders) = &self.orders else {
            return Err(self.problem.clone().unwrap_or_default());
        };
        orders
            .send(order)
            .map_err(|_| "No sound: the audio thread stopped".to_owned())
    }
}

/// The song's parts plus one more, last, holding every note no part selects.
fn with_unassigned(song: &Song, mut parts: Parts) -> Parts {
    let extra = u8::try_from(parts.parts.len()).unwrap_or(NO_PART - 1);
    for (event, part) in song.events.iter().zip(parts.event_part.iter_mut()) {
        if *part == NO_PART && (event.is_note_on() || event.is_note_off()) {
            *part = extra;
        }
    }
    for part in &mut parts.note_part {
        if *part == NO_PART {
            *part = extra;
        }
    }
    parts.parts.push(Part {
        name: "Unassigned notes".to_owned(),
        program: None,
        selectors: Vec::new(),
    });
    parts
}

/// Opens the output with the SoundFont at `path`, else the bundled one, and says why when it is the
/// bundled one.
fn open(path: Option<&Path>) -> Result<(AudioOutput, Option<String>), String> {
    let (soundfont, notice) = choose_soundfont(path)?;
    let mut output = AudioOutput::open().map_err(|e| format!("No sound: {e}"))?;
    output
        .set_soundfont(&soundfont)
        .map_err(|e| format!("SoundFont refused: {e}"))?;
    tracing::info!("audio ready");
    Ok((output, notice))
}

/// The bank set, else the bundled one with why it plays instead.
fn choose_soundfont(path: Option<&Path>) -> Result<(Arc<SoundFont>, Option<String>), String> {
    let reason = match path {
        None => "No SoundFont set".to_owned(),
        Some(path) => match std::fs::File::open(path)
            .map_err(|e| e.to_string())
            .and_then(|mut file| SoundFont::new(&mut file).map_err(|e| e.to_string()))
        {
            Ok(soundfont) => {
                tracing::info!(soundfont = %path.display(), "SoundFont loaded");
                return Ok((Arc::new(soundfont), None));
            }
            Err(e) => format!("Cannot load SoundFont {}: {e}", path.display()),
        },
    };
    let soundfont = pm_bank::load()
        .map_err(|e| format!("{reason}. The bundled {} did not load: {e}", pm_bank::NAME))?;
    let notice = format!(
        "{reason}. Test play uses the bundled {}; Colombo is recommended: pass --soundfont \
         BANK.sf2 or set PM_SOUNDFONT",
        pm_bank::NAME
    );
    tracing::warn!("{notice}");
    Ok((soundfont, Some(notice)))
}

/// The audio thread's loop: carries out orders and reports the position until the server goes.
fn serve(output: &mut AudioOutput, orders: &Receiver<Order>, status: &Status) {
    let mut number = 0u64;
    let mut mutes: Vec<bool> = Vec::new();
    loop {
        match orders.recv_timeout(TICK) {
            Ok(Order::Load { song, parts, keep }) => {
                let position = status.position_us.load(Ordering::Acquire);
                let playing = status.playing.load(Ordering::Acquire);
                number += 1;
                let shared = output.shared();
                shared.mutes.clear();
                mutes.resize(parts.parts.len(), false);
                for (i, &muted) in mutes.iter().enumerate() {
                    shared.mutes.set(i as u8, muted);
                }
                output.send(Command::Load(song, parts, number));
                if keep {
                    output.send(Command::Seek(position));
                    if playing {
                        output.send(Command::Play);
                    }
                } else {
                    status.position_us.store(0, Ordering::Release);
                    status.playing.store(false, Ordering::Release);
                }
            }
            Ok(Order::Play) => {
                output.send(Command::Play);
            }
            Ok(Order::Pause) => {
                output.send(Command::Pause);
            }
            Ok(Order::Seek(us)) => {
                output.send(Command::Seek(us));
            }
            Ok(Order::Mutes(muted)) => {
                for (i, &m) in muted.iter().enumerate() {
                    output.shared().mutes.set(i as u8, m);
                }
                mutes = muted;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        output.collect_retired();
        // Until the player takes the song last loaded, what it reports is the previous one's, and
        // the last report stands.
        let shared = output.shared();
        if shared.song.load(Ordering::Acquire) == number {
            let position = shared.position_us.load(Ordering::Acquire);
            status.position_us.store(position, Ordering::Release);
            let playing = shared.playing.load(Ordering::Acquire);
            status.playing.store(playing, Ordering::Release);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pm_song::{Event, Note, Selector};

    #[test]
    fn without_a_bank_test_play_uses_the_bundled_one_and_says_why() {
        let (_, notice) = choose_soundfont(None).expect("the bundled bank");
        let notice = notice.expect("a notice");
        assert!(notice.starts_with("No SoundFont set. Test play uses the bundled GeneralUser GS"));
        assert!(notice.contains("Colombo") && notice.contains("PM_SOUNDFONT"));

        let missing = Path::new("no-such-bank.sf2");
        let (_, notice) = choose_soundfont(Some(missing)).expect("the bundled bank");
        let notice = notice.expect("a notice");
        assert!(notice.starts_with("Cannot load SoundFont no-such-bank.sf2: "));
    }

    #[test]
    fn notes_in_no_part_get_a_last_part_of_their_own() {
        let on = |channel, time_us| Event {
            time_us,
            channel,
            command: 0x90,
            data1: 60,
            data2: 100,
            track: 0,
        };
        let off = |channel, time_us| Event {
            command: 0x80,
            data2: 0,
            ..on(channel, time_us)
        };
        let program = Event {
            command: 0xC0,
            data1: 5,
            data2: 0,
            ..on(1, 0)
        };
        let note = |channel| Note {
            start_us: 0,
            end_us: 10,
            key: 60,
            velocity: 100,
            channel,
            track: 0,
            drums: channel == pm_song::DRUM_CHANNEL,
            bend: pm_song::Bend::NONE,
        };
        let song = Song {
            events: vec![program, on(0, 0), on(1, 0), off(0, 10), off(1, 10)],
            notes: vec![note(0), note(1)],
            duration_us: 10,
            longest_note_us: 10,
            discarded_events: 0,
            ..Song::default()
        };
        let part = Part {
            name: "Zero".to_owned(),
            program: Some(0),
            selectors: vec![Selector::channel(0)],
        };
        let parts = with_unassigned(&song, Parts::new(&song, vec![part]));
        assert_eq!(parts.parts.len(), 2);
        assert_eq!(parts.parts[1].name, "Unassigned notes");
        assert_eq!(parts.event_part, [NO_PART, 0, 1, 0, 1]);
        assert_eq!(parts.note_part, [0, 1]);
    }
}
