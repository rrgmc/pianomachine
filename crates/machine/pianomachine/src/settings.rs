//! `settings.json`: what the app remembers between runs.
//!
//! One file in the per-user config folder (`%APPDATA%\PianoMachine\settings.json` on Windows), as
//! KaraokeMachine's. **Every field has a default and nothing is required**: a file from an older
//! build, edited by hand or deleted still starts the app, with missing keys at their defaults and
//! unknown ones ignored. A file that does not parse is kept as `settings.json.bad` and the defaults
//! are used.
//!
//! The file is written when the person changes a setting in the app, not at the start. A command
//! line switch applies to its run only and is not written. `PM_SETTINGS` names another file for
//! this run, and set but empty keeps none, so tests and trial runs leave a person's settings alone.

use std::path::{Path, PathBuf};

use pm_display::{RollChords, Scheme};
use serde::{Deserialize, Serialize};

/// The environment variable naming the file this run's settings live in.
pub const ENV: &str = "PM_SETTINGS";

/// The settings shape this build writes.
pub const CURRENT_SETTINGS_VERSION: u32 = 1;

fn current_settings_version() -> u32 {
    CURRENT_SETTINGS_VERSION
}

/// Everything the app remembers: the switches of the control strip that are the player's, not
/// a song's. The speed, the transpose, the loop and the parts belong to the song open, and are not
/// here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Which settings shape this file was written in.
    #[serde(default = "current_settings_version")]
    pub settings_version: u32,
    /// The metronome and the count-in.
    pub practice: PracticeSettings,
    /// What the screen shows.
    pub display: DisplaySettings,
    /// The language the app speaks, as a tag (`en`, `pt-BR`), chosen with Ctrl+L. Unset follows
    /// the system's; a tag this build has no catalog for reads as unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// The views folder, where the song views live, chosen in the Views list; when none,
    /// `views::default_folder`'s.
    pub views_folder: Option<String>,
    /// The sound bank file chosen in the Settings panel; when none, the downloaded Colombo bank,
    /// else the bundled one. `--soundfont` and `PM_SOUNDFONT` win over it for their run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub soundfont: Option<String>,
    /// The songs opened from the song list, most recent first, by their catalog key
    /// (`pm_pkg::CatalogSong::key`); at most [`RECENT_MOST`].
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub recent: Vec<String>,
    /// The songs starred in the song list, by their catalog key, in the order starred.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub favorites: Vec<String>,
}

/// How many songs the song list's Recent keeps.
pub const RECENT_MOST: usize = 50;

impl Default for Settings {
    fn default() -> Self {
        Self {
            settings_version: CURRENT_SETTINGS_VERSION,
            practice: PracticeSettings::default(),
            display: DisplaySettings::default(),
            locale: None,
            views_folder: None,
            soundfont: None,
            recent: Vec::new(),
            favorites: Vec::new(),
        }
    }
}

/// The metronome and the count-in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PracticeSettings {
    /// Whether a click sounds on every beat (M).
    pub metronome: bool,
    /// Whether playing from the start or from A counts a bar in first (Shift+M).
    pub count_in: bool,
    /// How loud the clicks are, in percent of their own level.
    pub click_volume: u16,
}

impl Default for PracticeSettings {
    fn default() -> Self {
        Self {
            metronome: false,
            count_in: true,
            click_volume: 100,
        }
    }
}

/// What the screen shows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DisplaySettings {
    /// Whether the lyrics are shown (L).
    pub lyrics: bool,
    /// Whether falling notes carry their names (K).
    pub note_names: bool,
    /// Whether every note of a run of one key is named, not only the first (Shift+K).
    pub repeated_names: bool,
    /// Whether the keys fit the section of the song being played (Z), rather than the whole song.
    pub auto_fit: bool,
    /// Whether the drum lanes are shown whenever the song has drums (D), rather than only while a
    /// part with drums is played.
    pub drums_always: bool,
    /// Whether the parts list lights a part while its note sounds (N).
    pub part_lights: bool,
    /// Whether the Parts panel shows each part's timeline in place of its roles (G).
    pub part_timelines: bool,
    /// How notes are colored (F1, F2), as `--colors` names it: `pitch` or `part`.
    pub colors: String,
    /// Whether the General MIDI instrument names that name a part are said in the app's language
    /// (Ctrl+Shift+L), rather than in their original English.
    pub translate_instruments: bool,
    /// Whether the chord symbols a song marks are drawn over its lyrics (Settings, experimental).
    pub chords: bool,
    /// Which chords the piano rolls show (Settings, experimental), as `--roll-chords` names it:
    /// `off`, `chart`, `detected` or `struck`.
    pub roll_chords: String,
    /// Whether a line falls across the rolls at every beat, the bar's first in a color of its own
    /// (Settings, experimental).
    pub beat_lines: bool,
    /// Whether, with chords on the rolls, the chord that last reached the keyboard is named in each
    /// roll's top-right corner (Settings, experimental).
    pub last_chord: bool,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            lyrics: true,
            note_names: true,
            repeated_names: true,
            auto_fit: true,
            drums_always: false,
            part_lights: true,
            part_timelines: false,
            colors: scheme_name(Scheme::default()).to_owned(),
            translate_instruments: true,
            chords: false,
            roll_chords: RollChords::Off.name().to_owned(),
            beat_lines: false,
            last_chord: false,
        }
    }
}

impl DisplaySettings {
    /// The color scheme named; the default for a name this build does not know.
    pub fn scheme(&self) -> Scheme {
        Scheme::from_name(&self.colors).unwrap_or_default()
    }

    /// Which chords the piano rolls show; none for a name this build does not know.
    pub fn roll_chords(&self) -> RollChords {
        RollChords::from_name(&self.roll_chords).unwrap_or_default()
    }

    /// Names `scheme`.
    pub fn set_scheme(&mut self, scheme: Scheme) {
        scheme_name(scheme).clone_into(&mut self.colors);
    }
}

/// The name `--colors` and the file give `scheme`.
fn scheme_name(scheme: Scheme) -> &'static str {
    match scheme {
        Scheme::PitchClass => "pitch",
        Scheme::Part => "part",
    }
}

/// The settings file, or `None` when this run keeps none.
pub fn file() -> Option<PathBuf> {
    if let Some(named) = std::env::var_os(ENV) {
        return (!named.is_empty()).then(|| PathBuf::from(named));
    }
    if cfg!(test) {
        return None;
    }
    if let Some(dirs) = crate::ioscfg::dirs() {
        return Some(dirs.support.join("settings.json"));
    }
    let name = if cfg!(any(windows, target_os = "macos")) {
        "PianoMachine"
    } else {
        "pianomachine"
    };
    directories::BaseDirs::new().map(|dirs| dirs.config_dir().join(name).join("settings.json"))
}

impl Settings {
    /// This run's settings: the file's, or the defaults when there is none.
    pub fn load() -> Self {
        file().map_or_else(Self::default, |file| Self::read(&file))
    }

    /// The settings in `file`; the defaults when it is missing, and when it does not parse, which
    /// moves it aside as `settings.json.bad`.
    pub fn read(file: &Path) -> Self {
        match std::fs::read_to_string(file) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_else(|error| {
                let broken = file.with_extension("json.bad");
                tracing::error!(
                    %error,
                    kept = %broken.display(),
                    "settings.json could not be read; starting from defaults"
                );
                let _ = std::fs::rename(file, &broken);
                Self::default()
            }),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(error) => {
                tracing::error!(%error, file = %file.display(), "settings.json could not be opened");
                Self::default()
            }
        }
    }

    /// Writes the settings to this run's file, if it keeps one. A failure is logged, not fatal:
    /// the app goes on with what it has.
    pub fn save(&self) {
        if let Some(file) = file()
            && let Err(error) = self.write(&file)
        {
            tracing::warn!(%error, file = %file.display(), "cannot remember the settings");
        }
    }

    /// Writes the settings to `file`, stamped with this build's version: a temporary file and then
    /// a rename, so an interrupted write cannot leave half a file.
    pub fn write(&self, file: &Path) -> std::io::Result<()> {
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let stamped = Self {
            settings_version: CURRENT_SETTINGS_VERSION,
            ..self.clone()
        };
        let mut text = serde_json::to_string_pretty(&stamped)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
        text.push('\n');
        let temporary = file.with_extension("json.tmp");
        std::fs::write(&temporary, text)?;
        std::fs::rename(&temporary, file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pm-settings-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn auto_fit_is_on_by_default() {
        assert!(Settings::default().display.auto_fit);
        assert_eq!(Settings::default().display.scheme(), Scheme::default());
        let missing = folder("missing").join("settings.json");
        assert!(Settings::read(&missing).display.auto_fit);
    }

    #[test]
    fn a_setting_written_is_read_back() {
        let file = folder("round").join("settings.json");
        let mut settings = Settings::default();
        settings.display.auto_fit = false;
        settings.practice.metronome = true;
        settings.display.drums_always = true;
        settings.display.part_lights = false;
        settings.display.part_timelines = true;
        settings.display.set_scheme(Scheme::Part);
        settings.write(&file).unwrap();
        assert_eq!(Settings::read(&file), settings);
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn missing_keys_take_their_defaults() {
        let dir = folder("partial");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("settings.json");
        std::fs::write(&file, r#"{"display": {}, "unknown": 3}"#).unwrap();
        assert_eq!(Settings::read(&file), Settings::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_broken_file_is_kept_aside() {
        let dir = folder("broken");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("settings.json");
        std::fs::write(&file, "{ not json").unwrap();
        assert_eq!(Settings::read(&file), Settings::default());
        assert!(!file.exists());
        assert!(dir.join("settings.json.bad").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
