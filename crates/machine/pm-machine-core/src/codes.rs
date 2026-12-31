//! `codes/home-network.json`: the codes of the home network, kept apart from the settings.
//!
//! The code or password that opens this app's API, the id it announces itself by, and the codes of
//! the apps it controls are in a `codes` folder beside `settings.json`. **Android's backup leaves
//! that folder out** (`res/xml` of the Android app), and copies the settings: a code is of no use on
//! another device, and is not the backup's to hold. See `The codes of the home network stay out of
//! Android's backup` in `docs/decisions/interface.md`.
//!
//! The rest of the app sees them where they always were, in [`Settings`]: they are parted from it
//! as it is written, and joined to it as it is read ([`Settings::read`], [`Settings::write`]).
//!
//! **The settings file held them before.** What it still holds was written by such a build, the
//! latest to run, so it wins over what is here. The app writes the settings at its next start when
//! it holds any ([`Settings::held_codes`]), which parts them.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::settings::Settings;

/// The folder the backup leaves out, beside the settings file.
const FOLDER: &str = "codes";

/// The file in it.
const FILE_NAME: &str = "home-network.json";

/// What the file holds. Every field has a default, as the settings' do.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Codes {
    /// `ApiSettings::code`.
    #[serde(skip_serializing_if = "Option::is_none")]
    code: Option<String>,
    /// `ApiSettings::chosen`: the code is a password the person chose.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    chosen: bool,
    /// `ApiSettings::id`: a device restored from another's backup is another device.
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    /// The code of `Settings::remote`, the app controlled last.
    #[serde(skip_serializing_if = "String::is_empty")]
    remote: String,
    /// `Settings::remote_codes`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    remotes: BTreeMap<String, String>,
}

/// The codes' file for the settings file `settings`.
pub(crate) fn file(settings: &Path) -> PathBuf {
    settings.with_file_name(FOLDER).join(FILE_NAME)
}

impl Codes {
    /// The codes in `file`: none when it is missing, and when it does not parse, which moves it
    /// aside, still in the folder the backup leaves out.
    pub(crate) fn read(file: &Path) -> Self {
        let text = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(error) => {
                if error.kind() != std::io::ErrorKind::NotFound {
                    tracing::error!(%error, file = %file.display(), "the codes could not be opened");
                }
                return Self::default();
            }
        };
        serde_json::from_str(&text).unwrap_or_else(|error| {
            tracing::error!(%error, "the codes could not be read; new ones are made");
            let _ = std::fs::rename(file, file.with_extension("json.bad"));
            Self::default()
        })
    }

    /// Writes the codes to `file`, unless it has them already: a temporary file and then a rename,
    /// so an interrupted write cannot leave half a file.
    pub(crate) fn write(&self, file: &Path) -> std::io::Result<()> {
        if file.exists() && Self::read(file) == *self {
            return Ok(());
        }
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut text = serde_json::to_string_pretty(self)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
        text.push('\n');
        let temporary = file.with_extension("json.tmp");
        std::fs::write(&temporary, text)?;
        std::fs::rename(&temporary, file)
    }

    /// Takes the codes out of `settings`.
    pub(crate) fn take(settings: &mut Settings) -> Self {
        Self {
            code: settings.api.code.take(),
            chosen: std::mem::take(&mut settings.api.chosen),
            id: settings.api.id.take(),
            remote: (settings.remote.as_mut())
                .map(|remote| std::mem::take(&mut remote.code))
                .unwrap_or_default(),
            remotes: std::mem::take(&mut settings.remote_codes),
        }
    }

    /// Puts these codes into `settings`, which hold none.
    pub(crate) fn put(self, settings: &mut Settings) {
        settings.api.code = self.code;
        settings.api.chosen = self.chosen;
        settings.api.id = self.id;
        if let Some(remote) = &mut settings.remote {
            remote.code = self.remote;
        }
        settings.remote_codes = self.remotes;
    }

    /// Whether there is any.
    pub(crate) fn any(&self) -> bool {
        *self != Self::default()
    }

    /// These codes, and those of `older` that these have no other for.
    pub(crate) fn over(mut self, older: Self) -> Self {
        if self.code.is_none() {
            self.code = older.code;
            self.chosen = older.chosen;
        }
        self.id = self.id.or(older.id);
        if self.remote.is_empty() {
            self.remote = older.remote;
        }
        for (id, code) in older.remotes {
            self.remotes.entry(id).or_insert(code);
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::RemoteTarget;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pm-codes-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Settings as a build before the codes' file wrote them.
    const OLD: &str = r#"{
        "locale": "pt-BR",
        "api": {"on": true, "reach": "network", "code": "482913", "id": "0123456789abcdef"},
        "remote": {"host": "192.0.2.5", "port": 7370, "code": "111222"},
        "remote_codes": {"fedcba9876543210": "333444"}
    }"#;

    #[test]
    fn an_older_builds_codes_move_to_their_file_and_none_is_lost() {
        let dir = folder("move");
        let file = dir.join("settings.json");
        std::fs::write(&file, OLD).unwrap();
        let settings = Settings::read(&file);
        assert!(settings.held_codes, "to be written at the start");
        settings.write(&file).unwrap();
        let kept = std::fs::read_to_string(&file).unwrap();
        for code in ["482913", "0123456789abcdef", "111222", "333444"] {
            assert!(!kept.contains(code), "{code} is still in the settings");
        }
        assert!(kept.contains("192.0.2.5") && kept.contains("network"));

        let again = Settings::read(&file);
        assert!(!again.held_codes);
        assert_eq!(again.api, settings.api);
        assert_eq!(again.remote, settings.remote);
        assert_eq!(again.remote_codes, settings.remote_codes);
        assert_eq!(again.api.code.as_deref(), Some("482913"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_restore_without_the_codes_makes_new_ones_and_keeps_the_settings() {
        let dir = folder("restore");
        let kept = dir.join("settings.json");
        std::fs::write(&kept, OLD).unwrap();
        Settings::read(&kept).write(&kept).unwrap();
        std::fs::remove_dir_all(dir.join(FOLDER)).unwrap();

        let mut restored = Settings::read(&kept);
        assert_eq!(restored.locale.as_deref(), Some("pt-BR"));
        assert_eq!(
            restored.remote.as_ref().unwrap().code,
            "",
            "asked for again"
        );
        assert!(restored.remote_codes.is_empty());
        let (code, made) = restored.api.code_or(|| "765432".to_owned());
        assert!(made && code == "765432");
        assert!(restored.api.id_or_new().1, "another device, another id");
        for (asked, there) in [(Some(true), None), (Some(false), Some(false)), (None, None)] {
            restored.bank_download = asked;
            restored.on_a_new_device();
            assert_eq!(
                restored.bank_download, there,
                "{asked:?} on the device before"
            );
        }
        restored.write(&kept).unwrap();
        assert_eq!(Settings::read(&kept).api.code.as_deref(), Some("765432"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_an_older_build_wrote_since_wins() {
        let dir = folder("since");
        let file = dir.join("settings.json");
        let mut newer = Settings::default();
        newer.api.choose_password("Fur;Elise");
        newer.api.id = Some("00000000000000aa".into());
        newer.remote = Some(RemoteTarget::default());
        newer
            .remote_codes
            .insert("00000000000000bb".into(), "555666".into());
        newer.write(&file).unwrap();
        assert_eq!(Settings::read(&file).api, newer.api, "a password too");
        std::fs::write(&file, OLD).unwrap();
        let read = Settings::read(&file);
        assert_eq!(read.api.code.as_deref(), Some("482913"));
        assert!(!read.api.chosen, "the older build's code, not a password");
        assert_eq!(read.remote_codes.len(), 2, "both apps' codes");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_that_does_not_parse_is_kept_in_its_folder() {
        let dir = folder("bad");
        let settings = dir.join("settings.json");
        std::fs::create_dir_all(dir.join(FOLDER)).unwrap();
        std::fs::write(file(&settings), "{").unwrap();
        assert!(!Codes::read(&file(&settings)).any());
        assert!(dir.join(FOLDER).join("home-network.json.bad").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
