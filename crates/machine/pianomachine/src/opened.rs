//! A file handed to the app from outside: named on the command line, dropped on the window, or
//! double-clicked in a file manager (which on Windows and Linux is the command line, and on macOS
//! an open-document event SDL delivers as a drop).
//!
//! A `.pmpkg` is **added**: copied into the data folder's packages folder, where the catalog reads
//! it from then on, as KaraokeMachine installs a double-clicked `.kmpkg`. Anything else is played
//! as a loose MIDI or KAR file.

use std::path::{Path, PathBuf};

use pm_locale::FluentValue;
use pm_pkg::Package;

use crate::words::say_with;

/// Whether `path` names a package rather than a song.
pub fn is_package(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(pm_pkg::EXTENSION))
}

/// What adding a package came to.
#[derive(Debug, PartialEq, Eq)]
pub enum Placed {
    /// It was already in a folder the catalog reads; nothing was copied.
    AlreadyThere,
    /// It was copied to this path.
    Copied(PathBuf),
}

/// Puts the package at `path` where the catalog will find it: left alone when it already sits in
/// one of `dirs`, else copied into `packages_dir`. Opened first, so a file that is not a package
/// is refused before anything is written. The error is the sentence to show.
///
/// A different file of the same name already in `packages_dir` is never written over: the person
/// renames one. The same file again is not an error.
pub fn place_package(
    path: &Path,
    dirs: &[PathBuf],
    packages_dir: Option<&Path>,
) -> Result<(Package, Placed), String> {
    let name = path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into(),
    );
    let said = |id: &str, folder: Option<&Path>, error: Option<String>| {
        let mut args: Vec<(&str, FluentValue<'_>)> = vec![("name", name.as_str().into())];
        if let Some(folder) = folder {
            args.push(("folder", folder.display().to_string().into()));
        }
        if let Some(error) = error {
            args.push(("error", error.into()));
        }
        say_with(id, &args)
    };
    let package =
        Package::open(path).map_err(|e| said("open-cannot-open", None, Some(e.to_string())))?;

    let parent = path.parent().and_then(|p| p.canonicalize().ok());
    let read_already = dirs
        .iter()
        .filter_map(|dir| dir.canonicalize().ok())
        .any(|dir| Some(&dir) == parent.as_ref());
    if read_already {
        return Ok((package, Placed::AlreadyThere));
    }

    let Some(dir) = packages_dir else {
        return Err(said("open-no-folder", None, None));
    };
    let Some(file_name) = path.file_name() else {
        return Err(said("open-no-name", None, None));
    };
    let destination = dir.join(file_name);
    if destination.exists() {
        let same = matches!(
            (std::fs::read(&destination), std::fs::read(path)),
            (Ok(a), Ok(b)) if a == b
        );
        if same {
            return Ok((package, Placed::AlreadyThere));
        }
        return Err(said("open-name-taken", Some(dir), None));
    }
    std::fs::create_dir_all(dir)
        .and_then(|()| std::fs::copy(path, &destination))
        .map_err(|e| said("open-cannot-copy", Some(dir), Some(e.to_string())))?;
    Ok((package, Placed::Copied(destination)))
}

#[cfg(test)]
mod tests {
    use super::*;

    use pm_pkg::{PackageBuilder, PackageMeta, SongEntry};

    /// A one-note MIDI file on channel 1.
    #[rustfmt::skip]
    const ONE_NOTE: [u8; 30] = [
        b'M', b'T', b'h', b'd', 0, 0, 0, 6, 0, 0, 0, 1, 0x01, 0xE0,
        b'M', b'T', b'r', b'k', 0, 0, 0, 12,
        0x00, 0x90, 60, 100,
        0x60, 0x80, 60, 0,
    ];

    /// A scratch folder, removed when dropped.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("pm-opened-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Writes a one-song package with the id `id` to `path`.
    fn write_package(path: &Path, id: &str) {
        let mut builder = PackageBuilder::new(PackageMeta {
            id: id.into(),
            name: format!("Package {id}"),
            version: "1".into(),
            publisher: None,
            created: None,
        });
        let entry: SongEntry = serde_json::from_str(
            r#"{"number": 1, "title": "One", "file": "", "duration_ms": 0,
                "parts": [{"name": "Piano", "selectors": [{"channel": 0}]}]}"#,
        )
        .unwrap();
        builder.add(entry, ONE_NOTE.to_vec()).unwrap();
        builder.write(path).unwrap();
    }

    #[test]
    fn names_a_package_by_its_extension() {
        assert!(is_package(Path::new("a/b.pmpkg")));
        assert!(is_package(Path::new("B.PMPKG")));
        assert!(!is_package(Path::new("song.mid")));
        assert!(!is_package(Path::new("song.kar")));
    }

    #[test]
    fn copies_a_package_into_the_packages_folder() {
        let scratch = Scratch::new("copy");
        let downloads = scratch.0.join("downloads");
        let packages = scratch.0.join("packages");
        std::fs::create_dir_all(&downloads).unwrap();
        let given = downloads.join("songs.pmpkg");
        write_package(&given, "songs");

        let (package, placed) =
            place_package(&given, std::slice::from_ref(&packages), Some(&packages)).unwrap();
        assert_eq!(package.manifest.package.id, "songs");
        assert_eq!(placed, Placed::Copied(packages.join("songs.pmpkg")));
        assert!(packages.join("songs.pmpkg").is_file());

        // The same file again is not an error, and copies nothing.
        let (_, placed) =
            place_package(&given, std::slice::from_ref(&packages), Some(&packages)).unwrap();
        assert_eq!(placed, Placed::AlreadyThere);
    }

    #[test]
    fn leaves_a_package_alone_in_a_folder_already_read() {
        let scratch = Scratch::new("there");
        let given = scratch.0.join("songs.pmpkg");
        write_package(&given, "songs");
        let elsewhere = scratch.0.join("packages");
        let (_, placed) =
            place_package(&given, std::slice::from_ref(&scratch.0), Some(&elsewhere)).unwrap();
        assert_eq!(placed, Placed::AlreadyThere);
        assert!(!elsewhere.exists());
    }

    #[test]
    fn never_writes_over_a_different_package_of_the_same_name() {
        let scratch = Scratch::new("clash");
        let downloads = scratch.0.join("downloads");
        let packages = scratch.0.join("packages");
        std::fs::create_dir_all(&downloads).unwrap();
        std::fs::create_dir_all(&packages).unwrap();
        write_package(&packages.join("songs.pmpkg"), "first");
        let given = downloads.join("songs.pmpkg");
        write_package(&given, "second");

        let why = place_package(&given, &[], Some(&packages)).unwrap_err();
        assert!(why.contains("rename one"), "{why}");
        let kept = Package::open(&packages.join("songs.pmpkg")).unwrap();
        assert_eq!(kept.manifest.package.id, "first");
    }

    #[test]
    fn refuses_what_is_not_a_package_before_writing() {
        let scratch = Scratch::new("refuse");
        let given = scratch.0.join("not.pmpkg");
        std::fs::write(&given, b"not a zip").unwrap();
        let packages = scratch.0.join("packages");
        assert!(place_package(&given, &[], Some(&packages)).is_err());
        assert!(!packages.exists());
    }
}
