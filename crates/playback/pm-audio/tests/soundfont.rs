//! The player through a real SoundFont: notes make sound, muting their part or a pause silences
//! them.
//!
//! Needs a General MIDI bank in `PM_SOUNDFONT`; with none set it passes without checking, since a
//! bank is not something the repository can carry.

use std::sync::Arc;

use pm_audio::{Command, Player, Shared};
use pm_song::{Event, Part, Parts, Selector, Song};
use rustysynth::{SoundFont, Synthesizer, SynthesizerSettings};

const RATE: u32 = 48_000;

fn song() -> Arc<Song> {
    let event = |time_us, command, data1, data2| Event {
        time_us,
        channel: 0,
        command,
        data1,
        data2,
        track: 0,
    };
    Arc::new(Song {
        events: vec![
            event(0, 0xC0, 0, 0),
            event(0, 0x90, 60, 110),
            event(0, 0x90, 64, 110),
            event(2_000_000, 0x80, 60, 0),
            event(2_000_000, 0x80, 64, 0),
        ],
        notes: Vec::new(),
        duration_us: 2_000_000,
        longest_note_us: 2_000_000,
        discarded_events: 0,
        ..Song::default()
    })
}

fn rms(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}

#[test]
fn notes_sound_and_muting_or_a_pause_silences_them() {
    let Some(path) = std::env::var_os("PM_SOUNDFONT").filter(|p| !p.is_empty()) else {
        eprintln!("PM_SOUNDFONT not set: skipped");
        return;
    };
    let mut file = std::fs::File::open(&path).expect("open the bank");
    let soundfont = Arc::new(SoundFont::new(&mut file).expect("read the bank"));
    let synth =
        Synthesizer::new(&soundfont, &SynthesizerSettings::new(RATE as i32)).expect("synth");

    let (mut commands, command_rx) = rtrb::RingBuffer::new(8);
    let (retired_tx, _retired) = rtrb::RingBuffer::new(8);
    let shared = Arc::new(Shared::default());
    let mut player = Player::new(RATE, command_rx, retired_tx, Arc::clone(&shared));
    let song = song();
    let parts = Parts::new(
        &song,
        vec![Part {
            name: "Piano".into(),
            program: Some(0),
            selectors: vec![Selector::channel(0)],
        }],
    );
    commands.push(Command::Synth(Box::new(synth))).ok();
    commands.push(Command::Load(song, Arc::new(parts), 1)).ok();
    commands.push(Command::Play).ok();

    let mut out = vec![0.0f32; 4_800 * 2];
    player.render(&mut out, 2);
    player.render(&mut out, 2);
    let playing = rms(&out);
    assert!(playing > 0.005, "the chord is audible, rms {playing}");
    assert!(out.iter().all(|s| (-1.0..=1.0).contains(s)));

    // Muting the part ends its sounding notes; released voices fade, so give them a second.
    shared.mutes.set(0, true);
    for _ in 0..10 {
        player.render(&mut out, 2);
    }
    let muted = rms(&out);
    assert!(muted < playing / 20.0, "muting silences it, rms {muted}");

    // Back to the start with the part unmuted: it sounds again, until a pause.
    shared.mutes.set(0, false);
    commands.push(Command::Seek(0)).ok();
    player.render(&mut out, 2);
    player.render(&mut out, 2);
    assert!(rms(&out) > 0.005, "unmuted, the chord is audible again");
    commands.push(Command::Pause).ok();
    for _ in 0..10 {
        player.render(&mut out, 2);
    }
    let paused = rms(&out);
    assert!(paused < playing / 20.0, "pause silences it, rms {paused}");
}
