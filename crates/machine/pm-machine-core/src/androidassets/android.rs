//! The unpacking itself, which needs SDL and an APK to read from.

use std::fs;
use std::io;
use std::path::Path;

use sdl3::iostream::IOStream;

use super::{Entry, MANIFEST, departed, entries};

/// Unpacks every asset the APK's manifest lists into `dir`, unless the manifest there already
/// says the same; removes what left the manifest; writes the manifest last.
pub(super) fn unpack() {
    match super::dir() {
        Some(dir) => unpack_into(&dir),
        None => tracing::error!("no internal folder to unpack the bundled assets into"),
    }
}

fn unpack_into(dir: &Path) {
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
