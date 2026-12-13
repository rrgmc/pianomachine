//! An in-memory app, so the HTTP surface can be driven with no window, no audio and no catalog.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use pm_pkg::SongEntry;

use crate::dto::{
    AppDto, ControlDto, ControlValue, FolderDto, GroupDto, NowPlayingDto, NumberDto, PackageDto,
    PanelDto, RowDto, SongDto, TransportCommand, TransportDto,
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
}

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
                ..Held::default()
            }),
            live: Arc::new(Live::new(AppDto {
                name: "PianoMachine".into(),
                version: "0.0.0-test".into(),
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
            song: state.song,
            transport: state.transport,
            setup: state.setup,
            panels: vec![self.practice()],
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
        Ok(vec![
            FolderDto {
                index: 0,
                name: "Favorites".into(),
                songs: 3,
            },
            FolderDto {
                index: 1,
                name: "Recital".into(),
                songs: 0,
            },
        ])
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
