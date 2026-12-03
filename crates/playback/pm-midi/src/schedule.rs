//! The sender's bookkeeping, apart from any MIDI device: the messages waiting for their moment,
//! which to drop as too late, which notes sound on the port, and what a reset or a pause sends.
//! Copied from TickTapDrum's `dm-midi` and adapted: messages keep the order they came in, and
//! only a late note-on is dropped.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use pm_audio::{MidiEvent, MidiMessage};

/// How late a note-on may be and still go out. A later one is dropped, so a stall does not burst
/// out a run of stale notes; every other message goes out however late, since programs and
/// controllers are the instruments' state and a note-off ends a note.
pub(crate) const LATE_LIMIT: Duration = Duration::from_millis(50);

/// How many messages may wait at once: twice the audio thread's queue.
pub(crate) const MAX_PENDING: usize = 2 * pm_audio::midi::MIDI_QUEUE_CAPACITY;

/// Controller 120, All Sound Off.
const ALL_SOUND_OFF: u8 = 120;
/// Controller 121, Reset All Controllers.
const RESET_CONTROLLERS: u8 = 121;
/// Controller 123, All Notes Off.
const ALL_NOTES_OFF: u8 = 123;
/// Controller 7, channel volume.
const VOLUME: u8 = 7;
/// The channel volume a General MIDI channel starts at, and a reset puts back.
const GM_VOLUME: u8 = 100;
/// The sustain (damper) pedal.
const SUSTAIN: u8 = 64;
/// The sostenuto pedal.
const SOSTENUTO: u8 = 66;
/// Channel 10, General MIDI's drums, counted from 0.
const DRUM_CHANNEL: u8 = 9;

/// The messages waiting to be sent, in the order the player sent them. Each goes when it and
/// every message before it are due, so a reset can never overtake the notes before it, however
/// the audio thread's estimate of the output latency wavers.
#[derive(Debug, Default)]
pub(crate) struct Pending {
    events: VecDeque<MidiEvent>,
}

impl Pending {
    /// Adds a message at the end. Returns false, and drops it, when the list is full.
    pub(crate) fn push(&mut self, event: MidiEvent) -> bool {
        if self.events.len() >= MAX_PENDING {
            return false;
        }
        self.events.push_back(event);
        true
    }

    /// When the first message falls due, if any waits.
    pub(crate) fn next_due(&self) -> Option<Instant> {
        self.events.front().map(|e| e.at)
    }

    /// Takes the first message if it is due at `now` or earlier.
    pub(crate) fn pop_due(&mut self, now: Instant) -> Option<MidiEvent> {
        if self.events.front()?.at <= now {
            self.events.pop_front()
        } else {
            None
        }
    }

    /// Forgets every waiting message.
    pub(crate) fn clear(&mut self) {
        self.events.clear();
    }

    /// Whether a pitch bend on `bytes`' channel waits, due by `by`: one that replaces it.
    pub(crate) fn bend_waits(&self, bytes: [u8; 3], by: Instant) -> bool {
        self.events
            .iter()
            .take_while(|e| e.at <= by)
            .any(|e| matches!(e.message, MidiMessage::Channel(b) if b[0] == bytes[0]))
    }

    /// How many messages wait.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn len(&self) -> usize {
        self.events.len()
    }
}

/// Whether a due message goes out: all do, except a note-on later than [`LATE_LIMIT`].
pub(crate) fn should_send(event: &MidiEvent, now: Instant) -> bool {
    let late = now.saturating_duration_since(event.at);
    late <= LATE_LIMIT || !is_note_on(event.message)
}

fn is_note_on(message: MidiMessage) -> bool {
    matches!(message, MidiMessage::Channel([status, _, velocity]) if status & 0xF0 == 0x90 && velocity > 0)
}

/// Every channel, as a [`Sounding::touched`] mask.
const ALL_CHANNELS: u16 = 0xFFFF;

/// The notes sounding on the port, sent a note-on and no note-off since, and the channels the
/// song has changed since they were last put back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Sounding {
    /// One bit per key, one word per channel.
    keys: [u128; 16],
    /// One bit per channel that a message went to since the last reset. Only these are silenced
    /// and put back: a reset of all sixteen is 176 messages, which over a Bluetooth link holds
    /// up the notes after it by several milliseconds. A port just opened counts every channel,
    /// since another program may have left any of them changed.
    touched: u16,
    /// The channel volume the song last set on each channel, as the song wrote it, before the
    /// level scaled it ([`crate::Level`]). A channel starts at General MIDI's 100, which a reset
    /// puts back. The level is applied again to these when it changes, so the change is heard
    /// without waiting for the song's next volume message.
    volumes: [u8; 16],
}

impl Default for Sounding {
    fn default() -> Self {
        Self {
            keys: [0; 16],
            touched: ALL_CHANNELS,
            volumes: [GM_VOLUME; 16],
        }
    }
}

impl Sounding {
    /// Notes a channel message that went out.
    pub(crate) fn track(&mut self, bytes: &[u8]) {
        let Some(&status) = bytes.first() else {
            return;
        };
        if (0x80..0xF0).contains(&status) {
            self.touched |= 1 << (status & 0x0F);
        }
        let [status, key, velocity] = *bytes else {
            return;
        };
        let channel = usize::from(status & 0x0F);
        let bit = 1u128 << (key & 0x7F);
        match status & 0xF0 {
            0x90 if velocity > 0 => self.keys[channel] |= bit,
            0x80 | 0x90 => self.keys[channel] &= !bit,
            // A controller message: `key` is the controller and `velocity` its value.
            0xB0 if key == VOLUME => self.volumes[channel] = velocity & 0x7F,
            _ => {}
        }
    }

    /// The channel volumes to send again when the level changes: what the song last set on each
    /// touched channel, as the song wrote it. The caller scales them on their way out.
    pub(crate) fn volumes(&self) -> Vec<[u8; 3]> {
        self.channels()
            .map(|channel| [0xB0 | channel, VOLUME, self.volumes[usize::from(channel)]])
            .collect()
    }

    /// The note-off to send before `bytes` when it is a note-on for a key still sounding on its
    /// channel: the earlier note ends first, as a repeat on the same key reads anyway. Songs have
    /// such repeats (overlapping notes, drum tracks that send no note-offs), and a keyboard that
    /// keeps a voice for each note never ended runs out of them and falls silent; TickTapDrum
    /// heard that on an arranger keyboard 20 seconds into a beat.
    pub(crate) fn end_first(&self, bytes: [u8; 3]) -> Option<[u8; 3]> {
        let [status, key, velocity] = bytes;
        let channel = status & 0x0F;
        let sounding = self.keys[usize::from(channel)] & (1u128 << (key & 0x7F)) != 0;
        (status & 0xF0 == 0x90 && velocity > 0 && sounding).then_some([0x80 | channel, key, 0])
    }

    /// Whether no note sounds.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn is_empty(&self) -> bool {
        self.keys.iter().all(|&k| k == 0)
    }

    /// What pausing and the song's end send: a note-off for every note sounding (some devices
    /// ignore All Notes Off), then on every touched channel the sustain and sostenuto pedals
    /// lifted (a pedal down holds what All Notes Off ends) and All Notes Off. Forgets the notes;
    /// the channels stay touched, since their instruments are still the song's.
    pub(crate) fn notes_off(&mut self) -> Vec<[u8; 3]> {
        let mut messages = Vec::new();
        for (channel, keys) in (0u8..).zip(self.keys.iter()) {
            for key in (0..128u8).filter(|key| keys & (1u128 << key) != 0) {
                messages.push([0x80 | channel, key, 0]);
            }
        }
        for control in self.channels().map(|channel| 0xB0 | channel) {
            messages.extend([
                [control, SUSTAIN, 0],
                [control, SOSTENUTO, 0],
                [control, ALL_NOTES_OFF, 0],
            ]);
        }
        self.keys = [0; 16];
        messages
    }

    /// What a reset sends: [`Sounding::notes_off`], then on every touched channel what a
    /// synthesizer's reset does: All Sound Off, Reset All Controllers, bank 0, program 0, volume
    /// 100, pan in the center and the pitch bend in the center. A seek or the loop's jump starts
    /// with this, before the instruments of the new position are sent. Leaves no channel touched.
    ///
    /// The drum channel gets no bank select: General MIDI ignores it there, but a Yamaha (XG)
    /// instrument not in General MIDI mode takes bank 0 on channel 10 for a melodic bank and
    /// plays the drums as a piano.
    pub(crate) fn reset(&mut self) -> Vec<[u8; 3]> {
        let mut messages = self.notes_off();
        for channel in self.channels() {
            let control = 0xB0 | channel;
            messages.extend([[control, ALL_SOUND_OFF, 0], [control, RESET_CONTROLLERS, 0]]);
            if channel != DRUM_CHANNEL {
                messages.extend([[control, 0, 0], [control, 32, 0]]);
            }
            messages.extend([
                [0xC0 | channel, 0, 0],
                [control, VOLUME, GM_VOLUME],
                [control, 10, 64],
                [0xE0 | channel, 0, 64],
            ]);
        }
        self.touched = 0;
        self.volumes = [GM_VOLUME; 16];
        messages
    }

    /// The touched channels, lowest first.
    fn channels(&self) -> impl Iterator<Item = u8> + use<> {
        let touched = self.touched;
        (0..16u8).filter(move |channel| touched & (1 << channel) != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(at: Instant, bytes: [u8; 3]) -> MidiEvent {
        MidiEvent {
            at,
            message: MidiMessage::Channel(bytes),
        }
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn pending_keeps_the_order_messages_came_in() {
        let t = Instant::now();
        let mut pending = Pending::default();
        pending.push(event(t + ms(20), [0x90, 60, 100]));
        // Due earlier, but sent after: it waits for the message before it.
        pending.push(event(t + ms(19), [0x80, 60, 0]));
        pending.push(event(t + ms(30), [0x90, 62, 100]));
        assert_eq!(pending.next_due(), Some(t + ms(20)));
        assert!(
            pending.pop_due(t + ms(19)).is_none(),
            "the first is not due"
        );
        let order: Vec<_> = std::iter::from_fn(|| pending.pop_due(t + ms(25)))
            .map(|e| e.message)
            .collect();
        assert_eq!(
            order,
            vec![
                MidiMessage::Channel([0x90, 60, 100]),
                MidiMessage::Channel([0x80, 60, 0])
            ]
        );
        assert_eq!(pending.len(), 1);
        pending.clear();
        assert_eq!(pending.next_due(), None);
    }

    #[test]
    fn pending_refuses_messages_when_full() {
        let t = Instant::now();
        let mut pending = Pending::default();
        for _ in 0..MAX_PENDING {
            assert!(pending.push(event(t, [0x90, 60, 100])));
        }
        assert!(!pending.push(event(t, [0x90, 60, 100])));
    }

    #[test]
    fn a_bend_waits_only_on_its_own_channel_and_in_time() {
        let t = Instant::now();
        let mut pending = Pending::default();
        pending.push(event(t + ms(1), [0x90, 60, 100]));
        pending.push(event(t + ms(2), [0xE1, 0, 70]));
        pending.push(event(t + ms(4), [0xE0, 0, 70]));
        pending.push(event(t + ms(9), [0xE2, 0, 70]));
        assert!(pending.bend_waits([0xE0, 0, 64], t + ms(5)));
        assert!(pending.bend_waits([0xE1, 0, 64], t + ms(5)));
        assert!(
            !pending.bend_waits([0xE2, 0, 64], t + ms(5)),
            "too late to replace it"
        );
        assert!(
            !pending.bend_waits([0xE3, 0, 64], t + ms(50)),
            "none on that channel"
        );
    }

    #[test]
    fn only_late_note_ons_are_dropped() {
        let t = Instant::now();
        let on = event(t, [0x90, 60, 100]);
        assert!(should_send(&on, t + LATE_LIMIT));
        assert!(!should_send(&on, t + ms(51)));
        for bytes in [[0x80, 60, 0], [0x90, 60, 0], [0xC0, 5, 0], [0xB0, 7, 90]] {
            assert!(should_send(&event(t, bytes), t + ms(500)), "{bytes:?}");
        }
        let reset = MidiEvent {
            at: t,
            message: MidiMessage::Reset,
        };
        assert!(should_send(&reset, t + ms(500)));
    }

    #[test]
    fn notes_off_ends_what_sounds_then_every_channel() {
        let mut sounding = Sounding::default();
        sounding.track(&[0x92, 64, 100]);
        sounding.track(&[0x90, 60, 100]);
        sounding.track(&[0x90, 62, 100]);
        sounding.track(&[0x90, 62, 0]);
        sounding.track(&[0xC0, 5]);
        let messages = sounding.notes_off();
        assert_eq!(&messages[..2], &[[0x80, 60, 0], [0x82, 64, 0]]);
        assert_eq!(messages.len(), 2 + 16 * 3);
        assert_eq!(
            &messages[2..5],
            &[[0xB0, 64, 0], [0xB0, 66, 0], [0xB0, 123, 0]]
        );
        assert_eq!(messages[49], [0xBF, 123, 0]);
        assert!(sounding.is_empty());
    }

    #[test]
    fn a_reset_silences_first_then_puts_every_channel_back() {
        let mut sounding = Sounding::default();
        sounding.track(&[0x90, 60, 100]);
        let messages = sounding.reset();
        assert_eq!(messages[0], [0x80, 60, 0], "the note sounding ends first");
        assert_eq!(
            messages.len(),
            1 + 16 * 3 + 16 * 8 - 2,
            "no bank select on the drums"
        );
        assert!(
            !messages
                .iter()
                .any(|m| m[0] == 0xB9 && matches!(m[1], 0 | 32)),
            "channel 10 keeps its drum bank"
        );
        let channel_3: Vec<_> = messages[1 + 16 * 3..]
            .iter()
            .filter(|m| m[0] & 0x0F == 3)
            .copied()
            .collect();
        assert_eq!(
            channel_3,
            vec![
                [0xB3, 120, 0],
                [0xB3, 121, 0],
                [0xB3, 0, 0],
                [0xB3, 32, 0],
                [0xC3, 0, 0],
                [0xB3, 7, 100],
                [0xB3, 10, 64],
                [0xE3, 0, 64],
            ]
        );
        assert!(sounding.is_empty());
    }

    #[test]
    fn the_channel_volumes_to_send_again_are_the_songs_own() {
        let mut sounding = Sounding::default();
        sounding.reset();
        assert!(sounding.volumes().is_empty(), "no channel touched");
        sounding.track(&[0xB3, 7, 90]);
        sounding.track(&[0xB5, 11, 40]);
        sounding.track(&[0x90, 60, 100]);
        assert_eq!(
            sounding.volumes(),
            vec![[0xB0, 7, 100], [0xB3, 7, 90], [0xB5, 7, 100]],
            "the song's value, General MIDI's 100 where it set none"
        );
        sounding.reset();
        sounding.track(&[0x93, 60, 100]);
        assert_eq!(
            sounding.volumes(),
            vec![[0xB3, 7, 100]],
            "a reset puts the volumes back"
        );
    }

    #[test]
    fn a_repeated_note_on_ends_the_earlier_note_first() {
        let mut sounding = Sounding::default();
        assert_eq!(
            sounding.end_first([0x99, 36, 100]),
            None,
            "not sounding yet"
        );
        sounding.track(&[0x99, 36, 100]);
        assert_eq!(sounding.end_first([0x99, 36, 90]), Some([0x89, 36, 0]));
        assert_eq!(sounding.end_first([0x99, 38, 90]), None, "another key");
        assert_eq!(sounding.end_first([0x98, 36, 90]), None, "another channel");
        assert_eq!(
            sounding.end_first([0x99, 36, 0]),
            None,
            "a note-off by velocity 0"
        );
        assert_eq!(sounding.end_first([0xB9, 36, 90]), None, "not a note");
        sounding.track(&[0x89, 36, 0]);
        assert_eq!(sounding.end_first([0x99, 36, 90]), None, "ended");
    }

    #[test]
    fn after_the_first_reset_only_the_channels_the_song_used_are_put_back() {
        let mut sounding = Sounding::default();
        sounding.reset();
        assert!(sounding.reset().is_empty(), "nothing touched since");

        sounding.track(&[0xC2, 5]);
        sounding.track(&[0x99, 36, 100]);
        let off = sounding.notes_off();
        assert_eq!(
            off,
            vec![
                [0x89, 36, 0],
                [0xB2, 64, 0],
                [0xB2, 66, 0],
                [0xB2, 123, 0],
                [0xB9, 64, 0],
                [0xB9, 66, 0],
                [0xB9, 123, 0],
            ]
        );
        let reset = sounding.reset();
        assert_eq!(
            reset.len(),
            2 * 3 + 2 * 8 - 2,
            "a pause leaves the channels touched"
        );
        assert!(reset.iter().all(|m| matches!(m[0] & 0x0F, 2 | 9)));
        assert!(sounding.reset().is_empty());
    }
}
