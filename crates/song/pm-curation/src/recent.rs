//! The folders this person has opened before, newest first: the one piece of state that is not in
//! a curated folder.
//!
//! A JSON list in the per-user data folder (`PianoMachine/data/package-builder-recent.json` on
//! Windows). As in KaraokeMachine, `PM_PACKAGE_BUILDER_RECENT` names another file for this run, and
//! set but empty keeps no list at all, so tests and trial runs leave a person's list alone. A
//! folder that has gone missing is kept: a drive not plugged in is not a folder forgotten.

use std::path::{Path, PathBuf};

/// The environment variable naming the file this run's list lives in.
pub const ENV: &str = "PM_PACKAGE_BUILDER_RECENT";

/// The most folders remembered.
pub const MAX: usize = 20;

/// The list's file, or `None` when this run keeps none.
pub fn file() -> Option<PathBuf> {
    if let Some(named) = std::env::var_os(ENV) {
        return (!named.is_empty()).then(|| PathBuf::from(named));
    }
    if cfg!(test) {
        return None;
    }
    directories::ProjectDirs::from("", "", "PianoMachine")
        .map(|dirs| dirs.data_dir().join("package-builder-recent.json"))
}

/// The folders remembered, newest first.
pub fn list() -> Vec<PathBuf> {
    file().map_or_else(Vec::new, |file| read(&file))
}

/// The folder opened last, if any.
pub fn last() -> Option<PathBuf> {
    list().into_iter().next()
}

/// Puts `folder` first in the list.
pub fn remember(folder: &Path) {
    if let Some(file) = file() {
        let mut folders = read(&file);
        folders.retain(|f| f != folder);
        folders.insert(0, folder.to_owned());
        folders.truncate(MAX);
        write(&file, &folders);
    }
}

/// Takes `folder` off the list.
pub fn forget(folder: &Path) {
    if let Some(file) = file() {
        let mut folders = read(&file);
        folders.retain(|f| f != folder);
        write(&file, &folders);
    }
}

/// The language this person chose for the pages, if they chose one: kept beside the list, since
/// it is theirs and not a curated folder's.
pub fn locale() -> Option<sm_locale::Locale> {
    let file = file()?.with_file_name("package-builder-locale.txt");
    std::fs::read_to_string(file)
        .ok()
        .and_then(|tag| sm_locale::Locale::parse(tag.trim()))
}

/// Remembers the language chosen for the pages.
pub fn set_locale(locale: sm_locale::Locale) {
    if let Some(file) = file().map(|f| f.with_file_name("package-builder-locale.txt")) {
        if let Some(parent) = file.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Err(e) = std::fs::write(&file, locale.tag()) {
            tracing::warn!("cannot remember the language in {}: {e}", file.display());
        }
    }
}

fn read(file: &Path) -> Vec<PathBuf> {
    std::fs::read(file)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn write(file: &Path, folders: &[PathBuf]) {
    if let Some(parent) = file.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let json = serde_json::to_vec_pretty(folders).expect("paths serialize");
    if let Err(e) = std::fs::write(file, json) {
        tracing::warn!(
            "cannot remember the recent folders in {}: {e}",
            file.display()
        );
    }
}
