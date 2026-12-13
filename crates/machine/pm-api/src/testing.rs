//! An in-memory app, so the HTTP surface can be driven with no window, no audio and no catalog.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use pm_pkg::SongEntry;

use crate::dto::{
    AppDto, ControlDto, ControlValue, FolderCommand, FolderDto, GroupDto, LanguageDto, LibraryDto,
    NowPlayingDto, NumberDto, PackageDto, PanelDto, RowDto, SongDto, SongFilterDto, SongPageDto,
    SongRowDto, SongSearch, TransportCommand, TransportDto, ViewCommand,
};
use crate::live::{Live, Snapshot};
use crate::machine::{ControlError, Controller, FileOut};

/// What the in-memory app holds.
#[derive(Debug, Default)]
pub struct Held {
    /// Every file taken, in order: the name it was sent as, and its bytes.
    pub files: Vec<(String, Vec<u8>)>,
    /// Every favorites file added: its text and the folder asked for.
    pub favorites: Vec<(String, Option<usize>)>,
    /// The song open's views file; `None` with no song open.
    pub views: Option<String>,
    /// Every transport command, in order.
    pub transport: Vec<TransportCommand>,
    /// The practice panel's speed, in percent.
    pub speed: i64,
    /// The practice panel's metronome.
    pub metronome: bool,
    /// The favorites folders: each one's name and its songs' keys.
    pub folders: Vec<(String, Vec<String>)>,
    /// The song open's views' names; what `/song/views/{view}` names.
    pub view_names: Vec<String>,
    /// The view last put back.
    pub view: Option<usize>,
    /// The songs opened through the API, by key, in order.
    pub opened: Vec<String>,
}

/// The songs of the in-memory song list: key, title, artist, language.
pub const SONGS: [(&str, &str, Option<&str>, Option<&str>); 3] = [
    ("sha256:aa", "Für Elise", Some("Beethoven"), Some("de")),
    ("sha256:bb", "Gymnopédie No. 1", Some("Satie"), Some("fr")),
    ("sha256:cc", "Ode to Joy", Some("Beethoven"), None),
];

/// An app that records what it was asked, and refuses a file it is told to.
#[derive(Debug)]
pub struct TestMachine {
    /// Every song played, in order: its bytes and its entry.
    pub played: Mutex<Vec<(Vec<u8>, SongEntry)>>,
    /// When set, every play is refused with this.
    pub refuse: Option<ControlError>,
    /// What it holds.
    pub held: Mutex<Held>,
    /// What it shows, published as the app does on its frame.
    pub live: Arc<Live>,
    /// Where a file sent waits.
    pub upload_dir: PathBuf,
}

impl Default for TestMachine {
    fn default() -> Self {
        let machine = Self {
            played: Mutex::default(),
            refuse: None,
            held: Mutex::new(Held {
                speed: 100,
                folders: vec![
                    ("Favorites".into(), vec!["sha256:aa".into()]),
                    ("Recital".into(), Vec::new()),
                ],
                ..Held::default()
            }),
            live: Arc::new(Live::new(AppDto {
                name: "PianoMachine".into(),
                version: "0.0.0-test".into(),
                locale: String::new(),
            })),
            upload_dir: std::env::temp_dir().join(format!("pm-api-test-{}", std::process::id())),
        };
        machine.show();
        machine
    }
}

impl TestMachine {
    fn held(&self) -> std::sync::MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Opens a song whose views file is `views`.
    pub fn open_song(&self, title: &str, views: &str) {
        self.held().views = Some(views.to_owned());
        self.live.publish(
            Snapshot {
                song: Some(SongDto {
                    title: title.to_owned(),
                    ..SongDto::default()
                }),
                ..self.snapshot()
            },
            Instant::now(),
        );
    }

    /// The song open as it is now, with its views as held.
    fn song_now(&self) -> Option<SongDto> {
        let held = self.held();
        self.live.state().song.map(|song| SongDto {
            views: held.view_names.clone(),
            view: held.view,
            ..song
        })
    }

    /// The favorites folders as the API gives them.
    fn folder_dtos(&self) -> Vec<FolderDto> {
        (self.held().folders.iter().enumerate())
            .map(|(index, (name, songs))| FolderDto {
                index,
                name: name.clone(),
                songs: songs.len(),
            })
            .collect()
    }

    /// The Practice panel as this app describes it: a speed and a metronome.
    #[must_use]
    pub fn practice(&self) -> PanelDto {
        let held = self.held();
        PanelDto {
            id: "practice".into(),
            title: "Practice".into(),
            groups: vec![GroupDto {
                section: None,
                rows: vec![
                    RowDto {
                        id: Some("speed".into()),
                        label: "Speed".into(),
                        hint: None,
                        control: ControlDto::Stepper {
                            value: format!("{}%", held.speed),
                            number: Some(NumberDto {
                                value: held.speed,
                                min: 25,
                                max: 150,
                                step: 5,
                            }),
                        },
                    },
                    RowDto {
                        id: Some("metronome".into()),
                        label: "Metronome".into(),
                        hint: None,
                        control: ControlDto::Switch { on: held.metronome },
                    },
                ],
            }],
        }
    }

    fn snapshot(&self) -> Snapshot {
        let state = self.live.state();
        Snapshot {
            song: self.song_now(),
            transport: state.transport,
            setup: state.setup,
            panels: vec![self.practice()],
            library: LibraryDto {
                songs: SONGS.len(),
                packages: 1,
                folders: self.folder_dtos(),
                recent: self.held().opened.iter().rev().cloned().collect(),
            },
            locale: "en".into(),
        }
    }

    /// Publishes what it shows now, as the app does each frame.
    pub fn show(&self) {
        self.live.publish(self.snapshot(), Instant::now());
    }
}

impl Controller for TestMachine {
    fn play_upload(&self, midi: Vec<u8>, entry: SongEntry) -> Result<NowPlayingDto, ControlError> {
        if let Some(refusal) = &self.refuse {
            return Err(refusal.clone());
        }
        let now = NowPlayingDto {
            title: entry.title.clone(),
            artist: entry.artist.clone(),
            parts: entry.parts.len(),
        };
        self.played
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((midi, entry));
        Ok(now)
    }

    fn packages(&self) -> Result<Vec<PackageDto>, ControlError> {
        Ok(vec![PackageDto {
            name: "Classics".into(),
            version: "1.0".into(),
            songs: 12,
            folder: false,
        }])
    }

    fn folders(&self) -> Result<Vec<FolderDto>, ControlError> {
        Ok(self.folder_dtos())
    }

    fn upload_dir(&self) -> PathBuf {
        self.upload_dir.clone()
    }

    fn add_file(&self, path: &Path, name: &str) -> Result<String, ControlError> {
        let bytes = std::fs::read(path).map_err(|e| ControlError::Rejected(e.to_string()))?;
        if let Some(refusal) = &self.refuse {
            return Err(refusal.clone());
        }
        self.held().files.push((name.to_owned(), bytes));
        Ok(format!("{name} added"))
    }

    fn favorites(&self) -> Result<FileOut, ControlError> {
        Ok(FileOut {
            name: "PianoMachine favorites.json".into(),
            bytes: br#"{"kind":"pm-favorites","folders":[]}"#.to_vec(),
        })
    }

    fn add_favorites(
        &self,
        text: &str,
        _name: &str,
        into: Option<usize>,
    ) -> Result<String, ControlError> {
        self.held().favorites.push((text.to_owned(), into));
        Ok("favorites added".into())
    }

    fn song_views(&self) -> Result<FileOut, ControlError> {
        let views = self.held().views.clone().ok_or(ControlError::NoSong)?;
        Ok(FileOut {
            name: "Für Elise views.json".into(),
            bytes: views.into_bytes(),
        })
    }

    fn add_song_views(&self, text: &str) -> Result<String, ControlError> {
        let mut held = self.held();
        let views = held.views.as_mut().ok_or(ControlError::NoSong)?;
        views.clone_from(&text.to_owned());
        Ok("views added".into())
    }

    fn set_control(
        &self,
        panel: &str,
        control: &str,
        value: Option<ControlValue>,
    ) -> Result<PanelDto, ControlError> {
        if panel != "practice" {
            return Err(ControlError::Unknown(format!("no panel `{panel}`")));
        }
        {
            let mut held = self.held();
            match (control, value) {
                ("speed", Some(ControlValue::Number(n))) => held.speed = n.clamp(25, 150),
                ("speed", Some(ControlValue::Name(step))) if step == "up" => held.speed += 5,
                ("speed", Some(ControlValue::Name(step))) if step == "down" => held.speed -= 5,
                ("metronome", Some(ControlValue::Bool(on))) => held.metronome = on,
                ("metronome", None) => held.metronome = !held.metronome,
                ("speed" | "metronome", _) => {
                    return Err(ControlError::Rejected(format!("not a value for {control}")));
                }
                _ => return Err(ControlError::Unknown(format!("no control `{control}`"))),
            }
        }
        self.show();
        Ok(self.practice())
    }

    fn transport(&self, command: TransportCommand) -> Result<(), ControlError> {
        self.held().transport.push(command);
        let mut snapshot = self.snapshot();
        snapshot.transport = match command {
            TransportCommand::Play => TransportDto {
                playing: true,
                speed: 100,
                ..snapshot.transport
            },
            TransportCommand::Pause => TransportDto {
                playing: false,
                ..snapshot.transport
            },
            TransportCommand::Restart => TransportDto {
                position_ms: 0,
                ..snapshot.transport
            },
            TransportCommand::Seek(position_ms) => TransportDto {
                position_ms,
                ..snapshot.transport
            },
        };
        self.live.publish(snapshot, Instant::now());
        Ok(())
    }

    fn songs(&self, search: SongSearch) -> Result<SongPageDto, ControlError> {
        let held = self.held();
        let words: Vec<String> = (search.query.split_whitespace())
            .map(str::to_lowercase)
            .collect();
        let folders_of = |key: &str| -> Vec<usize> {
            (held.folders.iter().enumerate())
                .filter(|(_, (_, songs))| songs.iter().any(|k| k == key))
                .map(|(i, _)| i)
                .collect()
        };
        let matching: Vec<SongRowDto> = SONGS
            .iter()
            .filter(|(key, title, artist, language)| {
                let text = format!("{title} {}", artist.unwrap_or_default()).to_lowercase();
                words.iter().all(|w| text.contains(w.as_str()))
                    && search
                        .language
                        .as_deref()
                        .is_none_or(|l| Some(l) == *language)
                    && match search.filter {
                        SongFilterDto::All | SongFilterDto::Package(0) => true,
                        SongFilterDto::Recent => held.opened.iter().any(|k| k == key),
                        SongFilterDto::Favorites(f) => held
                            .folders
                            .get(f)
                            .is_some_and(|(_, s)| s.iter().any(|k| k == key)),
                        SongFilterDto::Package(_) | SongFilterDto::Files => false,
                    }
            })
            .map(|(key, title, artist, language)| SongRowDto {
                key: (*key).to_owned(),
                title: (*title).to_owned(),
                artist: artist.map(str::to_owned),
                duration_ms: 60_000,
                parts: 2,
                package: 0,
                language: language.map(str::to_owned),
                folders: folders_of(key),
                ..SongRowDto::default()
            })
            .collect();
        Ok(SongPageDto {
            total: matching.len(),
            offset: search.offset,
            songs: matching
                .into_iter()
                .skip(search.offset)
                .take(search.limit)
                .collect(),
        })
    }

    fn languages(&self) -> Result<Vec<LanguageDto>, ControlError> {
        Ok(vec![
            LanguageDto {
                tag: "de".into(),
                name: "German".into(),
                songs: 1,
            },
            LanguageDto {
                tag: "fr".into(),
                name: "French".into(),
                songs: 1,
            },
        ])
    }

    fn open_song(&self, key: &str) -> Result<NowPlayingDto, ControlError> {
        let (_, title, artist, _) = SONGS
            .iter()
            .find(|(k, ..)| *k == key)
            .ok_or_else(|| ControlError::Unknown(format!("there is no song `{key}`")))?;
        {
            let mut held = self.held();
            held.opened.push(key.to_owned());
            held.views = Some(r#"{"views":[]}"#.to_owned());
            held.view_names.clear();
            held.view = None;
        }
        let mut snapshot = self.snapshot();
        snapshot.song = Some(SongDto {
            title: (*title).to_owned(),
            artist: artist.map(str::to_owned),
            key: Some(key.to_owned()),
            ..SongDto::default()
        });
        self.live.publish(snapshot, Instant::now());
        Ok(NowPlayingDto {
            title: (*title).to_owned(),
            artist: artist.map(str::to_owned),
            parts: 2,
        })
    }

    fn favorites_folder(&self, command: FolderCommand) -> Result<String, ControlError> {
        let said = {
            let mut held = self.held();
            let gone = |i: usize| ControlError::Unknown(format!("there is no folder {i}"));
            match command {
                FolderCommand::Make(name) => {
                    held.folders.push((name.clone(), Vec::new()));
                    format!("made {name}")
                }
                FolderCommand::Rename(i, name) => {
                    held.folders
                        .get_mut(i)
                        .ok_or_else(|| gone(i))?
                        .0
                        .clone_from(&name);
                    format!("renamed {name}")
                }
                FolderCommand::Delete(i) => {
                    if i >= held.folders.len() {
                        return Err(gone(i));
                    }
                    if held.folders.len() < 2 {
                        return Err(ControlError::Rejected("the last folder stays".into()));
                    }
                    format!("deleted {}", held.folders.remove(i).0)
                }
                FolderCommand::File { folder, key, put } => {
                    if !SONGS.iter().any(|(k, ..)| *k == key) {
                        return Err(ControlError::Unknown(format!("there is no song `{key}`")));
                    }
                    let songs = &mut held.folders.get_mut(folder).ok_or_else(|| gone(folder))?.1;
                    songs.retain(|k| k != &key);
                    if put {
                        songs.push(key);
                    }
                    if put { "added" } else { "removed" }.to_owned()
                }
            }
        };
        self.show();
        Ok(said)
    }

    fn song_view(&self, command: ViewCommand) -> Result<String, ControlError> {
        if self.live.state().song.is_none() {
            return Err(ControlError::NoSong);
        }
        let said = {
            let mut held = self.held();
            let count = held.view_names.len();
            let gone = |i: usize| ControlError::Unknown(format!("there is no view {i}"));
            let check = |i: usize| if i < count { Ok(i) } else { Err(gone(i)) };
            match command {
                ViewCommand::Save(name) => {
                    let name = name.unwrap_or_else(|| format!("View {}", count + 1));
                    held.view_names.push(name.clone());
                    held.view = Some(count);
                    format!("saved {name}")
                }
                ViewCommand::Update(i) => format!("updated {}", held.view_names[check(i)?]),
                ViewCommand::Apply(i) => {
                    held.view = Some(check(i)?);
                    format!("put back {}", held.view_names[i])
                }
                ViewCommand::Rename(i, name) => {
                    held.view_names[check(i)?].clone_from(&name);
                    format!("renamed {name}")
                }
                ViewCommand::Delete(i) => {
                    let name = held.view_names.remove(check(i)?);
                    held.view = None;
                    format!("deleted {name}")
                }
            }
        };
        self.show();
        Ok(said)
    }
}

/// Serves `machine` on this device, on a port of the system's choosing, as the app would with
/// *Playing from outside* on this device: what a client's tests talk to.
///
/// # Errors
///
/// When no port can be had.
pub fn serve(machine: &Arc<TestMachine>) -> std::io::Result<crate::Server> {
    crate::Server::start(
        0,
        crate::Reach::ThisDevice,
        "482913",
        Arc::clone(machine) as Arc<dyn Controller>,
        Arc::clone(&machine.live),
    )
}
