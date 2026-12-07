//! Audio focus: asking Android for the sound while a song plays, and pausing when somebody else
//! takes it. Copied from KaraokeMachine's `audiofocus`, without its Samsung television half.
//!
//! **Android arbitrates who is heard.** An app that never asks is talked over by another player,
//! and one that never listens plays on under a phone call. Both halves are here.
//!
//! **The policy is a pure function.** [`action`] takes the change Android reported and whether a
//! song is owed, and says what to do, so every branch is tested on a desktop. [`Focus`] holds the
//! two flags an app keeps between frames; what is left (a request, an abandon and the listener)
//! is platform code, and the listener's JNI export is in each app's Android crate, since a
//! `no_mangle` symbol in this rlib need not reach the library (the reason `SDL_main` is there too).
//!
//! **Focus is held only while a song plays**, and given back when the app leaves the screen
//! ([`Focus::leave`]): an app holding focus is exempt from Android's cached-app freezer, and leaving
//! the screen pauses the song anyway.
//!
//! Off Android, [`Focus`] asks nobody and answers nothing: iOS has an audio session, which cpal
//! answers, and a desktop lets every app be heard at once.

/// What Android said about the sound: the four `AUDIOFOCUS_*` changes, named for what they mean.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// Somebody else owns the sound now, and is not giving it back (another player).
    Lost,
    /// Somebody else needs it for a while; a call is the ordinary case.
    LostForNow,
    /// Somebody else is heard over the top, and Android lowers the song itself (a chime).
    Ducked,
    /// It is the app's again.
    Regained,
}

/// Android's `AudioManager` constants, which are stable API.
mod code {
    /// `AUDIOFOCUS_GAIN`.
    pub const GAIN: i32 = 1;
    /// `AUDIOFOCUS_LOSS`.
    pub const LOSS: i32 = -1;
    /// `AUDIOFOCUS_LOSS_TRANSIENT`.
    pub const LOSS_TRANSIENT: i32 = -2;
    /// `AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK`.
    pub const LOSS_TRANSIENT_CAN_DUCK: i32 = -3;
}

/// Reads the integer Android hands the listener; a value it adds later is `None`, rather than a
/// guess that would pause a song for a reason nobody could name.
pub fn from_code(value: i32) -> Option<Change> {
    match value {
        code::GAIN => Some(Change::Regained),
        code::LOSS => Some(Change::Lost),
        code::LOSS_TRANSIENT => Some(Change::LostForNow),
        code::LOSS_TRANSIENT_CAN_DUCK => Some(Change::Ducked),
        _ => None,
    }
}

/// What the app does to the song about a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Pause the song.
    Pause,
    /// Play the song again, which this paused.
    Play,
}

/// What to do about `change`, and whether a song is owed afterwards; `owed` says whether one is
/// coming in.
///
/// **The owed flag is what keeps this from resuming what the person paused.** Only a song this
/// paused for a while (a call) is owed, and only an owed song plays again when the sound comes back.
/// `Ducked` does nothing on purpose: the request says the app does not pause when ducked, so
/// Android lowers the song for the length of the chime, and a player plays through it.
pub fn action(change: Change, owed: bool) -> (Option<Command>, bool) {
    match change {
        Change::Lost => (Some(Command::Pause), false),
        Change::LostForNow => (Some(Command::Pause), true),
        Change::Ducked => (None, owed),
        Change::Regained if owed => (Some(Command::Play), false),
        Change::Regained => (None, false),
    }
}

/// An app's side of audio focus, settled once a frame.
#[derive(Debug, Default)]
pub struct Focus {
    /// Whether the app holds the request (asked and not given back).
    held: bool,
    /// Whether a song was paused for a while and plays again when the sound comes back.
    owed: bool,
}

impl Focus {
    /// Reads what Android reported since the last frame and says what to do to the song, given
    /// whether it is `playing` now; then asks for the sound if the song plays (or is about to), and
    /// gives it back once it is paused and nothing is owed.
    pub fn settle(&mut self, playing: bool) -> Option<Command> {
        self.settle_with(
            platform::take(),
            playing,
            platform::request,
            platform::abandon,
        )
    }

    /// [`Self::settle`], with the platform's three calls handed in, so the tests can play Android.
    fn settle_with(
        &mut self,
        change: Option<Change>,
        playing: bool,
        request: impl FnOnce() -> bool,
        abandon: impl FnOnce(),
    ) -> Option<Command> {
        let mut command = None;
        if let Some(change) = change {
            tracing::debug!(?change, owed = self.owed, "audio focus changed");
            let (said, owed) = action(change, self.owed);
            self.owed = owed;
            // A pause nobody needs (the song already stopped) is not said, but the debt stands.
            command = said.filter(|c| (*c == Command::Pause) == playing);
        }
        let will_play = match command {
            Some(Command::Pause) => false,
            Some(Command::Play) => true,
            None => playing,
        };
        if will_play && command.is_none() {
            // The person played it themselves: nothing is owed any more.
            self.owed = false;
        }
        if will_play && !self.held {
            self.held = request();
        } else if !will_play && self.held && !self.owed {
            abandon();
            self.held = false;
        }
        command
    }

    /// The app is leaving the screen, which pauses the song: give the sound back and forget a debt,
    /// so a call ending while the app is away does not start a song nobody sees.
    pub fn leave(&mut self) {
        self.owed = false;
        if self.held {
            platform::abandon();
            self.held = false;
        }
    }
}

/// Everywhere but Android, where nothing arbitrates the sound.
#[cfg(not(target_os = "android"))]
mod platform {
    use super::Change;

    pub fn request() -> bool {
        true
    }

    pub fn abandon() {}

    pub fn take() -> Option<Change> {
        None
    }
}

#[cfg(target_os = "android")]
pub use platform::report;

/// Android: the activity's `requestAudioFocus` and `abandonAudioFocus`, and the listener's store.
#[cfg(target_os = "android")]
mod platform {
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
        crate::androidctx::call_activity(jni::jni_str!("requestAudioFocus")).unwrap_or_else(
            |error| {
                tracing::warn!(%error, "could not ask for audio focus");
                true
            },
        )
    }

    /// Gives the sound back.
    pub fn abandon() {
        if let Err(error) = crate::androidctx::call_activity(jni::jni_str!("abandonAudioFocus")) {
            tracing::warn!(%error, "could not give audio focus back");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_codes_are_the_four_cases() {
        assert_eq!(from_code(1), Some(Change::Regained));
        assert_eq!(from_code(-1), Some(Change::Lost));
        assert_eq!(from_code(-2), Some(Change::LostForNow));
        assert_eq!(from_code(-3), Some(Change::Ducked));
        for stranger in [0, 2, -4, i32::MIN, i32::MAX] {
            assert_eq!(from_code(stranger), None, "{stranger}");
        }
    }

    #[test]
    fn what_each_change_asks_for() {
        let pause = Some(Command::Pause);
        let play = Some(Command::Play);
        let cases = [
            (Change::Lost, false, pause, false),
            (Change::Lost, true, pause, false),
            (Change::LostForNow, false, pause, true),
            (Change::LostForNow, true, pause, true),
            (Change::Ducked, false, None, false),
            (Change::Ducked, true, None, true),
            (Change::Regained, false, None, false),
            (Change::Regained, true, play, false),
        ];
        for (change, owed, want, want_owed) in cases {
            assert_eq!(
                action(change, owed),
                (want, want_owed),
                "{change:?} owed={owed}"
            );
        }
    }

    /// Runs one frame of `focus` and returns its command and what it asked of the platform.
    fn frame(
        focus: &mut Focus,
        change: Option<Change>,
        playing: bool,
    ) -> (Option<Command>, &'static str) {
        let asked = std::cell::Cell::new("");
        let command = focus.settle_with(
            change,
            playing,
            || {
                asked.set("request");
                true
            },
            || asked.set("abandon"),
        );
        (command, asked.get())
    }

    /// Asked for when a song starts, given back when it stops.
    #[test]
    fn held_only_while_playing() {
        let mut focus = Focus::default();
        assert_eq!(frame(&mut focus, None, false), (None, ""));
        assert_eq!(frame(&mut focus, None, true), (None, "request"));
        assert_eq!(frame(&mut focus, None, true), (None, ""), "once");
        assert_eq!(frame(&mut focus, None, false), (None, "abandon"));
        assert_eq!(frame(&mut focus, None, false), (None, ""), "once");
    }

    /// A call pauses the song and keeps the request, so Android gives the sound back; then it plays.
    #[test]
    fn a_call_pauses_and_comes_back() {
        let mut focus = Focus::default();
        frame(&mut focus, None, true);
        assert_eq!(
            frame(&mut focus, Some(Change::LostForNow), true),
            (Some(Command::Pause), ""),
            "paused, and the request kept"
        );
        assert_eq!(
            frame(&mut focus, None, false),
            (None, ""),
            "kept while owed"
        );
        assert_eq!(
            frame(&mut focus, Some(Change::Regained), false),
            (Some(Command::Play), "")
        );
        assert_eq!(frame(&mut focus, None, true), (None, ""));
    }

    /// Another player taking the sound pauses the song for good.
    #[test]
    fn another_player_pauses_for_good() {
        let mut focus = Focus::default();
        frame(&mut focus, None, true);
        assert_eq!(
            frame(&mut focus, Some(Change::Lost), true),
            (Some(Command::Pause), "abandon")
        );
        assert_eq!(frame(&mut focus, Some(Change::Regained), false), (None, ""));
    }

    /// A song the person paused does not start when the sound comes back.
    #[test]
    fn nothing_resumes_what_the_person_paused() {
        let mut focus = Focus::default();
        frame(&mut focus, None, true);
        frame(&mut focus, None, false);
        assert_eq!(frame(&mut focus, Some(Change::Regained), false), (None, ""));
    }

    /// Played again by hand during a call: the debt is gone, so the end of the call starts nothing.
    #[test]
    fn played_by_hand_pays_the_debt() {
        let mut focus = Focus::default();
        frame(&mut focus, None, true);
        frame(&mut focus, Some(Change::LostForNow), true);
        frame(&mut focus, None, true);
        frame(&mut focus, None, false);
        assert_eq!(frame(&mut focus, Some(Change::Regained), false), (None, ""));
    }

    /// A chime ducks the song and nothing else happens.
    #[test]
    fn a_chime_is_played_through() {
        let mut focus = Focus::default();
        frame(&mut focus, None, true);
        assert_eq!(frame(&mut focus, Some(Change::Ducked), true), (None, ""));
    }
}
