//! Where a curated folder keeps its database and the tool's output.
//!
//! As in KaraokeMachine: **the database is the document**, `pm-package-builder.pmbuild` in the
//! root folder it curates, and opening a folder looks for whatever single `*.pmbuild` it holds, so a
//! corpus may rename its own. What the tool writes (packages) goes to `_pmout` inside the root,
//! which the scan never reads: it collects songs by extension.

use std::path::{Path, PathBuf};

/// The database's name in a folder newly curated.
pub const DB_FILE: &str = "pm-package-builder.pmbuild";

/// The database's extension, registered as a document type.
pub const EXTENSION: &str = "pmbuild";

/// The folder inside the root where packages are written.
pub const OUT_DIR: &str = "_pmout";

/// The database of the folder at `root`: the single `*.pmbuild` there, else `None`. With several,
/// the one named [`DB_FILE`] if present, else the first by name.
pub fn find_db(root: &Path) -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(root)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))
        })
        .collect();
    found.sort();
    let named = root.join(DB_FILE);
    if found.contains(&named) {
        return Some(named);
    }
    found.into_iter().next()
}

/// Whether the folder at `root` has been curated: it holds a database.
pub fn is_indexed(root: &Path) -> bool {
    find_db(root).is_some()
}

/// The folder a `.pmbuild` curates: the one it sits in. A folder given stays itself.
pub fn root_of(given: &Path) -> PathBuf {
    if given
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))
        && !given.is_dir()
    {
        given.parent().map_or_else(PathBuf::new, Path::to_owned)
    } else {
        given.to_owned()
    }
}

/// Where packages from the root at `root` are written by default.
pub fn out_dir(root: &Path) -> PathBuf {
    root.join(OUT_DIR)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_database_is_found_by_extension_and_its_folder_is_the_root() {
        let dir = std::env::temp_dir().join(format!("pm-curation-ws-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(find_db(&dir), None);
        std::fs::write(dir.join("Brasil.pmbuild"), b"").unwrap();
        assert_eq!(find_db(&dir), Some(dir.join("Brasil.pmbuild")));
        std::fs::write(dir.join(DB_FILE), b"").unwrap();
        assert_eq!(find_db(&dir), Some(dir.join(DB_FILE)));
        assert_eq!(root_of(&dir.join(DB_FILE)), dir);
        assert_eq!(root_of(&dir), dir);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
