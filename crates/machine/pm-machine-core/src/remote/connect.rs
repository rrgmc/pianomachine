//! Where the app to control is: a list over the song list, as the favorites folders' names are
//! typed in theirs. Its lines are the apps found on the home network (`pm_api::discover`), then
//! the address and the code typed, Connect and Cancel; filled in with the app controlled last,
//! kept in `settings.json`.
//!
//! An app is found by its mDNS announcement or by a sweep of the API's port on this device's
//! networks, which finds an iPad's too. An app found is picked and connected to at once when its code is known (kept by its id, or
//! the last app's at its address); else its address is filled in and the code asked, once. The
//! address typed is what the other app's address card shows (`http://192.168.1.5:7370/admin/`),
//! or any part of it: the host alone takes the API's port, 7370. The code is its six digits; none
//! is needed for this device's own address.

use std::collections::BTreeMap;

use pm_api::discover::{Finder, Sighting};
use sdl3::keyboard::{Keycode, Mod};

use super::RemoteTarget;
use crate::words::{say, say_hint, say_with};
use pm_display::ChoiceList;
use sm_locale::FluentValue;

/// A line of the form.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Line {
    /// Over the apps found: *Looking…*, or *On the home network*. Never selected.
    Heading,
    /// An app found, by its id.
    Found(String),
    Address,
    Code,
    Connect,
    Cancel,
}

/// The caret after the text being typed, as the lists that name things draw it.
const CARET: char = '\u{258f}';

/// What the form asks of the app after a key or a press.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    /// Nothing: the form stays.
    Nothing,
    /// Control this app: the form closes.
    Connect(RemoteTarget),
    /// Close the form.
    Close,
}

/// Where the app to control is (see the module's documentation).
#[derive(Debug)]
pub struct ConnectForm {
    address: String,
    code: String,
    selected: Line,
    problem: Option<String>,
    /// The app controlled last, whose code goes with its address.
    last: Option<RemoteTarget>,
    /// The codes of the apps controlled, by their ids.
    known: BTreeMap<String, String>,
    /// Looking on the home network, while the form is open; `None` where there is no mDNS.
    finder: Option<Finder>,
    /// The apps found, by name.
    found: Vec<Sighting>,
    /// Whether a key or a press moved the selection or typed: until then, the first app found
    /// takes the selection.
    touched: bool,
}

impl ConnectForm {
    /// The form, filled in with `last`, the app controlled last, if any: on Connect then, so
    /// Enter connects to it again. `known` are the codes of the apps controlled, by their ids.
    #[must_use]
    pub fn new(last: Option<&RemoteTarget>, known: BTreeMap<String, String>) -> Self {
        let (address, code) = last.map_or_else(Default::default, |t| (t.address(), t.code.clone()));
        let selected = if address.is_empty() {
            Line::Address
        } else {
            Line::Connect
        };
        Self {
            address,
            code,
            selected,
            problem: None,
            last: last.cloned(),
            known,
            finder: None,
            found: Vec::new(),
            touched: false,
        }
    }

    /// Looks for the apps on the home network while the form is open (by mDNS, and a sweep of
    /// `port`, this app's own API's), leaving out this app's own (`own`, its id).
    #[must_use]
    pub fn looking(mut self, own: &str, port: u16) -> Self {
        self.finder = Some(Finder::start(own, port));
        self
    }

    /// Takes what the network said since the last call; whether the form changed.
    pub fn poll(&mut self) -> bool {
        let Some(finder) = &mut self.finder else {
            return false;
        };
        if !finder.poll() {
            return false;
        }
        let found = finder.found();
        self.see(found);
        true
    }

    /// Whether an app was found on the home network.
    #[must_use]
    pub fn found_any(&self) -> bool {
        !self.found.is_empty()
    }

    /// The apps found now: the selection stays on its line, or moves to the first app found while
    /// nothing was pressed and no app was offered.
    fn see(&mut self, found: Vec<Sighting>) {
        self.found = found;
        if let Line::Found(id) = &self.selected
            && !self.found.iter().any(|f| &f.id == id)
        {
            self.selected = Line::Address;
        }
        if !self.touched
            && self.selected == Line::Address
            && let Some(first) = self.found.first()
        {
            self.selected = Line::Found(first.id.clone());
        }
    }

    /// The lines, in order: the apps found under their heading (while looking, or once found),
    /// then the address, the code, Connect and Cancel.
    fn lines(&self) -> Vec<Line> {
        let mut lines = Vec::new();
        if self.finder.is_some() || !self.found.is_empty() {
            lines.push(Line::Heading);
            lines.extend(self.found.iter().map(|f| Line::Found(f.id.clone())));
        }
        lines.extend([Line::Address, Line::Code, Line::Connect, Line::Cancel]);
        lines
    }

    /// Where the selection is among [`ConnectForm::lines`].
    fn selected_at(&self, lines: &[Line]) -> usize {
        lines.iter().position(|l| *l == self.selected).unwrap_or(0)
    }

    /// Whether a line typed into is selected: the system's keyboard shows on a touch screen.
    #[must_use]
    pub fn typing(&self) -> bool {
        matches!(self.selected, Line::Address | Line::Code)
    }

    /// An app found's address as typed: its host, and its port unless it is the API's own.
    fn address_of(found: &Sighting) -> String {
        if found.port == pm_api::DEFAULT_PORT {
            found.host.to_string()
        } else {
            format!("{}:{}", found.host, found.port)
        }
    }

    /// The form as a list to draw.
    #[must_use]
    pub fn view(&self) -> ChoiceList {
        let typed = |line: Line, text: &str| {
            if self.selected == line {
                format!("{text}{CARET}")
            } else {
                text.to_owned()
            }
        };
        let lines = self.lines();
        let mut items = Vec::with_capacity(lines.len());
        let mut headings = Vec::new();
        let mut current = None;
        for (at, line) in lines.iter().enumerate() {
            items.push(match line {
                Line::Heading => {
                    headings.push(at);
                    say(if self.found.is_empty() {
                        "remote-connect-looking"
                    } else {
                        "remote-connect-found"
                    })
                }
                Line::Found(id) => {
                    let found = self.found.iter().find(|f| &f.id == id);
                    let (name, address) = found
                        .map_or_else(Default::default, |f| (f.name.clone(), Self::address_of(f)));
                    if found.is_some_and(|f| self.is_last(f)) {
                        current = Some(at);
                    }
                    say_with(
                        "remote-connect-app",
                        &[
                            ("name", FluentValue::from(name.as_str())),
                            ("address", FluentValue::from(address.as_str())),
                        ],
                    )
                }
                Line::Address => say_with(
                    "remote-connect-address",
                    &[(
                        "address",
                        FluentValue::from(typed(Line::Address, &self.address).as_str()),
                    )],
                ),
                Line::Code => say_with(
                    "remote-connect-code",
                    &[(
                        "code",
                        FluentValue::from(typed(Line::Code, &self.code).as_str()),
                    )],
                ),
                Line::Connect => say("remote-connect-go"),
                Line::Cancel => say("remote-connect-cancel"),
            });
        }
        let address_at = lines.iter().position(|l| *l == Line::Address).unwrap_or(0);
        let hint = self.problem.clone().unwrap_or_else(|| {
            if self.found.is_empty() {
                say_hint("remote-connect-hint", "remote-connect-hint-touch")
            } else {
                say_hint(
                    "remote-connect-hint-found",
                    "remote-connect-hint-found-touch",
                )
            }
        });
        ChoiceList {
            title: say("remote-connect-title"),
            items,
            selected: self.selected_at(&lines),
            current,
            hint,
            separators: if address_at > 0 {
                vec![address_at, address_at + 2]
            } else {
                vec![address_at + 2]
            },
            headings,
            ..ChoiceList::default()
        }
    }

    /// Whether `found` is the app controlled last: its id's code is the last's, or it is at the
    /// last's address.
    fn is_last(&self, found: &Sighting) -> bool {
        self.last.as_ref().is_some_and(|last| {
            (last.host == found.host.to_string() && last.port == found.port)
                || self.known.get(&found.id) == Some(&last.code) && !last.code.is_empty()
        })
    }

    /// Text typed into the line selected: the address takes anything but spaces, the code the
    /// signs a password has ([`pm_api::auth::is_password`]): the six digits on the other app's
    /// card, or the password chosen on its page.
    pub fn type_text(&mut self, text: &str) {
        match self.selected {
            Line::Address => self.address.extend(
                text.chars()
                    .filter(|c| !c.is_whitespace() && !c.is_control()),
            ),
            Line::Code => {
                for sign in text.chars().filter(char::is_ascii_graphic) {
                    if self.code.len() < pm_api::auth::PASSWORD_MAX {
                        self.code.push(sign);
                    }
                }
            }
            _ => return,
        }
        self.touched = true;
        self.problem = None;
    }

    /// Moves the selection `by` lines, over the headings, within the list.
    fn step(&mut self, by: isize) {
        let lines = self.lines();
        let mut at = self.selected_at(&lines);
        loop {
            let next = at.saturating_add_signed(by).min(lines.len() - 1);
            if next == at {
                break;
            }
            at = next;
            if lines[at] != Line::Heading {
                self.selected = lines[at].clone();
                break;
            }
        }
        self.touched = true;
    }

    /// A key pressed with `keymod` held: the arrows and Tab move between the lines, Enter
    /// chooses one, Backspace takes from the line typed into, Esc closes.
    pub fn key(&mut self, key: Keycode, keymod: Mod) -> Asked {
        match key {
            Keycode::Escape => return Asked::Close,
            Keycode::Up => self.step(-1),
            Keycode::Down | Keycode::Tab => self.step(1),
            Keycode::Backspace => {
                let all = crate::typing::erases_all(keymod);
                match self.selected {
                    Line::Address => crate::typing::backspace(&mut self.address, all),
                    Line::Code => crate::typing::backspace(&mut self.code, all),
                    _ => {}
                }
                self.touched = true;
            }
            Keycode::Return | Keycode::KpEnter | Keycode::Select => return self.choose(),
            _ => {}
        }
        Asked::Nothing
    }

    /// A press on line `line` of the list: it is selected, and an app found, Connect and Cancel
    /// act.
    pub fn pick(&mut self, line: usize) -> Asked {
        let lines = self.lines();
        let Some(picked) = lines.get(line).filter(|l| **l != Line::Heading) else {
            return Asked::Nothing;
        };
        self.selected = picked.clone();
        self.touched = true;
        match self.selected {
            Line::Address | Line::Code => Asked::Nothing,
            _ => self.choose(),
        }
    }

    /// Enter on the line selected: an app found, connected to when its code is known, else its
    /// code asked; from the address to the code; from the code or Connect, the app to control,
    /// or why not; Cancel closes.
    fn choose(&mut self) -> Asked {
        match self.selected.clone() {
            Line::Heading => Asked::Nothing,
            Line::Found(id) => {
                let Some(found) = self.found.iter().find(|f| f.id == id).cloned() else {
                    return Asked::Nothing;
                };
                self.choose_found(&found)
            }
            Line::Address => {
                self.selected = Line::Code;
                Asked::Nothing
            }
            Line::Code | Line::Connect => match self.target() {
                Ok(target) => Asked::Connect(target),
                Err(why) => {
                    self.problem = Some(why);
                    Asked::Nothing
                }
            },
            Line::Cancel => Asked::Close,
        }
    }

    /// An app found picked: connected to with the code known for it, by its id or as the last
    /// app at its address; else its address filled in and its code asked.
    fn choose_found(&mut self, found: &Sighting) -> Asked {
        let known = self.known.get(&found.id).cloned().or_else(|| {
            self.last
                .as_ref()
                .filter(|last| last.host == found.host.to_string() && last.port == found.port)
                .map(|last| last.code.clone())
                .filter(|code| !code.is_empty())
        });
        let target = |code: String| RemoteTarget {
            host: found.host.to_string(),
            port: found.port,
            code,
        };
        if let Some(code) = known {
            return Asked::Connect(target(code));
        }
        self.address = Self::address_of(found);
        self.code.clear();
        self.selected = Line::Code;
        self.problem = Some(say_with(
            "remote-connect-type-code",
            &[("name", FluentValue::from(found.name.as_str()))],
        ));
        Asked::Nothing
    }

    /// The app the form names, or why it names none.
    fn target(&self) -> Result<RemoteTarget, String> {
        let (host, port) =
            parse_address(&self.address).ok_or_else(|| say("remote-connect-no-address"))?;
        if !(self.code.is_empty() || pm_api::auth::is_password(&self.code)) {
            return Err(say("remote-connect-code-short"));
        }
        Ok(RemoteTarget {
            host,
            port,
            code: self.code.clone(),
        })
    }
}

/// The host and the port an address typed names: `192.168.1.5`, `192.168.1.5:7371`, the address
/// card's `http://192.168.1.5:7370/admin/`, or `[::1]:7370`; the API's port when none is given.
#[must_use]
pub fn parse_address(typed: &str) -> Option<(String, u16)> {
    parse_address_or(typed, pm_api::DEFAULT_PORT)
}

/// As [`parse_address`], with `default` the port of an address typed without one: a song
/// library's (7372) rather than an app's.
#[must_use]
pub fn parse_address_or(typed: &str, default: u16) -> Option<(String, u16)> {
    let typed = typed.trim();
    let rest = (typed.strip_prefix("http://"))
        .or_else(|| typed.strip_prefix("https://"))
        .unwrap_or(typed);
    let authority = rest.split('/').next().unwrap_or_default();
    let (host, port) = if let Some(inner) = authority.strip_prefix('[') {
        let (host, after) = inner.split_once(']')?;
        (host, after.strip_prefix(':'))
    } else {
        match authority.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        }
    };
    if host.is_empty() || host.contains(char::is_whitespace) {
        return None;
    }
    let port = match port {
        Some(port) => port.parse().ok().filter(|&p| p != 0)?,
        None => default,
    };
    Some((host.to_owned(), port))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_read_as_typed_or_as_the_card_shows_it() {
        let lan = |port| Some(("192.168.1.5".to_owned(), port));
        assert_eq!(parse_address("192.168.1.5"), lan(pm_api::DEFAULT_PORT));
        assert_eq!(parse_address(" 192.168.1.5:7371 "), lan(7371));
        assert_eq!(parse_address("http://192.168.1.5:7370/admin/"), lan(7370));
        assert_eq!(parse_address("[::1]:7470"), Some(("::1".to_owned(), 7470)));
        assert_eq!(
            parse_address("piano.local"),
            Some(("piano.local".to_owned(), 7370))
        );
        assert_eq!(parse_address(""), None);
        assert_eq!(parse_address("192.168.1.5:port"), None);
        assert_eq!(parse_address("192.168.1.5:0"), None);
    }

    #[test]
    fn the_form_is_typed_into_and_connects_to_what_it_names() {
        let mut form = ConnectForm::new(None, BTreeMap::new());
        assert!(form.typing());
        form.type_text("192.168.1.5");
        assert_eq!(form.key(Keycode::Return, Mod::NOMOD), Asked::Nothing);
        // Spaces are dropped: a code is read aloud in two threes.
        form.type_text("482 913");
        assert!(
            form.view().items[1].contains("482913"),
            "{}",
            form.view().items[1]
        );
        let Asked::Connect(target) = form.key(Keycode::Return, Mod::NOMOD) else {
            panic!("connects");
        };
        assert_eq!(
            target,
            RemoteTarget {
                host: "192.168.1.5".into(),
                port: 7370,
                code: "482913".into()
            }
        );
        assert_eq!(form.pick(3), Asked::Close);
    }

    #[test]
    fn a_password_chosen_on_the_other_apps_page_is_typed_as_a_code() {
        let mut form = ConnectForm::new(None, BTreeMap::new());
        form.type_text("192.168.1.5");
        form.key(Keycode::Return, Mod::NOMOD);
        form.type_text("Fur;Elise");
        let Asked::Connect(target) = form.key(Keycode::Return, Mod::NOMOD) else {
            panic!("connects");
        };
        assert_eq!(target.code, "Fur;Elise");
        form.type_text(&"x".repeat(pm_api::auth::PASSWORD_MAX + 5));
        assert!(form.code.len() <= pm_api::auth::PASSWORD_MAX);
    }

    #[test]
    fn the_last_app_is_offered_and_a_short_code_is_said_so() {
        let last = RemoteTarget {
            host: "10.0.0.2".into(),
            port: 7470,
            code: "123".into(),
        };
        let mut form = ConnectForm::new(Some(&last), BTreeMap::new());
        assert!(!form.typing(), "on Connect, to connect again");
        assert!(form.view().items[0].contains("10.0.0.2:7470"));
        assert_eq!(form.key(Keycode::Return, Mod::NOMOD), Asked::Nothing);
        assert_eq!(form.view().hint, say("remote-connect-code-short"));
        form.key(Keycode::Up, Mod::NOMOD);
        form.key(Keycode::Backspace, Mod::LCTRLMOD);
        assert_eq!(
            form.pick(2),
            Asked::Connect(RemoteTarget {
                code: String::new(),
                ..last
            }),
            "no code, for this device"
        );
    }

    fn tv(id: &str, last: u8) -> Sighting {
        Sighting {
            id: id.repeat(16),
            name: "Google TV Streamer".into(),
            version: "1.24.0".into(),
            host: std::net::Ipv4Addr::new(192, 168, 68, last),
            port: 7370,
            auth: false,
        }
    }

    #[test]
    fn an_app_found_takes_the_selection_and_asks_its_code_once() {
        let mut form = ConnectForm::new(None, BTreeMap::new());
        form.see(vec![tv("a", 55)]);
        let view = form.view();
        assert!(
            view.items[1].contains("Google TV Streamer"),
            "{:?}",
            view.items
        );
        assert!(view.items[1].contains("192.168.68.55"));
        assert!(
            !view.items[1].contains("7370"),
            "the API's own port is left out"
        );
        assert_eq!(view.headings, vec![0]);
        assert_eq!(view.selected, 1, "the app found, as nothing was pressed");

        assert_eq!(form.pick(1), Asked::Nothing, "its code is not known");
        assert!(form.typing(), "on the code");
        assert!(form.view().hint.contains("Google TV Streamer"));
        form.type_text("482913");
        assert_eq!(
            form.key(Keycode::Return, Mod::NOMOD),
            Asked::Connect(RemoteTarget {
                host: "192.168.68.55".into(),
                port: 7370,
                code: "482913".into(),
            })
        );
    }

    #[test]
    fn an_app_whose_code_is_known_is_connected_to_at_its_new_address() {
        let known = BTreeMap::from([("a".repeat(16), "482913".to_owned())]);
        let mut form = ConnectForm::new(None, known);
        form.see(vec![tv("a", 77)]);
        assert_eq!(
            form.key(Keycode::Return, Mod::NOMOD),
            Asked::Connect(RemoteTarget {
                host: "192.168.68.77".into(),
                port: 7370,
                code: "482913".into(),
            })
        );
    }

    #[test]
    fn the_last_app_at_its_address_lends_its_code_and_is_marked() {
        let last = RemoteTarget {
            host: "192.168.68.55".into(),
            port: 7370,
            code: "111222".into(),
        };
        let mut form = ConnectForm::new(Some(&last), BTreeMap::new());
        form.see(vec![tv("a", 55), tv("b", 60)]);
        let view = form.view();
        assert_eq!(view.current, Some(1));
        assert_eq!(view.items.len(), 7, "a heading, two apps, four lines");
        assert_eq!(view.selected, 5, "still on Connect, to connect again");
        assert_eq!(
            form.pick(1),
            Asked::Connect(RemoteTarget {
                code: "111222".into(),
                ..last
            })
        );
    }

    #[test]
    fn the_arrows_step_over_the_heading_and_an_app_gone_leaves_the_selection() {
        let mut form = ConnectForm::new(None, BTreeMap::new());
        form.see(vec![tv("a", 55)]);
        form.key(Keycode::Up, Mod::NOMOD);
        assert_eq!(form.view().selected, 1, "never on the heading");
        form.key(Keycode::Down, Mod::NOMOD);
        assert!(form.typing(), "on the address");
        form.key(Keycode::Up, Mod::NOMOD);
        form.see(Vec::new());
        assert!(form.typing(), "the app gone, on the address again");
        assert_eq!(form.view().items.len(), 4, "no heading when not looking");
    }
}
