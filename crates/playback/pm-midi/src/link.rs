//! Keeping a chosen port open, apart from any MIDI device: at each look at the port list, whether
//! to open the port, keep it, or count it lost. The MIDI thread does what this says.

use crate::ports::find_port;

/// A chosen port and the one open for it.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Link {
    /// What was asked for: a name, or part of one. `None` when no port is chosen.
    pub(crate) wanted: Option<String>,
    /// The name of the port open now.
    pub(crate) open: Option<String>,
}

/// What to do after a look at the port list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Action {
    /// Leave things as they are: open and still listed, or chosen and still not there.
    Keep,
    /// Open the port of this name, which matches what was asked for.
    Open(String),
    /// The open port is no longer listed: close it.
    Lost,
}

impl Link {
    /// What to do, given the port names listed now.
    pub(crate) fn check(&self, names: &[String]) -> Action {
        let Some(pattern) = &self.wanted else {
            return Action::Keep;
        };
        match &self.open {
            Some(open) if names.contains(open) => Action::Keep,
            Some(_) => Action::Lost,
            None => find_port(names, pattern).map_or(Action::Keep, |n| Action::Open(n.to_owned())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn a_port_is_opened_when_listed_lost_when_not_and_opened_again_when_back() {
        let mut link = Link {
            wanted: Some("synth".into()),
            open: None,
        };
        assert_eq!(
            link.check(&names(&["Other"])),
            Action::Keep,
            "not there yet"
        );
        let action = link.check(&names(&["Other", "USB Synth"]));
        assert_eq!(action, Action::Open("USB Synth".into()));
        link.open = Some("USB Synth".into());
        assert_eq!(link.check(&names(&["USB Synth"])), Action::Keep);
        assert_eq!(link.check(&names(&["Other"])), Action::Lost, "unplugged");
        link.open = None;
        assert_eq!(link.check(&names(&[])), Action::Keep, "still gone");
        assert_eq!(
            link.check(&names(&["USB Synth"])),
            Action::Open("USB Synth".into()),
            "back"
        );
    }

    #[test]
    fn nothing_chosen_does_nothing() {
        let link = Link::default();
        assert_eq!(link.check(&names(&["Any"])), Action::Keep);
    }

    #[test]
    fn an_open_port_is_kept_while_listed_even_if_another_matches_better() {
        let link = Link {
            wanted: Some("Synth".into()),
            open: Some("USB Synth".into()),
        };
        assert_eq!(link.check(&names(&["Synth", "USB Synth"])), Action::Keep);
    }
}
