//! What the app does as a port comes and goes, apart from any MIDI device: when to send the song
//! to the port or back to the built-in synthesizer, the notice to show, and the status line's
//! tag. The app calls [`Follow::update`] each frame with the status the MIDI thread reports.
//!
//! **A notice and a tag are what happened, not a sentence**: the app words them in the language
//! it speaks, as KaraokeMachine's screen leaves the sentences it does not draw to its caller.

use crate::Status;
use sm_midi_io::ports::short_name;

/// The longest port name the status line shows.
const TAG_NAME: usize = 24;

/// Which way a port goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// MIDI out: the song plays through it.
    Out,
    /// MIDI in: the keys pressed on it light up.
    In,
}

/// What changed, for the app to act on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    /// For MIDI out, whether the song should now go to the port (`true`) or to the built-in
    /// synthesizer (`false`); `None` when that did not change.
    pub to_port: Option<bool>,
    /// A notice to show, if any.
    pub notice: Option<Notice>,
}

/// What a notice says happened to the port of a direction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    /// The port, lost before, is open again.
    Back(String),
    /// The port chosen is open.
    Connected(String),
    /// The port was open and is gone: until it returns, the song plays on the built-in
    /// synthesizer, or the keys are not lit.
    Lost(String),
    /// The port chosen was never found: until it appears, as for [`Notice::Lost`].
    NotFound(String),
    /// The port chosen cannot be opened, for this reason.
    Failed {
        /// The port chosen.
        port: String,
        /// Why, as the system says it.
        reason: String,
    },
}

/// The status line's tag for one direction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tag {
    /// The song plays on the built-in synthesizer, as chosen.
    OutBuiltIn,
    /// The song plays on this port, its name shortened.
    Out(String),
    /// The output chosen, named shortened, is missing: the built-in synthesizer plays.
    OutMissing(String),
    /// The keys played on this port, its name shortened, light.
    In(String),
    /// The input chosen, named shortened, is missing.
    InMissing(String),
}

/// Follows one direction's status from frame to frame.
#[derive(Debug, Clone)]
pub struct Follow {
    direction: Direction,
    last: Status,
    /// The choice the status belongs to, to tell a port lost from one never found.
    chosen: Option<String>,
    /// Whether the port chosen has been open since it was chosen.
    was_open: bool,
}

impl Follow {
    /// Follows MIDI out or MIDI in, with nothing chosen yet.
    pub fn new(direction: Direction) -> Self {
        Self {
            direction,
            last: Status::Off,
            chosen: None,
            was_open: false,
        }
    }

    /// Takes the status now, for the port `chosen` (a name or part of one; `None` when none is).
    /// Returns what changed since the last call, if anything did.
    pub fn update(&mut self, chosen: Option<&str>, status: &Status) -> Option<Update> {
        if self.chosen.as_deref() != chosen {
            self.chosen = chosen.map(str::to_owned);
            self.was_open = false;
        }
        if status.same_kind(&self.last) {
            return None;
        }
        let was_connected = matches!(self.last, Status::Connected(_));
        let lost_name = match &self.last {
            Status::Connected(name) => Some(name.clone()),
            _ => None,
        };
        let connected = matches!(status, Status::Connected(_));
        let notice = self.notice(status, lost_name.as_deref(), chosen);
        if connected {
            self.was_open = true;
        }
        self.last = status.clone();
        Some(Update {
            to_port: (self.direction == Direction::Out && was_connected != connected)
                .then_some(connected),
            notice,
        })
    }

    fn notice(&self, status: &Status, lost: Option<&str>, chosen: Option<&str>) -> Option<Notice> {
        let chosen = chosen.unwrap_or_default().to_owned();
        Some(match status {
            Status::Off => return None,
            Status::Connected(name) if self.was_open => Notice::Back(name.clone()),
            Status::Connected(name) => Notice::Connected(name.clone()),
            Status::Missing => match lost {
                Some(name) => Notice::Lost(name.to_owned()),
                None => Notice::NotFound(chosen),
            },
            Status::Failed(reason) => Notice::Failed {
                port: chosen,
                reason: reason.clone(),
            },
        })
    }
}

/// The status line's tag for one direction: for MIDI out always (the built-in synthesizer or the
/// port), for MIDI in only when an input is chosen.
pub fn status_tag(direction: Direction, chosen: Option<&str>, status: &Status) -> Option<Tag> {
    let short = |name: &str| short_name(name, TAG_NAME);
    match (direction, chosen, status) {
        (Direction::Out, None, _) => Some(Tag::OutBuiltIn),
        (Direction::In, None, _) => None,
        (Direction::Out, _, Status::Connected(name)) => Some(Tag::Out(short(name))),
        (Direction::In, _, Status::Connected(name)) => Some(Tag::In(short(name))),
        (Direction::Out, Some(chosen), _) => Some(Tag::OutMissing(short(chosen))),
        (Direction::In, Some(chosen), _) => Some(Tag::InMissing(short(chosen))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn connected(name: &str) -> Status {
        Status::Connected(name.into())
    }

    #[test]
    fn a_lost_output_falls_back_and_returns() {
        let mut follow = Follow::new(Direction::Out);
        let chosen = Some("synth");
        assert_eq!(follow.update(chosen, &Status::Off), None, "not looked yet");
        let update = follow.update(chosen, &connected("USB Synth")).unwrap();
        assert_eq!(update.to_port, Some(true));
        assert_eq!(update.notice, Some(Notice::Connected("USB Synth".into())));
        assert_eq!(follow.update(chosen, &connected("USB Synth")), None);

        let update = follow.update(chosen, &Status::Missing).unwrap();
        assert_eq!(update.to_port, Some(false));
        assert_eq!(update.notice, Some(Notice::Lost("USB Synth".into())));
        assert_eq!(follow.update(chosen, &Status::Missing), None, "said once");

        let update = follow.update(chosen, &connected("USB Synth")).unwrap();
        assert_eq!(update.to_port, Some(true));
        assert_eq!(update.notice, Some(Notice::Back("USB Synth".into())));
    }

    #[test]
    fn an_output_never_found_stays_on_the_built_in_synthesizer() {
        let mut follow = Follow::new(Direction::Out);
        let update = follow.update(Some("Roland"), &Status::Missing).unwrap();
        assert_eq!(
            update.to_port, None,
            "it never left the built-in synthesizer"
        );
        assert_eq!(update.notice, Some(Notice::NotFound("Roland".into())));
        let failed = |reason: &str| Status::Failed(reason.into());
        let update = follow.update(Some("Roland"), &failed("busy")).unwrap();
        assert_eq!(
            update.notice,
            Some(Notice::Failed {
                port: "Roland".into(),
                reason: "busy".into()
            })
        );
        assert_eq!(
            follow.update(Some("Roland"), &failed("still busy")),
            None,
            "a new reason is not a new notice"
        );
    }

    #[test]
    fn choosing_the_built_in_synthesizer_leaves_the_port_without_a_notice() {
        let mut follow = Follow::new(Direction::Out);
        follow.update(Some("A"), &connected("A"));
        let update = follow.update(None, &Status::Off).unwrap();
        assert_eq!(update.to_port, Some(false));
        assert_eq!(update.notice, None);
        // A new choice that connects is not "back".
        let update = follow.update(Some("A"), &connected("A")).unwrap();
        assert_eq!(update.notice, Some(Notice::Connected("A".into())));
    }

    #[test]
    fn a_lost_input_says_keys_are_not_lit_and_never_routes() {
        let mut follow = Follow::new(Direction::In);
        let update = follow.update(Some("Keys"), &connected("Keys 49")).unwrap();
        assert_eq!(update.to_port, None);
        assert_eq!(update.notice, Some(Notice::Connected("Keys 49".into())));
        let update = follow.update(Some("Keys"), &Status::Missing).unwrap();
        assert_eq!(update.notice, Some(Notice::Lost("Keys 49".into())));
        let update = follow.update(Some("Keys"), &connected("Keys 49")).unwrap();
        assert_eq!(update.notice, Some(Notice::Back("Keys 49".into())));
    }

    #[test]
    fn the_status_tag_names_the_choice() {
        let out = Direction::Out;
        assert_eq!(status_tag(out, None, &Status::Off), Some(Tag::OutBuiltIn));
        assert_eq!(
            status_tag(out, Some("x"), &connected("Microsoft GS Wavetable Synth")),
            Some(Tag::Out("Microsoft GS Wavetable…".into()))
        );
        assert_eq!(
            status_tag(out, Some("Roland"), &Status::Missing),
            Some(Tag::OutMissing("Roland".into()))
        );
        let input = Direction::In;
        assert_eq!(status_tag(input, None, &Status::Off), None);
        assert_eq!(
            status_tag(input, Some("k"), &connected("Keys")),
            Some(Tag::In("Keys".into()))
        );
        assert_eq!(
            status_tag(input, Some("Keys"), &Status::Failed("busy".into())),
            Some(Tag::InMissing("Keys".into()))
        );
    }
}
