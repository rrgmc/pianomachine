//! The song library chosen on the app's own screen: a list over either screen, opened from the
//! Settings panel's *Song library* row, of the libraries found on the home network, and *Stop
//! using it* (see [the decision](../../../docs/decisions/library.md)).
//!
//! **The libraries are found as the remote finds apps** ([`pm_api::discover::Finder`], for
//! `_pmlibrary._tcp`): by mDNS, and by a sweep of the libraries' port, while the list is open.
//!
//! **An open library is chosen with one press**: it is asked first, as the admin page's choice
//! is ([`library::choose`]), on a thread of its own, since that waits on the network and the
//! screen never does; the list says it is asking meanwhile. **A library with a read password is
//! not chosen here**: the list says to choose it on the admin page, where the password is typed,
//! as a television's remote has no letters to type it with.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use pm_api::discover::{Finder, LIBRARY_SERVICE, Sighting};
use pm_api::library::DEFAULT_PORT;
use pm_display::ChoiceList;
use sdl3::keyboard::Keycode;
use sm_locale::FluentValue;

use crate::library::{self, LibraryChoice, Refusal};
use crate::words::{say, say_hint, say_with};

/// A line of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Line {
    /// The first: *Stop using* the library in use, or *No song library* with none.
    Nothing,
    /// Over the libraries: *Looking…*, or *On the home network*. Never selected.
    Heading,
    /// A library, by its id: the one in use, then those found.
    Library(String),
}

/// What the list asks of the app after a key or a press.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    /// Nothing: the list stays.
    Nothing,
    /// Stop using the library in use: the list closes.
    Leave,
    /// Close the list.
    Close,
}

/// A library being asked whether it will be used, and the answer to come.
#[derive(Debug)]
struct Asking {
    /// Its id.
    id: String,
    /// The answer, from the thread asking it.
    answer: Receiver<Result<LibraryChoice, Refusal>>,
}

/// The song libraries to choose from (see the module's documentation).
#[derive(Debug)]
pub struct LibraryList {
    /// Where the libraries' folders are kept: a token kept for one is read there.
    root: PathBuf,
    /// The library in use, if any.
    current: Option<LibraryChoice>,
    /// Looking on the home network, while the list is open; `None` until [`LibraryList::looking`].
    finder: Option<Finder>,
    /// The libraries found, by name.
    found: Vec<Sighting>,
    /// The line the arrows are on.
    selected: Line,
    /// What the hint says in place of how to use the list: asking, or why not.
    problem: Option<String>,
    /// The library being asked, while it is.
    asking: Option<Asking>,
    /// The library that answered and is to be used: [`LibraryList::take_chosen`].
    chosen: Option<LibraryChoice>,
}

impl LibraryList {
    /// The list, with `current` the library in use and `root` where the libraries' folders are:
    /// on the library in use, or on the first line with none.
    #[must_use]
    pub fn new(root: PathBuf, current: Option<LibraryChoice>) -> Self {
        let selected = current
            .as_ref()
            .map_or(Line::Nothing, |c| Line::Library(c.id.clone()));
        Self {
            root,
            current,
            finder: None,
            found: Vec::new(),
            selected,
            problem: None,
            asking: None,
            chosen: None,
        }
    }

    /// Looks for the song libraries on the home network while the list is open.
    #[must_use]
    pub fn looking(mut self) -> Self {
        self.finder = Some(Finder::start_for(&LIBRARY_SERVICE, "", DEFAULT_PORT));
        self
    }

    /// Takes what the network said since the last call, and the answer of the library asked;
    /// whether the list changed.
    pub fn poll(&mut self) -> bool {
        let mut changed = false;
        if let Some(finder) = &mut self.finder
            && finder.poll()
        {
            let found = finder.found();
            self.see(found);
            changed = true;
        }
        if let Some(asking) = &self.asking {
            match asking.answer.try_recv() {
                Ok(answer) => {
                    let id = asking.id.clone();
                    self.asking = None;
                    self.answered(&id, answer);
                    changed = true;
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    self.asking = None;
                    self.problem = Some(say_with(
                        "library-failed",
                        &[("error", "the question was lost".into())],
                    ));
                    changed = true;
                }
            }
        }
        changed
    }

    /// The libraries found now. The selection stays on its line, or goes back to the first
    /// line when its library is gone.
    fn see(&mut self, found: Vec<Sighting>) {
        self.found = found;
        if let Line::Library(id) = &self.selected
            && !self.lines().contains(&Line::Library(id.clone()))
        {
            self.selected = Line::Nothing;
        }
    }

    /// Whether a song library was found on the home network.
    #[must_use]
    pub fn found_any(&self) -> bool {
        !self.found.is_empty()
    }

    /// Whether a library is being asked.
    #[must_use]
    pub fn asking(&self) -> bool {
        self.asking.is_some()
    }

    /// The library that answered and is to be used, once: the list is then closed.
    pub fn take_chosen(&mut self) -> Option<LibraryChoice> {
        self.chosen.take()
    }

    /// The lines, in order: the first line, then the libraries under their heading, the one in
    /// use first.
    fn lines(&self) -> Vec<Line> {
        let mut lines = vec![Line::Nothing, Line::Heading];
        if let Some(current) = &self.current {
            lines.push(Line::Library(current.id.clone()));
        }
        lines.extend(
            (self.found.iter())
                .filter(|f| self.current.as_ref().is_none_or(|c| c.id != f.id))
                .map(|f| Line::Library(f.id.clone())),
        );
        lines
    }

    /// Where the selection is among [`LibraryList::lines`].
    fn selected_at(&self, lines: &[Line]) -> usize {
        lines.iter().position(|l| *l == self.selected).unwrap_or(0)
    }

    /// A library found, by its id.
    fn sighting(&self, id: &str) -> Option<&Sighting> {
        self.found.iter().find(|f| f.id == id)
    }

    /// A library's line: its name and where it is, or that it has a read password.
    fn library_words(&self, id: &str) -> String {
        let found = self.sighting(id);
        let current = self.current.as_ref().filter(|c| c.id == id);
        let name = (found.map(|f| f.name.as_str()))
            .or(current.map(|c| c.name.as_str()))
            .unwrap_or_default();
        if found.is_some_and(|f| f.auth) && current.is_none() {
            return say_with("library-list-locked", &[("name", FluentValue::from(name))]);
        }
        let address = found.map_or_else(
            || {
                current
                    .map(|c| short_address(&c.address))
                    .unwrap_or_default()
            },
            |f| format!("{}:{}", f.host, f.port),
        );
        say_with(
            "library-list-library",
            &[
                ("name", FluentValue::from(name)),
                ("address", FluentValue::from(address.as_str())),
            ],
        )
    }

    /// The list as the screen draws it.
    #[must_use]
    pub fn view(&self) -> ChoiceList {
        let lines = self.lines();
        let mut headings = Vec::new();
        let mut current = None;
        let items = (lines.iter().enumerate())
            .map(|(at, line)| match line {
                Line::Nothing => match &self.current {
                    Some(c) => say_with(
                        "library-list-leave",
                        &[("name", FluentValue::from(c.name.as_str()))],
                    ),
                    None => {
                        current = Some(at);
                        say("library-list-none")
                    }
                },
                Line::Heading => {
                    headings.push(at);
                    say(if self.found.is_empty() {
                        "library-list-looking"
                    } else {
                        "library-list-found"
                    })
                }
                Line::Library(id) => {
                    if self.current.as_ref().is_some_and(|c| &c.id == id) {
                        current = Some(at);
                    }
                    self.library_words(id)
                }
            })
            .collect();
        ChoiceList {
            title: say("library-list-title"),
            items,
            selected: self.selected_at(&lines),
            current,
            hint: (self.problem.clone())
                .unwrap_or_else(|| say_hint("library-list-hint", "library-list-hint-touch")),
            separators: vec![1],
            headings,
            ..ChoiceList::default()
        }
    }

    /// Moves the selection `by` lines, over the heading, stopping at the ends.
    pub fn move_by(&mut self, by: isize) {
        let lines = self.lines();
        let mut at = self.selected_at(&lines);
        let (mut to, mut moved) = (at, 0);
        while moved < by.unsigned_abs() {
            let next = at.saturating_add_signed(by.signum()).min(lines.len() - 1);
            if next == at {
                break;
            }
            at = next;
            if lines[at] != Line::Heading {
                (to, moved) = (at, moved + 1);
            }
        }
        self.selected = lines[to].clone();
    }

    /// A key: the arrows move, Enter chooses the line selected, Esc closes.
    pub fn key(&mut self, key: Keycode) -> Asked {
        match key {
            Keycode::Escape => return Asked::Close,
            Keycode::Up => self.move_by(-1),
            Keycode::Down => self.move_by(1),
            Keycode::PageUp | Keycode::Home => self.move_by(isize::MIN / 2),
            Keycode::PageDown | Keycode::End => self.move_by(isize::MAX / 2),
            Keycode::Return | Keycode::KpEnter | Keycode::Select => return self.choose(),
            _ => {}
        }
        Asked::Nothing
    }

    /// A press on line `line`: it is selected and chosen.
    pub fn pick(&mut self, line: usize) -> Asked {
        let lines = self.lines();
        let Some(picked) = lines.get(line).filter(|l| **l != Line::Heading) else {
            return Asked::Nothing;
        };
        self.selected = picked.clone();
        self.choose()
    }

    /// Enter on the line selected: the first line leaves the library in use, or closes with none;
    /// the library in use closes; another is asked, or said to be the admin page's.
    fn choose(&mut self) -> Asked {
        if self.asking.is_some() {
            return Asked::Nothing;
        }
        match self.selected.clone() {
            Line::Nothing if self.current.is_some() => Asked::Leave,
            Line::Nothing => Asked::Close,
            Line::Heading => Asked::Nothing,
            Line::Library(id) if self.current.as_ref().is_some_and(|c| c.id == id) => Asked::Close,
            Line::Library(id) => {
                let Some(found) = self.sighting(&id).cloned() else {
                    return Asked::Nothing;
                };
                if found.auth {
                    self.problem = Some(admin_page(&found.name));
                    return Asked::Nothing;
                }
                self.ask(&found);
                Asked::Nothing
            }
        }
    }

    /// Asks `found` whether it will be used, on a thread of its own; [`LibraryList::poll`] takes
    /// the answer.
    fn ask(&mut self, found: &Sighting) {
        let (tell, answer) = mpsc::channel();
        let root = self.root.clone();
        let (id, address) = (
            found.id.clone(),
            format!("http://{}:{}", found.host, found.port),
        );
        let expect = id.clone();
        let spawned = std::thread::Builder::new()
            .name("pm-library-ask".into())
            .spawn(move || {
                let _ = tell.send(library::choose(&root, &address, Some(&expect), None));
            });
        if let Err(e) = spawned {
            self.problem = Some(say_with(
                "library-failed",
                &[("error", e.to_string().into())],
            ));
            return;
        }
        self.problem = Some(say_with(
            "library-list-asking",
            &[("name", FluentValue::from(found.name.as_str()))],
        ));
        self.asking = Some(Asking { id, answer });
    }

    /// Library `id`, asked, answered: chosen, or why not, a read password sent to the admin
    /// page.
    fn answered(&mut self, id: &str, answer: Result<LibraryChoice, Refusal>) {
        match answer {
            Ok(choice) => {
                self.problem = None;
                self.chosen = Some(choice);
            }
            Err(refusal) if refusal.wants_password() => {
                let name = self
                    .sighting(id)
                    .map(|f| f.name.clone())
                    .unwrap_or_default();
                self.problem = Some(admin_page(&name));
            }
            Err(refusal) => self.problem = Some(refusal.said()),
        }
    }
}

/// Why a library with a read password is not chosen here.
fn admin_page(name: &str) -> String {
    say_with(
        "library-list-on-the-page",
        &[("name", FluentValue::from(name))],
    )
}

/// `host:port` of a library's `http://host:port`.
fn short_address(address: &str) -> String {
    address
        .strip_prefix("http://")
        .unwrap_or(address)
        .to_owned()
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;
    use std::time::{Duration, Instant};

    use pm_api::testing::Peer;
    use pm_library::{Dirs, Library};

    use super::*;

    /// A scratch folder, removed when dropped.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("pm-list-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn sighting(id: &str, name: &str, port: u16, auth: bool) -> Sighting {
        Sighting {
            id: id.into(),
            name: name.into(),
            version: "1.25.0".into(),
            host: Ipv4Addr::LOCALHOST,
            port,
            auth,
        }
    }

    fn in_use() -> LibraryChoice {
        LibraryChoice {
            id: "a".repeat(16),
            name: "Den".into(),
            address: "http://192.168.1.20:7372".into(),
        }
    }

    /// Polls `list` until it has stopped asking, or panics after a while.
    fn answered(list: &mut LibraryList) {
        let until = Instant::now() + Duration::from_secs(20);
        while list.asking() {
            assert!(Instant::now() < until, "no answer");
            list.poll();
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn the_first_line_stops_using_the_library_in_use_or_closes() {
        let mut list = LibraryList::new(PathBuf::from("unused"), Some(in_use()));
        let view = list.view();
        assert_eq!(view.items[0], "Stop using Den");
        assert_eq!(view.items[1], "Looking on the home network…");
        assert_eq!(view.headings, vec![1]);
        assert_eq!(
            view.items[2], "Den · 192.168.1.20:7372",
            "in use, though not found"
        );
        assert_eq!((view.selected, view.current), (2, Some(2)));
        assert_eq!(list.pick(1), Asked::Nothing, "the heading");
        assert_eq!(list.pick(2), Asked::Close, "the library in use");
        assert_eq!(list.pick(0), Asked::Leave);

        let mut none = LibraryList::new(PathBuf::from("unused"), None);
        let view = none.view();
        assert_eq!(view.items[0], "No song library");
        assert_eq!((view.selected, view.current), (0, Some(0)));
        assert_eq!(none.key(Keycode::Return), Asked::Close);
        assert_eq!(none.key(Keycode::Escape), Asked::Close);
    }

    #[test]
    fn the_arrows_pass_over_the_heading() {
        let mut list = LibraryList::new(PathBuf::from("unused"), None);
        list.see(vec![
            sighting(&"b".repeat(16), "Attic", 7372, false),
            sighting(&"c".repeat(16), "Study", 7372, true),
        ]);
        list.key(Keycode::Down);
        assert_eq!(list.view().selected, 2);
        list.key(Keycode::End);
        assert_eq!(list.view().selected, 3);
        assert_eq!(list.view().items[3], "Study · read password");
        list.key(Keycode::Up);
        list.key(Keycode::Up);
        assert_eq!(list.view().selected, 0);
        assert_eq!(list.view().items[1], "On the home network");
        // The library selected goes: the selection goes back to the first line.
        list.key(Keycode::Down);
        list.see(Vec::new());
        assert_eq!(list.view().selected, 0);
    }

    #[test]
    fn a_library_with_a_read_password_is_left_to_the_admin_page() {
        let mut list = LibraryList::new(PathBuf::from("unused"), None);
        list.see(vec![sighting(&"c".repeat(16), "Study", 7372, true)]);
        assert_eq!(list.pick(2), Asked::Nothing);
        assert!(!list.asking(), "never asked");
        assert_eq!(list.view().hint, admin_page("Study"));
        assert_eq!(list.take_chosen(), None);
    }

    #[test]
    fn an_open_library_is_chosen_with_one_press() {
        let scratch = Scratch::new("open");
        let served = Library::open(Dirs::at(scratch.0.join("library")), "9.9.9").expect("opens");
        let server = (served.serve_seen_from(&Peer::new([192, 168, 1, 23]))).expect("serves");
        let id = served.host().settings().id;

        let mut list = LibraryList::new(scratch.0.join("device"), None);
        list.see(vec![sighting(&id, "Den", server.port(), false)]);
        assert_eq!(list.pick(2), Asked::Nothing, "asked first");
        assert!(list.asking());
        assert_eq!(list.view().hint, "Asking Den…");
        assert_eq!(list.pick(0), Asked::Nothing, "nothing else while it asks");
        answered(&mut list);
        let chosen = list.take_chosen().expect("chosen");
        assert_eq!(chosen.id, id);
        assert_eq!(
            chosen.address,
            format!("http://127.0.0.1:{}", server.port())
        );
    }

    #[test]
    fn a_read_password_the_advert_did_not_tell_is_left_to_the_admin_page_too() {
        let scratch = Scratch::new("closed");
        let served = Library::open(Dirs::at(scratch.0.join("library")), "9.9.9").expect("opens");
        let server = (served.serve_seen_from(&Peer::new([192, 168, 1, 23]))).expect("serves");
        let set = reqwest::blocking::Client::new()
            .put(format!(
                "http://127.0.0.1:{}/library/v1/admin/read-password",
                server.port()
            ))
            .header("x-pm-code", served.host().settings().code)
            .json(&serde_json::json!({ "password": "tuba" }))
            .send()
            .expect("sent");
        assert_eq!(set.status().as_u16(), 204);
        let id = served.host().settings().id;

        let mut list = LibraryList::new(scratch.0.join("device"), None);
        list.see(vec![sighting(&id, "Den", server.port(), false)]);
        list.pick(2);
        answered(&mut list);
        assert_eq!(list.take_chosen(), None);
        assert_eq!(list.view().hint, admin_page("Den"));
    }

    #[test]
    fn a_library_that_does_not_answer_is_said_so() {
        let scratch = Scratch::new("away");
        // A port nothing listens on: one just let go.
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .and_then(|l| l.local_addr())
            .unwrap()
            .port();
        let mut list = LibraryList::new(scratch.0.join("device"), None);
        list.see(vec![sighting(&"d".repeat(16), "Den", port, false)]);
        list.pick(2);
        answered(&mut list);
        assert_eq!(list.take_chosen(), None);
        assert_eq!(
            list.view().hint,
            Refusal::Unreachable(format!("http://127.0.0.1:{port}")).said()
        );
    }
}
