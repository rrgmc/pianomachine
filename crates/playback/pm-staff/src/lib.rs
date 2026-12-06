//! Musical staves, clefs, spelled pitches, chord stacks and vector drawing on SDL3.
//!
//! Kept apart as a library (like `pm-ui`), with no dependency on `pm-song` or `pm-display`, so
//! the same staff layout and rendering primitives serve falling chord cards, stationary chord
//! staves, live MIDI-input staves, and future scrolling staff views alike.

mod draw;
mod layout;
mod pitch;

pub use draw::{
    StaffStyle, draw_accidental, draw_clef, draw_cluster, draw_cluster_labels, draw_notehead,
    draw_staff_lines,
};
pub use layout::{ClusterLayout, Duration, LedgerLine, NoteHead, PlacedNote, StaffMetrics, Stem};
pub use pitch::{Accidental, Clef, Letter, SpelledPitch};
