//! Unpacking the APK's bundled assets into the app's private folder, copied from KaraokeMachine's
//! `androidassets`.
//!
//! **Android assets are not files.** They live inside the APK, and only the asset API reads them,
//! but SDL_ttf opens a font by path. So the assets are unpacked once, into `assets` in the app's
//! internal folder ([`dir`]), and everything downstream opens ordinary files: `pm-ui`'s `text.rs`
//! looks for `assets/fonts/DejaVuSans.ttf` there, as it looks for it beside the executable on iOS.
//!
//! **SDL does the reading, so this needs no JNI and no `unsafe`.** `SDL_IOFromFile` on Android tries
//! the internal folder for a relative path and then the APK's assets (`AAssetManager_open`), and the
//! `sdl3` crate's [`IOStream`](sdl3::iostream::IOStream) implements [`std::io::Read`], so unpacking
//! is `io::copy`. The unpacked copies are under `assets`, not at the internal folder's root, so the
//! first try never finds one of them in place of the APK's.
//!
//! **The manifest says what is there**, since SDL can open an asset by name but not list a folder of
//! them. `tools/port/machine/android/assets.sh` writes `MANIFEST` at the APK's asset root, last, as
//! sorted `size<TAB>path` lines (relative, forward slashes, itself not listed). Sizes are in it so an
//! asset changed in place still differs, and so a short read is caught.
//!
//! The unpacking is Android's alone; the manifest's parsing, the files that left it and the path
//! check have no SDL in them, so they compile and are tested on every platform.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// The bundled list of what to unpack, at the APK's asset root and at the root of [`dir`].
pub const MANIFEST: &str = "MANIFEST";

/// Where the assets are unpacked: `assets` in the app's internal folder
/// ([`crate::folders::device_dirs`]' `support`, `SDL_GetAndroidInternalStoragePath`). `None` where
/// there is no device folder, which on Android means SDL named no internal folder.
///
/// `pm-ui`'s `text.rs` asks SDL for the same internal folder and looks for the font in `assets`
/// there; the two must agree.
pub fn dir() -> Option<PathBuf> {
    crate::folders::device_dirs().map(|dirs| dirs.support.join("assets"))
}

/// Unpacks the bundled assets into [`dir`] if they are missing or out of date; nothing off Android.
///
/// Called at the start of a device run ([`crate::phone::run_on_phone`]), before anything opens the
/// window or a font. Reports rather than fails: without the bundled font the text falls back to the
/// system's fonts, or SDL's debug font, which beats not starting.
pub fn unpack() {
    #[cfg(target_os = "android")]
    {
        match dir() {
            Some(dir) => apk::unpack_into(&dir),
            None => tracing::error!("no internal folder to unpack the bundled assets into"),
        }
    }
}

/// The unpacking itself, which needs SDL and an APK to read from.
#[cfg(target_os = "android")]
mod apk {
    use std::fs;
    use std::io;
    use std::path::Path;

    use sdl3::iostream::IOStream;

    use super::{Entry, MANIFEST, departed, entries};

    /// Unpacks every asset the APK's manifest lists into `dir`, unless the manifest there already
    /// says the same; removes what left the manifest; writes the manifest last.
    pub(super) fn unpack_into(dir: &Path) {
        let Some(wanted) = read_asset_to_string(MANIFEST) else {
            // An APK built without `assets.sh`, as in native-only iteration: nothing to do.
            tracing::debug!("no asset manifest in the APK; nothing bundled to unpack");
            return;
        };

        let installed = fs::read_to_string(dir.join(MANIFEST)).ok();
        if installed.as_deref() == Some(wanted.as_str()) {
            tracing::debug!("bundled assets are already unpacked and current");
            return;
        }

        let wanted_entries = entries(&wanted);
        if wanted_entries.is_empty() {
            tracing::warn!("the asset manifest is present but lists nothing usable");
            return;
        }

        tracing::info!(
            files = wanted_entries.len(),
            dir = %dir.display(),
            "unpacking bundled assets"
        );

        let mut bytes: u64 = 0;
        let mut failed = 0usize;
        for entry in &wanted_entries {
            match unpack_one(entry, dir) {
                Ok(written) => bytes += written,
                Err(error) => {
                    failed += 1;
                    tracing::error!(path = entry.path, %error, "could not unpack a bundled asset");
                }
            }
        }

        if failed > 0 {
            // The manifest is not written, so the next start tries again rather than taking a
            // half-unpacked folder for a finished one.
            tracing::error!(
                failed,
                of = wanted_entries.len(),
                "some assets did not unpack; will retry on the next start"
            );
            return;
        }

        // **The private folder survives an upgrade**, so an asset a build stopped shipping stays
        // for ever unless something removes it (KaraokeMachine's stale wallpapers). Only paths the
        // previous manifest listed are removed, so a file put there by hand is left alone. A
        // removal that fails is logged, not retried: the unpack itself succeeded.
        if let Some(installed) = installed.as_deref() {
            for path in departed(installed, &wanted) {
                match fs::remove_file(dir.join(path)) {
                    Ok(()) => tracing::info!(path, "removed an asset this build no longer carries"),
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                    Err(error) => {
                        tracing::warn!(path, %error, "could not remove a departed asset");
                    }
                }
            }
        }

        // Last: it is the mark that says the folder is complete.
        if let Err(error) = fs::write(dir.join(MANIFEST), &wanted) {
            tracing::error!(%error, "unpacked the assets but could not record the manifest");
            return;
        }
        tracing::info!(
            files = wanted_entries.len(),
            bytes,
            "bundled assets are ready"
        );
    }

    /// Copies one asset out of the APK into `dir`, making its folder.
    fn unpack_one(entry: &Entry<'_>, dir: &Path) -> io::Result<u64> {
        let target = dir.join(entry.path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }

        let mut source = IOStream::from_file(entry.path, "rb")
            .map_err(|error| io::Error::other(format!("APK asset: {error}")))?;
        let mut sink = fs::File::create(&target)?;
        let written = io::copy(&mut source, &mut sink)?;

        // A short read is silent otherwise, and shows later as a font that will not open, which
        // points nowhere near here.
        if written != entry.size {
            return Err(io::Error::other(format!(
                "expected {} bytes, unpacked {written}",
                entry.size
            )));
        }
        Ok(written)
    }

    /// A whole asset out of the APK as text, or `None` if it is not there.
    fn read_asset_to_string(name: &str) -> Option<String> {
        let mut stream = IOStream::from_file(name, "rb").ok()?;
        let mut text = String::new();
        io::Read::read_to_string(&mut stream, &mut text).ok()?;
        Some(text)
    }
}

/// One line of the manifest: an asset's size in bytes and its path under the asset root.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry<'a> {
    /// The size in bytes, which the unpacked copy must have.
    pub size: u64,
    /// The path, relative and with forward slashes; never escaping the asset folder.
    pub path: &'a str,
}

impl<'a> Entry<'a> {
    /// Parses `size<TAB>path`, ignoring surrounding spaces; `None` for anything malformed, and for a
    /// path [`is_safe_asset_path`] refuses.
    pub fn parse(line: &'a str) -> Option<Self> {
        let (size, path) = line.split_once('\t')?;
        let size = size.trim().parse().ok()?;
        let path = path.trim();
        is_safe_asset_path(path).then_some(Self { size, path })
    }
}

/// Every usable line of a manifest, in its order; malformed and unsafe lines are skipped.
pub fn entries(manifest: &str) -> Vec<Entry<'_>> {
    manifest.lines().filter_map(Entry::parse).collect()
}

/// The paths the `installed` manifest lists that the `wanted` one no longer does.
///
/// Both go through [`Entry::parse`], so an escaping line in either is ignored rather than acted on,
/// and a line of the installed one that cannot be read leaves its file where it is: the safe
/// direction to fail in. A file that only changed size has not departed.
pub fn departed<'a>(installed: &'a str, wanted: &str) -> Vec<&'a str> {
    let kept: HashSet<&str> = entries(wanted).into_iter().map(|e| e.path).collect();
    entries(installed)
        .into_iter()
        .map(|entry| entry.path)
        .filter(|path| !kept.contains(path))
        .collect()
}

/// Whether `path` stays inside the asset folder: not empty, not absolute, no `..`.
///
/// Nothing generates an escaping path, which is why it is refused rather than assumed: an APK is a
/// thing somebody else can rebuild, and an escaping path would write anywhere the app can.
///
/// The leading-separator check is on the string as well as `Path::is_absolute`, because the
/// manifest is written on a build host and read on a device: on Windows
/// `Path::new("/data/…").is_absolute()` is false, since an absolute path there needs a drive.
pub fn is_safe_asset_path(path: &str) -> bool {
    !(path.is_empty()
        || path.starts_with('/')
        || path.starts_with('\\')
        || path.contains("..")
        || Path::new(path).is_absolute())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_manifest_line_is_a_size_and_a_path() {
        let entry = Entry::parse("757076\tfonts/DejaVuSans.ttf").expect("parses");
        assert_eq!(entry.size, 757_076);
        assert_eq!(entry.path, "fonts/DejaVuSans.ttf");
    }

    #[test]
    fn surrounding_whitespace_does_not_defeat_the_parse() {
        let entry = Entry::parse(" 42 \t fonts/DejaVuSans.ttf ").expect("parses");
        assert_eq!(entry.size, 42);
        assert_eq!(entry.path, "fonts/DejaVuSans.ttf");
    }

    #[test]
    fn malformed_lines_are_skipped_rather_than_guessed_at() {
        assert!(Entry::parse("").is_none());
        assert!(Entry::parse("no tab here").is_none());
        assert!(Entry::parse("notanumber\tfonts/x.ttf").is_none());
        assert!(Entry::parse("123\t").is_none(), "empty path");
    }

    #[test]
    fn a_path_escaping_the_asset_folder_is_refused() {
        assert!(Entry::parse("10\t../settings.json").is_none());
        assert!(Entry::parse("10\tfonts/../../settings.json").is_none());
        assert!(Entry::parse("10\t/data/data/other/files/x").is_none());
        assert!(Entry::parse("10\t\\windows\\x").is_none());
        if cfg!(windows) {
            assert!(
                !is_safe_asset_path("C:\\x"),
                "a drive path is absolute there"
            );
        }
        assert!(is_safe_asset_path("fonts/DejaVuSans-LICENSE.txt"));
    }

    #[test]
    fn the_shipped_manifest_parses_whole() {
        let manifest = "7356\tfonts/DejaVuSans-LICENSE.txt\n757076\tfonts/DejaVuSans.ttf\n";
        let paths: Vec<&str> = entries(manifest).iter().map(|e| e.path).collect();
        assert_eq!(
            paths,
            ["fonts/DejaVuSans-LICENSE.txt", "fonts/DejaVuSans.ttf"]
        );
    }

    #[test]
    fn an_asset_that_left_the_manifest_is_reported_as_departed() {
        let installed = "1\tfonts/Old.ttf\n2\tfonts/DejaVuSans.ttf\n";
        let wanted = "2\tfonts/DejaVuSans.ttf\n3\tfonts/New.ttf\n";
        assert_eq!(departed(installed, wanted), ["fonts/Old.ttf"]);
    }

    #[test]
    fn a_file_that_only_changed_size_has_not_departed() {
        // The size triggers the re-unpack; it must not also mark the file for deletion.
        assert!(departed("1\tfonts/DejaVuSans.ttf\n", "2\tfonts/DejaVuSans.ttf\n").is_empty());
    }

    #[test]
    fn nothing_departs_when_the_manifests_agree() {
        let manifest = "1\ta.txt\n2\tb/c.txt\n";
        assert!(departed(manifest, manifest).is_empty());
    }

    #[test]
    fn an_unparseable_installed_line_leaves_its_file_alone() {
        let installed = "10\t../settings.json\nnonsense\n10\tgone.txt\n";
        assert_eq!(departed(installed, ""), ["gone.txt"]);
    }
}
