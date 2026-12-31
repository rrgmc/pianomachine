//! The Licenses page on the app's own screen: Settings' *Licenses* opens [`LicensesPage`] over the
//! whole window, and it takes every key, click, wheel and finger until it is closed.

use pm_display::{LicensesHit, LicensesPage};
use pm_machine_core::words;
use sdl3::keyboard::Keycode;
use sdl3::render::WindowCanvas;

use crate::App;

/// How many lines of text a step of the wheel moves.
const WHEEL_LINES: f32 = 3.0;

impl App {
    /// Settings' *Licenses*: opens the page, its rows closed.
    pub(crate) fn open_licenses(&mut self) {
        let tv = pm_machine_core::tv::is_tv();
        self.licenses = Some(LicensesPage::new(words::locale(), tv));
        self.fling = None;
    }

    /// A key while the page is open: Up and Down go through the rows, Enter opens one, Page Up,
    /// Page Down, Home and End scroll, and Esc (Android's BACK) closes it. Returns whether the
    /// page was open to take it.
    pub(crate) fn licenses_key(&mut self, key: Keycode) -> bool {
        let (scale, room) = (self.scale, self.room());
        let Some(page) = &mut self.licenses else {
            return false;
        };
        match key {
            Keycode::Escape => self.licenses = None,
            Keycode::Up | Keycode::Down => {
                page.step(&self.text, scale, room, key == Keycode::Down);
            }
            Keycode::Return | Keycode::KpEnter | Keycode::Select | Keycode::Space => {
                if let Some(row) = page.marked() {
                    page.toggle(&self.text, scale, room, row);
                }
            }
            Keycode::PageUp | Keycode::PageDown => {
                page.page(&self.text, scale, room, key == Keycode::PageDown);
            }
            Keycode::Home | Keycode::End => page.to_end(key == Keycode::End),
            _ => {}
        }
        true
    }

    /// A click, or a tap, at `(x, y)` in the window's pixels while the page is open. Returns
    /// whether it was open to take it.
    pub(crate) fn licenses_click(&mut self, x: f32, y: f32) -> bool {
        let (scale, room) = (self.scale, self.room());
        let Some(page) = &mut self.licenses else {
            return false;
        };
        match page.hit(&self.text, scale, room, (x, y)) {
            Some(LicensesHit::Close) => self.licenses = None,
            Some(LicensesHit::Entry(row)) => page.toggle(&self.text, scale, room, row),
            None => {}
        }
        true
    }

    /// The wheel turned `steps`, a trackpad's share of one included (up is positive), while the
    /// page is open. Returns whether it was open to take it.
    pub(crate) fn licenses_wheel(&mut self, steps: f32) -> bool {
        let by = -steps * WHEEL_LINES * self.text.small().line_height();
        self.scroll_licenses(by)
    }

    /// Scrolls the page down by `pixels`, as a finger drags it. Returns whether it was open.
    pub(crate) fn scroll_licenses(&mut self, pixels: f32) -> bool {
        match &mut self.licenses {
            Some(page) => {
                page.scroll_by(pixels);
                true
            }
            None => false,
        }
    }

    /// Draws the page over the whole window, while it is open. Returns whether it was.
    pub(crate) fn draw_licenses(&mut self, canvas: &mut WindowCanvas) -> Result<bool, sdl3::Error> {
        self.set_frame(canvas);
        let (scale, room) = (self.scale, self.room());
        let pointer = self.pointer.at();
        match &mut self.licenses {
            Some(page) => page
                .draw(canvas, &self.text, scale, room, pointer)
                .map(|()| true),
            None => Ok(false),
        }
    }
}
