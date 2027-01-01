//! A file handed to the app from outside: named on the command line, dropped on the window, or
//! double-clicked in a file manager (which on Windows and Linux is the command line, and on macOS
//! an open-document event SDL delivers as a drop).
//!
//! A `.pmpkg` is **added**: copied into the data folder's packages folder, where the catalog reads
//! it from then on, as KaraokeMachine installs a double-clicked `.kmpkg`. Anything else is played
//! as a loose MIDI or KAR file.
//!
//! **Packages chosen with Install wait in a static queue** ([`open_package`], [`take_opened`]),
//! as KaraokeMachine's do: SDL's file dialog answers on a thread of its own on Windows, and iOS's
//! document picker answers through `pm_machine_open_package`, and neither can reach the app. The
//! main loop drains the queue once a frame into the same [`place_package`] a drop reaches.
//!
//! **Files the shell hands over wait in a second queue** ([`hand`], [`take_handed`]), for the app's
//! main loop to open as it opens a drop: a package added, anything else played. Android's shell
//! stages a document opened in the app (or chosen with Install) and hands its path down through a
//! JNI call, not SDL's drop event, because a drop sent before `SDL_Init` is lost, and a small
//! `.mid` opened from a file manager is staged before the app has started.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use pm_pkg::Package;
use sm_locale::FluentValue;

use crate::words::say_with;

/// The path SDL means by a dropped file, copied from KaraokeMachine's `dropped_path`.
///
/// **On iOS the payload is a URL; everywhere else it is a path.** SDL's UIKit delegate answers
/// `application:openURL:` (a package or song opened in the app from the Files app or a share sheet)
/// with a drop event carrying `file:///private/var/…/song.pmpkg`, percent-encoded. No file system
/// path starts with `file://`, so this needs no `cfg`. The escapes are decoded as bytes, since an
/// accented letter is two escapes that mean one character together; a `%` not followed by two hex
/// digits is kept as itself.
pub fn dropped_path(filename: &str) -> PathBuf {
    let Some(rest) = filename.strip_prefix("file://") else {
        return PathBuf::from(filename);
    };
    // The authority, empty or `localhost` for a local file.
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let src = rest.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(src.len());
    let mut at = 0;
    while at < src.len() {
        if src[at] == b'%'
            && let Some(hex) = src.get(at + 1..at + 3)
            && hex.iter().all(u8::is_ascii_hexdigit)
            && let Ok(byte) = u8::from_str_radix(&String::from_utf8_lossy(hex), 16)
        {
            out.push(byte);
            at += 3;
            continue;
        }
        out.push(src[at]);
        at += 1;
    }
    PathBuf::from(String::from_utf8_lossy(&out).into_owned())
}

/// Packages chosen since the main loop last looked, oldest first.
static OPENED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Queues a package the person chose with Install, for the main loop to add within a frame. Call
/// it on any thread.
pub fn open_package(path: impl AsRef<Path>) {
    let path = path.as_ref().to_path_buf();
    tracing::info!(path = %path.display(), "a package was chosen to install");
    OPENED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .push(path);
}

/// The packages chosen since the last call, oldest first: the main loop drains them once a frame.
pub fn take_opened() -> Vec<PathBuf> {
    let mut opened = OPENED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    std::mem::take(&mut *opened)
}

/// Files the shell handed over since the main loop last looked, oldest first.
static HANDED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Queues a file the shell handed over, a package or a song, for the app's main loop to open as it
/// opens a dropped one. Call it on any thread, before the app has started too.
pub fn hand(path: impl AsRef<Path>) {
    let path = path.as_ref().to_path_buf();
    tracing::info!(path = %path.display(), "a file was handed to the app");
    HANDED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .push(path);
}

/// The files handed over since the last call, oldest first: the app's main loop drains them once
/// a frame into the same `open` a dropped file reaches.
pub fn take_handed() -> Vec<PathBuf> {
    let mut handed = HANDED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    std::mem::take(&mut *handed)
}

/// Whether `path` names a package rather than a song.
pub fn is_package(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(pm_pkg::EXTENSION))
}

/// Why a file handed to the app is not opened, said before it is read: it is neither a package nor
/// a MIDI or KAR file by its name. `None` when it is one of those. Android's shell hands such a file
/// over without copying it, since a file manager offers the app every unknown binary, and the name
/// is all this needs.
pub fn refusal(path: &Path) -> Option<String> {
    if is_package(path) || pm_pkg::is_song_file(path) {
        return None;
    }
    let name = path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into(),
    );
    Some(say_with("open-not-song", &[("name", name.into())]))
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
/// one of `dirs`, else copied into `packages_dir`, as KaraokeMachine's `dropped::place`. Opened
/// first, so a file that is not a package is refused before anything is written. The error is the
/// sentence to show.
///
/// **The copy is named by the package, not by the file given**: [`pm_pkg::PackageMeta::file_stem`],
/// its name and its id. A file of the same package already at that name is replaced, which is what
/// makes adding a newer version of a package do the obvious thing; any other file of that package
/// in `packages_dir` is removed once the new one is in place, so the catalog never keeps reading
/// the older one. A file of another package, or one that will not open, at that name is stepped
/// over to `-2`, `-3`… and never written over.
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
    let id = package.manifest.package.id.clone();
    // The name is settled before the folder is made, so a refusal leaves nothing behind.
    let Some(destination) = free_name(dir, &package.manifest.package.file_stem(), &id) else {
        return Err(said("open-name-taken", Some(dir), None));
    };
    let same = destination.exists()
        && matches!(
            (std::fs::read(&destination), std::fs::read(path)),
            (Ok(a), Ok(b)) if a == b
        );
    if !same {
        // Copied under a name the catalog ignores and then renamed, so a copy cut short cannot
        // leave something that looks like a package; the rename replaces an older version.
        let partial = destination.with_extension("part");
        std::fs::create_dir_all(dir)
            .and_then(|()| std::fs::copy(path, &partial))
            .and_then(|_| std::fs::rename(&partial, &destination))
            .map_err(|e| {
                let _ = std::fs::remove_file(&partial);
                said("open-cannot-copy", Some(dir), Some(e.to_string()))
            })?;
    }
    // After the new file is in place, never before, so a failed copy keeps the old one.
    sweep_superseded(dir, &destination, &id);
    let placed = if same {
        Placed::AlreadyThere
    } else {
        Placed::Copied(destination)
    };
    Ok((package, placed))
}

/// How far the `-2`, `-3` suffixes go before a package is refused for want of a name. The id is in
/// the name, so what is stepped over is a file of another package whose name and id fold alike,
/// or a file that will not open.
const MAX_NAME_ATTEMPTS: u32 = 32;

/// A name in `dir` for the package `id` that takes no other package's file: `stem.pmpkg` when it
/// is free or holds the same package, else the first such of `stem-2.pmpkg`, `stem-3.pmpkg`…
fn free_name(dir: &Path, stem: &str, id: &str) -> Option<PathBuf> {
    (1..=MAX_NAME_ATTEMPTS)
        .map(|attempt| {
            if attempt == 1 {
                dir.join(format!("{stem}.{}", pm_pkg::EXTENSION))
            } else {
                dir.join(format!("{stem}-{attempt}.{}", pm_pkg::EXTENSION))
            }
        })
        .find(|candidate| {
            !candidate.exists()
                || Package::open(candidate).is_ok_and(|held| held.manifest.package.id == id)
        })
}

/// Removes every other file in `dir` holding the package `id`, now that `keep` holds it: a file
/// added before names came from the package, or under another name, would otherwise go on being
/// the one the catalog reads (it sorts by file name and keeps the first of an id). Only `dir`, the
/// app's own folder, never one the person keeps files in; never a file that will not open.
fn sweep_superseded(dir: &Path, keep: &Path, id: &str) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let keep = keep.canonicalize().unwrap_or_else(|_| keep.to_owned());
    for path in entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && is_package(path))
    {
        if path.canonicalize().unwrap_or_else(|_| path.clone()) == keep {
            continue;
        }
        if !Package::open(&path).is_ok_and(|held| held.manifest.package.id == id) {
            continue;
        }
        match std::fs::remove_file(&path) {
            Ok(()) => tracing::warn!(
                package = %id,
                superseded = %path.display(),
                kept = %keep.display(),
                "deleted an older file of a package just added again"
            ),
            Err(error) => tracing::warn!(
                package = %id,
                superseded = %path.display(),
                %error,
                "cannot delete an older file of a package just added again"
            ),
        }
    }
}

/// Deletes every file in `dir`, the app's own packages folder, that holds the package `id`. A file
/// that will not open is left alone.
pub fn remove_package(dir: &Path, id: &str) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_file()
            && is_package(&path)
            && Package::open(&path).is_ok_and(|held| held.manifest.package.id == id)
        {
            std::fs::remove_file(&path)?;
            tracing::info!(package = %id, file = %path.display(), "package removed");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_chosen_package_is_taken_once_in_the_order_it_came() {
        // One test owns the static, so no other test can drain it underneath this one.
        let _ = super::take_opened();
        super::open_package("first.pmpkg");
        super::open_package("second.pmpkg");
        assert_eq!(
            super::take_opened(),
            [
                std::path::PathBuf::from("first.pmpkg"),
                std::path::PathBuf::from("second.pmpkg")
            ]
        );
        assert!(super::take_opened().is_empty());
    }

    #[test]
    fn only_a_package_or_a_song_is_opened() {
        assert_eq!(super::refusal(std::path::Path::new("a.PMPKG")), None);
        assert_eq!(super::refusal(std::path::Path::new("b.mid")), None);
        assert_eq!(super::refusal(std::path::Path::new("c.Kar")), None);
        assert_eq!(super::refusal(std::path::Path::new("d.midi")), None);
        assert!(super::refusal(std::path::Path::new("e.mp3")).is_some());
        assert!(super::refusal(std::path::Path::new("f")).is_some());
    }

    #[test]
    fn a_handed_file_is_taken_once_in_the_order_it_came() {
        // One test owns the static, as above.
        let _ = super::take_handed();
        super::hand("song.mid");
        super::hand("songs.pmpkg");
        assert_eq!(
            super::take_handed(),
            [
                std::path::PathBuf::from("song.mid"),
                std::path::PathBuf::from("songs.pmpkg")
            ]
        );
        assert!(super::take_handed().is_empty());
    }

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
        write_version(path, id, "1");
    }

    /// Writes version `version` of a one-song package with the id `id` to `path`.
    fn write_version(path: &Path, id: &str, version: &str) {
        let mut builder = PackageBuilder::new(PackageMeta {
            id: id.into(),
            name: format!("Package {id}"),
            version: version.into(),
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
        // Named by the package: its name folded, and its id.
        let named = packages.join("package-songs-songs.pmpkg");
        assert_eq!(placed, Placed::Copied(named.clone()));
        assert!(named.is_file());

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

    /// The ids of the packages in `dir`, with their versions, by file name.
    fn held(dir: &Path) -> Vec<(String, String, String)> {
        let mut held: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .map(|p| {
                let m = Package::open(&p).unwrap().manifest.package;
                (
                    p.file_name().unwrap().to_string_lossy().into(),
                    m.id,
                    m.version,
                )
            })
            .collect();
        held.sort();
        held
    }

    #[test]
    fn a_newer_version_replaces_the_older_whatever_either_is_called() {
        let scratch = Scratch::new("newer");
        let downloads = scratch.0.join("downloads");
        let packages = scratch.0.join("packages");
        std::fs::create_dir_all(&downloads).unwrap();
        std::fs::create_dir_all(&packages).unwrap();
        // One added under the derived name, one from before names came from the package.
        write_version(&packages.join("package-songs-songs.pmpkg"), "songs", "1");
        write_version(&packages.join("songs-1.pmpkg"), "songs", "1");
        write_package(&packages.join("other.pmpkg"), "other");
        let given = downloads.join("songs-2.pmpkg");
        write_version(&given, "songs", "2");

        let (_, placed) = place_package(&given, &[], Some(&packages)).unwrap();
        let named = packages.join("package-songs-songs.pmpkg");
        assert_eq!(placed, Placed::Copied(named));
        assert_eq!(
            held(&packages),
            [
                ("other.pmpkg".into(), "other".into(), "1".into()),
                (
                    "package-songs-songs.pmpkg".into(),
                    "songs".into(),
                    "2".into()
                ),
            ]
        );
    }

    #[test]
    fn a_package_is_removed_by_its_id_and_no_other_file_is() {
        let scratch = Scratch::new("remove");
        write_package(&scratch.0.join("one.pmpkg"), "songs");
        write_package(&scratch.0.join("again.pmpkg"), "songs");
        write_package(&scratch.0.join("other.pmpkg"), "other");
        std::fs::write(scratch.0.join("broken.pmpkg"), b"broken").unwrap();
        std::fs::write(scratch.0.join("notes.txt"), b"notes").unwrap();
        remove_package(&scratch.0, "songs").unwrap();
        let mut left: Vec<_> = std::fs::read_dir(&scratch.0)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        assert_eq!(left, ["broken.pmpkg", "notes.txt", "other.pmpkg"]);
    }

    #[test]
    fn never_writes_over_a_different_package_or_an_unreadable_file() {
        let scratch = Scratch::new("clash");
        let downloads = scratch.0.join("downloads");
        let packages = scratch.0.join("packages");
        std::fs::create_dir_all(&downloads).unwrap();
        std::fs::create_dir_all(&packages).unwrap();
        std::fs::write(packages.join("package-songs-songs.pmpkg"), b"broken").unwrap();
        let given = downloads.join("package-songs-songs.pmpkg");
        write_package(&given, "songs");

        let (_, placed) = place_package(&given, &[], Some(&packages)).unwrap();
        assert_eq!(
            placed,
            Placed::Copied(packages.join("package-songs-songs-2.pmpkg"))
        );
        assert_eq!(
            std::fs::read(packages.join("package-songs-songs.pmpkg")).unwrap(),
            b"broken"
        );

        // Every name taken by files that are not this package: refused, nothing written.
        let full = scratch.0.join("full");
        std::fs::create_dir_all(&full).unwrap();
        std::fs::write(full.join("package-songs-songs.pmpkg"), b"broken").unwrap();
        for n in 2..=MAX_NAME_ATTEMPTS {
            write_package(&full.join(format!("package-songs-songs-{n}.pmpkg")), "x");
        }
        let why = place_package(&given, &[], Some(&full)).unwrap_err();
        assert!(why.contains("already holds"), "{why}");
        assert!(!full.join("package-songs-songs.part").exists());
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

    /// A desktop drop is a path and passes through; an iOS URL becomes the path it names, its
    /// escapes decoded as bytes of UTF-8.
    #[test]
    fn dropped_path_turns_a_drop_into_the_file_it_names() {
        let cases = [
            ("/songs/party.pmpkg", "/songs/party.pmpkg"),
            (r"D:\songs\party.pmpkg", r"D:\songs\party.pmpkg"),
            (
                "file:///var/mobile/Documents/party.pmpkg",
                "/var/mobile/Documents/party.pmpkg",
            ),
            (
                "file:///var/mobile/party%20night.pmpkg",
                "/var/mobile/party night.pmpkg",
            ),
            (
                "file://localhost/var/mobile/party.pmpkg",
                "/var/mobile/party.pmpkg",
            ),
            (
                "file:///var/mobile/can%C3%A7%C3%B5es.mid",
                "/var/mobile/canções.mid",
            ),
            ("file:///var/mobile/100%.mid", "/var/mobile/100%.mid"),
            ("file:///var/mobile/a%2", "/var/mobile/a%2"),
            ("file:///var/mobile/%+1.mid", "/var/mobile/%+1.mid"),
        ];
        for (dropped, path) in cases {
            assert_eq!(dropped_path(dropped), PathBuf::from(path), "{dropped}");
        }
    }
}
