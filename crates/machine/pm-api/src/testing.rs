//! An in-memory app, so the HTTP surface can be driven with no window, no audio and no catalog.

use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use pm_pkg::SongEntry;

use crate::dto::{
    AppDto, ControlDto, ControlValue, DividerDto, FolderCommand, FolderDto, GroupDto, LaneDto,
    LanguageDto, LibraryDto, NowPlayingDto, NumberDto, OptionDto, PackageDto, PanelDto, PartDto,
    RectDto, RowDto, SectionDto, SongDto, SongFilterDto, SongPageDto, SongRowDto, SongSearch,
    StageCommand, StageDto, TransportCommand, TransportDto, ViewCommand,
};
use crate::live::{Live, Snapshot};
use crate::machine::{ControlError, Controller, FileOut};

/// A port of this device that refuses every connection for as long as this is held, for a test of
/// what is not there. A port bound and let go is not that: another test's server can be given it
/// before this one's connection comes.
///
/// It is held by a connection accepted on it, whose listener is then closed. A socket bound and
/// never listening would be simpler, but macOS leaves a connection to one unanswered instead of
/// refusing it.
#[derive(Debug)]
pub struct ClosedPort {
    /// The port's end of the connection, which keeps it from anyone else.
    held: TcpStream,
    /// The other end, which keeps the connection open.
    _other: TcpStream,
}

impl ClosedPort {
    /// A port of the system's choosing.
    ///
    /// # Errors
    ///
    /// When no port can be had.
    pub fn new() -> std::io::Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let other = TcpStream::connect(listener.local_addr()?)?;
        let (held, _) = listener.accept()?;
        Ok(Self {
            held,
            _other: other,
        })
    }

    /// Its number.
    ///
    /// # Panics
    ///
    /// Never: a connected socket has an address.
    #[must_use]
    pub fn port(&self) -> u16 {
        self.held.local_addr().expect("connected").port()
    }
}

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
    /// The song open's Stage, lanes and parts; `None` with no song open.
    pub stage: Option<StageDto>,
    /// The Settings panel's controls the app was asked to press, by name, in order.
    pub settings_pressed: Vec<String>,
    /// The password the person chose last, kept as the app keeps it.
    pub password: Option<String>,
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
                id: "0123456789abcdef".into(),
                device: "Test room".into(),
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
        {
            let mut held = self.held();
            held.views = Some(views.to_owned());
            held.stage = Some(first_stage());
        }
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

    /// The Settings panel as this app describes it, with every control only its own screen may
    /// press ([`crate::dto::LOCAL_ONLY_CONTROLS`]), as an app that forgot to leave them out
    /// would: who listens, the views folder's Change and the bank's Choose…; the address card's
    /// Show, which opens on its screen; and the instrument names' choice, which a client may set.
    #[must_use]
    pub fn settings(&self) -> PanelDto {
        let option = |id: &str, label: &str| OptionDto {
            id: Some(id.into()),
            label: label.into(),
        };
        let row = |id: &str, label: &str, control| RowDto {
            id: Some(id.into()),
            label: label.into(),
            hint: None,
            control,
        };
        PanelDto {
            id: "settings".into(),
            title: "Settings".into(),
            groups: vec![
                GroupDto {
                    section: Some(SectionDto {
                        id: "sound".into(),
                        title: "Sound".into(),
                        hint: "The bank".into(),
                    }),
                    rows: vec![row(
                        "choose-bank",
                        "Sound bank",
                        ControlDto::Buttons {
                            buttons: vec![OptionDto {
                                id: None,
                                label: "Choose\u{2026}".into(),
                            }],
                        },
                    )],
                },
                GroupDto {
                    section: Some(SectionDto {
                        id: "general".into(),
                        title: "General".into(),
                        hint: "Files and playing from outside".into(),
                    }),
                    rows: vec![
                        row(
                            "instrument-names",
                            "Instrument names",
                            ControlDto::Choice {
                                options: vec![
                                    option("translated", "Translated"),
                                    option("original", "Original"),
                                ],
                                chosen: Some(0),
                            },
                        ),
                        row(
                            "views-folder",
                            "Views folder",
                            ControlDto::Button {
                                label: "Change".into(),
                            },
                        ),
                        RowDto {
                            id: Some("api-card".into()),
                            label: "Address and code".into(),
                            hint: Some("http://192.168.1.40:7370".into()),
                            control: ControlDto::Button {
                                label: "Show".into(),
                            },
                        },
                        row(
                            "listening",
                            "Playing from outside",
                            ControlDto::Choice {
                                options: vec![
                                    option("off", "Off"),
                                    option("this-device", "This device"),
                                    option("home-network", "Home network"),
                                ],
                                chosen: Some(2),
                            },
                        ),
                    ],
                },
            ],
        }
    }

    fn snapshot(&self) -> Snapshot {
        let state = self.live.state();
        // Each lock taken and let go on its own: two in one expression would wait on each other.
        let stage = self.held().stage.clone();
        Snapshot {
            song: self.song_now(),
            transport: state.transport,
            setup: state.setup,
            stage,
            panels: vec![self.practice(), self.settings()],
            library: LibraryDto {
                songs: SONGS.len(),
                packages: 1,
                folders: self.folder_dtos(),
                recent: self.held().opened.iter().rev().cloned().collect(),
            },
            locale: "en".into(),
            midi: None,
            sounding: Vec::new(),
        }
    }

    /// Publishes what it shows now, as the app does each frame.
    pub fn show(&self) {
        self.live.publish(self.snapshot(), Instant::now());
    }
}

impl Controller for TestMachine {
    fn set_password(&self, password: &str) -> Result<(), ControlError> {
        if let Some(refusal) = &self.refuse {
            return Err(refusal.clone());
        }
        self.held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .password = Some(password.to_owned());
        Ok(())
    }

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
            id: "classics".into(),
            name: "Classics".into(),
            version: "1.0".into(),
            songs: 12,
            folder: false,
            library: false,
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
        if panel == "settings" {
            self.held().settings_pressed.push(control.to_owned());
            return Ok(self.settings());
        }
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
            held.stage = Some(first_stage());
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

    fn browse(&self, browsing: bool) -> Result<(), ControlError> {
        let mut snapshot = self.snapshot();
        match &mut snapshot.song {
            Some(song) => song.browsing = browsing,
            None if browsing => return Ok(()),
            None => return Err(ControlError::NoSong),
        }
        if browsing {
            snapshot.transport.playing = false;
        }
        self.live.publish(snapshot, Instant::now());
        Ok(())
    }

    fn show_panel(&self, panel: Option<String>) -> Result<(), ControlError> {
        const PANELS: [&str; 5] = ["lanes", "parts", "practice", "view", "settings"];
        match panel {
            Some(panel) if !PANELS.contains(&panel.as_str()) => Err(ControlError::Unknown(
                format!("there is no panel `{panel}`"),
            )),
            _ => Ok(()),
        }
    }

    fn stage(&self, command: StageCommand) -> Result<StageDto, ControlError> {
        {
            let mut held = self.held();
            let stage = held.stage.as_mut().ok_or(ControlError::NoSong)?;
            change_stage(stage, command)?;
        }
        self.show();
        Ok(self.held().stage.clone().unwrap_or_default())
    }
}

/// The Stage of a song as it opens in the in-memory app: Piano on lane A, Bass on lane B, side by
/// side, and Voice on no lane.
#[must_use]
pub fn first_stage() -> StageDto {
    let mut stage = StageDto {
        every: false,
        band: true,
        arrange: true,
        aspect: 2.0,
        layout: "A|B".into(),
        parts: [("Piano", "keys"), ("Bass", "bass"), ("Voice", "voice")]
            .into_iter()
            .map(|(name, kind)| PartDto {
                name: name.into(),
                color: "#808080".into(),
                kind: kind.into(),
                sings: kind == "voice",
                ..PartDto::default()
            })
            .collect(),
        ..StageDto::default()
    };
    for (part, letter) in [(0, "A"), (1, "B")] {
        stage.lanes.push(LaneDto {
            letter: letter.into(),
            shows: "notes".into(),
            sounds: true,
            wait: letter == "A",
            can_wait: true,
            parts: vec![part],
            ..LaneDto::default()
        });
        stage.parts[part].lane = Some(letter.into());
    }
    boxes(&mut stage);
    stage
}

/// Stands the in-memory Stage's lanes shown side by side, its parts' lane chips with them.
fn boxes(stage: &mut StageDto) {
    let shown: Vec<usize> = (0..stage.lanes.len())
        .filter(|&i| !stage.lanes[i].hidden)
        .collect();
    let width = 1.0 / shown.len().max(1) as f32;
    for lane in &mut stage.lanes {
        lane.rect = None;
    }
    for (at, &i) in shown.iter().enumerate() {
        stage.lanes[i].rect = Some(RectDto {
            x: at as f32 * width,
            y: 0.0,
            w: width,
            h: 1.0,
        });
    }
    let percent = stage.dividers.first().map_or(50, |d| d.percent);
    stage.dividers = (shown.len() == 2)
        .then(|| DividerDto {
            id: 0,
            split: "across".into(),
            percent,
            gap: RectDto {
                x: 0.5,
                y: 0.0,
                w: 0.0,
                h: 1.0,
            },
            span: RectDto {
                x: 0.0,
                y: 0.0,
                w: 1.0,
                h: 1.0,
            },
        })
        .into_iter()
        .collect();
    stage.free = ["A", "B", "C", "D", "E", "F"]
        .into_iter()
        .find(|l| !stage.lanes.iter().any(|lane| lane.letter == *l))
        .map(str::to_owned);
    let mut lanes = vec![OptionDto {
        id: Some("none".into()),
        label: "No lane".into(),
    }];
    lanes.extend(stage.lanes.iter().map(|l| OptionDto {
        id: Some(l.letter.clone()),
        label: l.letter.clone(),
    }));
    lanes.push(OptionDto {
        id: Some("new".into()),
        label: "New lane".into(),
    });
    for part in &mut stage.parts {
        part.chosen = lanes
            .iter()
            .position(|o| o.id.as_deref() == Some(part.lane.as_deref().unwrap_or("none")));
        part.lanes.clone_from(&lanes);
    }
}

/// Lane `letter` of `stage`, or why not.
fn lane_of<'a>(stage: &'a mut StageDto, letter: &str) -> Result<&'a mut LaneDto, ControlError> {
    stage
        .lanes
        .iter_mut()
        .find(|l| l.letter.eq_ignore_ascii_case(letter))
        .ok_or_else(|| ControlError::Unknown(format!("there is no lane `{letter}`")))
}

/// A switch set to `value`, or turned over with none.
fn switch(on: &mut bool, value: Option<ControlValue>) -> Result<(), ControlError> {
    *on = match value {
        None => !*on,
        Some(ControlValue::Bool(wanted)) => wanted,
        Some(_) => return Err(ControlError::Rejected("not a switch's value".into())),
    };
    Ok(())
}

/// What the in-memory app does for `command`.
fn change_stage(stage: &mut StageDto, command: StageCommand) -> Result<(), ControlError> {
    let wrong = |what: &str| ControlError::Rejected(format!("that is not {what}"));
    match command {
        StageCommand::Every(every) => stage.every = every,
        StageCommand::Band(band) => stage.band = band,
        StageCommand::Divider(id, percent) => {
            let divider = (stage.dividers.iter_mut())
                .find(|d| d.id == id)
                .ok_or_else(|| ControlError::Unknown(format!("there is no divider {id}")))?;
            divider.percent = u8::try_from(percent.clamp(10, 90)).unwrap_or(50);
        }
        StageCommand::Move { lane, onto, to } => {
            if !["left", "right", "top", "bottom", "middle"].contains(&to.as_str()) {
                return Err(wrong("a place on a box"));
            }
            lane_of(stage, &onto)?;
            let lane = lane_of(stage, &lane)?.letter.clone();
            stage.layout = format!("{onto}|{lane}");
        }
        StageCommand::Layout(layout) => {
            if layout.trim().is_empty() {
                return Err(wrong("a layout"));
            }
            stage.layout = layout;
        }
        StageCommand::NewLane(with) => {
            if stage.lanes.len() >= 6 {
                return Err(ControlError::Rejected("six lanes at most".into()));
            }
            let letter = ["A", "B", "C", "D", "E", "F"]
                .into_iter()
                .find(|l| !stage.lanes.iter().any(|lane| lane.letter == *l))
                .unwrap_or("F");
            let mut lane = LaneDto {
                letter: letter.into(),
                shows: with.shows.clone().unwrap_or_else(|| "notes".into()),
                ..LaneDto::default()
            };
            if let Some(part) = with.part {
                let part = stage
                    .parts
                    .get_mut(part)
                    .ok_or_else(|| ControlError::Unknown("no such part".into()))?;
                if let Some(old) = part.lane.replace(letter.into()) {
                    for lane in &mut stage.lanes {
                        if lane.letter == old {
                            lane.parts.retain(|&p| Some(p) != with.part);
                        }
                    }
                }
                lane.parts.push(with.part.unwrap_or_default());
                lane.sounds = true;
            }
            stage.lanes.push(lane);
            stage.lanes.sort_by(|a, b| a.letter.cmp(&b.letter));
        }
        StageCommand::RemoveLane(letter) => {
            let letter = lane_of(stage, &letter)?.letter.clone();
            stage.lanes.retain(|l| l.letter != letter);
            for part in &mut stage.parts {
                if part.lane.as_deref() == Some(letter.as_str()) {
                    part.lane = None;
                }
            }
        }
        StageCommand::ClearLanes => {
            // As the app: the lanes of notes go with their parts, those of chords and lyrics stay.
            stage.parts.iter_mut().for_each(|p| p.lane = None);
            stage.lanes.retain(|l| l.shows != "notes");
        }
        StageCommand::RenameLane(letter, name) => lane_of(stage, &letter)?.name = name,
        StageCommand::SwapLetters(a, b) => {
            let a = lane_of(stage, &a)?.letter.clone();
            let b = lane_of(stage, &b)?.letter.clone();
            let swapped = |letter: &mut String| {
                if *letter == a {
                    letter.clone_from(&b);
                } else if *letter == b {
                    letter.clone_from(&a);
                }
            };
            stage.lanes.iter_mut().for_each(|l| swapped(&mut l.letter));
            stage
                .parts
                .iter_mut()
                .filter_map(|p| p.lane.as_mut())
                .for_each(swapped);
            stage.lanes.sort_by(|x, y| x.letter.cmp(&y.letter));
        }
        StageCommand::LaneSetting {
            lane,
            setting,
            value,
        } => {
            if setting == "wait" {
                let lane = lane_of(stage, &lane)?;
                let (letter, can, on) = (lane.letter.clone(), lane.can_wait, lane.wait);
                match value {
                    _ if !can => return Err(wrong("a lane of notes")),
                    None | Some(ControlValue::Bool(true)) => {
                        for lane in &mut stage.lanes {
                            lane.wait = lane.letter == letter;
                        }
                    }
                    Some(ControlValue::Bool(false)) if on => {
                        return Err(ControlError::Rejected(
                            "make another lane the one waited on".into(),
                        ));
                    }
                    Some(ControlValue::Bool(false)) => {}
                    Some(_) => return Err(wrong("a switch's value")),
                }
                return Ok(());
            }
            let lane = lane_of(stage, &lane)?;
            match setting.as_str() {
                "i-play" => switch(&mut lane.i_play, value)?,
                "solo" => switch(&mut lane.solo, value)?,
                "hide" => switch(&mut lane.hidden, value)?,
                "shows" => match value {
                    Some(ControlValue::Name(shows)) if shows == "notes" || shows == "chords" => {
                        lane.shows = shows;
                    }
                    _ => return Err(wrong("what a lane shows")),
                },
                _ => return Err(ControlError::Unknown(format!("a lane has no `{setting}`"))),
            }
        }
        StageCommand::PartSetting {
            part,
            setting,
            value,
        } => {
            let letters: Vec<String> = stage.lanes.iter().map(|l| l.letter.clone()).collect();
            let part = stage
                .parts
                .get_mut(part)
                .ok_or_else(|| ControlError::Unknown(format!("there is no part {part}")))?;
            match (setting.as_str(), value) {
                ("mute", value) => switch(&mut part.muted, value)?,
                ("solo", value) => switch(&mut part.solo, value)?,
                ("lane", Some(ControlValue::Name(lane))) if lane == "none" => part.lane = None,
                ("lane", Some(ControlValue::Name(lane))) if letters.contains(&lane) => {
                    part.lane = Some(lane);
                }
                ("color", None) => {
                    part.own_color = false;
                    part.color = "#808080".into();
                }
                ("color", Some(ControlValue::Name(color)))
                    if color.len() == 7 && color.starts_with('#') =>
                {
                    part.own_color = true;
                    part.color = color;
                }
                ("lane" | "color", _) => return Err(wrong("a value it takes")),
                _ => return Err(ControlError::Unknown(format!("a part has no `{setting}`"))),
            }
        }
        StageCommand::ChordPart(part) => {
            if part.is_some_and(|p| p >= stage.parts.len()) {
                return Err(ControlError::Unknown("there is no such part".into()));
            }
            for (i, each) in stage.parts.iter_mut().enumerate() {
                each.chord_part = Some(i) == part;
            }
        }
        StageCommand::Spotlight(part) => {
            if part >= stage.parts.len() {
                return Err(ControlError::Unknown("there is no such part".into()));
            }
        }
        StageCommand::SpotlightLane(letter) | StageCommand::OpenLane(letter, _) => {
            lane_of(stage, &letter)?;
        }
        StageCommand::Pick(part) => {
            if part >= stage.parts.len() {
                return Err(ControlError::Unknown("there is no such part".into()));
            }
        }
        StageCommand::Reset => *stage = first_stage(),
    }
    // A part's lane and a lane's parts agree.
    for lane in &mut stage.lanes {
        let letter = lane.letter.clone();
        lane.parts = (stage.parts.iter().enumerate())
            .filter(|(_, p)| p.lane.as_deref() == Some(letter.as_str()))
            .map(|(i, _)| i)
            .collect();
    }
    boxes(stage);
    Ok(())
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

/// Who a test server started with [`crate::Server::start_seen_from`] sees a connection as
/// coming from: an address of the home network, which a test changes between connections to be
/// another device. The connection's own port is kept.
///
/// The address is the test's, held here: nothing a client sends reaches it.
#[derive(Debug, Clone)]
pub struct Peer(Arc<Mutex<IpAddr>>);

impl Peer {
    /// Connections from `ip`, such as `192.168.1.23`.
    #[must_use]
    pub fn new(ip: impl Into<IpAddr>) -> Self {
        Self(Arc::new(Mutex::new(ip.into())))
    }

    /// Connections accepted from now on come from `ip`.
    pub fn set(&self, ip: impl Into<IpAddr>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = ip.into();
    }

    /// The address a connection from `real` is seen from.
    fn seen(&self, real: SocketAddr) -> SocketAddr {
        SocketAddr::new(
            *self.0.lock().unwrap_or_else(PoisonError::into_inner),
            real.port(),
        )
    }
}

/// A loopback listener whose connections are seen from a [`Peer`], for
/// [`crate::Server::start_seen_from`].
#[derive(Debug)]
pub struct SeenFrom {
    listener: tokio::net::TcpListener,
    peer: Peer,
}

impl SeenFrom {
    /// Accepts on `listener`, each connection seen from `peer`.
    #[must_use]
    pub fn new(listener: tokio::net::TcpListener, peer: Peer) -> Self {
        Self { listener, peer }
    }
}

impl axum::serve::Listener for SeenFrom {
    type Io = tokio::net::TcpStream;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        let (io, real) = axum::serve::Listener::accept(&mut self.listener).await;
        (io, self.peer.seen(real))
    }

    fn local_addr(&self) -> std::io::Result<Self::Addr> {
        self.listener.local_addr()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closed_port_refuses() {
        let closed = ClosedPort::new().expect("a port");
        for _ in 0..3 {
            let refused = TcpStream::connect(("127.0.0.1", closed.port())).expect_err("refused");
            assert_eq!(refused.kind(), std::io::ErrorKind::ConnectionRefused);
        }
    }
}
