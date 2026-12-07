//! Everywhere but Android: the folders iOS's shell handed down, and none on a desktop.

use crate::ioscfg::Dirs;

pub(super) fn device_dirs() -> Option<&'static Dirs> {
    crate::ioscfg::dirs()
}
