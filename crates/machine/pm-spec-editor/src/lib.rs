//! The PM Spec Editor: a curator's tool for turning MIDI and KAR files into `.pmpkg` packages.
//!
//! It is a local web server on the loopback address ([`server`]) whose page edits a
//! [`pm_pkg::spec::Spec`] held in memory: the songs, their metadata, fixes and parts, with each
//! song's problems and suitability worked out again after every edit ([`view`], [`edit`]). It
//! test-plays a song in-process through `pm-audio` ([`play`]), so solo and mute are heard at once.
//! The binary shows the page in a window of its own, with native file dialogs ([`dialog`]), or in
//! the default browser.

mod browser;
pub mod cli;
#[cfg(all(feature = "desktop", any(windows, target_os = "macos")))]
mod desktop;
pub mod dialog;
pub mod edit;
pub mod icon;
pub mod play;
pub mod server;
pub mod view;

pub use play::Player;
pub use server::{State, router};
