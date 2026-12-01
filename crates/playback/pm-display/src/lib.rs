//! The falling-notes screen: notes fall toward a keyboard and light the keys they reach.
//!
//! * [`keyboard`] lays the keys out across a width, with no drawing, so it is tested on its own.
//! * [`colour`] gives every note its colour, by pitch class.
//! * [`screen`] draws a frame with SDL3.

pub mod colour;
pub mod keyboard;
pub mod screen;

pub use crate::keyboard::{KeyRange, Keyboard};
pub use crate::screen::{Overlay, Screen};
