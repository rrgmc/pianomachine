//! Fixes: corrections to a song file's own MIDI events, applied when the song is loaded.
//!
//! Types, constants, wire JSON format, and detectors come from `sm-fixes`.

pub use sm_fixes::{
    BEND_CENTER, CC_BANK_SELECT_LSB, CC_BANK_SELECT_MSB, CC_VOLUME, CHANNELS,
    DEFAULT_RECENTER_GAP_US as RECENTER_GAP_US, FIRST_KIT_BANK, Fix,
};
use sm_fixes::{CC_RESET_ALL_CONTROLLERS, FixEvent, FixEventKind};

use crate::{Event, Song};

fn fix_events(song: &Song) -> Vec<FixEvent> {
    song.events
        .iter()
        .filter_map(|e| {
            let kind = match e.command {
                0x90 if e.data2 > 0 => FixEventKind::NoteOn { velocity: e.data2 },
                0xB0 => FixEventKind::Controller {
                    controller: e.data1,
                    value: e.data2,
                },
                0xE0 => FixEventKind::PitchBend {
                    value: u16::from(e.data1 & 0x7F) | (u16::from(e.data2 & 0x7F) << 7),
                },
                _ => return None,
            };
            Some(FixEvent {
                time: e.time_us,
                channel: e.channel & 0x0F,
                kind,
            })
        })
        .collect()
}

/// The fixes a song may be given without anybody being asked: a bank select naming a kit bank
/// ([`FIRST_KIT_BANK`] or above) on a melodic channel that then plays notes, and a channel whose
/// volume ([`CC_VOLUME`]) is 0 at every note it starts, muted ([`silent_channels`]).
pub fn automatic_fixes(song: &Song) -> Vec<Fix> {
    let events = fix_events(song);
    let silent = sm_fixes::mute_channel::silent_channels(&events);
    let mut fixes: Vec<Fix> = sm_fixes::ignore_bank_select::detect(&events, song.drum_channels())
        .into_iter()
        .filter(|fix| fix.channel().is_none_or(|c| !silent[usize::from(c)]))
        .collect();
    fixes.extend(
        (0..CHANNELS)
            .filter(|&c| silent[c])
            .map(|c| Fix::MuteChannel { channel: c as u8 }),
    );
    fixes
}

/// The fixes a song is offered and given only when somebody agrees: a channel whose bend a return
/// left off center, with notes starting on it ([`Fix::RecenterBend`]), found by the rule its
/// applying uses, [`RECENTER_GAP_US`] after the channel's last bend.
pub fn suggested_fixes(song: &Song) -> Vec<Fix> {
    sm_fixes::suggested(&fix_events(song), song.drum_channels(), RECENTER_GAP_US)
}

/// The channels that play notes, every one of them while the file holds the channel's volume
/// ([`CC_VOLUME`]) at 0.
pub fn silent_channels(song: &Song) -> [bool; CHANNELS] {
    sm_fixes::mute_channel::silent_channels(&fix_events(song))
}

impl Song {
    /// Applies `fixes` to the events and notes in memory. Unknown fixes, and fixes naming a channel
    /// past 15, are skipped. Event and note indices change, so this comes before [`crate::Parts`]
    /// are worked out.
    pub fn apply_fixes(&mut self, fixes: &[Fix]) {
        let mut notes_changed = false;
        let mut bends_changed = false;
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
                Fix::RecenterBend { channel } => {
                    self.recenter_bend(channel);
                    bends_changed = true;
                }
                Fix::Unknown(_) => {}
            }
        }
        if notes_changed {
            self.measure();
        }
        if bends_changed {
            crate::bend::bend_notes(&self.events, &mut self.notes);
        }
    }

    /// Replaces every program change on `channel` with one to `program` at the start.
    fn force_program(&mut self, channel: u8, program: u8) {
        self.events
            .retain(|e| !(e.channel == channel && e.command == 0xC0));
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
                    && sm_fixes::recenter_bend::is_stranded(
                        e.time_us,
                        bend,
                        last_bend_us,
                        RECENTER_GAP_US,
                    )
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
    fn a_channel_held_at_volume_zero_under_every_note_is_muted() {
        let s = song(vec![
            event(0, 0, 0xB0, CC_VOLUME, 0),
            event(0, 0, 0xB0, CC_BANK_SELECT_MSB, 127),
            event(10, 0, 0x90, 60, 100),
            event(20, 0, 0x80, 60, 0),
        ]);
        assert!(silent_channels(&s)[0]);
        assert_eq!(automatic_fixes(&s), [Fix::MuteChannel { channel: 0 }]);
    }

    #[test]
    fn a_bend_left_behind_is_recentered_before_the_next_note() {
        let mut s = song(vec![
            event(0, 0, 0xE0, 0, 0x30),
            event(100, 0, 0x90, 60, 100),
            event(200, 0, 0x80, 60, 0),
            event(1_000_000, 0, 0x90, 62, 100),
            event(1_100_000, 0, 0x80, 62, 0),
        ]);
        s.apply_fixes(&[Fix::RecenterBend { channel: 0 }]);
        let bends: Vec<_> = s
            .events
            .iter()
            .filter(|e| e.command == 0xE0)
            .map(|e| (e.time_us, e.data1, e.data2))
            .collect();
        assert_eq!(bends, [(0, 0, 0x30), (1_000_000, 0, 0x40)]);
    }

    /// A pitch bend `offset` from center.
    fn bend(time_us: u64, channel: u8, offset: i32) -> Event {
        let value = u16::try_from(i32::from(BEND_CENTER) + offset).unwrap();
        event(
            time_us,
            channel,
            0xE0,
            (value & 0x7F) as u8,
            (value >> 7) as u8,
        )
    }

    #[test]
    fn a_return_shuffled_into_one_tick_that_stops_short_is_suggested_not_applied() {
        // Up to full, then the way back written on a coarse grid: four bends in one tick, in an
        // order whose last leaves the channel 44 cents sharp under every later note.
        let mut events = vec![
            bend(0, 2, 2144),
            bend(20_000, 2, 8191),
            bend(40_000, 2, 5536),
        ];
        for offset in [3520, 576, 0, 1792] {
            events.push(bend(60_000, 2, offset));
        }
        for (start, key) in [(1_000_000, 60), (2_000_000, 62)] {
            events.push(event(start, 2, 0x90, key, 100));
            events.push(event(start + 400_000, 2, 0x80, key, 0));
        }
        let s = song(events);
        assert_eq!(suggested_fixes(&s), [Fix::RecenterBend { channel: 2 }]);
        assert_eq!(automatic_fixes(&s), []);
    }
}
