//! The Open page's folder browser: the folders in one folder, or the drives.
//!
//! KaraokeMachine's `browse` cut down: a folder is listed only when it is pressed, hidden and
//! system folders are passed over, and each folder says whether it is curated already.

use std::path::{Path, PathBuf};

use crate::views::OpenList;

/// The most folders a listing shows.
const MAX_FOLDERS: usize = 2_000;

/// The folders in `at`, or the drives (the root on other systems) when `at` is `None`.
pub fn list(at: Option<&Path>) -> OpenList {
    let places = places();
    let Some(at) = at else {
        return OpenList {
            here: None,
            parent: None,
            indexed: false,
            folders: drives(),
            places,
            error: None,
        };
    };
    let here = std::path::absolute(at).unwrap_or_else(|_| at.to_owned());
    let mut folders = Vec::new();
    let error = match std::fs::read_dir(&here) {
        Ok(entries) => {
            for entry in entries.filter_map(Result::ok) {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().into_owned();
                if !path.is_dir() || hidden(&name, &path) {
                    continue;
                }
                let indexed = pm_curation::workspace::is_indexed(&path);
                folders.push((name, path.display().to_string(), indexed));
            }
            folders.sort_by_key(|(name, _, _)| name.to_lowercase());
            folders.truncate(MAX_FOLDERS);
            None
        }
        Err(e) => Some(crate::views::said(
            &pm_curation::words::Said::new("open-cannot-read")
                .with("path", here.display())
                .with("reason", e),
        )),
    };
    OpenList {
        indexed: pm_curation::workspace::is_indexed(&here),
        parent: here.parent().map(|p| p.display().to_string()),
        here: Some(here.display().to_string()),
        folders,
        places,
        error,
    }
}

/// Whether a folder is one nobody curates: hidden, or the system's.
fn hidden(name: &str, path: &Path) -> bool {
    if name.starts_with('.') || name.starts_with('$') {
        return true;
    }
    if cfg!(windows) {
        return matches!(
            name,
            "System Volume Information" | "AppData" | "Windows" | "ProgramData" | "Recovery"
        ) || path.ends_with("Program Files")
            || path.ends_with("Program Files (x86)");
    }
    false
}

/// The drives on Windows; the root elsewhere.
fn drives() -> Vec<(String, String, bool)> {
    if cfg!(windows) {
        ('A'..='Z')
            .map(|letter| PathBuf::from(format!("{letter}:\\")))
            .filter(|p| p.is_dir())
            .map(|p| {
                let s = p.display().to_string();
                (s.clone(), s, false)
            })
            .collect()
    } else {
        vec![("/".to_owned(), "/".to_owned(), false)]
    }
}

/// Home, and its Music folder when it has one.
fn places() -> Vec<(String, String)> {
    let Some(home) =
        std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
    else {
        return Vec::new();
    };
    let mut out = vec![(crate::views::say("open-home"), home.display().to_string())];
    let music = home.join("Music");
    if music.is_dir() {
        out.push((crate::views::say("open-music"), music.display().to_string()));
    }
    out
}

/// The home folder, as the typed box's hint.
pub fn home() -> String {
    places().first().map(|p| p.1.clone()).unwrap_or_default()
}
