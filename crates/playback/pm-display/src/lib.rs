//! The falling-notes screen: notes fall toward a keyboard and light the keys they reach.
//!
//! * [`keyboard`] lays the keys out across a width, with no drawing, so it is tested on its own.
//! * [`colour`] gives every note its colour, by pitch class.
//! * [`view`] draws one part's notes; the [`PianoRoll`] is the only view so far.
//! * [`screen`] draws a frame with SDL3: the notes of the parts played, the keyboard, the
//!   parts list.

pub mod colour;
pub mod keyboard;
pub mod screen;
pub mod view;

pub use crate::keyboard::{KeyRange, Keyboard};
pub use crate::screen::{Overlay, PanelHit, PartLine, Screen, Shown};
pub use crate::view::{PartView, PianoRoll};
