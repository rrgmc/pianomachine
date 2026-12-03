//! What a curated folder remembers about how it is curated, in its database's `settings` table.

use crate::db::{Db, DbError};

/// When the last scan finished.
pub const LAST_SCAN: &str = "last_scan";
/// Who new packages are published by.
pub const PUBLISHER: &str = "publisher";
/// Tags offered before any song carries them, a JSON array.
pub const DEFAULT_TAGS: &str = "default_tags";
/// The folder packages are written to, when not `_pmout`.
pub const OUT_FOLDER: &str = "out_folder";

/// The settings a person edits on the Settings page.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    /// Who new packages are published by.
    pub publisher: String,
    /// Tags offered before any song carries them.
    pub default_tags: Vec<String>,
    /// Where packages are written; empty for `_pmout` in the root.
    pub out_folder: String,
}

impl Settings {
    /// Reads them.
    pub fn load(db: &Db) -> Result<Self, DbError> {
        Ok(Self {
            publisher: db.setting(PUBLISHER)?.unwrap_or_default(),
            default_tags: db
                .setting(DEFAULT_TAGS)?
                .and_then(|json| serde_json::from_str(&json).ok())
                .unwrap_or_default(),
            out_folder: db.setting(OUT_FOLDER)?.unwrap_or_default(),
        })
    }

    /// Writes them.
    pub fn save(&self, db: &Db) -> Result<(), DbError> {
        db.set_setting(PUBLISHER, self.publisher.trim())?;
        let tags: Vec<&str> = self
            .default_tags
            .iter()
            .map(|t| t.trim())
            .filter(|t| !t.is_empty())
            .collect();
        db.set_setting(DEFAULT_TAGS, &serde_json::to_string(&tags).expect("json"))?;
        db.set_setting(OUT_FOLDER, self.out_folder.trim())?;
        Ok(())
    }

    /// Where packages are written.
    pub fn out_dir(&self, db: &Db) -> std::path::PathBuf {
        if self.out_folder.trim().is_empty() {
            crate::workspace::out_dir(db.root())
        } else {
            db.root().join(self.out_folder.trim())
        }
    }
}

/// Where the row's ▶ plays a song: `builder` (the default) or `app`.
pub const PLAY_ON: &str = "play_on";
/// The port the PianoMachine app listens on, when the ▶ plays there.
pub const APP_PORT: &str = "app_port";
/// The song last sent to the app, whose ▶ stays lit: KaraokeMachine's `last_played`. Kept in the
/// database, as there, because which song was last tried is what somebody wants to see after
/// closing the window and coming back to the same list.
pub const LAST_PLAYED: &str = "last_played";
/// The KaraokeMachine `.kmbuild` imported from last, offered for the next import.
pub const KMBUILD: &str = "kmbuild";

/// Where a song is played when its ▶ is pressed: in the folder's database, as KaraokeMachine's
/// Builder keeps its machine's address.
///
/// **Only an app on this computer**, so there is a port and no address: the app serves the
/// loopback address alone, and nothing else would answer. See `The app has a control API` in
/// `docs/decisions/interface.md`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Playing {
    /// On the PianoMachine app rather than here, in the Builder.
    pub on_app: bool,
    /// The port the app listens on; empty for its default, which is what `--api-port` moves.
    pub app_port: String,
}

impl Playing {
    /// Reads them.
    pub fn load(db: &Db) -> Result<Self, DbError> {
        Ok(Self {
            on_app: db.setting(PLAY_ON)?.as_deref() == Some("app"),
            app_port: db.setting(APP_PORT)?.unwrap_or_default(),
        })
    }

    /// Writes them.
    pub fn save(&self, db: &Db) -> Result<(), DbError> {
        db.set_setting(PLAY_ON, if self.on_app { "app" } else { "builder" })?;
        db.set_setting(APP_PORT, self.app_port.trim())?;
        Ok(())
    }
}
