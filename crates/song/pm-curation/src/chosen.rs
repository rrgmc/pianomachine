//! Which song library this folder's packages are sent to, and where that is kept.
//!
//! KaraokeMachine's `km_curation::chosen`, which keeps the machine its Builder installs into; here
//! it is a song library, the one place on the home network the Builder sends packages to
//! (`docs/decisions/curation.md`, "The Builder sends packages to a song library").
//!
//! **In the folder's database**, as KaraokeMachine keeps its machine and as this Builder keeps where
//! its ▶ plays ([`crate::settings::Playing`]): a `.pmbuild` opened on another computer sends to the
//! same library. **One record, as JSON in one setting**: an address, an id, a name and the code are
//! written and read together.
//!
//! **Anchored on the library's id.** A library is only chosen after its `/discover` answered as a
//! song library, so the id is always known; when the library answers at a new address the record
//! follows it there ([`moved`]), and an address that answers with another id is never taken for it.

use serde::{Deserialize, Serialize};

use crate::db::{Db, DbError};

/// The setting holding the library chosen, as a [`Chosen`] in JSON.
pub const SETTING: &str = "library";

/// A song library chosen on the Settings page.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chosen {
    /// Where it answered last: `http://192.168.1.20:7372`.
    pub url: String,
    /// Its id, from its `/discover`, which outlives a new address.
    pub id: String,
    /// What it calls itself.
    #[serde(default)]
    pub name: String,
    /// Its six-digit code, which adding a package to it needs from the home network; empty for a
    /// library on this computer, which asks none.
    #[serde(default)]
    pub code: String,
}

/// The library this folder sends to, if one was chosen.
///
/// A record this build cannot read is no record, as KaraokeMachine reads its own.
pub fn load(db: &Db) -> Result<Option<Chosen>, DbError> {
    Ok(db
        .setting(SETTING)?
        .filter(|text| !text.is_empty())
        .and_then(|text| serde_json::from_str(&text).ok()))
}

/// Chooses `chosen`, which has just answered as a song library at its address.
pub fn save(db: &Db, chosen: &Chosen) -> Result<(), DbError> {
    let text = serde_json::to_string(chosen).expect("a library is JSON");
    db.set_setting(SETTING, &text)
}

/// Follows the library chosen to `url`, where it answered with its id.
pub fn moved(db: &Db, url: &str) -> Result<(), DbError> {
    let Some(chosen) = load(db)? else {
        return Ok(());
    };
    save(
        db,
        &Chosen {
            url: url.to_owned(),
            ..chosen
        },
    )
}

/// Sends to no library.
pub fn forget(db: &Db) -> Result<(), DbError> {
    db.set_setting(SETTING, "")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db(name: &str) -> (std::path::PathBuf, Db) {
        let dir =
            std::env::temp_dir().join(format!("pm-curation-chosen-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db = Db::open(&dir, true).expect("create");
        (dir, db)
    }

    fn library() -> Chosen {
        Chosen {
            url: "http://192.168.1.20:7372".to_owned(),
            id: "0123456789abcdef".to_owned(),
            name: "Study".to_owned(),
            code: "123456".to_owned(),
        }
    }

    #[test]
    fn a_library_is_kept_with_its_id_and_follows_it_to_a_new_address() {
        let (dir, db) = db("kept");
        assert_eq!(load(&db).unwrap(), None, "none until one is chosen");

        save(&db, &library()).unwrap();
        assert_eq!(load(&db).unwrap(), Some(library()));

        moved(&db, "http://192.168.1.77:7372").unwrap();
        let moved = load(&db).unwrap().unwrap();
        assert_eq!(moved.url, "http://192.168.1.77:7372");
        assert_eq!(moved.id, library().id, "the same library");
        assert_eq!(moved.code, library().code, "and the same code");

        forget(&db).unwrap();
        assert_eq!(load(&db).unwrap(), None);
        drop(db);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_record_that_does_not_read_is_no_record() {
        let (dir, db) = db("unread");
        db.set_setting(SETTING, "{not json").unwrap();
        assert_eq!(load(&db).unwrap(), None);
        drop(db);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
