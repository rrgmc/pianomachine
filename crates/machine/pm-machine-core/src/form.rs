//! The form a window takes, chosen at run time: its size, and whether its sizes are a touch
//! screen's.
//!
//! A computer's window opens where it was left, with the mouse's sizes; a tablet's or a phone's
//! fills the screen, with a finger's. **The command line can choose either for a run** (and for a
//! screenshot, which is what it is mostly for): `--window WxH` opens the window that many points
//! wide and tall, `--touch on|off` lays it out for a finger or a mouse, and `--phone
//! portrait|landscape` is an iPhone 15's screen, touched. So every screen can be drawn and tried at
//! a phone's size on the desktop, before a phone runs it. Neither is remembered.

use std::ffi::OsString;

use anyhow::{Context, Result, bail};

use crate::song_list::ON_SCREEN_KEYBOARD;

/// An iPhone 15's screen in portrait, in points: the phone Pocket is checked at first.
pub const IPHONE_15: (u32, u32) = (393, 852);

/// The options, for an app's usage line.
pub const USAGE: &str = "[--window WxH] [--touch on|off] [--phone portrait|landscape]";

/// The window's size and touch sizes chosen on the command line; what is not chosen is the
/// platform's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Form {
    /// The window's width and height in points, for this run only; `None` opens it where and as
    /// it was left.
    pub size: Option<(u32, u32)>,
    /// Whether the window is laid out for a finger; `None` is the platform's own answer.
    pub touch: Option<bool>,
}

impl Form {
    /// Whether the window is laid out for a finger: as chosen, else on a tablet or a phone.
    #[must_use]
    pub fn touch(&self) -> bool {
        self.touch.unwrap_or(ON_SCREEN_KEYBOARD)
    }

    /// Reads `option` if it is one of the form's, taking its value from `value`. Returns whether
    /// it was.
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
                self.size = Some(match value()?.as_str() {
                    "portrait" => (w, h),
                    "landscape" => (h, w),
                    _ => bail!("--phone needs portrait or landscape"),
                });
                self.touch = Some(true);
            }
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
