//! What the library remembers between starts, in `settings.json`, and where its files are.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The settings file's name, in the data folder.
pub const SETTINGS_FILE: &str = "settings.json";

/// What a library is called until its owner names it.
pub const DEFAULT_NAME: &str = "Song library";

/// The longest name kept, in characters: what a list shows, and what an announcement holds.
pub const NAME_CHARS: usize = 40;

/// Where the library keeps its files: one folder, and every path it writes is named here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dirs {
    /// The folder.
    pub root: PathBuf,
}

impl Dirs {
    /// Everything in `dir`, which is what `--data-dir` asks for.
    pub fn at(dir: impl Into<PathBuf>) -> Self {
        Self { root: dir.into() }
    }

    /// The per-user data folder's `PianoMachine Library` (`pianomachine-library` on Linux), beside
    /// the app's own; `None` where the platform names no home, when `--data-dir` is the only way.
    pub fn discover() -> Option<Self> {
        let name = if cfg!(any(windows, target_os = "macos")) {
            "PianoMachine Library"
        } else {
            "pianomachine-library"
        };
        directories::BaseDirs::new().map(|dirs| Self::at(dirs.data_dir().join(name)))
    }

    /// The settings file.
    #[must_use]
    pub fn settings_file(&self) -> PathBuf {
        self.root.join(SETTINGS_FILE)
    }

    /// The packages, which devices copy: only `.pmpkg` files are read from it.
    #[must_use]
    pub fn packages_dir(&self) -> PathBuf {
        self.root.join("packages")
    }

    /// Where a package sent lands while it arrives.
    #[must_use]
    pub fn upload_dir(&self) -> PathBuf {
        self.root.join("upload")
    }

    /// The log, which repeats the console's lines, the code the library made among them.
    #[must_use]
    pub fn log_file(&self) -> PathBuf {
        self.root.join("pm-library.log")
    }

    /// Where the window's webview keeps its profile (WebView2's, on Windows): in the library's own
    /// folder, never beside the executable.
    #[must_use]
    pub fn webview_dir(&self) -> PathBuf {
        self.root.join("webview")
    }

    /// Makes the folders a library needs.
    ///
    /// # Errors
    ///
    /// When one cannot be made.
    pub fn create(&self) -> io::Result<()> {
        std::fs::create_dir_all(self.packages_dir())?;
        std::fs::create_dir_all(self.upload_dir())
    }
}

/// The settings file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// This library's id, which a device anchors on: made once, at the first start, as the app's.
    pub id: String,
    /// What a list calls it.
    pub name: String,
    /// What changes it: adding and removing packages, its name, its read password. Six digits made
    /// at the first start, as the app's code is, or the password its owner chose ([`Self::chosen`]).
    pub code: String,
    /// Whether [`Self::code`] is a password the owner chose on the page, which nothing prints or
    /// shows, rather than the code the library made.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub chosen: bool,
    /// The read password's hash, or `None` for a library anybody on the home network may read.
    pub read_password_hash: Option<String>,
    /// Raised to end every read token at once, when the read password is set or cleared.
    pub read_epoch: u64,
    /// Whether the first start on macOS has asked about starting at sign-in, whatever the answer:
    /// the answer itself is the registration, which the system holds (`autostart`).
    pub autostart_asked: bool,
}

impl Settings {
    /// The settings in `dirs`, made and written at the first start: a new id and a new code.
    /// A file that does not read is kept aside as `settings.json.bad` and new settings made, so a
    /// broken file never stops the library; its devices then see a new library.
    ///
    /// # Errors
    ///
    /// When the settings cannot be written.
    pub fn load_or_create(dirs: &Dirs) -> io::Result<Self> {
        let path = dirs.settings_file();
        let mut settings = match std::fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice::<Self>(&bytes) {
                Ok(settings) => settings,
                Err(error) => {
                    tracing::warn!(%error, "the settings do not read; starting afresh");
                    let _ = std::fs::rename(&path, path.with_extension("json.bad"));
                    Self::default()
                }
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => Self::default(),
            Err(error) => return Err(error),
        };
        let before = settings.clone();
        if !pm_api::discover::is_id(&settings.id) {
            settings.id = pm_api::discover::new_id();
        }
        if settings.name.trim().is_empty() {
            settings.name = DEFAULT_NAME.to_owned();
        }
        let reads = if settings.chosen {
            pm_api::auth::is_password(&settings.code)
        } else {
            pm_api::auth::is_code(&settings.code)
        };
        if !reads {
            settings.new_code();
        }
        if settings != before {
            settings.save(dirs)?;
        }
        Ok(settings)
    }

    /// Keeps `password`, chosen on the page, as what changes the library, in place of the code it
    /// made.
    pub fn choose_password(&mut self, password: &str) {
        password.clone_into(&mut self.code);
        self.chosen = true;
    }

    /// Drops what changed the library, a password its owner chose included, for a code made now:
    /// the way back in when it is forgotten (`--reset-password`).
    pub fn new_code(&mut self) {
        self.code = pm_api::auth::new_code();
        self.chosen = false;
    }

    /// Writes the settings, all at once: to a file beside them, then renamed over them.
    ///
    /// # Errors
    ///
    /// When the file cannot be written.
    pub fn save(&self, dirs: &Dirs) -> io::Result<()> {
        let path = dirs.settings_file();
        let json = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        write_whole(&path, &json)
    }
}

/// Writes `bytes` to `path` whole or not at all.
fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let partial = path.with_extension("partial");
    std::fs::write(&partial, bytes)?;
    std::fs::rename(&partial, path)
}

/// `name` as kept: trimmed, cut to [`NAME_CHARS`], [`DEFAULT_NAME`] for none.
#[must_use]
pub fn clean_name(name: &str) -> String {
    let name: String = name.trim().chars().take(NAME_CHARS).collect();
    if name.is_empty() {
        DEFAULT_NAME.to_owned()
    } else {
        name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_start_makes_an_id_and_a_code_and_the_next_keeps_them() {
        let dir = std::env::temp_dir().join(format!("pm-library-settings-{}", std::process::id()));
        let dirs = Dirs::at(&dir);
        let first = Settings::load_or_create(&dirs).expect("made");
        assert!(pm_api::discover::is_id(&first.id));
        assert!(pm_api::auth::is_code(&first.code));
        assert_eq!(first.name, DEFAULT_NAME);
        assert_eq!(Settings::load_or_create(&dirs).expect("read"), first);

        std::fs::write(dirs.settings_file(), b"{ not json").unwrap();
        let fresh = Settings::load_or_create(&dirs).expect("made again");
        assert_ne!(fresh.id, first.id, "a broken file is a new library");
        assert!(dir.join("settings.json.bad").is_file(), "kept aside");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_password_chosen_is_kept_until_a_new_code_is_made() {
        let dir = std::env::temp_dir().join(format!("pm-library-chosen-{}", std::process::id()));
        let dirs = Dirs::at(&dir);
        let mut settings = Settings::load_or_create(&dirs).expect("made");
        let read = || std::fs::read_to_string(dirs.settings_file()).expect("written");
        assert!(!read().contains("chosen"), "only once there is one");

        settings.choose_password("Fur;Elise");
        settings.save(&dirs).expect("saved");
        let kept = Settings::load_or_create(&dirs).expect("read");
        assert_eq!((kept.code.as_str(), kept.chosen), ("Fur;Elise", true));
        assert_eq!(kept.id, settings.id, "the same library");

        settings.new_code();
        settings.save(&dirs).expect("saved");
        let kept = Settings::load_or_create(&dirs).expect("read");
        assert!(pm_api::auth::is_code(&kept.code) && !kept.chosen);

        // Typed into the file by hand: one the routes would refuse is a new code.
        settings.choose_password("two words");
        settings.save(&dirs).expect("saved");
        let kept = Settings::load_or_create(&dirs).expect("read");
        assert!(pm_api::auth::is_code(&kept.code) && !kept.chosen);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn every_file_is_inside_the_folder() {
        let dirs = Dirs::at("/srv/pm-library");
        for path in [
            dirs.settings_file(),
            dirs.packages_dir(),
            dirs.upload_dir(),
            dirs.log_file(),
            dirs.webview_dir(),
        ] {
            assert!(path.starts_with("/srv/pm-library"), "{}", path.display());
        }
    }

    #[test]
    fn a_name_is_trimmed_and_cut_and_never_empty() {
        assert_eq!(clean_name("  Den  "), "Den");
        assert_eq!(clean_name("   "), DEFAULT_NAME);
        assert_eq!(clean_name(&"x".repeat(60)).chars().count(), NAME_CHARS);
    }
}
