//! The address and the code of the app to control, typed: a list over the song list, as the
//! favorites folders' names are typed in theirs, whose lines are the address, the code, Connect
//! and Cancel. Filled in with the app controlled last, kept in `settings.json`.
//!
//! The address is what the other app's address card shows (`http://192.168.1.5:7370/admin/`),
//! or any part of it: the host alone takes the API's port, 7370. The code is its six digits;
//! none is needed for this device's own address.

use sdl3::keyboard::{Keycode, Mod};

use super::RemoteTarget;
use crate::words::{say, say_hint, say_with};
use pm_display::ChoiceList;
use sm_locale::FluentValue;

/// The form's lines, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Line {
    Address,
    Code,
    Connect,
    Cancel,
}

const LINES: [Line; 4] = [Line::Address, Line::Code, Line::Connect, Line::Cancel];

/// How many digits a code has.
const CODE_DIGITS: usize = 6;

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

/// The address and the code being typed (see the module's documentation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectForm {
    address: String,
    code: String,
    selected: usize,
    problem: Option<String>,
}

impl ConnectForm {
    /// The form, filled in with `last`, the app controlled last, if any: on Connect then, so
    /// Enter connects to it again.
    #[must_use]
    pub fn new(last: Option<&RemoteTarget>) -> Self {
        let (address, code) = last.map_or_else(Default::default, |t| (t.address(), t.code.clone()));
        let selected = if address.is_empty() { 0 } else { 2 };
        Self {
            address,
            code,
            selected,
            problem: None,
        }
    }

    fn line(&self) -> Line {
        LINES[self.selected.min(LINES.len() - 1)]
    }

    /// Whether a line typed into is selected: the system's keyboard shows on a touch screen.
    #[must_use]
    pub fn typing(&self) -> bool {
        matches!(self.line(), Line::Address | Line::Code)
    }

    /// The form as a list to draw.
    #[must_use]
    pub fn view(&self) -> ChoiceList {
        let typed = |line: Line, text: &str| {
            if self.line() == line {
                format!("{text}{CARET}")
            } else {
                text.to_owned()
            }
        };
        let address = typed(Line::Address, &self.address);
        let code = typed(Line::Code, &self.code);
        ChoiceList {
            title: say("remote-connect-title"),
            items: vec![
                say_with(
                    "remote-connect-address",
                    &[("address", FluentValue::from(address.as_str()))],
                ),
                say_with(
                    "remote-connect-code",
                    &[("code", FluentValue::from(code.as_str()))],
                ),
                say("remote-connect-go"),
                say("remote-connect-cancel"),
            ],
            selected: self.selected,
            hint: self
                .problem
                .clone()
                .unwrap_or_else(|| say_hint("remote-connect-hint", "remote-connect-hint-touch")),
            separators: vec![2],
            ..ChoiceList::default()
        }
    }

    /// Text typed into the line selected: the address takes anything but spaces, the code its
    /// digits.
    pub fn type_text(&mut self, text: &str) {
        match self.line() {
            Line::Address => self.address.extend(
                text.chars()
                    .filter(|c| !c.is_whitespace() && !c.is_control()),
            ),
            Line::Code => {
                for digit in text.chars().filter(char::is_ascii_digit) {
                    if self.code.chars().count() < CODE_DIGITS {
                        self.code.push(digit);
                    }
                }
            }
            Line::Connect | Line::Cancel => return,
        }
        self.problem = None;
    }

    /// A key pressed with `keymod` held: the arrows and Tab move between the lines, Enter
    /// chooses one, Backspace takes from the line typed into, Esc closes.
    pub fn key(&mut self, key: Keycode, keymod: Mod) -> Asked {
        match key {
            Keycode::Escape => return Asked::Close,
            Keycode::Up => self.selected = self.selected.saturating_sub(1),
            Keycode::Down | Keycode::Tab => {
                self.selected = (self.selected + 1).min(LINES.len() - 1);
            }
            Keycode::Backspace => {
                let all = crate::typing::erases_all(keymod);
                match self.line() {
                    Line::Address => crate::typing::backspace(&mut self.address, all),
                    Line::Code => crate::typing::backspace(&mut self.code, all),
                    Line::Connect | Line::Cancel => {}
                }
            }
            Keycode::Return | Keycode::KpEnter | Keycode::Select => return self.choose(),
            _ => {}
        }
        Asked::Nothing
    }

    /// A press on line `line` of the list: it is selected, and Connect and Cancel act.
    pub fn pick(&mut self, line: usize) -> Asked {
        if line >= LINES.len() {
            return Asked::Nothing;
        }
        self.selected = line;
        match self.line() {
            Line::Address | Line::Code => Asked::Nothing,
            Line::Connect | Line::Cancel => self.choose(),
        }
    }

    /// Enter on the line selected: from the address to the code; from the code or Connect, the
    /// app to control, or why not; Cancel closes.
    fn choose(&mut self) -> Asked {
        match self.line() {
            Line::Address => {
                self.selected = 1;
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

    /// The app the form names, or why it names none.
    fn target(&self) -> Result<RemoteTarget, String> {
        let (host, port) =
            parse_address(&self.address).ok_or_else(|| say("remote-connect-no-address"))?;
        if !(self.code.is_empty() || self.code.chars().count() == CODE_DIGITS) {
            return Err(say("remote-connect-code-digits"));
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
        None => pm_api::DEFAULT_PORT,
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
        let mut form = ConnectForm::new(None);
        assert!(form.typing());
        form.type_text("192.168.1.5");
        assert_eq!(form.key(Keycode::Return, Mod::NOMOD), Asked::Nothing);
        form.type_text("48a2 913 7");
        assert_eq!(form.view().items[1].matches(char::is_numeric).count(), 6);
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
    fn the_last_app_is_offered_and_a_short_code_is_said_so() {
        let last = RemoteTarget {
            host: "10.0.0.2".into(),
            port: 7470,
            code: "123".into(),
        };
        let mut form = ConnectForm::new(Some(&last));
        assert!(!form.typing(), "on Connect, to connect again");
        assert!(form.view().items[0].contains("10.0.0.2:7470"));
        assert_eq!(form.key(Keycode::Return, Mod::NOMOD), Asked::Nothing);
        assert_eq!(form.view().hint, say("remote-connect-code-digits"));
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
}
