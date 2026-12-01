//! A spec made for files suggests their parts and fixes, round-trips, scores and builds.

use std::path::PathBuf;

use midly::num::{u4, u7, u15, u28};
use midly::{Format, Header, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
use pm_pkg::spec::Spec;
use pm_pkg::{Fix, Package};

fn midi(channel: u8, delta: u32, message: MidiMessage) -> TrackEvent<'static> {
    TrackEvent {
        delta: u28::new(delta),
        kind: TrackEventKind::Midi {
            channel: u4::new(channel),
            message,
        },
    }
}

fn program(channel: u8, delta: u32, program: u8) -> TrackEvent<'static> {
    midi(
        channel,
        delta,
        MidiMessage::ProgramChange {
            program: u7::new(program),
        },
    )
}

fn note(channel: u8, delta: u32, key: u8, on: bool) -> TrackEvent<'static> {
    let (key, vel) = (u7::new(key), u7::new(if on { 100 } else { 0 }));
    midi(
        channel,
        delta,
        if on {
            MidiMessage::NoteOn { key, vel }
        } else {
            MidiMessage::NoteOff { key, vel }
        },
    )
}

/// Channel 0 plays a piano then, from 2 s, a violin; channel 1 plays a piano throughout, after a
/// bank select of an XG drum bank. 120 bpm, 480 ticks a beat: a beat is half a second.
fn song() -> Vec<u8> {
    let bank = midi(
        1,
        0,
        MidiMessage::Controller {
            controller: u7::new(0),
            value: u7::new(127),
        },
    );
    let smf = Smf {
        header: Header::new(Format::Parallel, Timing::Metrical(u15::new(480))),
        tracks: vec![
            vec![
                program(0, 0, 0),
                note(0, 0, 60, true),
                note(0, 480, 60, false),
                program(0, 1440, 40),
                note(0, 0, 76, true),
                note(0, 480, 76, false),
            ],
            vec![
                bank,
                program(1, 0, 0),
                note(1, 0, 48, true),
                note(1, 2400, 48, false),
            ],
        ],
    };
    let mut out = Vec::new();
    smf.write_std(&mut out).expect("write");
    out
}

#[test]
fn a_spec_for_files_suggests_parts_and_builds_a_scored_package() {
    let dir = std::env::temp_dir().join(format!("pm-pkg-spec-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("songs")).unwrap();
    let midi_path = dir.join("songs").join("Two Pianos.mid");
    std::fs::write(&midi_path, song()).unwrap();
    let spec_path = dir.join("My Songs.json");

    let mut spec = Spec::for_files(&spec_path, std::slice::from_ref(&midi_path)).unwrap();
    assert_eq!(spec.package.id, "my-songs");
    let song = &spec.songs[0];
    assert_eq!(song.midi, PathBuf::from("songs").join("Two Pianos.mid"));
    assert_eq!(song.entry.title, "Two Pianos");
    assert_eq!(song.entry.fixes, [Fix::IgnoreBankSelect { channel: 1 }]);
    let parts: Vec<_> = song
        .entry
        .parts
        .iter()
        .map(|p| (p.name.as_str(), p.selectors.len()))
        .collect();
    assert_eq!(parts, [("Acoustic Grand Piano", 2), ("Violin", 1)]);
    // The violin's stretch starts at its program change and runs just past the song's end.
    assert_eq!(song.entry.parts[1].selectors[0].time_ms, Some([2000, 2501]));

    spec.save(&spec_path).unwrap();
    assert_eq!(Spec::load(&spec_path).unwrap(), spec);

    // A curator's rating survives scoring and building.
    spec.songs[0].entry.suitability = Some(serde_json::json!({ "rating": 10 }));
    let scores = spec.score(&spec_path).unwrap();
    assert_eq!(scores[0].rating, Some(10));
    assert_eq!(scores[0].breakdown.curator, Some(2));

    let out = dir.join("songs.pmpkg");
    let manifest = spec.build(&spec_path, &out).unwrap();
    let suitability = manifest.songs[0].suitability.as_ref().unwrap();
    assert_eq!(suitability["rating"], 10);
    assert_eq!(suitability["revision"], pm_suitability::REVISION);
    assert_eq!(suitability["value"], u64::from(scores[0].value));
    // The words are scored too, apart: this song has none.
    let sung = manifest.songs[0].lyrics_suitability.as_ref().unwrap();
    assert_eq!(sung["value"], 0);
    assert_eq!(sung["warnings"][0]["code"], "no_lyrics");
    assert_eq!(sung["revision"], pm_suitability::LYRICS_REVISION);

    let loaded = Package::open(&out).unwrap().load(1).unwrap();
    assert_eq!(loaded.parts.note_counts(), [2, 1]);
    // The bank select is gone when the song plays.
    assert!(!loaded.song.events.iter().any(|e| e.command == 0xB0));

    std::fs::remove_dir_all(&dir).unwrap();
}
