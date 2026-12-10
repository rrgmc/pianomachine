//! Android: opening APK assets through SDL's `IOStream` for [`sm_android::assets::unpack`].

use std::io;

use sdl3::iostream::IOStream;

pub(super) fn unpack() {
    match super::dir() {
        Some(dir) => sm_android::assets::unpack(&dir, |path| {
            IOStream::from_file(path, "rb")
                .map_err(|error| io::Error::other(format!("APK asset: {error}")))
        }),
        None => tracing::error!("no internal folder to unpack the bundled assets into"),
    }
}
