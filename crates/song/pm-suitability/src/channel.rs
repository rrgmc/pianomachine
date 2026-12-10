//! Per-channel measurements taken from a parsed song, delegating to `sm-melody`.

use pm_song::Song;
pub use sm_melody::ChannelStats;
use sm_melody::{MelodyThresholds, NoteInput};

/// Measures every channel that plays a note, ordered by channel number.
pub fn measure(song: &Song) -> Vec<ChannelStats> {
    let notes: Vec<NoteInput> = song
        .notes
        .iter()
        .map(|n| NoteInput {
            channel: n.channel,
            key: n.key,
            start_us: n.start_us,
            end_us: n.end_us,
            track: n.track,
            drums: n.drums,
        })
        .collect();
    sm_melody::measure_notes(&notes, &song.track_names, &MelodyThresholds::default())
}

pub(crate) fn ms(us: u64) -> u32 {
    sm_melody::channel::us_to_ms(us)
}
