//! What the app does as a port comes and goes, apart from any MIDI device: when to send the song
//! to the port or back to the built-in synthesizer, the notice to show, and the status line's
//! tag. The app calls [`Follow::update`] each frame with the status the MIDI thread reports.

use crate::Status;
use crate::ports::short_name;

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
    pub notice: Option<String>,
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

    fn notice(&self, status: &Status, lost: Option<&str>, chosen: Option<&str>) -> Option<String> {
        let (way, fallback) = match self.direction {
            Direction::Out => ("MIDI out", "playing on the built-in synthesizer"),
            Direction::In => ("MIDI in", "keys are not lit"),
        };
        let chosen = chosen.unwrap_or_default();
        Some(match status {
            Status::Off => return None,
            Status::Connected(name) if self.was_open => format!("{way} {name} is back"),
            Status::Connected(name) => format!("{way}: {name}"),
            Status::Missing => match lost {
                Some(name) => format!("{way} {name} lost: {fallback} until it returns"),
                None => format!("{way} {chosen} not found: {fallback} until it appears"),
            },
            Status::Failed(reason) => {
                format!("{way} {chosen} cannot be opened ({reason}): {fallback}")
            }
        })
    }
}

/// The status line's tag for one direction: for MIDI out always (the built-in synthesizer or the
/// port), for MIDI in only when an input is chosen.
pub fn status_tag(direction: Direction, chosen: Option<&str>, status: &Status) -> Option<String> {
    let short = |name: &str| short_name(name, TAG_NAME);
    match (direction, chosen, status) {
        (Direction::Out, None, _) => Some("Out: built-in".into()),
        (Direction::In, None, _) => None,
        (Direction::Out, _, Status::Connected(name)) => Some(format!("Out: {}", short(name))),
        (Direction::In, _, Status::Connected(name)) => Some(format!("In: {}", short(name))),
        (Direction::Out, Some(chosen), _) => {
            Some(format!("Out: built-in ({} missing)", short(chosen)))
        }
        (Direction::In, Some(chosen), _) => Some(format!("In: {} missing", short(chosen))),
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
        assert_eq!(update.notice.as_deref(), Some("MIDI out: USB Synth"));
        assert_eq!(follow.update(chosen, &connected("USB Synth")), None);

        let update = follow.update(chosen, &Status::Missing).unwrap();
        assert_eq!(update.to_port, Some(false));
        assert_eq!(
            update.notice.as_deref(),
            Some("MIDI out USB Synth lost: playing on the built-in synthesizer until it returns")
        );
        assert_eq!(follow.update(chosen, &Status::Missing), None, "said once");

        let update = follow.update(chosen, &connected("USB Synth")).unwrap();
        assert_eq!(update.to_port, Some(true));
        assert_eq!(update.notice.as_deref(), Some("MIDI out USB Synth is back"));
    }

    #[test]
    fn an_output_never_found_stays_on_the_built_in_synthesizer() {
        let mut follow = Follow::new(Direction::Out);
        let update = follow.update(Some("Roland"), &Status::Missing).unwrap();
        assert_eq!(
            update.to_port, None,
            "it never left the built-in synthesizer"
        );
        assert_eq!(
            update.notice.as_deref(),
            Some("MIDI out Roland not found: playing on the built-in synthesizer until it appears")
        );
        let failed = |reason: &str| Status::Failed(reason.into());
        let update = follow.update(Some("Roland"), &failed("busy")).unwrap();
        assert!(update.notice.unwrap().contains("cannot be opened (busy)"));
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
        assert_eq!(update.notice.as_deref(), Some("MIDI out: A"));
    }

    #[test]
    fn a_lost_input_says_keys_are_not_lit_and_never_routes() {
        let mut follow = Follow::new(Direction::In);
        let update = follow.update(Some("Keys"), &connected("Keys 49")).unwrap();
        assert_eq!(update.to_port, None);
        assert_eq!(update.notice.as_deref(), Some("MIDI in: Keys 49"));
        let update = follow.update(Some("Keys"), &Status::Missing).unwrap();
        assert_eq!(
            update.notice.as_deref(),
            Some("MIDI in Keys 49 lost: keys are not lit until it returns")
        );
        let update = follow.update(Some("Keys"), &connected("Keys 49")).unwrap();
        assert_eq!(update.notice.as_deref(), Some("MIDI in Keys 49 is back"));
    }

    #[test]
    fn the_status_tag_names_the_choice() {
        let out = Direction::Out;
        assert_eq!(
            status_tag(out, None, &Status::Off).as_deref(),
            Some("Out: built-in")
        );
        assert_eq!(
            status_tag(out, Some("x"), &connected("Microsoft GS Wavetable Synth")).as_deref(),
            Some("Out: Microsoft GS Wavetable…")
        );
        assert_eq!(
            status_tag(out, Some("Roland"), &Status::Missing).as_deref(),
            Some("Out: built-in (Roland missing)")
        );
        let input = Direction::In;
        assert_eq!(status_tag(input, None, &Status::Off), None);
        assert_eq!(
            status_tag(input, Some("k"), &connected("Keys")).as_deref(),
            Some("In: Keys")
        );
        assert_eq!(
            status_tag(input, Some("Keys"), &Status::Failed("busy".into())).as_deref(),
            Some("In: Keys missing")
        );
    }
}
