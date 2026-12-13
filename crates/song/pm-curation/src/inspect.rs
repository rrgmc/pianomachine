//! What the song page shows of a song's parts: the notes each takes, the problems, the score, and
//! what each channel of the file plays.
//!
//! The Spec Editor's song view (`view.rs`), moved here with its editing. Everything is worked out
//! from the file as it will play (its fixes applied, the selectors on its own keys) every time the
//! page asks, so the page never shows a stale problem or score.

use std::collections::BTreeMap;

use pm_pkg::{PartRecord, fixes::to_json};
use pm_song::{
    CHANNELS, Fix, NO_PART, Part, Parts, Song, automatic_fixes, is_drums, suggested_fixes,
};
use pm_suitability::Suitability;

use crate::words::Said;

/// A song's parts as the page shows them.
#[derive(Debug, Clone)]
pub struct Inspection {
    /// How long it plays, in milliseconds.
    pub duration_ms: u64,
    /// What stops a package from taking these parts.
    pub problems: Vec<Said>,
    /// Its score with these parts, the transpose and the rating.
    pub suitability: Suitability,
    /// Per part, in order: what it takes.
    pub parts: Vec<PartInfo>,
    /// Notes in no part.
    pub unassigned: usize,
    /// What each channel and track of the file plays.
    pub channels: Vec<ChannelRow>,
    /// The fixes the file calls for by itself, as JSON.
    pub automatic_fixes: Vec<serde_json::Value>,
    /// The fixes the file is offered, which wait for somebody to agree, as JSON.
    pub suggested_fixes: Vec<serde_json::Value>,
}

/// What a part takes.
#[derive(Debug, Clone, Default)]
pub struct PartInfo {
    /// How many notes.
    pub notes: usize,
    /// The tracks they come from.
    pub tracks: Vec<u16>,
    /// The channels they are on, 0–15.
    pub channels: Vec<u8>,
    /// Their lowest and highest key, on the file's own keys.
    pub keys: Option<[u8; 2]>,
}

/// What one channel plays on one track.
#[derive(Debug, Clone)]
pub struct ChannelRow {
    /// MIDI channel, 0–15.
    pub channel: u8,
    /// The track.
    pub track: u16,
    /// Whether it is a drum channel: channel 10, or one a GS message makes one.
    pub drums: bool,
    /// How many notes.
    pub notes: usize,
    /// Lowest and highest key.
    pub keys: [u8; 2],
    /// The most notes sounding at once.
    pub polyphony: usize,
    /// The programs the channel is set to, with when, in milliseconds (on any track, as the
    /// synthesizer hears it).
    pub programs: Vec<(u64, u8)>,
    /// Which parts its notes go to, with how many each; `None` is no part.
    pub parts: Vec<(Option<usize>, usize)>,
}

/// The song `raw` (as its file has it) with `fixes` applied: what selectors are matched against.
#[must_use]
pub fn fixed(raw: &Song, fixes: &[Fix]) -> Song {
    let mut song = raw.clone();
    song.apply_fixes(fixes);
    song
}

/// Works out what the page shows of `raw` with these parts, fixes, default transpose and rating.
#[must_use]
pub fn inspect(
    raw: &Song,
    parts: &[PartRecord],
    fixes: &[Fix],
    transpose: i8,
    rating: Option<u8>,
) -> Inspection {
    let song = fixed(raw, fixes);
    let records: Vec<Part> = parts.iter().map(Part::from).collect();
    let suitability = pm_suitability::assess(&song, &records, transpose, rating);
    let assigned = Parts::new(&song, records);

    let mut infos = vec![PartInfo::default(); parts.len()];
    let mut unassigned = 0;
    for (note, &part) in song.notes.iter().zip(&assigned.note_part) {
        let Some(info) = (part != NO_PART)
            .then(|| infos.get_mut(usize::from(part)))
            .flatten()
        else {
            unassigned += 1;
            continue;
        };
        info.notes += 1;
        if !info.tracks.contains(&note.track) {
            info.tracks.push(note.track);
        }
        if !info.channels.contains(&note.channel) {
            info.channels.push(note.channel);
        }
        info.keys = Some(match info.keys {
            Some([lo, hi]) => [lo.min(note.key), hi.max(note.key)],
            None => [note.key, note.key],
        });
    }
    for info in &mut infos {
        info.tracks.sort_unstable();
        info.channels.sort_unstable();
    }

    Inspection {
        duration_ms: song.duration_us / 1000,
        problems: crate::parts::problems(&song, parts),
        suitability,
        parts: infos,
        unassigned,
        channels: channels(&song, &assigned),
        automatic_fixes: automatic_fixes(raw).iter().map(to_json).collect(),
        suggested_fixes: suggested_fixes(raw).iter().map(to_json).collect(),
    }
}

/// What each channel plays on each track, in channel then track order.
fn channels(song: &Song, assigned: &Parts) -> Vec<ChannelRow> {
    let drum_channels = song.drum_channels();
    let mut programs: [Vec<(u64, u8)>; CHANNELS] = Default::default();
    for e in &song.events {
        if e.command == 0xC0 {
            programs[usize::from(e.channel) % CHANNELS].push((e.time_us / 1000, e.data1));
        }
    }
    // Notes are sorted by start, so each row's are too.
    let mut rows: BTreeMap<(u8, u16), Vec<usize>> = BTreeMap::new();
    for (i, n) in song.notes.iter().enumerate() {
        rows.entry((n.channel, n.track)).or_default().push(i);
    }
    rows.into_iter()
        .map(|((channel, track), notes)| {
            let mut keys = [u8::MAX, 0];
            let mut by_part: BTreeMap<Option<usize>, usize> = BTreeMap::new();
            let mut ends: Vec<u64> = Vec::new();
            let mut polyphony = 0;
            for &i in &notes {
                let n = &song.notes[i];
                keys = [keys[0].min(n.key), keys[1].max(n.key)];
                let part = assigned.note_part.get(i).copied().unwrap_or(NO_PART);
                *by_part
                    .entry((part != NO_PART).then_some(usize::from(part)))
                    .or_default() += 1;
                ends.retain(|&end| end > n.start_us);
                ends.push(n.end_us);
                polyphony = polyphony.max(ends.len());
            }
            ChannelRow {
                channel,
                track,
                drums: is_drums(drum_channels, channel),
                notes: notes.len(),
                keys,
                polyphony,
                programs: programs[usize::from(channel) % CHANNELS].clone(),
                parts: by_part.into_iter().collect(),
            }
        })
        .collect()
}
