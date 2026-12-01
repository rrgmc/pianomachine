//! The app as the API sees it: [`Machine`] implements `pm_api::Controller`, as KaraokeMachine's
//! machine implements `km_api::Controller`.
//!
//! The API's requests arrive on its own threads, and the window, the screen and the player belong
//! to the main loop. So a request does what it can where it is (a song sent is parsed and prepared
//! there, so a bad file is refused in the reply) and hands the rest to the main loop as an
//! [`Order`], which [`App::take_orders`](crate::App) reads once a frame.

use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};

use pm_api::dto::NowPlayingDto;
use pm_api::{ControlError, Controller};
use pm_pkg::{LoadedSong, SongEntry};

/// What the API asks the main loop to do.
pub enum Order {
    /// Show this song, with its parts, and play it from the start.
    Play {
        /// The song, prepared as its package would prepare it.
        loaded: LoadedSong,
        /// The MIDI file it was prepared from, to prepare it again by channel.
        midi: Arc<[u8]>,
        /// Its entry, likewise.
        entry: Arc<SongEntry>,
        /// The title to show, with the artist when there is one.
        title: String,
    },
}

/// The app, for the API: what it is called, how many songs it has, and the way to its main loop.
pub struct Machine {
    orders: Mutex<Sender<Order>>,
    song_count: usize,
}

impl Machine {
    /// The machine, and the end of the channel the main loop reads its orders from.
    pub fn new(song_count: usize) -> (Self, Receiver<Order>) {
        let (orders, receive) = std::sync::mpsc::channel();
        (
            Self {
                orders: Mutex::new(orders),
                song_count,
            },
            receive,
        )
    }
}

/// The title the song's screen shows: `Title  ·  Artist`, as the browser opens one.
pub fn shown_title(title: &str, artist: Option<&str>) -> String {
    match artist {
        Some(artist) if !artist.trim().is_empty() => format!("{title}  ·  {artist}"),
        _ => title.to_owned(),
    }
}

impl Controller for Machine {
    fn name(&self) -> String {
        "PianoMachine".to_owned()
    }

    fn song_count(&self) -> Option<usize> {
        Some(self.song_count)
    }

    fn play_upload(&self, midi: Vec<u8>, entry: SongEntry) -> Result<NowPlayingDto, ControlError> {
        if entry.parts.is_empty() {
            return Err(ControlError::Rejected(format!(
                "{} has no parts to play",
                entry.title
            )));
        }
        let loaded = pm_pkg::prepare(&midi, &entry)
            .map_err(|e| ControlError::Rejected(format!("cannot play {}: {e}", entry.title)))?;
        let now = NowPlayingDto {
            title: entry.title.clone(),
            artist: entry.artist.clone(),
            parts: loaded.parts.parts.len(),
        };
        let title = shown_title(&entry.title, entry.artist.as_deref());
        self.orders
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .send(Order::Play {
                loaded,
                midi: midi.into(),
                entry: Arc::new(entry),
                title,
            })
            .map_err(|_| ControlError::Unavailable("PianoMachine is closing".to_owned()))?;
        Ok(now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A one-note MIDI file on channel 1.
    #[rustfmt::skip]
    const ONE_NOTE: [u8; 30] = [
        b'M', b'T', b'h', b'd', 0, 0, 0, 6, 0, 0, 0, 1, 0x01, 0xE0,
        b'M', b'T', b'r', b'k', 0, 0, 0, 12,
        0x00, 0x90, 60, 100,
        0x60, 0x80, 60, 0,
    ];

    fn entry(json: &str) -> SongEntry {
        serde_json::from_str(json).expect("entry")
    }

    #[test]
    fn a_song_sent_reaches_the_main_loop_with_its_parts_and_title() {
        let (machine, orders) = Machine::new(5);
        assert_eq!(machine.song_count(), Some(5));
        let now = machine
            .play_upload(
                ONE_NOTE.to_vec(),
                entry(
                    r#"{"number":1,"title":"Ode","artist":"Beethoven",
                        "parts":[{"name":"Melody","program":0,"selectors":[{"channel":0}]}]}"#,
                ),
            )
            .expect("played");
        assert_eq!(now.title, "Ode");
        assert_eq!(now.parts, 1);
        let Ok(Order::Play {
            loaded,
            midi,
            entry,
            title,
        }) = orders.try_recv()
        else {
            panic!("no order");
        };
        assert_eq!(title, "Ode  ·  Beethoven");
        assert_eq!(&*midi, ONE_NOTE.as_slice(), "the file, to prepare again");
        assert_eq!(entry.title, "Ode");
        assert_eq!(loaded.parts.parts[0].name, "Melody");
    }

    #[test]
    fn a_file_that_does_not_read_is_refused_in_the_reply_and_nothing_is_shown() {
        let (machine, orders) = Machine::new(0);
        let refused = machine.play_upload(
            b"not midi".to_vec(),
            entry(r#"{"number":1,"title":"Junk","parts":[{"name":"All","selectors":[{"channel":0}]}]}"#),
        );
        assert!(
            matches!(refused, Err(ControlError::Rejected(why)) if why.starts_with("cannot play Junk"))
        );
        assert!(orders.try_recv().is_err());
    }

    #[test]
    fn a_closed_main_loop_is_unavailable() {
        let (machine, orders) = Machine::new(0);
        drop(orders);
        let refused = machine.play_upload(
            ONE_NOTE.to_vec(),
            entry(r#"{"number":1,"title":"Ode","parts":[{"name":"All","selectors":[{"channel":0}]}]}"#),
        );
        assert!(matches!(refused, Err(ControlError::Unavailable(_))));
    }
}
