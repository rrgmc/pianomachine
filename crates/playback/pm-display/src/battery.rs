//! The device's battery, drawn at the bottom right of the song list and of the song screen, since
//! the app hides the system's status bar on a device.
//!
//! [`Battery::read`] asks SDL; [`push`] lays out the indicator: a bolt while plugged in, the
//! battery's outline filled to its level, and the level in percent.

use sdl3::render::FRect;
use sdl3::sys::power::{
    SDL_GetPowerInfo, SDL_POWERSTATE_CHARGED, SDL_POWERSTATE_CHARGING, SDL_POWERSTATE_ON_BATTERY,
    SDL_PowerState,
};

use crate::text::Text;
use crate::ui::{Align, Glyph, Kind, Layer, Scale, Size, theme};

/// At or under this level, in percent, the battery is drawn as running low.
pub const LOW: u8 = 20;

/// The battery as the indicator shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Battery {
    /// How full it is, in percent, from 0 to 100.
    pub percent: u8,
    /// Whether the device is plugged in: charging, or charged full.
    pub plugged_in: bool,
}

impl Battery {
    /// The battery now, from SDL; `None` when there is none, or SDL cannot tell its level.
    #[expect(
        unsafe_code,
        reason = "SDL_GetPowerInfo has no safe wrapper in sdl3 0.18.4; it only writes the one \
                  integer it is given, and takes a null pointer for the seconds left"
    )]
    #[must_use]
    pub fn read() -> Option<Self> {
        let mut percent: std::ffi::c_int = -1;
        // SAFETY: `percent` is a live integer for the call; SDL documents a null `seconds` as
        // allowed, and keeps neither pointer.
        let state = unsafe { SDL_GetPowerInfo(std::ptr::null_mut(), &raw mut percent) };
        Self::from_power(state, percent)
    }

    /// The battery from what SDL tells: its power state and its level in percent, -1 when not
    /// known.
    #[must_use]
    pub fn from_power(state: SDL_PowerState, percent: std::ffi::c_int) -> Option<Self> {
        let plugged_in = if state == SDL_POWERSTATE_ON_BATTERY {
            false
        } else if state == SDL_POWERSTATE_CHARGING || state == SDL_POWERSTATE_CHARGED {
            true
        } else {
            return None;
        };
        let percent = u8::try_from(percent).ok().filter(|p| *p <= 100)?;
        Some(Self {
            percent,
            plugged_in,
        })
    }

    /// The color of its level: green while plugged in, red when low, else the ink.
    #[must_use]
    pub fn color(self) -> crate::color::Rgb {
        if self.plugged_in {
            theme::CONNECTED
        } else if self.percent <= LOW {
            theme::OFF
        } else {
            theme::INK
        }
    }
}

/// The battery's outline, in points.
const BODY: (f32, f32) = (24.0, 12.0);

/// How wide the indicator for `battery` is, in pixels.
#[must_use]
pub fn width(text: &Text, scale: Scale, battery: Battery) -> f32 {
    let bolt = if battery.plugged_in {
        scale.pt(BODY.1 + 2.0)
    } else {
        0.0
    };
    bolt + scale.pt(BODY.0 + 2.0 + 6.0) + text.small().width(&label(battery))
}

/// The level as the indicator writes it.
fn label(battery: Battery) -> String {
    format!("{}%", battery.percent)
}

/// Lays the indicator for `battery` out in `layer`, ending at `right` and centered on `mid`, both
/// in pixels; it takes [`width`] pixels.
pub fn push<H: Copy>(
    layer: &mut Layer<H>,
    text: &Text,
    scale: Scale,
    battery: Battery,
    (right, mid): (f32, f32),
) {
    let s = scale;
    let words = label(battery);
    let small = text.small();
    let mut x = right - width(text, s, battery);
    if battery.plugged_in {
        let side = s.pt(BODY.1 + 2.0);
        layer.push(
            FRect::new(x, mid - side / 2.0, side, side),
            Kind::Picture {
                glyph: Glyph::Bolt,
                color: theme::CONNECTED,
            },
            None,
        );
        x += side;
    }
    let (w, h) = (s.pt(BODY.0), s.pt(BODY.1));
    let body = FRect::new(x, mid - h / 2.0, w, h);
    layer.push(
        body,
        Kind::Outline {
            color: theme::DIM,
            radius: s.pt(3.0),
        },
        None,
    );
    // The terminal, a nub on the right.
    let nub_h = h * 0.4;
    layer.fill(
        FRect::new(x + w, mid - nub_h / 2.0, s.pt(2.0), nub_h),
        theme::DIM,
        s.pt(1.0),
    );
    // The level, inside the outline.
    let inset = s.pt(2.5);
    let full = w - 2.0 * inset;
    let level = (full * f32::from(battery.percent) / 100.0).max(s.pt(1.5));
    layer.fill(
        FRect::new(x + inset, body.y + inset, level, h - 2.0 * inset),
        battery.color(),
        s.pt(1.5),
    );
    let label_x = x + w + s.pt(2.0 + 6.0);
    layer.label(
        FRect::new(
            label_x,
            mid - small.line_height() / 2.0,
            (right - label_x).max(0.0),
            small.line_height(),
        ),
        &words,
        Size::Small,
        theme::DIM,
        Align::Right,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use sdl3::sys::power::{
        SDL_POWERSTATE_ERROR, SDL_POWERSTATE_NO_BATTERY, SDL_POWERSTATE_UNKNOWN,
    };

    #[test]
    fn a_battery_is_read_from_its_power_state() {
        assert_eq!(
            Battery::from_power(SDL_POWERSTATE_ON_BATTERY, 84),
            Some(Battery {
                percent: 84,
                plugged_in: false
            })
        );
        assert_eq!(
            Battery::from_power(SDL_POWERSTATE_CHARGING, 40).map(|b| b.plugged_in),
            Some(true)
        );
        assert_eq!(
            Battery::from_power(SDL_POWERSTATE_CHARGED, 100).map(|b| b.plugged_in),
            Some(true)
        );
    }

    #[test]
    fn no_battery_or_no_level_shows_nothing() {
        for state in [
            SDL_POWERSTATE_ERROR,
            SDL_POWERSTATE_UNKNOWN,
            SDL_POWERSTATE_NO_BATTERY,
        ] {
            assert_eq!(Battery::from_power(state, 50), None);
        }
        assert_eq!(Battery::from_power(SDL_POWERSTATE_ON_BATTERY, -1), None);
        assert_eq!(Battery::from_power(SDL_POWERSTATE_ON_BATTERY, 101), None);
    }

    #[test]
    fn the_level_is_green_plugged_in_and_red_when_low() {
        let at = |percent, plugged_in| Battery {
            percent,
            plugged_in,
        };
        assert_eq!(at(10, true).color(), theme::CONNECTED);
        assert_eq!(at(LOW, false).color(), theme::OFF);
        assert_eq!(at(LOW + 1, false).color(), theme::INK);
    }
}
