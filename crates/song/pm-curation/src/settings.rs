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
