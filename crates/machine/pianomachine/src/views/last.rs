//! Each song's last setup: the parts as the player left them, put back when the song opens again.
//!
//! **A song opens as it was left**: its lanes, where they stand, each part's lane and switches,
//! its colors and chord part, and the drum tracks, kept without a name by the song's hash, as its
//! views are. See [the
//! decision](../../../../docs/decisions/parts.md#every-song-opens-as-it-was-left-and-views-keep-setups-by-name).
//!
//! **One file a song, `<hash>.json`, in the `Last` folder beside the views folder**, in the views'
//! v3 form without a name ([`File`]: `views_version`, the song's `title` for a person reading the
//! folder, and the setup as a [`View`] under `last`). The folder is the device's own: beside the
//! views folder that is used when the person has chosen none (`PianoMachine/Last` in their
//! documents, `Last` in a device's), whichever views folder they chose, so it is never moved,
//! exported or imported with the views. `PM_VIEWS` names the views folder for a run, and the
//! setups go beside it; set and empty, it keeps none, as it keeps no views. A run with a data
//! folder of its own (`PM_DATA`) keeps them as its views, in `Last` there.
//!
//! **A file is written whenever the setup changes, and kept once written**, a song set back as it
//! opened included: a song with a file of its own has had its setup, so Pocket's lanes for it
//! ([`pm_machine_core::pocket_lanes`]) are read only while it has none, once.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{CURRENT_VIEWS_VERSION, View};

/// The folder's name, beside the views folder.
const FOLDER: &str = "Last";

/// A song's last setup as its file holds it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct File {
    /// The views shape the setup is in: [`CURRENT_VIEWS_VERSION`].
    pub views_version: u32,
    /// The song's title when last written, for a person reading the folder; never matched.
    #[serde(default)]
    pub title: String,
    /// The setup, a view with no name.
    pub last: View,
}

/// The folder of the songs' last setups, or none.
#[derive(Debug, Clone, Default)]
pub struct Store {
    dir: Option<PathBuf>,
}

/// This run's folder of last setups: beside the folder `PM_VIEWS` names when it is set (empty
/// keeps none), else beside the views folder used when none is chosen
/// ([`super::default_folder`]); `None` when this run keeps none.
#[must_use]
pub fn folder() -> Option<PathBuf> {
    let views = match std::env::var_os(super::ENV) {
        Some(named) if named.is_empty() => return None,
        Some(named) => PathBuf::from(named),
        None => super::default_folder()?,
    };
    beside(&views)
}

/// The folder of last setups beside the views folder `views`.
pub(crate) fn beside(views: &Path) -> Option<PathBuf> {
    let parent = views.parent().filter(|p| !p.as_os_str().is_empty());
    Some(parent.map_or_else(|| PathBuf::from(FOLDER), |p| p.join(FOLDER)))
}

impl Store {
    /// This run's store: [`folder`]'s.
    #[must_use]
    pub fn open() -> Self {
        Self { dir: folder() }
    }

    /// A store in `dir`.
    #[cfg(test)]
    #[must_use]
    pub fn at(dir: PathBuf) -> Self {
        Self { dir: Some(dir) }
    }

    /// A store that keeps nothing: a screenshot's run.
    #[must_use]
    pub fn none() -> Self {
        Self { dir: None }
    }

    /// The folder, if this run keeps last setups.
    #[must_use]
    pub fn dir(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    fn file(&self, hash: &str) -> Option<PathBuf> {
        let dir = self.dir.as_ref()?;
        super::is_hash(hash).then(|| dir.join(format!("{hash}.json")))
    }

    /// The last setup of the song `hash`; `None` when it has none, or its file does not read
    /// (logged: the song opens as new, and its next change writes the file again).
    #[must_use]
    pub fn load(&self, hash: &str) -> Option<View> {
        let file = self.file(hash)?;
        let text = match std::fs::read_to_string(&file) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
            Err(error) => {
                tracing::warn!(%error, file = %file.display(), "a song's last setup could not be opened");
                return None;
            }
        };
        match serde_json::from_str::<File>(&text) {
            Ok(read) if read.views_version == CURRENT_VIEWS_VERSION => Some(read.last),
            Ok(read) => {
                tracing::info!(
                    file = %file.display(),
                    version = read.views_version,
                    "a song's last setup is of another views shape: it opens as new"
                );
                None
            }
            Err(error) => {
                tracing::warn!(%error, file = %file.display(), "a song's last setup does not read");
                None
            }
        }
    }

    /// Keeps `last` as the song `hash`'s setup, titled `title`: a temporary file and then a
    /// rename, so an interrupted write cannot leave half a file. Its name is not written.
    pub fn save(&self, hash: &str, title: &str, last: &View) -> std::io::Result<()> {
        let Some(file) = self.file(hash) else {
            return Ok(());
        };
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let kept = File {
            views_version: CURRENT_VIEWS_VERSION,
            title: title.to_owned(),
            last: View {
                name: String::new(),
                ..last.clone()
            },
        };
        let mut text = serde_json::to_string_pretty(&kept)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
        text.push('\n');
        let temporary = file.with_extension("json.tmp");
        std::fs::write(&temporary, text)?;
        std::fs::rename(&temporary, file)
    }
}

#[cfg(test)]
mod tests {
    use super::super::v3::{PartSetting, ViewLane};
    use super::*;
    use pm_display::{LaneShows, Letter};
    use pm_machine_core::lanes::Lane;

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pm-last-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn setup() -> View {
        View {
            name: "ignored".into(),
            by_channel: true,
            lanes: vec![ViewLane::new(Letter::A, &Lane::new(LaneShows::Notes))],
            layout: Some("A".into()),
            parts: vec![PartSetting {
                name: "Piano".into(),
                channels: vec![0],
                lane: Some(Letter::A),
                muted: false,
                solo: true,
                color: Some((1, 2, 3)),
                chord_part: false,
            }],
            drum_muted: vec![true, false],
            drum_solo: Vec::new(),
        }
    }

    #[test]
    fn a_setup_comes_back_without_its_name_kept_by_song() {
        let dir = folder("back");
        let store = Store::at(dir.clone());
        assert_eq!(store.load(A), None, "nothing kept yet");
        store.save(A, "A song", &setup()).unwrap();
        let text = std::fs::read_to_string(dir.join(format!("{A}.json"))).unwrap();
        assert!(!text.contains("ignored"), "no name written: {text}");
        assert!(text.contains("\"views_version\": 3"), "{text}");
        assert!(text.contains("\"title\": \"A song\""), "{text}");
        let back = store.load(A).unwrap();
        assert_eq!(
            back,
            View {
                name: String::new(),
                ..setup()
            }
        );
        assert_eq!(store.load(B), None, "kept by song");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_broken_or_other_shape_file_opens_the_song_as_new() {
        let dir = folder("broken");
        let store = Store::at(dir.clone());
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("{A}.json")), "{ not json").unwrap();
        assert_eq!(store.load(A), None);
        std::fs::write(
            dir.join(format!("{A}.json")),
            r#"{"views_version": 4, "last": {"parts": []}}"#,
        )
        .unwrap();
        assert_eq!(store.load(A), None);
        assert_eq!(store.load("not a hash"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_run_without_a_folder_keeps_nothing() {
        let store = Store::none();
        store.save(A, "A song", &setup()).unwrap();
        assert_eq!(store.load(A), None);
    }

    #[test]
    fn the_folder_stands_beside_the_views_folder() {
        assert_eq!(
            beside(Path::new("trial/views")),
            Some(PathBuf::from("trial/Last"))
        );
        assert_eq!(beside(Path::new("views")), Some(PathBuf::from("Last")));
    }
}
