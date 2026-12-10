//! The Open page's folder browser: the folders in one folder, or the drives.
//!
//! Built over [`sm_folders`]: hidden and system folders are skipped by `sm-folders`, and each
//! folder row is annotated with whether it is curated already.

use std::path::Path;

use sm_folders::{Ask, PlaceName};

use crate::views::OpenList;

/// The most folders a listing shows.
const MAX_FOLDERS: usize = 2_000;

/// The folders in `at`, or the drives (the root on other systems) when `at` is `None`.
pub fn list(at: Option<&Path>) -> OpenList {
    let places = places();
    let here = at.map(|p| std::path::absolute(p).unwrap_or_else(|_| p.to_owned()));
    let listing = sm_folders::list_with(
        &Ask {
            here: here.clone(),
            ..Ask::default()
        },
        MAX_FOLDERS,
        |_| false,
    );
    let indexed = here
        .as_deref()
        .is_some_and(pm_curation::workspace::is_indexed);
    let folders = listing
        .rows
        .into_iter()
        .map(|row| {
            let is_curated =
                here.is_some() && pm_curation::workspace::is_indexed(Path::new(&row.path));
            (row.name, row.path, is_curated)
        })
        .collect();
    OpenList {
        indexed,
        parent: listing.parent,
        here: listing.here,
        folders,
        places,
        error: listing.error,
    }
}

/// Home, its Music folder when it has one, and any macOS cloud folders from `sm-folders`.
fn places() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for place in sm_folders::places() {
        let is_home = matches!(place.name, PlaceName::Home);
        let label = match place.name {
            PlaceName::Home => crate::views::say("open-home"),
            PlaceName::ICloudDrive => "iCloud Drive".to_owned(),
            PlaceName::Named(name) => name,
        };
        out.push((label, place.path.clone()));
        if is_home {
            let music = Path::new(&place.path).join("Music");
            if music.is_dir() {
                out.push((crate::views::say("open-music"), music.display().to_string()));
            }
        }
    }
    out
}

/// The home folder, as the typed box's hint.
pub fn home() -> String {
    sm_folders::start()
        .map(|p| p.display().to_string())
        .unwrap_or_default()
}
