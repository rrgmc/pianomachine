//! The form a window takes, chosen at run time: its size, and whether its sizes are a touch
//! screen's.
//!
//! A computer's window opens where it was left, with the mouse's sizes; a tablet's or a phone's
//! fills the screen, with a finger's. **The command line can choose either for a run** (and for a
//! screenshot, which is what it is mostly for): `--window WxH` opens the window that many points
//! wide and tall, `--touch on|off` lays it out for a finger or a mouse, and `--phone
//! portrait|landscape` is an iPhone 15's screen, touched, with its safe area. So every screen can be
//! drawn and tried at a phone's size on the desktop, before a phone runs it. `--tv` makes the run a
//! television's ([`crate::tv`]), with the keyboard standing in for the remote. None is remembered.
//!
//! **The safe area can be faked** for a run: `--safe-area L,T,R,B` keeps that many points clear at
//! each edge, as a phone's notch, Dynamic Island and home indicator do, and `--phone` keeps an
//! iPhone 15's ([`IPHONE_15_PORTRAIT_INSETS`], [`IPHONE_15_LANDSCAPE_INSETS`]); `--safe-area 0,0,0,0`
//! after it takes them away. Only a screen that reads the safe area keeps it clear: the song list
//! and the compact layout do.

use std::ffi::OsString;

use anyhow::{Context, Result, bail};
use sdl3::render::FRect;

use crate::song_list::ON_SCREEN_KEYBOARD;

/// An iPhone 15's screen in portrait, in points: the phone a compact screen is checked at first.
pub const IPHONE_15: (u32, u32) = (393, 852);

/// An iPhone 15's safe area in portrait, in points: the Dynamic Island's band at the top, the home
/// indicator's at the bottom.
pub const IPHONE_15_PORTRAIT_INSETS: Insets = Insets {
    left: 0.0,
    top: 59.0,
    right: 0.0,
    bottom: 34.0,
};

/// An iPhone 15's safe area in landscape, in points: the Dynamic Island's side kept clear on both
/// sides, as the system does whichever way the phone is turned, and the home indicator's band.
pub const IPHONE_15_LANDSCAPE_INSETS: Insets = Insets {
    left: 59.0,
    top: 0.0,
    right: 59.0,
    bottom: 21.0,
};

/// The options, for an app's usage line.
pub const USAGE: &str =
    "[--window WxH] [--touch on|off] [--phone portrait|landscape] [--safe-area L,T,R,B] [--tv]";

/// Room kept clear at each edge of the window, in points.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Insets {
    /// At the left edge.
    pub left: f32,
    /// At the top.
    pub top: f32,
    /// At the right edge.
    pub right: f32,
    /// At the bottom.
    pub bottom: f32,
}

impl Insets {
    /// The same room, in pixels at `px` pixels a point.
    #[must_use]
    pub fn scaled(self, px: f32) -> Self {
        Self {
            left: self.left * px,
            top: self.top * px,
            right: self.right * px,
            bottom: self.bottom * px,
        }
    }

    /// What these insets leave of a window `(w, h)` wide and tall, in the same unit: never less
    /// than one across, however much they take.
    #[must_use]
    pub fn inside(self, (w, h): (f32, f32)) -> FRect {
        FRect::new(
            self.left,
            self.top,
            (w - self.left - self.right).max(1.0),
            (h - self.top - self.bottom).max(1.0),
        )
    }

    /// [`Insets::inside`] in whole pixels, as SDL's viewport takes it: a screen laid out in this
    /// room and drawn through [`crate::window::draw_in`] lands on the same pixels it reads.
    #[must_use]
    pub fn room(self, window: (f32, f32)) -> FRect {
        let safe = self.inside(window);
        let (x, y) = (safe.x.round(), safe.y.round());
        FRect::new(
            x,
            y,
            (safe.x + safe.w).round() - x,
            (safe.y + safe.h).round() - y,
        )
    }
}

/// The window's size and touch sizes chosen on the command line; what is not chosen is the
/// platform's.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Form {
    /// The window's width and height in points, for this run only; `None` opens it where and as
    /// it was left.
    pub size: Option<(u32, u32)>,
    /// Whether the window is laid out for a finger; `None` is the platform's own answer.
    pub touch: Option<bool>,
    /// The safe area to keep clear in place of the window's own, in points: a phone's, faked on a
    /// desktop. `None` reads the window's ([`crate::window::safe_area`]).
    pub safe_area: Option<Insets>,
    /// Whether the run is a television's though SDL says otherwise (`--tv`): a desktop trying what
    /// a television does. [`crate::tv::is_tv`] is the answer the app asks.
    pub tv: bool,
}

impl Form {
    /// Whether the window is laid out for a finger: as chosen, else on a tablet or a phone.
    #[must_use]
    pub fn touch(&self) -> bool {
        self.touch.unwrap_or(ON_SCREEN_KEYBOARD)
    }

    /// Reads `option` if it is one of the form's, taking its value from `value` (which `--tv`, a
    /// switch, does not ask for). Returns whether it was.
    pub fn option(
        &mut self,
        option: &str,
        value: impl FnOnce() -> Option<OsString>,
    ) -> Result<bool> {
        let value = || -> Result<String> {
            value()
                .and_then(|v| v.into_string().ok())
                .with_context(|| format!("{option} needs a value"))
        };
        match option {
            "--window" => self.size = Some(size(&value()?)?),
            "--touch" => {
                self.touch = Some(match value()?.as_str() {
                    "on" => true,
                    "off" => false,
                    _ => bail!("--touch needs on or off"),
                });
            }
            "--phone" => {
                let (w, h) = IPHONE_15;
                let (size, insets) = match value()?.as_str() {
                    "portrait" => ((w, h), IPHONE_15_PORTRAIT_INSETS),
                    "landscape" => ((h, w), IPHONE_15_LANDSCAPE_INSETS),
                    _ => bail!("--phone needs portrait or landscape"),
                };
                self.size = Some(size);
                self.touch = Some(true);
                self.safe_area = Some(insets);
            }
            "--safe-area" => self.safe_area = Some(insets(&value()?)?),
            "--tv" => self.tv = true,
            _ => return Ok(false),
        }
        Ok(true)
    }
}

/// `WxH` in points, each at least 200.
fn size(text: &str) -> Result<(u32, u32)> {
    let parsed = text
        .split_once(['x', 'X'])
        .and_then(|(w, h)| Some((w.trim().parse().ok()?, h.trim().parse().ok()?)));
    match parsed {
        Some((w, h)) if w >= 200 && h >= 200 => Ok((w, h)),
        _ => bail!("--window needs a size such as 393x852, each side at least 200"),
    }
}

/// `L,T,R,B` in points, each from 0 to 200.
fn insets(text: &str) -> Result<Insets> {
    let sides: Vec<f32> = text
        .split(',')
        .filter_map(|side| side.trim().parse().ok())
        .filter(|side: &f32| (0.0..=200.0).contains(side))
        .collect();
    match sides[..] {
        [left, top, right, bottom] if text.split(',').count() == 4 => Ok(Insets {
            left,
            top,
            right,
            bottom,
        }),
        _ => bail!("--safe-area needs four sides in points, such as 59,0,59,21, each 0 to 200"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(args: &[&str]) -> Result<Form> {
        let mut form = Form::default();
        let mut it = args.iter().map(OsString::from);
        while let Some(option) = it.next() {
            let option = option.into_string().unwrap();
            assert!(form.option(&option, || it.next())?, "{option} not taken");
        }
        Ok(form)
    }

    #[test]
    fn a_phone_is_an_iphone_touched_and_a_later_option_wins() {
        let form = read(&["--phone", "landscape"]).unwrap();
        assert_eq!(form.size, Some((852, 393)));
        assert!(form.touch());
        let form = read(&["--phone", "portrait", "--touch", "off"]).unwrap();
        assert_eq!(form.size, Some((393, 852)));
        assert!(!form.touch());
        let form = read(&["--window", "800x600"]).unwrap();
        assert_eq!(form.size, Some((800, 600)));
        assert_eq!(form.touch(), ON_SCREEN_KEYBOARD);
        assert_eq!(form.safe_area, None);
    }

    #[test]
    fn a_phone_keeps_its_safe_area_unless_another_is_given() {
        let form = read(&["--phone", "portrait"]).unwrap();
        assert_eq!(form.safe_area, Some(IPHONE_15_PORTRAIT_INSETS));
        let form = read(&["--phone", "landscape"]).unwrap();
        assert_eq!(form.safe_area, Some(IPHONE_15_LANDSCAPE_INSETS));
        let form = read(&["--phone", "landscape", "--safe-area", "0,0,0,0"]).unwrap();
        assert_eq!(form.safe_area, Some(Insets::default()));
        let form = read(&["--safe-area", "10, 20,30,40"]).unwrap();
        let sides = form.safe_area.unwrap();
        assert_eq!(
            (sides.left, sides.top, sides.right, sides.bottom),
            (10.0, 20.0, 30.0, 40.0)
        );
        assert!(read(&["--safe-area", "1,2,3"]).is_err());
        assert!(read(&["--safe-area", "1,2,3,x"]).is_err());
        assert!(read(&["--safe-area", "1,2,3,400"]).is_err());
    }

    #[test]
    fn the_room_is_the_window_less_the_insets_in_whole_pixels() {
        let rect = |r: FRect| (r.x, r.y, r.w, r.h);
        // A computer's window: no insets, so the room is the whole window, as it always was.
        let whole = Insets::default().room((1280.0, 720.0));
        assert_eq!(rect(whole), (0.0, 0.0, 1280.0, 720.0));
        // An iPhone 15 in landscape at 3 pixels a point: the island's sides and the indicator's
        // band are left out.
        let phone = IPHONE_15_LANDSCAPE_INSETS
            .scaled(3.0)
            .room((2556.0, 1179.0));
        assert_eq!(rect(phone), (177.0, 0.0, 2202.0, 1116.0));
        // An Android phone's cutout and bars, in fractions of a pixel, rounded at each edge.
        let insets = Insets {
            left: 0.4,
            top: 80.6,
            right: 10.5,
            bottom: 63.2,
        };
        let android = insets.room((1080.0, 2400.0));
        assert_eq!(rect(android), (0.0, 81.0, 1070.0, 2256.0));
        assert_eq!(rect(insets.inside((1080.0, 2400.0))).0, 0.4);
        // Insets wider than the window leave a pixel rather than nothing.
        let squeezed = Insets {
            left: 600.0,
            right: 600.0,
            ..Insets::default()
        };
        assert_eq!(squeezed.inside((1000.0, 500.0)).w, 1.0);
    }

    #[test]
    fn tv_marks_the_run_a_televisions_and_takes_no_value() {
        assert!(!read(&[]).unwrap().tv);
        let form = read(&["--tv", "--window", "800x600"]).unwrap();
        assert!(form.tv);
        assert_eq!(form.size, Some((800, 600)));
        assert_eq!(form.touch(), ON_SCREEN_KEYBOARD);
        assert!(read(&["--window", "800x600", "--tv"]).unwrap().tv);
    }

    #[test]
    fn a_size_or_a_switch_that_does_not_read_is_refused() {
        assert!(read(&["--window", "800"]).is_err());
        assert!(read(&["--window", "100x600"]).is_err());
        assert!(read(&["--touch", "yes"]).is_err());
        assert!(read(&["--phone"]).is_err());
        let mut form = Form::default();
        assert!(!form.option("--other", || None).unwrap());
    }
}
