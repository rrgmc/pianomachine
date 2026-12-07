//! Everywhere but Android, where nothing arbitrates the sound.

use super::Change;

pub fn request() -> bool {
    true
}

pub fn abandon() {}

pub fn take() -> Option<Change> {
    None
}
