//! The app's two storage folders on Android, via [`sm_android::storage`].

use crate::ioscfg::Dirs;

/// The two folders, asked of Android once.
pub(super) fn device_dirs() -> Option<&'static Dirs> {
    static DIRS: std::sync::OnceLock<Option<Dirs>> = std::sync::OnceLock::new();
    DIRS.get_or_init(|| {
        let support = sm_android::storage::internal_dir()?;
        let documents = sm_android::storage::external_dir()
            .filter(|ext| ext.writable)
            .map(|ext| ext.path)
            .unwrap_or_else(|| support.clone());
        tracing::info!(
            internal = %support.display(),
            external = %documents.display(),
            "the app's folders"
        );
        Some(Dirs { support, documents })
    })
    .as_ref()
}
