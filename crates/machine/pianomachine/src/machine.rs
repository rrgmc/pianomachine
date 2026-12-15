//! The app as the API sees it: [`Machine`] implements `pm_api::Controller`, as KaraokeMachine's
//! machine implements `km_api::Controller`.
//!
//! The API's requests arrive on its own threads, and the window, the screen and the player belong
//! to the main loop. So a request does what it can where it is (a song sent is parsed and prepared
//! there, so a bad file is refused in the reply) and hands the rest to the main loop as an
//! [`Order`], which [`App::take_orders`] reads once a frame: what the app does for a request it
//! does on its own frame, by the same code a key or a click runs, and the reply waits for it.
//!
//! What the app shows goes the other way: [`App::publish_live`] gives the API's
//! [`pm_api::Live`] a [`pm_api::Snapshot`] from the main loop, and the API tells its clients what
//! changed. The panels in it are described by the code that draws them
//! ([`SidePanelLayout::describe`]), and a command sets a control by pressing what its row would
//! press ([`App::set_control`]), so the API, the screen and a click cannot disagree. The Stage,
//! the lanes and the parts are [`stage`]'s, described from the Lanes panel's own lists and
//! changed by the clicks Arrange and the panels run.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use pm_api::dto::{
    ControlDto, ControlValue, FolderCommand, FolderDto, GroupDto, LanguageDto, LibraryDto, MidiDto,
    NowPlayingDto, NumberDto, OptionDto, PackageDto, PanelDto, RowDto, SectionDto, SongDto,
    SongFilterDto, SongPageDto, SongRowDto, SongSearch, StageCommand, StageDto, TransportCommand,
    TransportDto, ViewCommand,
};
use pm_api::{ControlError, Controller, FileOut, Snapshot};
use pm_display::{
    ControlHit, DescribedControl, PanelDescription, PanelId, SideHit, SidePanelLayout, SongFilter,
};
use pm_machine_core::practice::{
    CLICK_VOLUME_STEP, SPEED_MAX, SPEED_MIN, SPEED_STEP, TRANSPOSE_MAX,
};
use pm_pkg::{LoadedSong, Playable, SongEntry};

use pm_machine_core::browser;
use pm_machine_core::settings;
use pm_machine_core::song_language;
use pm_machine_core::words::{self, say, say_with};

use crate::App;
use crate::views;

mod stage;

/// What the API asks the main loop to do.
pub enum Order {
    /// Show this song, with its parts, and play it from the start.
    Play {
        /// The song, prepared as its package would prepare it.
        loaded: Box<LoadedSong>,
        /// The MIDI file it was prepared from, to prepare it again by channel.
        midi: Arc<[u8]>,
        /// Its entry, likewise.
        entry: Arc<SongEntry>,
        /// The title to show, with the artist when there is one.
        title: String,
        /// Told once the song is shown and what changed published, which the reply waits for.
        done: std::sync::mpsc::SyncSender<()>,
    },
    /// Run this on the main loop, with the app: a request's work, which answers through a
    /// channel of its own.
    Run(Box<dyn FnOnce(&mut App) + Send>),
}

/// The panels the API describes as rows and sets by their controls. Lanes and Parts are the
/// Stage's ([`App::stage_dto`]): a card a lane and a row a part, each set by its own route.
pub const DESCRIBED: [PanelId; 3] = [PanelId::Practice, PanelId::View, PanelId::Settings];

/// How long the MIDI ports read for the API's Settings panel are kept before they are read
/// again: the panel is described ten times a second, and a device plugged in shows soon enough.
#[cfg(feature = "midi")]
pub(crate) const PORTS_EVERY: Duration = Duration::from_secs(2);

/// How long a request waits for the main loop: long enough to read a large package, short
/// enough that a window gone still answers.
const WAIT: Duration = Duration::from_secs(20);

/// How long a transport command's reply waits for the player to take it: the player runs on
/// its own thread, and takes a command at its next buffer.
const SETTLE: Duration = Duration::from_secs(2);

/// How far from where a seek or a restart asked for the song may be and count as there: the
/// distance the API's clients let the position stray before they are told (`pm_api::live::JUMP`).
const SETTLED_US: u64 = 400_000;

/// How often what the app shows is published while nothing happens: the position, mostly,
/// which the API tells at most once a second anyway.
const PUBLISH_EVERY: Duration = Duration::from_millis(100);

/// The app, for the API: the way to its main loop.
pub struct Machine {
    orders: Mutex<Sender<Order>>,
    /// Where files sent wait while they arrive.
    upload_dir: PathBuf,
}

impl Machine {
    /// The machine, and the end of the channel the main loop reads its orders from.
    pub fn new() -> (Self, Receiver<Order>) {
        let (orders, receive) = std::sync::mpsc::channel();
        (
            Self {
                orders: Mutex::new(orders),
                upload_dir: std::env::temp_dir()
                    .join(format!("pianomachine-received-{}", std::process::id())),
            },
            receive,
        )
    }

    fn send(&self, order: Order) -> Result<(), ControlError> {
        self.orders
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .send(order)
            .map_err(|_| closing())
    }

    /// Runs `work` on the main loop, with the app, and answers what it answered **once what
    /// changed is published**, so the version the reply carries (`pm_api::VERSION_HEADER`) is
    /// one the change is in by.
    fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut App) -> T + Send + 'static,
    ) -> Result<T, ControlError> {
        let (reply, answer) = std::sync::mpsc::sync_channel(1);
        self.send(Order::Run(Box::new(move |app| {
            let done = work(app);
            app.publish_live(true);
            let _gone = reply.send(done);
        })))?;
        answer.recv_timeout(WAIT).map_err(waited)
    }
}

/// What a request that waited for the main loop in vain answers.
fn waited(error: std::sync::mpsc::RecvTimeoutError) -> ControlError {
    match error {
        std::sync::mpsc::RecvTimeoutError::Timeout => {
            ControlError::Unavailable("PianoMachine did not answer in time".to_owned())
        }
        std::sync::mpsc::RecvTimeoutError::Disconnected => closing(),
    }
}

fn closing() -> ControlError {
    ControlError::Unavailable("PianoMachine is closing".to_owned())
}

/// The title the song's screen shows: `Title  ·  Artist`, as the browser opens one.
pub fn shown_title(title: &str, artist: Option<&str>) -> String {
    match artist {
        Some(artist) if !artist.trim().is_empty() => format!("{title}  ·  {artist}"),
        _ => title.to_owned(),
    }
}

impl Controller for Machine {
    fn play_upload(&self, midi: Vec<u8>, entry: SongEntry) -> Result<NowPlayingDto, ControlError> {
        if entry.parts.is_empty() {
            return Err(ControlError::Rejected(format!(
                "{} has no parts to play",
                entry.title
            )));
        }
        let loaded = pm_pkg::prepare(&midi, &entry)
            .map_err(|e| ControlError::Rejected(format!("cannot play {}: {e}", entry.title)))?;
        let now = NowPlayingDto {
            title: entry.title.clone(),
            artist: entry.artist.clone(),
            parts: loaded.parts.parts.len(),
        };
        let title = shown_title(&entry.title, entry.artist.as_deref());
        let (done, shown) = std::sync::mpsc::sync_channel(1);
        self.send(Order::Play {
            loaded: Box::new(loaded),
            midi: midi.into(),
            entry: Arc::new(entry),
            title,
            done,
        })?;
        shown.recv_timeout(WAIT).map_err(waited)?;
        Ok(now)
    }

    fn packages(&self) -> Result<Vec<PackageDto>, ControlError> {
        self.run(|app| {
            let catalog = &app.songs.catalog;
            (catalog.packages.iter().enumerate())
                .map(|(at, package)| PackageDto {
                    name: package.manifest.package.name.clone(),
                    version: if package.folder {
                        String::new()
                    } else {
                        package.manifest.package.version.clone()
                    },
                    songs: catalog.songs.iter().filter(|s| s.package == at).count(),
                    folder: package.folder,
                })
                .collect()
        })
    }

    fn folders(&self) -> Result<Vec<FolderDto>, ControlError> {
        self.run(|app| {
            (app.songs.favorite_folders().iter().enumerate())
                .map(|(index, folder)| FolderDto {
                    index,
                    name: folder.shown_name(),
                    songs: folder.songs.len(),
                })
                .collect()
        })
    }

    fn upload_dir(&self) -> PathBuf {
        self.upload_dir.clone()
    }

    fn add_file(&self, path: &Path, name: &str) -> Result<String, ControlError> {
        let (path, name) = (path.to_owned(), name.to_owned());
        self.run(move |app| app.add_file(&path, &name))?
            .map_err(ControlError::Rejected)
    }

    fn favorites(&self) -> Result<FileOut, ControlError> {
        let (name, json) = self.run(|app| app.songs.favorites_file())?;
        Ok(FileOut {
            name,
            bytes: json.into_bytes(),
        })
    }

    fn add_favorites(
        &self,
        text: &str,
        name: &str,
        into: Option<usize>,
    ) -> Result<String, ControlError> {
        let (text, name) = (text.to_owned(), name.to_owned());
        self.run(move |app| {
            let said = app.songs.import_favorites_text(&text, &name, into);
            app.heed();
            said
        })?
        .map_err(ControlError::Rejected)
    }

    fn song_views(&self) -> Result<FileOut, ControlError> {
        self.run(|app| {
            app.loaded.as_ref().ok_or(ControlError::NoSong)?;
            let mut views = app.song_views.clone();
            views.title.clone_from(&app.title);
            let json = serde_json::to_string_pretty(&views)
                .map_err(|e| ControlError::Unavailable(e.to_string()))?;
            Ok(FileOut {
                name: format!("{} views.json", app.title),
                bytes: json.into_bytes(),
            })
        })?
    }

    fn add_song_views(&self, text: &str) -> Result<String, ControlError> {
        let text = text.to_owned();
        self.run(move |app| {
            let loaded = app.loaded.as_ref().ok_or(ControlError::NoSong)?;
            // A song whose bytes are not known keeps no views.
            let Some(song) = loaded.hash.clone() else {
                return Err(ControlError::Rejected(say("views-none-kept")));
            };
            app.take_views(&song, &text).map_err(ControlError::Rejected)
        })?
    }

    fn set_control(
        &self,
        panel: &str,
        control: &str,
        value: Option<ControlValue>,
    ) -> Result<PanelDto, ControlError> {
        let id = PanelId::from_key(panel)
            .filter(|id| DESCRIBED.contains(id))
            .ok_or_else(|| ControlError::Unknown(format!("there is no panel `{panel}`")))?;
        let control = control.to_owned();
        self.run(move |app| app.set_control(id, &control, value))?
    }

    /// The command, then the reply waits (at most [`SETTLE`]) until what the app shows has
    /// it: the player takes it on its own thread, a buffer later, and the reply's version is to
    /// be one the change is in by.
    fn transport(&self, command: TransportCommand) -> Result<(), ControlError> {
        self.run(move |app| app.transport(command))??;
        let until = Instant::now() + SETTLE;
        while !self.run(move |app| app.transport_settled(command))? {
            if Instant::now() >= until {
                return Err(ControlError::Unavailable(
                    "the player did not take it in time".to_owned(),
                ));
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        Ok(())
    }

    fn songs(&self, search: SongSearch) -> Result<SongPageDto, ControlError> {
        self.run(move |app| app.song_page(&search))
    }

    fn languages(&self) -> Result<Vec<LanguageDto>, ControlError> {
        self.run(|app| {
            (app.songs.catalog.languages().into_iter())
                .map(|(tag, songs)| LanguageDto {
                    name: song_language::language_name(&tag),
                    tag,
                    songs,
                })
                .collect()
        })
    }

    fn open_song(&self, key: &str) -> Result<NowPlayingDto, ControlError> {
        let key = key.to_owned();
        self.run(move |app| {
            let index = (app.songs.catalog.songs.iter())
                .position(|s| s.key == key)
                .ok_or_else(|| ControlError::Unknown(format!("there is no song `{key}`")))?;
            app.open_listed(index).map_err(ControlError::Rejected)?;
            let song = &app.songs.catalog.songs[index];
            Ok(NowPlayingDto {
                title: song.title.clone(),
                artist: song.artist.clone(),
                parts: app.loaded.as_ref().map_or(0, |l| l.parts.parts.len()),
            })
        })?
    }

    fn browse(&self, browsing: bool) -> Result<(), ControlError> {
        self.run(move |app| app.browse(browsing))?
    }

    fn favorites_folder(&self, command: FolderCommand) -> Result<String, ControlError> {
        self.run(move |app| {
            let said = app.favorites_folder(command);
            app.heed();
            said
        })?
    }

    fn song_view(&self, command: ViewCommand) -> Result<String, ControlError> {
        self.run(move |app| app.song_view(command))?
    }

    fn stage(&self, command: StageCommand) -> Result<StageDto, ControlError> {
        self.run(move |app| app.stage_command(command))?
    }
}

impl App {
    /// A package, or a MIDI or KAR file, sent through the API: opened as one dropped on the
    /// window is, a package added to the song list and a song file shown. Returns what it said,
    /// or why it could not.
    fn add_file(&mut self, path: &Path, name: &str) -> Result<String, String> {
        if let Some(why) = crate::opened::refusal(path) {
            return Err(why);
        }
        if crate::opened::is_package(path) {
            let said = self.songs.add_package(path, &self.settings);
            self.heed();
            return said;
        }
        let shown = self.song_number;
        self.load(path);
        if self.song_number == shown {
            return Err(self.song_problem.clone().unwrap_or_default());
        }
        Ok(words::say_with("api-song-opened", &[("file", name.into())]))
    }

    /// Sets control `control` of panel `id` to `value`, by pressing what its row would press, and
    /// answers the panel as it is then.
    ///
    /// Only a control the panel shows now can be set, so the API can do nothing a click could
    /// not: with no song open, the Practice panel says so and has no control to set.
    fn set_control(
        &mut self,
        id: PanelId,
        control: &str,
        value: Option<ControlValue>,
    ) -> Result<PanelDto, ControlError> {
        let described = self.describe(id);
        let row = described
            .row(control)
            .ok_or_else(|| ControlError::Unknown(format!("{} has no `{control}`", id.key())))?;
        let wrong = || ControlError::Rejected(format!("that is not a value `{control}` takes"));
        match (&row.control, value) {
            (DescribedControl::Switch { on, hit }, value) => {
                let wanted = match value {
                    None => !on,
                    Some(ControlValue::Bool(wanted)) => wanted,
                    Some(_) => return Err(wrong()),
                };
                if wanted != *on {
                    self.side_click(*hit);
                }
            }
            (DescribedControl::Stepper { down, up, .. }, Some(ControlValue::Name(step))) => {
                match step.as_str() {
                    "down" => self.side_click(*down),
                    "up" => self.side_click(*up),
                    _ => return Err(wrong()),
                }
            }
            (DescribedControl::Stepper { down, up, .. }, Some(ControlValue::Number(target))) => {
                let (down, up) = (*down, *up);
                let number = |app: &Self| app.number(control).map(|n| n.value);
                let mut now = number(self).ok_or_else(wrong)?;
                // Pressed until it is there, or will go no further.
                while now != target {
                    self.side_click(if target > now { up } else { down });
                    let next = number(self).ok_or_else(wrong)?;
                    let passed = (now < target) != (next < target) && next != target;
                    if next == now || passed {
                        break;
                    }
                    now = next;
                }
            }
            (DescribedControl::Choice { hits, .. }, Some(ControlValue::Name(option))) => {
                let hit = (hits.iter())
                    .find(|hit| hit.option_id() == Some(option.as_str()))
                    .ok_or_else(wrong)?;
                self.side_click(*hit);
            }
            (DescribedControl::Choice { hits, .. }, Some(ControlValue::Number(at))) => {
                let hit = usize::try_from(at)
                    .ok()
                    .and_then(|at| hits.get(at))
                    .ok_or_else(wrong)?;
                self.side_click(*hit);
            }
            (DescribedControl::Button { hit, .. }, None) => self.side_click(*hit),
            (DescribedControl::Buttons(buttons), value) => {
                let hit = match (buttons.as_slice(), value) {
                    ([(_, only)], None) => *only,
                    (buttons, Some(ControlValue::Name(button))) => (buttons.iter())
                        .map(|(_, hit)| *hit)
                        .find(|hit| hit.option_id() == Some(button.as_str()))
                        .ok_or_else(wrong)?,
                    _ => return Err(wrong()),
                };
                self.side_click(hit);
            }
            _ => return Err(wrong()),
        }
        Ok(self.panel_dto(id))
    }

    /// The song list on the screen, as the title row's ‹ Songs shows it (the song paused and kept
    /// open), or the song open again, as the list's *Back to the song*; nothing where the screen
    /// already shows it.
    fn browse(&mut self, browsing: bool) -> Result<(), ControlError> {
        if !browsing && self.loaded.is_none() {
            return Err(ControlError::NoSong);
        }
        if browsing && !self.browsing {
            self.back_to_browser();
        } else if !browsing && self.browsing {
            self.songs_highlight = None;
            self.browsing = false;
        }
        Ok(())
    }

    /// Plays, pauses, restarts or seeks the song open, as the bottom bar does.
    fn transport(&mut self, command: TransportCommand) -> Result<(), ControlError> {
        if self.loaded.is_none() {
            return Err(ControlError::NoSong);
        }
        let (_, playing) = self.position();
        match command {
            TransportCommand::Play if !playing => self.control(ControlHit::PlayPause),
            TransportCommand::Play => {}
            TransportCommand::Pause => self.pause(),
            TransportCommand::Restart => self.control(ControlHit::Stop),
            TransportCommand::Seek(position_ms) => {
                self.control(ControlHit::Seek(position_ms.saturating_mul(1_000)));
            }
        }
        Ok(())
    }

    /// Whether what the app shows has taken transport `command`: playing or paused as asked, or
    /// the song where a seek or a restart put it. Always, with no player or no song to move.
    fn transport_settled(&mut self, command: TransportCommand) -> bool {
        if self.audio.is_none() || self.loaded.is_none() {
            return true;
        }
        let (now_us, playing) = self.position();
        match command {
            TransportCommand::Play => playing,
            TransportCommand::Pause => !playing,
            TransportCommand::Seek(position_ms) => {
                now_us.abs_diff(position_ms.saturating_mul(1_000)) < SETTLED_US
            }
            TransportCommand::Restart => {
                now_us < self.practice.loop_a.unwrap_or(0).saturating_add(SETTLED_US)
            }
        }
    }

    /// A page of the song list: the songs `search` finds under its filter, as the song list
    /// would show them, with the folders each is in.
    fn song_page(&self, search: &SongSearch) -> SongPageDto {
        let songs = &self.songs;
        let catalog = &songs.catalog;
        let filter = match search.filter {
            SongFilterDto::All => SongFilter::All,
            SongFilterDto::Recent => SongFilter::Recent,
            SongFilterDto::Favorites(folder) => SongFilter::Favorites(folder),
            SongFilterDto::Package(package) => SongFilter::Package(package),
            SongFilterDto::Files => SongFilter::Folder,
        };
        let found = browser::matching(
            catalog,
            &search.query,
            filter,
            search.language.as_deref(),
            &songs.browser.recent,
            &songs.browser.folders,
        );
        let rows = (found.iter().skip(search.offset).take(search.limit))
            .map(|&index| {
                let song = &catalog.songs[index];
                SongRowDto {
                    key: song.key.clone(),
                    title: song.title.clone(),
                    artist: song.artist.clone(),
                    duration_ms: song.duration_ms,
                    parts: song.parts,
                    package: song.package,
                    language: song.language.clone(),
                    folders: self.folders_of(&song.key),
                    problem: match catalog.playable(index) {
                        Playable::No(why) => Some(why.clone()),
                        Playable::Yes | Playable::Unchecked => None,
                    },
                    play: song.play,
                    sing: song.sing,
                }
            })
            .collect();
        SongPageDto {
            total: found.len(),
            offset: search.offset,
            songs: rows,
        }
    }

    /// The favorites folders the song keyed `key` is in, by index.
    fn folders_of(&self, key: &str) -> Vec<usize> {
        (self.songs.browser.folders.iter().enumerate())
            .filter(|(_, folder)| folder.songs.iter().any(|k| k == key))
            .map(|(index, _)| index)
            .collect()
    }

    /// Makes, renames or deletes a favorites folder, or puts a song in one or takes it out, as
    /// the folders' lists do, with the folders as another copy of the app may have left them.
    fn favorites_folder(&mut self, command: FolderCommand) -> Result<String, ControlError> {
        self.songs.reload_lists();
        let folders = self.songs.browser.folders.len();
        let folder = |folder: usize| {
            (folder < folders)
                .then_some(folder)
                .ok_or_else(|| ControlError::Unknown(format!("there is no folder {folder}")))
        };
        Ok(match command {
            FolderCommand::Make(name) => self.songs.make_folder(&name),
            FolderCommand::Rename(at, name) => self.songs.rename_folder_to(folder(at)?, &name),
            FolderCommand::Delete(at) => {
                (self.songs.remove_folder(folder(at)?)).map_err(ControlError::Rejected)?
            }
            FolderCommand::File {
                folder: at,
                key,
                put,
            } => {
                let at = folder(at)?;
                let index = (self.songs.catalog.songs.iter())
                    .position(|s| s.key == key)
                    .ok_or_else(|| ControlError::Unknown(format!("there is no song `{key}`")))?;
                self.songs.file_song(index, at, put)
            }
        })
    }

    /// Saves, puts back, renames or deletes a view of the song open, as the Views list does, and
    /// says so on the screen as it does.
    fn song_view(&mut self, command: ViewCommand) -> Result<String, ControlError> {
        let Some(loaded) = &self.loaded else {
            return Err(ControlError::NoSong);
        };
        if !self.views.keeps() {
            return Err(ControlError::Rejected(say("views-none-kept")));
        }
        if loaded.hash.is_none() {
            return Err(ControlError::Rejected(say("views-no-hash")));
        }
        let count = self.song_views.views.len();
        let view = |view: usize| {
            (view < count)
                .then_some(view)
                .ok_or_else(|| ControlError::Unknown(format!("the song has no view {view}")))
        };
        let names = |except: Option<usize>| -> Vec<String> {
            (self.song_views.views.iter().enumerate())
                .filter(|&(i, _)| Some(i) != except)
                .map(|(_, v)| v.name.clone())
                .collect()
        };
        let said = match command {
            ViewCommand::Save(name) => {
                let name = match name {
                    Some(name) => {
                        let used = names(None);
                        let used: Vec<&str> = used.iter().map(String::as_str).collect();
                        views::unused_name(name.trim(), &used)
                    }
                    None => views::next_name(&self.song_views, &say("views-default-name")),
                };
                let captured = loaded.capture(name.clone());
                self.song_views.views.push(captured);
                if let Err(why) = self.write_views() {
                    self.song_views.views.pop();
                    return Err(ControlError::Rejected(why));
                }
                self.applied_view = Some(count);
                say_with("views-saved-new-touch", &[("name", name.into())])
            }
            ViewCommand::Update(at) => {
                let at = view(at)?;
                let old = self.song_views.views[at].clone();
                self.song_views.views[at] = loaded.capture(old.name.clone());
                if let Err(why) = self.write_views() {
                    self.song_views.views[at] = old;
                    return Err(ControlError::Rejected(why));
                }
                self.applied_view = Some(at);
                say_with("views-saved-changes", &[("name", old.name.into())])
            }
            ViewCommand::Apply(at) => {
                // Says it on the screen itself.
                return Ok(self.apply_view(view(at)?).unwrap_or_default());
            }
            ViewCommand::Rename(at, name) => {
                let at = view(at)?;
                let used = names(Some(at));
                let used: Vec<&str> = used.iter().map(String::as_str).collect();
                let name = views::unused_name(name.trim(), &used);
                let old = std::mem::replace(&mut self.song_views.views[at].name, name.clone());
                if old != name
                    && let Err(why) = self.write_views()
                {
                    self.song_views.views[at].name = old;
                    return Err(ControlError::Rejected(why));
                }
                say_with("views-renamed", &[("name", name.into())])
            }
            ViewCommand::Delete(at) => {
                let at = view(at)?;
                let removed = self.song_views.views.remove(at);
                if let Err(why) = self.write_views() {
                    self.song_views.views.insert(at, removed);
                    return Err(ControlError::Rejected(why));
                }
                self.applied_view = match self.applied_view {
                    Some(applied) if applied == at => None,
                    Some(applied) if applied > at => Some(applied - 1),
                    other => other,
                };
                // The list on the screen names its views by their places, which this moves.
                self.views_menu = None;
                say_with("views-deleted", &[("name", removed.name.into())])
            }
        };
        self.notify(said.clone());
        Ok(said)
    }

    /// Panel `id` described, by the code that lays it out, as a client of the API may see and
    /// set it: without a control only the app's own screen may press
    /// ([`PanelDescription::for_clients`]), so [`App::set_control`] finds none of them either.
    ///
    /// **A command never opens anything on the app's screen.** A row whose button opens a list
    /// there (the language, MIDI out and in) is described as a choice of the list's lines,
    /// chosen directly ([`App::offer_lists`]); what else only acts on that screen is left out.
    fn describe(&self, id: PanelId) -> PanelDescription {
        let mut described = SidePanelLayout::describe(words::locale(), id, &self.panel_state());
        if id == PanelId::Settings {
            self.offer_lists(&mut described);
        }
        described.for_clients()
    }

    /// The Settings panel's lists offered as choices: the language list's lines, and the MIDI
    /// port lists' while MIDI runs (it starts with the audio; until then the rows offer nothing).
    fn offer_lists(&self, described: &mut PanelDescription) {
        let list = pm_machine_core::language::LanguageList::new(self.settings.locale.as_deref());
        let view = list.view();
        let hits = (0..view.items.len())
            .map_while(pm_machine_core::language::LanguageList::choice)
            .map(SideHit::SetLanguage)
            .collect();
        described.offer_choice(SideHit::Language, view.items, view.current, hits);
        #[cfg(feature = "midi")]
        if let Some(midi) = &self.midi {
            let ports = self.api_ports();
            for (direction, button, line) in [
                (
                    pm_midi::Direction::Out,
                    SideHit::MidiOut,
                    SideHit::MidiOutLine as fn(u8) -> SideHit,
                ),
                (pm_midi::Direction::In, SideHit::MidiIn, SideHit::MidiInLine),
            ] {
                let list = midi.port_list_of(direction, &ports);
                let labels = list.labels();
                let hits = (0..labels.len())
                    .map_while(|at| u8::try_from(at).ok())
                    .map(line)
                    .collect::<Vec<_>>();
                let labels = labels.into_iter().take(hits.len()).collect();
                described.offer_choice(button, labels, list.current(), hits);
            }
        }
    }

    /// The MIDI ports the API's Settings panel offers: as read last, or read again when that was
    /// [`PORTS_EVERY`] ago.
    #[cfg(feature = "midi")]
    fn api_ports(&self) -> pm_machine_core::midi::Ports {
        let mut kept = self.api_ports.borrow_mut();
        match &*kept {
            Some((at, ports)) if at.elapsed() < PORTS_EVERY => ports.clone(),
            _ => {
                let ports = pm_machine_core::midi::ports();
                *kept = Some((Instant::now(), ports.clone()));
                ports
            }
        }
    }

    /// Chooses line `line` of the `direction` port list as the API offered it, without opening
    /// the list: the same ports the choice was described with.
    #[cfg(feature = "midi")]
    pub(crate) fn choose_port(&mut self, direction: pm_midi::Direction, line: u8) {
        let ports = self.api_ports();
        let notice = self.midi.as_mut().and_then(|midi| {
            let list = midi.port_list_of(direction, &ports);
            midi.pick(&list, usize::from(line))
        });
        if let Some(notice) = notice {
            self.notify(notice);
        }
    }

    /// Panel `id` as the API gives it.
    fn panel_dto(&self, id: PanelId) -> PanelDto {
        panel_dto(&self.describe(id), |control| self.number(control))
    }

    /// The number behind a stepper, with its range and step, for a client to set it to a value:
    /// Practice's, and the note timing; `None` for a stepper whose words are all there is.
    fn number(&self, control: &str) -> Option<NumberDto> {
        if control == "note-timing" {
            let (earliest, latest) = settings::NOTE_TIMING_RANGE.into_inner();
            return Some(NumberDto {
                value: i64::from(self.note_timing_ms),
                min: i64::from(earliest),
                max: i64::from(latest),
                step: i64::from(settings::NOTE_TIMING_STEP),
            });
        }
        // With no song open, the panel shows no practice aid's value.
        self.loaded.as_ref()?;
        let practice = &self.practice;
        let volume = pm_audio::CLICK_VOLUME_RANGE;
        Some(match control {
            "speed" => NumberDto {
                value: i64::from(practice.speed),
                min: i64::from(SPEED_MIN),
                max: i64::from(SPEED_MAX),
                step: i64::from(SPEED_STEP),
            },
            "transpose" => NumberDto {
                value: i64::from(practice.transpose),
                min: i64::from(-TRANSPOSE_MAX),
                max: i64::from(TRANSPOSE_MAX),
                step: 1,
            },
            "click-volume" => NumberDto {
                value: i64::from(practice.click_volume),
                min: i64::from(*volume.start()),
                max: i64::from(*volume.end()),
                step: i64::from(CLICK_VOLUME_STEP),
            },
            _ => return None,
        })
    }

    /// Gives the API what the app shows, while it listens: at once when `now` (an event or an
    /// order was taken this frame), else every [`PUBLISH_EVERY`]. The API sends its clients only
    /// what changed.
    pub(crate) fn publish_live(&mut self, now: bool) {
        if self.api.is_none() || !(now || self.live_at.elapsed() >= PUBLISH_EVERY) {
            return;
        }
        self.live_at = Instant::now();
        let snapshot = self.snapshot();
        self.live.publish(snapshot, self.live_at);
    }

    /// What the app shows, for the API.
    fn snapshot(&mut self) -> Snapshot {
        let (now_us, playing) = self.position();
        let loaded = self.loaded.as_ref();
        let song = loaded.map(|loaded| SongDto {
            title: self.title.clone(),
            artist: self.artist.clone(),
            key: self.song_key.clone(),
            parts: (loaded.parts.parts.iter())
                .map(|p| p.name.clone())
                .collect(),
            views: (self.song_views.views.iter())
                .map(|v| v.name.clone())
                .collect(),
            view: self.applied_view,
            view_changed: self.changed_view().is_some(),
            folders: (self.song_key.as_deref()).map_or_else(Vec::new, |key| self.folders_of(key)),
            browsing: self.browsing,
        });
        let ms = |us: u64| us / 1_000;
        let transport = TransportDto {
            playing,
            position_ms: ms(now_us),
            duration_ms: loaded.map_or(0, |l| ms(l.song.duration_us)),
            speed: self.practice.speed,
            loop_start_ms: self.practice.loop_a.map(ms),
            loop_end_ms: self.practice.loop_b.map(ms),
        };
        let setup = loaded
            .map(|l| l.capture(String::new()))
            .and_then(|view| serde_json::to_value(view).ok());
        let panels = DESCRIBED.map(|id| self.panel_dto(id)).to_vec();
        let browser = &self.songs.browser;
        let library = LibraryDto {
            songs: self.songs.catalog.songs.len(),
            packages: self.songs.catalog.packages.len(),
            folders: (browser.folders.iter().enumerate())
                .map(|(index, folder)| FolderDto {
                    index,
                    name: folder.shown_name(),
                    songs: folder.songs.len(),
                })
                .collect(),
            recent: browser.recent.clone(),
        };
        Snapshot {
            song,
            transport,
            setup,
            stage: self.stage_dto(),
            panels,
            library,
            locale: words::locale().tag().to_owned(),
            midi: self.midi_dto(),
            sounding: loaded.map_or_else(Vec::new, |l| {
                (l.sounding(now_us).into_iter().enumerate())
                    .filter_map(|(part, on)| on.then_some(part))
                    .collect()
            }),
        }
    }

    /// The MIDI ports' tags as the song screen's title row shows them (`App::midi_tags`), each
    /// with the Settings control its click presses; none without MIDI.
    fn midi_dto(&self) -> Option<MidiDto> {
        #[cfg(feature = "midi")]
        if let Some(midi) = &self.midi {
            return Some(MidiDto {
                connected: midi.to_port(),
                tags: (midi.tags().into_iter())
                    .map(|(text, direction)| pm_api::dto::MidiTagDto {
                        text,
                        // The Settings row that chooses the same ports, by its control's name.
                        opens: direction.map(|direction| {
                            match direction {
                                pm_midi::Direction::Out => SideHit::MidiOut,
                                pm_midi::Direction::In => SideHit::MidiIn,
                            }
                            .control_id()
                            .to_owned()
                        }),
                    })
                    .collect(),
            });
        }
        None
    }
}

/// `described` as the API gives it, with `number` the number behind each stepper, by its name.
fn panel_dto(described: &PanelDescription, number: impl Fn(&str) -> Option<NumberDto>) -> PanelDto {
    let option = |label: &str, hit: SideHit| OptionDto {
        id: hit.option_id().map(str::to_owned),
        label: label.to_owned(),
    };
    PanelDto {
        id: described.id.key().to_owned(),
        title: described.title.clone(),
        groups: (described.groups.iter())
            .map(|group| GroupDto {
                section: group.section.as_ref().map(|s| SectionDto {
                    id: s.section.name().to_owned(),
                    title: s.title.clone(),
                    hint: s.hint.clone(),
                }),
                rows: (group.rows.iter())
                    .map(|row| RowDto {
                        id: row.id().map(str::to_owned),
                        label: row.label.clone(),
                        hint: row.hint.clone(),
                        control: match &row.control {
                            DescribedControl::Info => ControlDto::Info,
                            DescribedControl::Value(value) => ControlDto::Value {
                                value: value.clone(),
                            },
                            DescribedControl::Switch { on, .. } => ControlDto::Switch { on: *on },
                            DescribedControl::Stepper { value, .. } => ControlDto::Stepper {
                                value: value.clone(),
                                number: row.id().and_then(&number),
                            },
                            DescribedControl::Choice {
                                options,
                                chosen,
                                hits,
                            } => ControlDto::Choice {
                                options: (options.iter().zip(hits))
                                    .map(|(label, hit)| option(label, *hit))
                                    .collect(),
                                chosen: *chosen,
                            },
                            DescribedControl::Button { label, .. } => ControlDto::Button {
                                label: label.clone(),
                            },
                            DescribedControl::Buttons(buttons) => ControlDto::Buttons {
                                buttons: (buttons.iter())
                                    .map(|(label, hit)| option(label, *hit))
                                    .collect(),
                            },
                        },
                    })
                    .collect(),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A one-note MIDI file on channel 1.
    #[rustfmt::skip]
    const ONE_NOTE: [u8; 30] = [
        b'M', b'T', b'h', b'd', 0, 0, 0, 6, 0, 0, 0, 1, 0x01, 0xE0,
        b'M', b'T', b'r', b'k', 0, 0, 0, 12,
        0x00, 0x90, 60, 100,
        0x60, 0x80, 60, 0,
    ];

    fn entry(json: &str) -> SongEntry {
        serde_json::from_str(json).expect("entry")
    }

    #[test]
    fn a_song_sent_reaches_the_main_loop_with_its_parts_and_title() {
        let (machine, orders) = Machine::new();
        // The reply waits for the main loop to show the song.
        let played = std::thread::spawn(move || {
            machine.play_upload(
                ONE_NOTE.to_vec(),
                entry(
                    r#"{"number":1,"title":"Ode","artist":"Beethoven",
                        "parts":[{"name":"Melody","program":0,"selectors":[{"channel":0}]}]}"#,
                ),
            )
        });
        let Ok(Order::Play {
            loaded,
            midi,
            entry,
            title,
            done,
        }) = orders.recv_timeout(Duration::from_secs(5))
        else {
            panic!("no order");
        };
        done.send(()).expect("waiting");
        let now = played.join().expect("joined").expect("played");
        assert_eq!(now.title, "Ode");
        assert_eq!(now.parts, 1);
        assert_eq!(title, "Ode  ·  Beethoven");
        assert_eq!(&*midi, ONE_NOTE.as_slice(), "the file, to prepare again");
        assert_eq!(entry.title, "Ode");
        assert_eq!(loaded.parts.parts[0].name, "Melody");
    }

    #[test]
    fn a_file_that_does_not_read_is_refused_in_the_reply_and_nothing_is_shown() {
        let (machine, orders) = Machine::new();
        let refused = machine.play_upload(
            b"not midi".to_vec(),
            entry(r#"{"number":1,"title":"Junk","parts":[{"name":"All","selectors":[{"channel":0}]}]}"#),
        );
        assert!(
            matches!(refused, Err(ControlError::Rejected(why)) if why.starts_with("cannot play Junk"))
        );
        assert!(orders.try_recv().is_err());
    }

    #[test]
    fn a_closed_main_loop_is_unavailable() {
        let (machine, orders) = Machine::new();
        drop(orders);
        let refused = machine.play_upload(
            ONE_NOTE.to_vec(),
            entry(r#"{"number":1,"title":"Ode","parts":[{"name":"All","selectors":[{"channel":0}]}]}"#),
        );
        assert!(matches!(refused, Err(ControlError::Unavailable(_))));
        assert!(matches!(
            machine.packages(),
            Err(ControlError::Unavailable(_))
        ));
    }

    #[test]
    fn a_request_is_answered_from_the_main_loop() {
        let (machine, orders) = Machine::new();
        let main = std::thread::spawn(move || {
            let Ok(Order::Run(_work)) = orders.recv() else {
                panic!("no work");
            };
            // The app is the main loop's: here the work is dropped unrun, as a closing loop
            // would, and the request hears so.
        });
        assert!(matches!(
            machine.folders(),
            Err(ControlError::Unavailable(_))
        ));
        main.join().expect("main loop");
    }

    #[test]
    fn a_panel_is_given_with_its_names_and_its_steppers_numbers() {
        let state = pm_display::PanelState {
            controls: pm_display::Controls {
                speed: 80,
                ..pm_display::Controls::default()
            },
            ..pm_display::PanelState::default()
        };
        let described =
            SidePanelLayout::describe(sm_locale::Locale::English, PanelId::Practice, &state);
        let speed = NumberDto {
            value: 80,
            min: 25,
            max: 150,
            step: 5,
        };
        let panel = panel_dto(&described, |name| (name == "speed").then_some(speed));
        assert_eq!(panel.id, "practice");
        let row = (panel.groups.iter().flat_map(|g| &g.rows))
            .find(|row| row.id.as_deref() == Some("speed"))
            .expect("speed");
        assert_eq!(
            row.control,
            ControlDto::Stepper {
                value: "80%".to_owned(),
                number: Some(speed),
            }
        );
        let view = panel_dto(
            &SidePanelLayout::describe(sm_locale::Locale::English, PanelId::View, &state),
            |_| None,
        );
        let colors = (view.groups.iter().flat_map(|g| &g.rows))
            .find(|row| row.id.as_deref() == Some("colors"))
            .expect("colors");
        let ControlDto::Choice { options, .. } = &colors.control else {
            panic!("a choice");
        };
        let ids: Vec<_> = options.iter().map(|o| o.id.as_deref()).collect();
        assert_eq!(ids, [Some("pitch"), Some("part"), Some("octave")]);
        assert_eq!(
            view.groups[0].section.as_ref().map(|s| s.id.as_str()),
            Some("lyrics")
        );
    }
}
