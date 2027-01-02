//! Musical staves, clefs, spelled pitches, chord stacks and vector drawing on SDL3.
//!
//! Kept apart as a library (like `pm-ui`), with no dependency on `pm-song` or `pm-display`, so
//! the same staff layout and rendering primitives serve falling chord cards, stationary chord
//! staves, live MIDI-input staves, and future scrolling staff views alike.

mod draw;
mod key;
mod layout;
mod pitch;
mod tuplet;

pub use draw::{
    StaffStyle, draw_accidental, draw_beams, draw_brace, draw_clef, draw_cluster,
    draw_cluster_labels, draw_key_signature, draw_notehead, draw_octave_down, draw_rest,
    draw_staff_lines, draw_time_signature, octave_down_step, rest_extent, rest_height,
};
pub use key::KeySignature;
pub use layout::{
    Beam, ClusterLayout, Duration, GrandStaffMetrics, LedgerLine, NoteHead, PlacedNote,
    StaffMetrics, Stem, beam,
};
pub use pitch::{Accidental, Clef, Letter, SpelledPitch};
pub use tuplet::{Tuplet, draw_tuplet};
