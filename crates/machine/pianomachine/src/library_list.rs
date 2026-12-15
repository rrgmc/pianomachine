//! The song library chosen on the app's own screen: Settings' *Song library* opens
//! [`LibraryList`] over either screen, as the language list is, and what it answers is done here
//! by the song list's own [`use_library`](pm_machine_core::song_list::SongList::use_library) and
//! [`leave_library`](pm_machine_core::song_list::SongList::leave_library), as the admin page's
//! card does through the API.

use std::time::{Duration, Instant};

use pm_display::ChoiceHit;
use pm_machine_core::library;
use pm_machine_core::library_list::{Asked, LibraryList};
use sdl3::keyboard::Keycode;
use sdl3::render::FRect;

use crate::App;
use crate::words::{say, say_with};

/// How long a screenshot waits for a song library to be found.
const SETTLE: Duration = Duration::from_secs(4);

impl App {
    /// Settings' *Song library*: the list of those on the home network, looking while it is open.
    pub(crate) fn open_library_list(&mut self) {
        let Some(root) = library::root() else {
            self.notify(say("library-failed-no-folder"));
            return;
        };
        let current = self.settings.library.clone();
        self.library_list = Some(LibraryList::new(root, current).looking());
    }

    /// Waits, a few seconds at most, for the list to find a song library on the home network: a
    /// screenshot's, drawn once.
    pub(crate) fn settle_library_list(&mut self) {
        let start = Instant::now();
        while let Some(list) = &mut self.library_list
            && start.elapsed() < SETTLE
        {
            list.poll();
            if list.found_any() {
                // The others answering at about the same moment.
                std::thread::sleep(Duration::from_millis(300));
                list.poll();
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Takes what the network said to the list since the last frame, and uses the library that
    /// answered; whether the screen is to be drawn again.
    pub(crate) fn poll_library_list(&mut self) -> bool {
        let Some(list) = &mut self.library_list else {
            return false;
        };
        let changed = list.poll();
        if let Some(choice) = list.take_chosen() {
            self.library_list = None;
            let name = choice.name.clone();
            self.songs.use_library(choice, &mut self.settings);
            self.notify(say_with("notice-library-chosen", &[("name", name.into())]));
        }
        changed || self.library_list.as_ref().is_some_and(LibraryList::asking)
    }

    /// A key while the list may be open: whether the list took it (it takes every key).
    pub(crate) fn library_list_key(&mut self, key: Keycode) -> bool {
        let Some(list) = &mut self.library_list else {
            return false;
        };
        let asked = list.key(key);
        self.library_list_asked(asked);
        true
    }

    /// The mouse wheel turned `steps` (up is positive) while the list may be open: whether it was
    /// open to take it.
    pub(crate) fn library_list_wheel(&mut self, steps: isize) -> bool {
        let Some(list) = &mut self.library_list else {
            return false;
        };
        list.move_by(-steps);
        true
    }

    /// A left click while the list may be open, at `(x, y)` in the window's pixels, with `room`
    /// the song list's: a line picked, or outside closing it. Whether the list took it.
    pub(crate) fn library_list_click(&mut self, room: FRect, x: f32, y: f32) -> bool {
        let Some(list) = &self.library_list else {
            return false;
        };
        let view = list.view();
        let asked = match self.choice_hit(&view, room, x, y) {
            ChoiceHit::Item(line) => {
                (self.library_list.as_mut()).map_or(Asked::Nothing, |l| l.pick(line))
            }
            ChoiceHit::Outside => Asked::Close,
            ChoiceHit::Inside => Asked::Nothing,
        };
        self.library_list_asked(asked);
        true
    }

    fn library_list_asked(&mut self, asked: Asked) {
        match asked {
            Asked::Nothing => {}
            Asked::Close => self.library_list = None,
            Asked::Leave => {
                self.library_list = None;
                let name = (self.settings.library.as_ref()).map(|l| l.name.clone());
                self.songs.leave_library(&mut self.settings);
                if let Some(name) = name {
                    self.notify(say_with("notice-library-left", &[("name", name.into())]));
                }
            }
        }
    }
}
