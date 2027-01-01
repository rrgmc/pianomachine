//! The sample songs that the iOS and Android apps carry, for somebody who has no songs yet.
//!
//! One small `.pmpkg`, built by `tools/dist/samples.sh` from the public-domain tunes of the
//! README's pictures. **Nothing installs it unasked.** The song list offers it with a button while
//! there are no songs, and a press hands it to [`crate::song_list::SongList::add_package`], which a
//! dropped file reaches too, so it is a package like any other afterwards. See `The phone apps carry
//! sample songs` in `docs/decisions/foundations.md`. Mirrors KaraokeMachine's `samples`.
//!
//! **Whether this copy carries it is asked of the app's own files**, not of the platform: only the
//! iOS and Android builds stage it.

use std::path::{Path, PathBuf};

/// The package's id, which `tools/dev/screenshots/demo.json` gives it.
pub const ID: &str = "sample-songs";

/// Where the package is among the bundled assets. `tools/port/machine/{ios,android}/assets.sh` put
/// it there.
const SUBPATH: &str = "samples/sample-songs.pmpkg";

/// The package, where this copy of the app carries one: on Android unpacked from the APK
/// ([`crate::androidassets::dir`]), on iOS in the bundle, beside the executable.
pub fn package() -> Option<PathBuf> {
    let beside = std::env::current_exe().ok().and_then(|exe| {
        let dir = exe.parent()?;
        Some(dir.join("assets"))
    });
    carried_in(crate::androidassets::dir().into_iter().chain(beside))
}

/// The package in the first of `assets` that holds it.
fn carried_in(assets: impl IntoIterator<Item = impl AsRef<Path>>) -> Option<PathBuf> {
    (assets.into_iter())
        .map(|dir| dir.as_ref().join(SUBPATH))
        .find(|file| file.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_are_found_only_where_the_app_carries_them() {
        let root = std::env::temp_dir().join(format!("pm-samples-{}", std::process::id()));
        let (without, with) = (root.join("without"), root.join("with"));
        let file = with.join(SUBPATH);
        std::fs::create_dir_all(&without).unwrap();
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        assert_eq!(carried_in([&without, &with]), None);
        std::fs::write(&file, b"a package").unwrap();
        assert_eq!(carried_in([&without, &with]), Some(file));
        std::fs::remove_dir_all(&root).unwrap();
    }
}
