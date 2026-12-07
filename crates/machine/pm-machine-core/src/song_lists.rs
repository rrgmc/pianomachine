//! `song-lists.json`: Recent and the favorites folders, which the full app and Pocket share.
//!
//! **One file both apps use**, beside `settings.json` in the settings folder (which `PM_SETTINGS`
//! moves): a song starred in one is starred in the other, and a song opened in one is first in
//! the other's Recent. Every other setting stays each app's own. On an iPhone or an iPad each
//! app's container is its own, so there each keeps its own file. See `Recent and Favorites are
//! kept on each device, and shared by the app and Pocket` in `docs/decisions/interface.md`.
//!
//! **Two apps may be open at once, so the file is never written from a stale copy.** Every change
//! is one [`Edit`], by song key and folder name rather than by place, applied to a fresh read of
//! the file under a lock (`song-lists.json.lock`, held for the read, the edit and the write), and
//! written through a temporary file and a rename ([`SongLists::apply`]). Each app notices the
//! other's changes by reading the file again and comparing it with what it last read or wrote
//! ([`SongLists::reload`]), which the apps do when the song list is shown and when the window
//! gains focus. The file's modified time and length would not do: two writes of the same length
//! within one tick of the file system's clock look the same.
//!
//! **The settings files held the lists before** (`recent`, `favorite_folders`, and `favorites`
//! before that). At the start ([`SongLists::open`]) they move here: into a new file when there is
//! none, or merged into the one the other app made, and then taken out of the settings file. The
//! merge unites favorites folders of the same name, case aside, with no song twice, and puts this
//! app's Recent first and the other's songs not in it after, to [`RECENT_MOST`]. A file that does
//! not parse is kept as `song-lists.json.bad`, and the app goes on with none.
//!
//! **The first favorites folder is kept unnamed** until the person renames it, and said in the
//! app's language whenever it is shown ([`FavoriteFolder::shown_name`]), so it follows a change
//! of language. Files of shape 1 named it in the language it was made in, and two apps in two
//! languages left one of each ("Favoritas" and "Favorites"), which shape 2 kept as a named folder
//! beside the unnamed one, showing the same name twice. Reading a file before shape 3 makes every
//! folder with such a name the one unnamed folder, its songs united ([`settings::adopt_first`]),
//! and the next write is shape 3. See the song list in `docs/architecture/app.md`.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::backup;
use crate::settings::{self, FavoriteFolder, RECENT_MOST, Settings};

/// The catalog key the first favorites folder is said by, unnamed
/// ([`FavoriteFolder::shown_name`]).
pub const FIRST_FOLDER: &str = "favorites-first-folder";

/// The file's name, in the settings folder.
pub const FILE_NAME: &str = "song-lists.json";

/// The file shape this build writes: 2 keeps the first folder unnamed, 3 has no other folder
/// named as the first folder is in a language.
pub const CURRENT_SONG_LISTS_VERSION: u32 = 3;

fn current_song_lists_version() -> u32 {
    CURRENT_SONG_LISTS_VERSION
}

/// What the file holds. Every field has a default, as the settings' do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Stored {
    /// Which shape the file was written in.
    #[serde(default = "current_song_lists_version")]
    song_lists_version: u32,
    /// The songs opened from the song list, most recent first, by their catalog key; at most
    /// [`RECENT_MOST`].
    recent: Vec<String>,
    /// The favorites folders, in the order made.
    favorite_folders: Vec<FavoriteFolder>,
}

impl Default for Stored {
    fn default() -> Self {
        Self {
            song_lists_version: CURRENT_SONG_LISTS_VERSION,
            recent: Vec::new(),
            favorite_folders: Vec::new(),
        }
    }
}

/// The two lists.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Lists {
    recent: Vec<String>,
    folders: Vec<FavoriteFolder>,
}

/// One change to the lists, by song key and folder name rather than place, so that it means the
/// same on the fresh read it is applied to as on the copy the person saw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Edit {
    /// Song `song` (its catalog key) was opened: it goes to the front of Recent.
    Opened {
        /// The song's catalog key.
        song: String,
    },
    /// Puts song `song` in favorites folder `folder` when `put`, else takes it out. A folder
    /// another app deleted meanwhile is made again to put the song in.
    File {
        /// The folder's name.
        folder: String,
        /// The song's catalog key.
        song: String,
        /// In (`true`) or out.
        put: bool,
    },
    /// Makes folder `folder`, last, unless one is called that already.
    Make {
        /// The folder's name.
        folder: String,
    },
    /// Renames folder `from` to `to`, " 2" after it when another has it.
    Rename {
        /// The folder's name now.
        from: String,
        /// The name it is given.
        to: String,
    },
    /// Deletes folder `folder`; never the last.
    Delete {
        /// The folder's name.
        folder: String,
    },
    /// Adds an imported favorites file's folders and songs ([`backup::merge`]).
    Import(backup::Document),
}

impl Edit {
    /// Makes the change in `recent` and `folders`.
    pub fn apply_to(&self, recent: &mut Vec<String>, folders: &mut Vec<FavoriteFolder>) {
        let at =
            |folders: &[FavoriteFolder], name: &str| folders.iter().position(|f| f.name == name);
        match self {
            Self::Opened { song } => {
                recent.retain(|k| k != song);
                recent.insert(0, song.clone());
                recent.truncate(RECENT_MOST);
            }
            Self::File { folder, song, put } => match (at(folders, folder), put) {
                (Some(i), true) => {
                    if !folders[i].songs.contains(song) {
                        folders[i].songs.push(song.clone());
                    }
                }
                (Some(i), false) => folders[i].songs.retain(|k| k != song),
                (None, true) => folders.push(FavoriteFolder {
                    name: folder.clone(),
                    songs: vec![song.clone()],
                }),
                (None, false) => {}
            },
            Self::Make { folder } => {
                if at(folders, folder).is_none() {
                    folders.push(FavoriteFolder {
                        name: folder.clone(),
                        songs: Vec::new(),
                    });
                }
            }
            Self::Rename { from, to } => {
                if let Some(i) = at(folders, from) {
                    folders[i].name = unused_name(folders, to, Some(i));
                }
            }
            Self::Delete { folder } => {
                if folders.len() > 1
                    && let Some(i) = at(folders, folder)
                {
                    folders.remove(i);
                }
            }
            Self::Import(document) => {
                backup::merge(folders, document);
            }
        }
    }
}

/// `name`, or `name 2`, `name 3`…: the first no folder of `folders` but `except` has, the first
/// folder's name in the language now counted.
pub fn unused_name(folders: &[FavoriteFolder], name: &str, except: Option<usize>) -> String {
    let taken = |n: &str| {
        folders
            .iter()
            .enumerate()
            .any(|(i, f)| Some(i) != except && f.shown_name() == n)
    };
    let mut candidate = name.to_owned();
    let mut number = 2;
    while taken(&candidate) {
        candidate = format!("{name} {number}");
        number += 1;
    }
    candidate
}

/// What reading the file found.
enum Read {
    /// No file.
    Missing,
    /// A file that does not parse.
    Damaged,
    /// The lists it holds, and its text.
    Lists(Lists, String),
}

/// Recent and the favorites folders as this app has them, and the file they are kept in: see the
/// [module](self).
#[derive(Debug)]
pub struct SongLists {
    /// The shared file, or `None` when this run keeps no settings.
    file: Option<PathBuf>,
    /// Whether this run writes the file; a screenshot only reads it.
    writes: bool,
    /// The lists, with never no favorites folder.
    lists: Lists,
    /// The file's text as last read or written, to tell when another app changed it; `None` when
    /// there was no file, or one that did not read.
    seen: Option<String>,
}

impl SongLists {
    /// The shared file: `song-lists.json` in the folder of this run's settings file, or `None`
    /// when this run keeps no settings.
    pub fn file() -> Option<PathBuf> {
        settings::file().map(|file| match file.parent() {
            Some(dir) => dir.join(FILE_NAME),
            None => PathBuf::from(FILE_NAME),
        })
    }

    /// This run's lists, from the shared file, taking in any the settings still hold and writing
    /// the settings without them.
    pub fn open(settings: &mut Settings) -> Self {
        let held = settings.holds_song_lists();
        let lists = Self::open_at(Self::file(), settings);
        if held && lists.file.is_some() {
            settings.save();
        }
        lists
    }

    /// The lists in the shared file for a run that writes nothing, a screenshot's: the file is
    /// read, and never made, moved aside or written.
    pub fn read_only() -> Self {
        Self::read_only_at(Self::file())
    }

    fn read_only_at(file: Option<PathBuf>) -> Self {
        let mut lists = Self {
            file,
            writes: false,
            lists: Lists::default(),
            seen: None,
        };
        if let Some(file) = lists.file.clone()
            && let Read::Lists(read, text) = lists.read(&file)
        {
            lists.lists = read;
            lists.seen = Some(text);
        }
        lists.never_none();
        lists
    }

    /// The lists in `file` (none for no file kept), taking in those `settings` hold, which are
    /// emptied: into a new file when there is none, else merged into the file's.
    pub fn open_at(file: Option<PathBuf>, settings: &mut Settings) -> Self {
        let held = Lists {
            recent: std::mem::take(&mut settings.recent),
            folders: settings.take_favorites(),
        };
        let mut lists = Self {
            file: file.clone(),
            writes: true,
            lists: held.clone(),
            seen: None,
        };
        let Some(file) = file else {
            lists.never_none();
            return lists;
        };
        let _lock = Lock::take(&file);
        match lists.read(&file) {
            Read::Lists(found, text) => {
                lists.lists = merged(&held, &found);
                lists.never_none();
                if lists.lists == found {
                    lists.seen = Some(text);
                } else {
                    tracing::info!(
                        file = %file.display(),
                        "the song lists this app's settings held are merged into the shared file"
                    );
                    lists.write(&file);
                }
            }
            Read::Missing | Read::Damaged => {
                lists.never_none();
                lists.write(&file);
            }
        }
        lists
    }

    /// The songs opened last, most recent first, by their catalog key.
    pub fn recent(&self) -> &[String] {
        &self.lists.recent
    }

    /// The favorites folders, in their order; never none.
    pub fn folders(&self) -> &[FavoriteFolder] {
        &self.lists.folders
    }

    /// Makes `edit` on a fresh read of the file and writes it, so that whatever the other app
    /// changed meanwhile is kept; afterwards [`Self::recent`] and [`Self::folders`] are the
    /// file's. Without a file, or in a run that writes nothing, the change is made here only.
    pub fn apply(&mut self, edit: &Edit) {
        let Some(file) = self.file.clone().filter(|_| self.writes) else {
            edit.apply_to(&mut self.lists.recent, &mut self.lists.folders);
            self.never_none();
            return;
        };
        let _lock = Lock::take(&file);
        let (found, before) = match self.read(&file) {
            Read::Lists(found, text) => (found.clone(), Some((found, text))),
            // Nothing to build on but this app's copy.
            Read::Missing | Read::Damaged => (self.lists.clone(), None),
        };
        let mut lists = found;
        edit.apply_to(&mut lists.recent, &mut lists.folders);
        self.lists = lists;
        self.never_none();
        if let Some((before, text)) = before
            && before == self.lists
        {
            // The change was made already, here or in the other app.
            self.seen = Some(text);
        } else {
            self.write(&file);
        }
    }

    /// Takes the file's lists if its text changed since this app last read or wrote it: another
    /// app changed the lists. Returns whether they changed. The file is small, so it is read
    /// every time rather than trusted to its modified time and length (see the [module](self)).
    pub fn reload(&mut self) -> bool {
        let Some(file) = self.file.clone() else {
            return false;
        };
        let Read::Lists(read, text) = self.read(&file) else {
            // Gone or damaged: this app's copy stands, and is written with the next change.
            self.seen = None;
            return false;
        };
        if self.seen.as_deref() == Some(text.as_str()) {
            return false;
        }
        self.seen = Some(text);
        let before = std::mem::replace(&mut self.lists, read);
        self.never_none();
        if self.lists == before {
            return false;
        }
        tracing::info!(file = %file.display(), "the song lists changed in another app");
        true
    }

    /// Reads the file; one that does not parse is moved aside as `song-lists.json.bad`, unless
    /// this run writes nothing.
    fn read(&self, file: &Path) -> Read {
        let text = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Read::Missing,
            Err(error) => {
                tracing::error!(%error, file = %file.display(), "the song lists could not be opened");
                return Read::Missing;
            }
        };
        match serde_json::from_str::<Stored>(&text) {
            Ok(mut stored) => {
                // Shape 1 named the first folder in the language it was made in, and shape 2 kept
                // a second such folder named beside the unnamed one ([`settings::adopt_first`]).
                if stored.song_lists_version < 3 {
                    settings::adopt_first(&mut stored.favorite_folders);
                }
                Read::Lists(
                    Lists {
                        recent: stored.recent,
                        folders: stored.favorite_folders,
                    },
                    text,
                )
            }
            Err(error) => {
                let broken = file.with_extension("json.bad");
                tracing::error!(
                    %error,
                    kept = %broken.display(),
                    "the song lists could not be read; going on with none"
                );
                if self.writes {
                    let _ = std::fs::rename(file, &broken);
                }
                Read::Damaged
            }
        }
    }

    /// Writes the lists to `file`: a temporary file of this process's and then a rename, so an
    /// interrupted write cannot leave half a file and two apps' writes cannot mix. A failure is
    /// logged, not fatal: the app goes on with what it has.
    fn write(&mut self, file: &Path) {
        let stored = Stored {
            song_lists_version: CURRENT_SONG_LISTS_VERSION,
            recent: self.lists.recent.clone(),
            favorite_folders: self.lists.folders.clone(),
        };
        let written = (|| {
            if let Some(parent) = file.parent()
                && !parent.as_os_str().is_empty()
            {
                std::fs::create_dir_all(parent)?;
            }
            let mut text = serde_json::to_string_pretty(&stored)
                .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
            text.push('\n');
            let temporary = file.with_extension(format!("json.{}.tmp", std::process::id()));
            std::fs::write(&temporary, &text)?;
            rename_over(&temporary, file)?;
            Ok::<_, std::io::Error>(text)
        })();
        match written {
            Ok(text) => self.seen = Some(text),
            Err(error) => {
                tracing::warn!(%error, file = %file.display(), "cannot remember the song lists");
            }
        }
    }

    /// Makes the first favorites folder, unnamed, when there is none: the song list always has
    /// one.
    fn never_none(&mut self) {
        if self.lists.folders.is_empty() {
            self.lists.folders.push(FavoriteFolder::first(Vec::new()));
        }
    }
}

/// The lists `held` in this app's settings taken into those `found` in the file: this app's Recent
/// first, then the file's songs not in it, to [`RECENT_MOST`]; the folders as an import merges
/// them.
fn merged(held: &Lists, found: &Lists) -> Lists {
    let mut recent = held.recent.clone();
    for key in &found.recent {
        if !recent.contains(key) {
            recent.push(key.clone());
        }
    }
    recent.truncate(RECENT_MOST);
    let mut folders = found.folders.clone();
    backup::merge(&mut folders, &document_of(&held.folders));
    Lists { recent, folders }
}

/// `folders` as a favorites document, to merge with [`backup::merge`].
fn document_of(folders: &[FavoriteFolder]) -> backup::Document {
    backup::Document {
        format: backup::FORMAT,
        folders: folders
            .iter()
            .map(|folder| backup::FolderDoc {
                name: folder.name.clone(),
                first: folder.is_first(),
                songs: folder
                    .songs
                    .iter()
                    .map(|key| backup::SongDoc {
                        key: key.clone(),
                        ..backup::SongDoc::default()
                    })
                    .collect(),
            })
            .collect(),
        ..backup::Document::default()
    }
}

/// Renames `from` over `to`, a few times over a moment: on Windows a rename fails while the other
/// app has the file open to read it.
fn rename_over(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut tries = 0;
    loop {
        match std::fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(_) if tries < 10 => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(error) => {
                let _ = std::fs::remove_file(from);
                return Err(error);
            }
        }
    }
}

/// The lock on `song-lists.json.lock`, held while the file is read, changed and written, so the
/// two apps take turns. Released when dropped. Where it cannot be had within a second (a file
/// system without locks, an app stuck holding it), the change goes ahead without it.
struct Lock(Option<File>);

/// How long to wait for the other app to finish its change.
const LOCK_WAIT: Duration = Duration::from_secs(1);

impl Lock {
    fn take(file: &Path) -> Self {
        let path = file.with_extension("json.lock");
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            let _ = std::fs::create_dir_all(parent);
        }
        let opened = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path);
        let lock = match opened {
            Ok(lock) => lock,
            Err(error) => {
                tracing::warn!(%error, file = %path.display(), "no lock on the song lists");
                return Self(None);
            }
        };
        let until = Instant::now() + LOCK_WAIT;
        loop {
            match lock.try_lock() {
                Ok(()) => return Self(Some(lock)),
                Err(std::fs::TryLockError::WouldBlock) if Instant::now() < until => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(error) => {
                    tracing::warn!(?error, file = %path.display(), "no lock on the song lists");
                    return Self(None);
                }
            }
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        if let Some(lock) = &self.0 {
            let _ = lock.unlock();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pm-song-lists-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn named(name: &str, songs: &[&str]) -> FavoriteFolder {
        FavoriteFolder {
            name: name.to_owned(),
            songs: songs.iter().map(|&s| s.to_owned()).collect(),
        }
    }

    fn stored(file: &Path) -> Stored {
        serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
    }

    fn put(folder: &str, song: &str) -> Edit {
        Edit::File {
            folder: folder.into(),
            song: song.into(),
            put: true,
        }
    }

    fn opened(song: &str) -> Edit {
        Edit::Opened { song: song.into() }
    }

    fn open(file: &Path) -> SongLists {
        SongLists::open_at(Some(file.to_path_buf()), &mut Settings::default())
    }

    fn first(songs: &[&str]) -> FavoriteFolder {
        FavoriteFolder::first(songs.iter().map(|&s| s.to_owned()).collect())
    }

    #[test]
    fn the_full_apps_lists_make_the_file() {
        let dir = folder("from-app");
        let file = dir.join(FILE_NAME);
        let mut settings: Settings = serde_json::from_str(
            r#"{"recent": ["c", "a"],
                "favorite_folders": [{"name": "Favorites", "songs": ["a"]},
                                     {"name": "Bach", "songs": ["b", "c"]}]}"#,
        )
        .unwrap();
        let lists = SongLists::open_at(Some(file.clone()), &mut settings);
        // The first folder, named in English when it was made, is said in the language now.
        let want = [first(&["a"]), named("Bach", &["b", "c"])];
        assert_eq!(lists.folders(), want);
        assert_eq!(lists.recent(), ["c", "a"]);
        let written = stored(&file);
        assert_eq!(written.favorite_folders, want);
        assert_eq!(written.recent, ["c", "a"]);
        assert!(!settings.holds_song_lists(), "taken out of the settings");
        let settings_now = serde_json::to_string(&settings).unwrap();
        assert!(!settings_now.contains("favorite"), "{settings_now}");
        assert!(!settings_now.contains("recent"), "{settings_now}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn pockets_oldest_favorites_make_the_file() {
        let dir = folder("from-pocket");
        let file = dir.join(FILE_NAME);
        let mut settings: Settings =
            serde_json::from_str(r#"{"favorites": ["a", "b"], "recent": ["b"]}"#).unwrap();
        let lists = SongLists::open_at(Some(file.clone()), &mut settings);
        assert_eq!(lists.folders(), [first(&["a", "b"])]);
        assert_eq!(lists.recent(), ["b"]);
        assert_eq!(stored(&file).favorite_folders, lists.folders());
        assert!(!settings.holds_song_lists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn none_held_and_no_file_makes_one_empty_folder() {
        let dir = folder("fresh");
        let file = dir.join(FILE_NAME);
        let lists = open(&file);
        assert_eq!(
            lists.folders(),
            [first(&[])],
            "unnamed, said in the language"
        );
        assert!(lists.recent().is_empty());
        assert_eq!(stored(&file).favorite_folders, lists.folders());
        assert_eq!(stored(&file).song_lists_version, CURRENT_SONG_LISTS_VERSION);
        let kept = SongLists::open_at(None, &mut Settings::default());
        assert_eq!(kept.folders(), [first(&[])], "no file kept");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_second_app_to_start_merges_its_lists_in() {
        let dir = folder("merge");
        let file = dir.join(FILE_NAME);
        let mut app: Settings = serde_json::from_str(
            r#"{"recent": ["x", "y", "z"],
                "favorite_folders": [{"name": "Favorites", "songs": ["a", "b"]},
                                     {"name": "Bach", "songs": ["c"]}]}"#,
        )
        .unwrap();
        SongLists::open_at(Some(file.clone()), &mut app);
        let mut pocket: Settings = serde_json::from_str(
            r#"{"recent": ["z", "w"],
                "favorite_folders": [{"name": "favorites", "songs": ["b", "d"]},
                                     {"name": "Jazz", "songs": ["e"]}]}"#,
        )
        .unwrap();
        let lists = SongLists::open_at(Some(file.clone()), &mut pocket);
        let want = [
            first(&["a", "b", "d"]),
            named("Bach", &["c"]),
            named("Jazz", &["e"]),
        ];
        assert_eq!(
            lists.folders(),
            want,
            "united by name, case aside, no song twice"
        );
        assert_eq!(
            lists.recent(),
            ["z", "w", "x", "y"],
            "this app's first, then the other's"
        );
        assert_eq!(stored(&file).favorite_folders, want);
        assert!(!pocket.holds_song_lists());
        let again = SongLists::open_at(Some(file.clone()), &mut pocket);
        assert_eq!(again.folders(), want, "merged once");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_merged_recent_keeps_to_its_most() {
        let held = Lists {
            recent: (0..RECENT_MOST).map(|i| format!("a{i}")).collect(),
            folders: Vec::new(),
        };
        let found = Lists {
            recent: vec!["b".into()],
            folders: Vec::new(),
        };
        let recent = merged(&held, &found).recent;
        assert_eq!(recent.len(), RECENT_MOST);
        assert!(!recent.contains(&"b".to_owned()));
    }

    #[test]
    fn two_apps_changing_the_file_keep_each_others_changes() {
        let dir = folder("two");
        let file = dir.join(FILE_NAME);
        let mut app = open(&file);
        let mut pocket = open(&file);
        app.apply(&put("", "a"));
        // Pocket has not reloaded: its copy has no "a", and its change keeps it all the same.
        pocket.apply(&put("", "b"));
        pocket.apply(&Edit::Make {
            folder: "Jazz".into(),
        });
        app.apply(&put("Jazz", "c"));
        app.apply(&Edit::Rename {
            from: String::new(),
            to: "Mine".into(),
        });
        pocket.apply(&Edit::File {
            folder: "Mine".into(),
            song: "a".into(),
            put: false,
        });
        app.apply(&opened("s1"));
        pocket.apply(&opened("s2"));
        // Already first in this app's copy, but not in the file.
        app.apply(&opened("s1"));
        let want = [named("Mine", &["b"]), named("Jazz", &["c"])];
        assert_eq!(stored(&file).favorite_folders, want);
        assert_eq!(stored(&file).recent, ["s1", "s2"]);
        assert_eq!(app.folders(), want, "the last to write has the file's");
        assert!(pocket.reload(), "the other's changes read");
        assert_eq!(pocket.folders(), want);
        assert_eq!(pocket.recent(), ["s1", "s2"]);
        app.apply(&Edit::Delete {
            folder: "Jazz".into(),
        });
        app.apply(&Edit::Delete {
            folder: "Mine".into(),
        });
        assert_eq!(
            stored(&file).favorite_folders,
            [named("Mine", &["b"])],
            "never the last folder"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_changed_file_is_read_again_and_an_unchanged_one_is_not() {
        let dir = folder("reload");
        let file = dir.join(FILE_NAME);
        let mut app = open(&file);
        assert!(!app.reload(), "nothing changed");
        app.apply(&put("", "a"));
        assert!(!app.reload(), "its own change");
        let text = serde_json::to_string(&Stored {
            song_lists_version: CURRENT_SONG_LISTS_VERSION,
            recent: vec!["r".into()],
            favorite_folders: vec![first(&["a", "b"])],
        })
        .unwrap();
        std::fs::write(&file, text).unwrap();
        assert!(app.reload(), "another app's change");
        assert_eq!(app.folders(), [first(&["a", "b"])]);
        assert_eq!(app.recent(), ["r"]);
        assert!(!app.reload(), "read once");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_damaged_file_is_kept_aside_and_the_app_goes_on_with_none() {
        let dir = folder("damaged");
        let file = dir.join(FILE_NAME);
        std::fs::write(&file, "{ not json").unwrap();
        let shown = SongLists::read_only_at(Some(file.clone()));
        assert_eq!(shown.folders(), [first(&[])]);
        assert!(file.exists(), "a screenshot moves nothing");
        let lists = SongLists::open_at(Some(file.clone()), &mut Settings::default());
        assert_eq!(lists.folders(), [first(&[])]);
        assert_eq!(
            std::fs::read_to_string(dir.join("song-lists.json.bad")).unwrap(),
            "{ not json"
        );
        assert_eq!(
            stored(&file).favorite_folders,
            [first(&[])],
            "a good file in its place"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_read_only_run_writes_nothing() {
        let dir = folder("read-only");
        let file = dir.join(FILE_NAME);
        let mut shown = SongLists::read_only_at(Some(file.clone()));
        shown.apply(&put("", "a"));
        shown.apply(&opened("s"));
        assert_eq!(shown.folders(), [first(&["a"])]);
        assert_eq!(shown.recent(), ["s"]);
        assert!(!file.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_import_adds_to_the_file() {
        let dir = folder("import");
        let file = dir.join(FILE_NAME);
        let mut app = open(&file);
        let mut pocket = open(&file);
        pocket.apply(&put("", "a"));
        app.apply(&Edit::Import(document_of(&[
            first(&["b"]),
            named("Jazz", &["c"]),
        ])));
        assert_eq!(
            stored(&file).favorite_folders,
            [first(&["a", "b"]), named("Jazz", &["c"])]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_new_name_never_takes_anothers() {
        let folders = [named("Bach", &[]), named("Jazz", &[])];
        assert_eq!(unused_name(&folders, "Jazz", None), "Jazz 2");
        assert_eq!(unused_name(&folders, "Jazz", Some(1)), "Jazz");
        assert_eq!(unused_name(&folders, "Rock", None), "Rock");
        // Nor the first folder's, as it is said now.
        let folders = [first(&[]), named("Bach", &[])];
        let said = folders[0].shown_name();
        assert_eq!(unused_name(&folders, &said, None), format!("{said} 2"));
        assert_eq!(unused_name(&folders, &said, Some(0)), said);
    }

    #[test]
    fn an_older_file_has_one_first_folder_said_in_the_language() {
        let dir = folder("shape-1");
        let file = dir.join(FILE_NAME);
        // Made in Portuguese by one app, in English by the other.
        let old = r#"{"song_lists_version": 1, "recent": [],
            "favorite_folders": [{"name": "Favoritas", "songs": ["a"]},
                                 {"name": "Favorites", "songs": ["b"]},
                                 {"name": "Bach", "songs": ["c"]}]}"#;
        std::fs::write(&file, old).unwrap();
        let mut lists = open(&file);
        assert_eq!(
            lists.folders(),
            [first(&["a", "b"]), named("Bach", &["c"])],
            "one first folder"
        );
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            old,
            "nothing to write yet"
        );
        lists.apply(&put("", "d"));
        let written = stored(&file);
        assert_eq!(written.song_lists_version, CURRENT_SONG_LISTS_VERSION);
        assert_eq!(
            written.favorite_folders,
            [first(&["a", "b", "d"]), named("Bach", &["c"])]
        );
        // Shape 2 kept the second beside the unnamed one: it is taken in too.
        let two = r#"{"song_lists_version": 2, "recent": [],
            "favorite_folders": [{"name": "", "songs": ["a"]},
                                 {"name": "Favorites", "songs": ["b"]}]}"#;
        std::fs::write(&file, two).unwrap();
        assert!(lists.reload());
        assert_eq!(lists.folders(), [first(&["a", "b"])]);
        // Shape 3 is taken as it is: a person's "Favorites" stays theirs.
        let new = r#"{"song_lists_version": 3, "recent": [],
            "favorite_folders": [{"name": "Favorites", "songs": ["a"]}]}"#;
        std::fs::write(&file, new).unwrap();
        assert!(lists.reload());
        assert_eq!(lists.folders(), [named("Favorites", &["a"])]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
