//! Fixes: corrections to a song file's own MIDI events, applied when the song is loaded.
//!
//! The MIDI file in a package ships unchanged; a fix is metadata that rewrites the song in memory
//! every time it is read ([`Song::apply_fixes`]). The four kinds are KaraokeMachine's `km-fixes`,
//! copied and renamed. **A fix depends only on what the file says, never on how a bank renders
//! it**, since a package is built once and played on many machines.
//!
//! Two kinds are detected ([`automatic_fixes`]): a bank select naming a drum or effects bank on a
//! melodic channel, which every bank then plays the same way once it is dropped; and a channel the
//! file holds at volume 0 under every note it plays, which is muted so it is no part to play. The
//! others are a curator's judgment and are only ever written by hand.

use std::fmt;

use crate::{Event, Song, is_drums};

/// The number of MIDI channels.
pub const CHANNELS: usize = 16;

/// Bank Select, coarse.
pub const CC_BANK_SELECT_MSB: u8 = 0;

/// Bank Select, fine.
pub const CC_BANK_SELECT_LSB: u8 = 32;

/// The lowest bank number that holds kits or effects rather than instruments (XG's 126 and 127).
/// A bank below this is an ordinary variation and is left alone.
pub const FIRST_KIT_BANK: u8 = 126;

/// Channel Volume, coarse: a channel holding it at 0 plays its notes unheard.
pub const CC_VOLUME: u8 = 7;

/// The center of a 14-bit pitch bend, where a note plays at its written pitch.
pub const BEND_CENTER: u16 = 8192;

/// How long after a channel's last bend a note must start for that bend to count as left behind.
///
/// KaraokeMachine uses one beat of the file. A [`Song`] keeps no tempo, so this is one beat at
/// 120 bpm: a bend moved within it is the note's own expression.
pub const RECENTER_GAP_US: u64 = 500_000;

/// Reset All Controllers, which returns a channel's bend to center.
const CC_RESET_ALL_CONTROLLERS: u8 = 121;

/// One correction to a song's events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fix {
    /// Drop Bank Select (both halves) on one channel, so its program selects from the default bank.
    IgnoreBankSelect {
        /// The channel, 0–15.
        channel: u8,
    },
    /// Silence one channel: its notes are removed.
    MuteChannel {
        /// The channel, 0–15.
        channel: u8,
    },
    /// Play one channel on a chosen program, whatever the file selects.
    ForceProgram {
        /// The channel, 0–15.
        channel: u8,
        /// The General MIDI program, 0–127.
        program: u8,
    },
    /// Return one channel's pitch bend to center when a note starts on a bend the file left behind.
    RecenterBend {
        /// The channel, 0–15.
        channel: u8,
    },
    /// A fix this build does not know, kept as the JSON text it was read from so that writing the
    /// list back loses nothing. Never applied.
    Unknown(String),
}

impl Fix {
    /// The channel the fix acts on, where it names one.
    pub fn channel(&self) -> Option<u8> {
        match self {
            Self::IgnoreBankSelect { channel }
            | Self::MuteChannel { channel }
            | Self::ForceProgram { channel, .. }
            | Self::RecenterBend { channel } => Some(*channel),
            Self::Unknown(_) => None,
        }
    }
}

impl fmt::Display for Fix {
    /// One line saying what the fix does, for a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IgnoreBankSelect { channel } => {
                write!(f, "channel {channel}: bank select ignored")
            }
            Self::MuteChannel { channel } => write!(f, "channel {channel}: muted"),
            Self::ForceProgram { channel, program } => {
                let name = crate::GM_PROGRAMS
                    .get(usize::from(*program))
                    .copied()
                    .unwrap_or("an unknown program");
                write!(f, "channel {channel}: played as {name}")
            }
            Self::RecenterBend { channel } => {
                write!(f, "channel {channel}: a bend left off center is recentered")
            }
            Self::Unknown(json) => write!(f, "unknown fix {json}, not applied"),
        }
    }
}

/// The fixes a song may be given without anybody being asked: a bank select naming a kit bank
/// ([`FIRST_KIT_BANK`] or above) on a melodic channel that then plays notes, and a channel whose
/// volume ([`CC_VOLUME`]) is 0 at every note it starts, muted ([`silent_channels`]).
pub fn automatic_fixes(song: &Song) -> Vec<Fix> {
    let mut flagged = [false; CHANNELS];
    let mut sounds = [false; CHANNELS];
    let drums = song.drum_channels();
    for e in &song.events {
        let channel = usize::from(e.channel & 0x0F);
        if e.command == 0xB0
            && e.data1 == CC_BANK_SELECT_MSB
            && !is_drums(drums, e.channel)
            && e.data2 >= FIRST_KIT_BANK
        {
            flagged[channel] = true;
        } else if e.is_note_on() {
            sounds[channel] = true;
        }
    }
    let silent = silent_channels(song);
    let mut fixes: Vec<Fix> = (0..CHANNELS)
        .filter(|&c| flagged[c] && sounds[c] && !silent[c])
        .map(|c| Fix::IgnoreBankSelect { channel: c as u8 })
        .collect();
    fixes.extend(
        (0..CHANNELS)
            .filter(|&c| silent[c])
            .map(|c| Fix::MuteChannel { channel: c as u8 }),
    );
    fixes
}

/// The channels that play notes, every one of them while the file holds the channel's volume
/// ([`CC_VOLUME`]) at 0: a part nobody hears, such as a guide copy of the tune an arranger turned
/// down. A channel starts at volume 100, as General MIDI has it; Reset All Controllers leaves the
/// volume where it was.
pub fn silent_channels(song: &Song) -> [bool; CHANNELS] {
    let mut volume = [100u8; CHANNELS];
    let mut heard = [false; CHANNELS];
    let mut unheard = [false; CHANNELS];
    for e in &song.events {
        let channel = usize::from(e.channel & 0x0F);
        if e.command == 0xB0 && e.data1 == CC_VOLUME {
            volume[channel] = e.data2;
        } else if e.is_note_on() {
            if volume[channel] == 0 {
                unheard[channel] = true;
            } else {
                heard[channel] = true;
            }
        }
    }
    std::array::from_fn(|c| unheard[c] && !heard[c])
}

impl Song {
    /// Applies `fixes` to the events and notes in memory. Unknown fixes, and fixes naming a channel
    /// past 15, are skipped. Event and note indices change, so this comes before [`crate::Parts`]
    /// are worked out.
    pub fn apply_fixes(&mut self, fixes: &[Fix]) {
        let mut notes_changed = false;
        for fix in fixes {
            if fix.channel().is_some_and(|c| usize::from(c) >= CHANNELS) {
                continue;
            }
            match *fix {
                Fix::IgnoreBankSelect { channel } => self.events.retain(|e| {
                    !(e.channel == channel
                        && e.command == 0xB0
                        && (e.data1 == CC_BANK_SELECT_MSB || e.data1 == CC_BANK_SELECT_LSB))
                }),
                Fix::MuteChannel { channel } => {
                    self.events.retain(|e| {
                        !(e.channel == channel && matches!(e.command, 0x80 | 0x90 | 0xA0))
                    });
                    self.notes.retain(|n| n.channel != channel);
                    notes_changed = true;
                }
                Fix::ForceProgram { channel, program } => self.force_program(channel, program),
                Fix::RecenterBend { channel } => self.recenter_bend(channel),
                Fix::Unknown(_) => {}
            }
        }
        if notes_changed {
            self.measure();
        }
    }

    /// Replaces every program change on `channel` with one to `program` at the start.
    fn force_program(&mut self, channel: u8, program: u8) {
        self.events
            .retain(|e| !(e.channel == channel && e.command == 0xC0));
        // After the other set-up messages at time 0 (a bank select must come first), before any
        // note.
        let at = self
            .events
            .iter()
            .position(|e| e.time_us > 0 || e.is_note_on())
            .unwrap_or(self.events.len());
        self.events.insert(
            at,
            Event {
                time_us: 0,
                channel,
                command: 0xC0,
                data1: program & 0x7F,
                data2: 0,
                track: 0,
            },
        );
    }

    /// Inserts a bend to center before each note on `channel` that starts at least
    /// [`RECENTER_GAP_US`] after the channel's last bend, while that bend is off center.
    fn recenter_bend(&mut self, channel: u8) {
        if self.is_drums(channel) {
            return;
        }
        let mut bend = BEND_CENTER;
        let mut last_bend_us: Option<u64> = None;
        let mut out = Vec::with_capacity(self.events.len());
        for e in self.events.drain(..) {
            if e.channel == channel {
                if e.command == 0xE0 {
                    bend = u16::from(e.data1 & 0x7F) | (u16::from(e.data2 & 0x7F) << 7);
                    last_bend_us = Some(e.time_us);
                } else if e.command == 0xB0 && e.data1 == CC_RESET_ALL_CONTROLLERS {
                    bend = BEND_CENTER;
                } else if e.is_note_on()
                    && bend != BEND_CENTER
                    && last_bend_us.is_some_and(|t| e.time_us >= t + RECENTER_GAP_US)
                {
                    out.push(Event {
                        command: 0xE0,
                        data1: (BEND_CENTER & 0x7F) as u8,
                        data2: (BEND_CENTER >> 7) as u8,
                        ..e
                    });
                    bend = BEND_CENTER;
                }
            }
            out.push(e);
        }
        self.events = out;
    }

    /// Recomputes the duration and the longest note after notes were removed.
    pub(crate) fn measure(&mut self) {
        let last_event = self.events.last().map_or(0, |e| e.time_us);
        let last_note = self.notes.iter().map(|n| n.end_us).max().unwrap_or(0);
        self.duration_us = last_event.max(last_note);
        self.longest_note_us = self
            .notes
            .iter()
            .map(|n| n.end_us - n.start_us)
            .max()
            .unwrap_or(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Note;

    fn event(time_us: u64, channel: u8, command: u8, data1: u8, data2: u8) -> Event {
        Event {
            time_us,
            channel,
            command,
            data1,
            data2,
            track: 0,
        }
    }

    /// A song from its events; notes are paired from them.
    fn song(events: Vec<Event>) -> Song {
        let notes: Vec<Note> = crate::pair_notes(&events, crate::drum_channels(&events));
        let mut song = Song {
            events,
            notes,
            duration_us: 0,
            longest_note_us: 0,
            discarded_events: 0,
            ..Song::default()
        };
        song.measure();
        song
    }

    #[test]
    fn ignoring_bank_select_drops_both_halves_on_that_channel_only() {
        let mut s = song(vec![
            event(0, 2, 0xB0, 0, 127),
            event(0, 2, 0xB0, 32, 0),
            event(0, 3, 0xB0, 0, 127),
            event(0, 2, 0xC0, 19, 0),
            event(0, 2, 0x90, 60, 100),
            event(0, 3, 0x90, 60, 100),
            event(1000, 2, 0x80, 60, 0),
            event(1000, 3, 0x80, 60, 0),
        ]);
        assert_eq!(
            automatic_fixes(&s),
            [
                Fix::IgnoreBankSelect { channel: 2 },
                Fix::IgnoreBankSelect { channel: 3 }
            ]
        );
        s.apply_fixes(&[Fix::IgnoreBankSelect { channel: 2 }]);
        let controllers: Vec<_> = s
            .events
            .iter()
            .filter(|e| e.command == 0xB0)
            .map(|e| e.channel)
            .collect();
        assert_eq!(controllers, [3]);
    }

    #[test]
    fn a_kit_bank_on_the_drum_channel_or_a_silent_channel_is_left_alone() {
        let s = song(vec![
            event(0, 9, 0xB0, 0, 127),
            event(0, 4, 0xB0, 0, 127),
            event(0, 5, 0xB0, 0, 8),
            event(0, 5, 0x90, 60, 100),
            event(0, 9, 0x90, 36, 100),
            event(10, 5, 0x80, 60, 0),
            event(10, 9, 0x80, 36, 0),
        ]);
        assert!(automatic_fixes(&s).is_empty());
    }

    #[test]
    fn a_channel_held_at_volume_zero_under_every_note_is_muted() {
        let s = song(vec![
            event(0, 0, 0xB0, CC_VOLUME, 0),
            event(0, 0, 0xB0, CC_BANK_SELECT_MSB, 127),
            event(0, 1, 0xB0, CC_VOLUME, 0),
            event(0, 2, 0xB0, CC_VOLUME, 0),
            event(10, 0, 0x90, 60, 100),
            event(10, 1, 0x90, 60, 100),
            event(10, 2, 0xB0, CC_VOLUME, 90),
            event(10, 2, 0x90, 60, 100),
            event(20, 0, 0x80, 60, 0),
            event(20, 1, 0x80, 60, 0),
            event(20, 2, 0x80, 60, 0),
            event(30, 1, 0xB0, CC_VOLUME, 80),
            event(30, 1, 0x90, 62, 100),
            event(40, 1, 0x80, 62, 0),
            event(40, 3, 0x90, 60, 100),
            event(50, 3, 0x80, 60, 0),
        ]);
        let silent = silent_channels(&s);
        assert!(silent[0], "silent under its only note");
        assert!(!silent[1], "turned up for a later note");
        assert!(!silent[2], "turned up before its note");
        assert!(!silent[3], "no volume given is full volume");
        assert!(!silent[4], "plays no note");
        assert_eq!(
            automatic_fixes(&s),
            [Fix::MuteChannel { channel: 0 }],
            "a muted channel needs no bank fix"
        );
    }

    #[test]
    fn muting_removes_the_channel_notes_and_shortens_the_song() {
        let mut s = song(vec![
            event(0, 0, 0x90, 60, 100),
            event(0, 1, 0x90, 64, 100),
            event(500, 0, 0x80, 60, 0),
            event(2000, 1, 0x80, 64, 0),
        ]);
        assert_eq!(s.duration_us, 2000);
        s.apply_fixes(&[Fix::MuteChannel { channel: 1 }]);
        assert_eq!(s.notes.len(), 1);
        assert!(s.events.iter().all(|e| e.channel == 0));
        assert_eq!((s.duration_us, s.longest_note_us), (500, 500));
    }

    #[test]
    fn forcing_a_program_replaces_every_change_with_one_at_the_start() {
        let mut s = song(vec![
            event(0, 1, 0xB0, 0, 1),
            event(0, 1, 0xC0, 5, 0),
            event(0, 1, 0x90, 60, 100),
            event(100, 1, 0x80, 60, 0),
            event(100, 1, 0xC0, 40, 0),
            event(200, 1, 0x90, 62, 100),
            event(300, 1, 0x80, 62, 0),
        ]);
        s.apply_fixes(&[Fix::ForceProgram {
            channel: 1,
            program: 52,
        }]);
        let programs: Vec<_> = s
            .events
            .iter()
            .enumerate()
            .filter(|(_, e)| e.command == 0xC0)
            .map(|(i, e)| (i, e.time_us, e.data1))
            .collect();
        // After the bank select, before the first note.
        assert_eq!(programs, [(1, 0, 52)]);
    }

    #[test]
    fn a_bend_left_behind_is_recentered_before_the_next_note() {
        let mut s = song(vec![
            event(0, 0, 0xE0, 0, 0x30),
            event(100, 0, 0x90, 60, 100),
            event(200, 0, 0x80, 60, 0),
            // A second after the bend, still off center.
            event(1_000_000, 0, 0x90, 62, 100),
            event(1_100_000, 0, 0x80, 62, 0),
            event(1_200_000, 0, 0x90, 64, 100),
            event(1_300_000, 0, 0x80, 64, 0),
        ]);
        s.apply_fixes(&[Fix::RecenterBend { channel: 0 }]);
        let bends: Vec<_> = s
            .events
            .iter()
            .filter(|e| e.command == 0xE0)
            .map(|e| (e.time_us, e.data1, e.data2))
            .collect();
        // The note within the gap keeps its bend; the next is recentered once.
        assert_eq!(bends, [(0, 0, 0x30), (1_000_000, 0, 0x40)]);
        assert_eq!(s.notes.len(), 3);
    }

    #[test]
    fn unknown_fixes_and_bad_channels_change_nothing() {
        let mut s = song(vec![event(0, 0, 0x90, 60, 100), event(10, 0, 0x80, 60, 0)]);
        let before = s.events.clone();
        s.apply_fixes(&[
            Fix::Unknown(r#"{"fix":"swap"}"#.into()),
            Fix::MuteChannel { channel: 16 },
        ]);
        assert_eq!(s.events, before);
    }
}
