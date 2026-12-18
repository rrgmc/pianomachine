//! The library behind the app's routes: its packages, its settings, its read password and its
//! announcement.
//!
//! **The app's routes, with the same meaning.** [`LibraryHost`] is `pm_api::Controller` for a
//! library: `GET /packages` lists what it holds, `POST /admin/packages/upload` adds a package and
//! `DELETE /admin/packages/{id}` takes one away. What only an app with a screen does (a song open,
//! its lanes, the transport, the favorites) answers `unavailable`, as KaraokeMachine's library
//! answers a machine's routes it has no use for.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, RwLock};
use std::time::SystemTime;

use pm_api::dto::{
    ControlValue, DiscoveryDto, FolderCommand, FolderDto, LanguageDto, NowPlayingDto, PackageDto,
    PanelDto, SongPageDto, SongSearch, StageCommand, StageDto, TransportCommand, ViewCommand,
};
use pm_api::{ControlError, Controller, FileOut};
use pm_pkg::{Package, SongEntry};
use sm_mirror::Manifest;
use sm_web_guard::PasswordGate;

use crate::settings::{Dirs, Settings};

/// What a library says to a request only an app with a screen can answer.
const NO_SCREEN: &str = "a song library has no screen: open a PianoMachine for that";

/// What the packages folder looked like: each file's name, size and time of change.
type Look = Vec<(String, u64, Option<SystemTime>)>;

/// A package's file in the library's folder, by its id.
#[derive(Debug, Clone)]
struct Held {
    path: PathBuf,
    package: Package,
}

/// The library, as the routes reach it.
#[derive(Debug)]
pub struct LibraryHost {
    dirs: Dirs,
    version: String,
    settings: Mutex<Settings>,
    read: Arc<PasswordGate>,
    /// Adding and removing packages, one at a time, so two at once never sweep each other's file.
    placing: Mutex<()>,
    /// The packages folder's manifest, and what the folder looked like when it was made: hashing
    /// every package for each device's every look would read the whole folder each time.
    manifest: RwLock<Option<(Look, Arc<Manifest>)>>,
    /// The announcement on the home network, made again when what it says changes.
    advert: Mutex<Option<pm_api::discover::Advert>>,
    /// The port it listens on, once it does, for the announcement.
    port: Mutex<Option<u16>>,
}

impl LibraryHost {
    /// The library in `dirs`, of build `version`, with the settings read from there.
    #[must_use]
    pub fn new(dirs: Dirs, version: &str, settings: Settings) -> Self {
        let read = PasswordGate::read()
            .with_hash(settings.read_password_hash.clone())
            .with_epoch(settings.read_epoch);
        Self {
            dirs,
            version: version.to_owned(),
            settings: Mutex::new(settings),
            read: Arc::new(read),
            placing: Mutex::new(()),
            manifest: RwLock::new(None),
            advert: Mutex::new(None),
            port: Mutex::new(None),
        }
    }

    /// Its folders.
    #[must_use]
    pub fn dirs(&self) -> &Dirs {
        &self.dirs
    }

    /// The settings as they are now.
    #[must_use]
    pub fn settings(&self) -> Settings {
        self.settings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The build's version.
    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    /// The read password's gate, which the copy's routes pass through.
    #[must_use]
    pub fn read_gate(&self) -> Arc<PasswordGate> {
        Arc::clone(&self.read)
    }

    /// Changes the settings with `change` and writes them; the announcement is made again, since
    /// it says the name and whether reading needs a password.
    ///
    /// # Errors
    ///
    /// When they cannot be written; nothing is changed then.
    pub fn change(&self, change: impl FnOnce(&mut Settings)) -> std::io::Result<Settings> {
        let mut settings = self.settings.lock().unwrap_or_else(PoisonError::into_inner);
        let mut next = settings.clone();
        change(&mut next);
        next.save(&self.dirs)?;
        *settings = next.clone();
        drop(settings);
        self.read.set_hash(next.read_password_hash.clone());
        self.read.set_epoch(next.read_epoch);
        self.announce();
        Ok(next)
    }

    /// Announces the library on the home network at `port`, and again whenever what the
    /// announcement says changes. Nothing where there is no mDNS (`PM_NO_MDNS`).
    pub fn advertise(&self, port: u16) {
        *self.port.lock().unwrap_or_else(PoisonError::into_inner) = Some(port);
        self.announce();
    }

    /// Takes the announcement off the home network, for a library that is stopping: devices stop
    /// seeing it before it stops answering. Nothing announces it again, not even a rename.
    pub fn withdraw(&self) {
        *self.port.lock().unwrap_or_else(PoisonError::into_inner) = None;
        self.advert
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
    }

    fn announce(&self) {
        let Some(port) = *self.port.lock().unwrap_or_else(PoisonError::into_inner) else {
            return;
        };
        let settings = self.settings();
        let what = pm_api::discover::Announcement {
            id: settings.id,
            name: settings.name,
            version: self.version.clone(),
            port,
        };
        let auth = if self.read.is_set() { "1" } else { "0" };
        let mut advert = self.advert.lock().unwrap_or_else(PoisonError::into_inner);
        // The old one withdrawn first, so the two never answer at once.
        advert.take();
        *advert = pm_api::discover::Advert::start_as(
            &pm_api::discover::LIBRARY_SERVICE,
            &what,
            &[("auth", auth.to_owned())],
        );
    }

    /// The packages folder's manifest, made again only when the folder changed.
    ///
    /// # Errors
    ///
    /// When the folder cannot be read.
    pub fn manifest(&self) -> std::io::Result<Arc<Manifest>> {
        let dir = self.dirs.packages_dir();
        let look = look_at(&dir)?;
        if let Some((seen, manifest)) = self
            .manifest
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            && *seen == look
        {
            return Ok(Arc::clone(manifest));
        }
        let manifest = Arc::new(Manifest::of_dir(&dir)?);
        *self
            .manifest
            .write()
            .unwrap_or_else(PoisonError::into_inner) = Some((look, Arc::clone(&manifest)));
        Ok(manifest)
    }

    /// Every package in the folder, in name order; one that does not read is logged and left
    /// out, as the app's catalog leaves it.
    fn held(&self) -> Vec<Held> {
        let dir = self.dirs.packages_dir();
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return Vec::new();
        };
        let mut paths: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| is_package(p))
            .collect();
        paths.sort();
        paths
            .into_iter()
            .filter_map(|path| match Package::open(&path) {
                Ok(package) => Some(Held { path, package }),
                Err(error) => {
                    tracing::warn!(package = %path.display(), %error, "a package does not read");
                    None
                }
            })
            .collect()
    }

    /// How many packages and songs it holds.
    #[must_use]
    pub fn counts(&self) -> (usize, usize) {
        let held = self.held();
        let songs = held.iter().map(|h| h.package.manifest.songs.len()).sum();
        (held.len(), songs)
    }

    /// Puts the package at `path` in the folder under its own name, replacing any other version
    /// of it (the same id), and answers what came of it.
    fn place(&self, path: &Path, sent_as: &str) -> Result<String, ControlError> {
        let package = Package::open(path)
            .map_err(|e| ControlError::Rejected(format!("{sent_as} is not a package: {e}")))?;
        let meta = &package.manifest.package;
        let dir = self.dirs.packages_dir();
        let destination = dir.join(format!("{}.pmpkg", meta.file_stem()));
        let _placing = self.placing.lock().unwrap_or_else(PoisonError::into_inner);
        let others: Vec<PathBuf> = self
            .held()
            .into_iter()
            .filter(|h| h.package.manifest.package.id == meta.id && h.path != destination)
            .map(|h| h.path)
            .collect();
        let replaced = destination.exists() || !others.is_empty();
        // Under a name the copy's manifest never lists, then renamed, so a device never copies a
        // package half written; the rename replaces an older version of the same name.
        let partial = dir.join(format!("{}{}", sm_mirror::TEMP_PREFIX, random_name()));
        let cannot = |e: std::io::Error| {
            ControlError::Unavailable(format!("the package cannot be kept: {e}"))
        };
        std::fs::create_dir_all(&dir).map_err(cannot)?;
        std::fs::copy(path, &partial)
            .and_then(|_| std::fs::rename(&partial, &destination))
            .map_err(|e| {
                let _ = std::fs::remove_file(&partial);
                cannot(e)
            })?;
        // Only once the new one is in place, so a failed copy keeps the old.
        for other in others {
            if let Err(error) = std::fs::remove_file(&other) {
                tracing::warn!(package = %other.display(), %error, "an old version stays");
            }
        }
        let songs = package.manifest.songs.len();
        tracing::info!(id = %meta.id, songs, replaced, "package added");
        Ok(if replaced {
            format!("{}: replaced, {songs} songs.", meta.name)
        } else {
            format!("{}: added, {songs} songs.", meta.name)
        })
    }
}

/// What the folder looks like, cheaply: each file's name, size and time of change.
fn look_at(dir: &Path) -> std::io::Result<Look> {
    let mut look = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let meta = entry.metadata()?;
        look.push((
            entry.file_name().to_string_lossy().into_owned(),
            meta.len(),
            meta.modified().ok(),
        ));
    }
    look.sort();
    Ok(look)
}

/// Whether `path` names a package by its extension.
fn is_package(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("pmpkg"))
}

/// Sixteen hex digits from the system's randomness.
pub(crate) fn random_name() -> String {
    let mut bytes = [0_u8; 8];
    let _ = getrandom::fill(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn no_screen<T>() -> Result<T, ControlError> {
    Err(ControlError::Unavailable(NO_SCREEN.to_owned()))
}

impl Controller for LibraryHost {
    fn discovery(&self) -> Option<DiscoveryDto> {
        let settings = self.settings();
        Some(DiscoveryDto {
            v: pm_api::discover::PROTOCOL_VERSION,
            app: pm_api::discover::LIBRARY_APP.to_owned(),
            id: settings.id,
            name: settings.name,
            version: self.version.clone(),
            auth: Some(self.read.is_set()),
        })
    }

    fn set_password(&self, password: &str) -> Result<(), ControlError> {
        self.change(|s| s.choose_password(password)).map_err(|e| {
            ControlError::Unavailable(format!("the settings cannot be written: {e}"))
        })?;
        tracing::info!("the password that changes the library is one its owner chose");
        Ok(())
    }

    fn remove_package(&self, id: &str) -> Result<String, ControlError> {
        let _placing = self.placing.lock().unwrap_or_else(PoisonError::into_inner);
        let held: Vec<Held> = self
            .held()
            .into_iter()
            .filter(|h| h.package.manifest.package.id == id)
            .collect();
        let Some(first) = held.first() else {
            return Err(ControlError::Unknown(format!(
                "this library has no package {id}"
            )));
        };
        let name = first.package.manifest.package.name.clone();
        for h in &held {
            std::fs::remove_file(&h.path).map_err(|e| {
                ControlError::Unavailable(format!("{name} cannot be taken away: {e}"))
            })?;
        }
        tracing::info!(%id, "package removed");
        Ok(format!("{name}: taken away."))
    }

    fn play_upload(
        &self,
        _midi: Vec<u8>,
        _entry: SongEntry,
    ) -> Result<NowPlayingDto, ControlError> {
        no_screen()
    }

    fn packages(&self) -> Result<Vec<PackageDto>, ControlError> {
        Ok(self
            .held()
            .into_iter()
            .map(|h| {
                let meta = &h.package.manifest.package;
                PackageDto {
                    id: meta.id.clone(),
                    name: meta.name.clone(),
                    version: meta.version.clone(),
                    songs: h.package.manifest.songs.len(),
                    folder: false,
                    library: false,
                }
            })
            .collect())
    }

    fn folders(&self) -> Result<Vec<FolderDto>, ControlError> {
        Ok(Vec::new())
    }

    fn upload_dir(&self) -> PathBuf {
        self.dirs.upload_dir()
    }

    fn add_file(&self, path: &Path, name: &str) -> Result<String, ControlError> {
        if !is_package(Path::new(name)) {
            return Err(ControlError::Rejected(format!(
                "{name}: a song library takes packages (.pmpkg) only"
            )));
        }
        self.place(path, name)
    }

    fn favorites(&self) -> Result<FileOut, ControlError> {
        no_screen()
    }

    fn add_favorites(
        &self,
        _text: &str,
        _name: &str,
        _into: Option<usize>,
    ) -> Result<String, ControlError> {
        no_screen()
    }

    fn song_views(&self) -> Result<FileOut, ControlError> {
        no_screen()
    }

    fn add_song_views(&self, _text: &str) -> Result<String, ControlError> {
        no_screen()
    }

    fn set_control(
        &self,
        _panel: &str,
        _control: &str,
        _value: Option<ControlValue>,
    ) -> Result<PanelDto, ControlError> {
        no_screen()
    }

    fn transport(&self, _command: TransportCommand) -> Result<(), ControlError> {
        no_screen()
    }

    fn songs(&self, _search: SongSearch) -> Result<SongPageDto, ControlError> {
        no_screen()
    }

    fn languages(&self) -> Result<Vec<LanguageDto>, ControlError> {
        no_screen()
    }

    fn open_song(&self, _key: &str) -> Result<NowPlayingDto, ControlError> {
        no_screen()
    }

    fn browse(&self, _browsing: bool) -> Result<(), ControlError> {
        no_screen()
    }

    fn show_panel(&self, _panel: Option<String>) -> Result<(), ControlError> {
        no_screen()
    }

    fn favorites_folder(&self, _command: FolderCommand) -> Result<String, ControlError> {
        no_screen()
    }

    fn song_view(&self, _command: ViewCommand) -> Result<String, ControlError> {
        no_screen()
    }

    fn stage(&self, _command: StageCommand) -> Result<StageDto, ControlError> {
        no_screen()
    }
}
