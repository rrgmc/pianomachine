//! The falling-notes screen: notes fall toward a keyboard and light the keys they reach.
//!
//! * [`keyboard`] lays the keys out across a width, with no drawing, so it is tested on its own.
//! * [`color`] gives every note its color, in the scheme chosen.
//! * [`view`] draws one part's notes: the [`PianoRoll`] on the keys, or [`DrumTracks`] for drums.
//! * [`screen`] draws a frame with SDL3: the notes of the parts played, the keyboard, the
//!   parts list.
//! * [`controls`] lays out and draws the control strip: the practice aids as buttons, and a seek
//!   bar.
//! * `pictures` draws a picture of each drum track's drum on its pad.
//! * [`choices`] draws a small list to pick from over the screen: the MIDI ports, the languages.
//! * [`layout`] holds where the lettered lanes stand: the stage as boxes split in two, with no
//!   drawing.
//! * [`list_popup`] lays out and draws a list under the button that opened it, and a lane's
//!   letter [`badge`].
//! * [`color_guide`] lays out and draws the color guide: what every note color means.
//! * [`help`] lays out and draws the keys sheet, opened over the screen with H.
//! * [`lyrics`] draws a song's lyrics in a row above the falling notes.
//! * [`roll_chords`] draws a song's chords across the lanes.
//! * [`chord_lane`] voices a song's chords for a lane that shows chords in place of notes.
//! * [`fretted`] finds how a guitar or a ukulele holds a chord, for a lane of chords drawn on strings.
//! * `names_lane` draws a lane of chords as their names alone, falling onto the chord sounding.
//! * [`staff_lane`] picks clefs and spells chords for a lane of chords drawn on a musical staff.
//! * [`browser`] draws the song list.
//! * [`battery`] draws the device's battery at the bottom right, on a device.
//! * [`highlight`] moves a television's highlight over a screen's buttons, and rings it.
//! * [`text`] draws text in a system font, or SDL's debug font when there is none.
//! * [`words`] holds what the screen says, in each language.

pub mod battery;
pub mod browser;
pub mod camera_picture;
pub mod choices;
pub mod chord_lane;
pub mod color;
pub mod color_guide;
pub mod controls;
pub mod described;
pub mod frame;
pub mod fretted;
pub mod grid;
pub mod help;
pub mod highlight;
pub mod icon;
pub mod keyboard;
pub mod lane;
pub mod lanes;
pub mod layout;
pub mod licenses;
pub mod list_popup;
pub mod lyrics;
pub mod menu;
mod names_lane;
pub mod panels;
pub mod parts;
pub mod parts_band;
mod pictures;
mod played;
pub mod png;
pub mod roll_chords;
pub mod screen;
pub mod sections;
pub mod sheet;
pub mod staff_lane;
pub mod staff_roll;
pub mod staff_triplets;
pub mod text;
pub mod ui;
pub mod view;
pub mod words;

pub use crate::browser::{
    BrowserFrame, BrowserHit, BrowserLayout, BrowserRow, BrowserView, SongFilter,
    browser_choice_hit, draw_browser, draw_choice_list,
};
pub use crate::camera_picture::CameraPicture;
pub use crate::choices::{ChoiceHit, ChoiceList, QrBeside};
pub use crate::chord_lane::{LaneBass, LaneType};
pub use crate::color::Scheme;
pub use crate::color_guide::ColorGuide;
pub use crate::controls::{ControlHit, Controls, WaitChord, WaitDoubles, WaitOctaves};
pub use crate::described::{
    DescribedControl, DescribedGroup, DescribedLane, DescribedLaneSetting, DescribedOption,
    DescribedRow, DescribedSection, LanesDescription, PanelDescription,
};
pub use crate::frame::{Bar, BarView, FrameHit, FrameView, Notice, PanelId, SongFrame, Transport};
pub use crate::fretted::{LaneCapo, LaneInstrument};
pub use crate::grid::{GRID_SIDE, Grid, SHARE_STEP};
pub use crate::help::{HelpSection, HelpSheet};
pub use crate::icon::{set_program_window_icon, set_window_icon};
pub use crate::keyboard::{KeyRange, Keyboard};
pub use crate::lane::{ChordsFrom, LaneChoice, LaneShows, Letter, PutOn};
pub use crate::lanes::{
    LaneLine, LaneSetting, LanesHit, LanesLayout, LanesList, LanesSheet, LanesView, NewLaneOf,
    lane_menu, lane_summary, part_lane_items,
};
pub use crate::layout::{Divider, Edge, Layout, LayoutError, Split};
pub use crate::licenses::{LicensesHit, LicensesPage};
pub use crate::list_popup::{Lead, ListItem, ListPopup, badge};
pub use crate::lyrics::{LyricChords, LyricsView};
pub use crate::panels::{
    ApiRows, BankChoices, Listening, LyricsPosition, MidiSettings, PanelSection, PanelState,
    ScreenOn, Sheet, SideHit, SidePanelLayout, UpdateRows, signed_ms,
};
pub use crate::parts::{
    ChordPartChoice, ColorOpen, Density, PartsHit, PartsLayout, PartsList, PartsView, Picker,
};
pub use crate::parts_band::{BandShape, BandView, PartsBand};
pub use crate::pictures::kind as draw_part_kind;
pub use crate::roll_chords::RollChords;
pub use crate::screen::{
    Arrange, ArrangeHit, Awaited, LaneBox, LaneBoxSpots, Overlay, PartKind, PartLine, PlayedChords,
    Screen, Shown, arrange_bar, draw_arrange_boxes, draw_arrange_ghost, draw_lane_box,
};
pub use crate::sheet::{SheetLook, SheetSize, SheetView};
pub use crate::staff_lane::LaneClef;
pub use crate::staff_roll::StaffLine;
pub use crate::text::{FontProblem, Text};
pub use crate::view::{
    DrumTrack, DrumTracks, LaneDrums, LaneSimplify, PartView, PianoRoll, simplified_strikes,
};
pub use sm_locale::Locale;
pub use sm_qr::{EcLevel, QrMatrix};
