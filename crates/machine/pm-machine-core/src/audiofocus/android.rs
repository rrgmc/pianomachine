//! Android: the activity's `requestAudioFocus` and `abandonAudioFocus`, and the listener's store.

use std::sync::atomic::{AtomicI32, Ordering};

use super::{Change, from_code};

/// The last change Android reported, until a frame reads it; [`NONE`] when there is none.
///
/// **Written on Android's main thread, read on the app's**, so an atomic: the listener runs on
/// the thread an ANR is measured on, so it stores one integer and returns.
static REPORTED: AtomicI32 = AtomicI32::new(NONE);

/// Nothing reported since the last read; zero is none of Android's codes.
const NONE: i32 = 0;

/// Keeps the change the listener was handed, for the next frame. Called by each app's
/// `Java_com_rrgmc_pianomachine_AudioFocus_onAudioFocusChange`.
pub fn report(change: i32) {
    REPORTED.store(change, Ordering::Release);
}

/// Takes the change Android reported, leaving nothing behind; two between frames read as the
/// later, which is the one that describes the sound now.
pub fn take() -> Option<Change> {
    match REPORTED.swap(NONE, Ordering::AcqRel) {
        NONE => None,
        value => from_code(value),
    }
}

/// Asks for the sound, and says whether it was given. A failure to reach Java answers yes:
/// playing over somebody is better than refusing to play, which is what the app did before.
pub fn request() -> bool {
    crate::androidctx::call_activity(jni::jni_str!("requestAudioFocus")).unwrap_or_else(|error| {
        tracing::warn!(%error, "could not ask for audio focus");
        true
    })
}

/// Gives the sound back.
pub fn abandon() {
    if let Err(error) = crate::androidctx::call_activity(jni::jni_str!("abandonAudioFocus")) {
        tracing::warn!(%error, "could not give audio focus back");
    }
}
