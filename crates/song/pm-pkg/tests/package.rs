//! A package written by `PackageBuilder` opens, and its songs load with their curated parts.

use midly::num::{u4, u7, u15, u28};
use midly::{Format, Header, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
use pm_pkg::{
    Package, PackageBuilder, PackageError, PackageMeta, PartRecord, SelectorRecord, SongEntry,
};

fn note(key: u8, on: bool, delta: u32) -> TrackEvent<'static> {
    let (key, vel) = (u7::new(key), u7::new(if on { 100 } else { 0 }));
    TrackEvent {
        delta: u28::new(delta),
        kind: TrackEventKind::Midi {
            channel: u4::new(0),
            message: if on {
                MidiMessage::NoteOn { key, vel }
            } else {
                MidiMessage::NoteOff { key, vel }
            },
        },
    }
}

/// One channel: a low note and a high note, one beat each.
fn two_hands() -> Vec<u8> {
    let smf = Smf {
        header: Header::new(Format::Parallel, Timing::Metrical(u15::new(480))),
        tracks: vec![vec![
            note(40, true, 0),
            note(40, false, 480),
            note(72, true, 0),
            note(72, false, 480),
        ]],
    };
    let mut out = Vec::new();
    smf.write_std(&mut out).expect("write");
    out
}

fn part(name: &str, keys: [u8; 2]) -> PartRecord {
    PartRecord {
        name: name.to_owned(),
        program: Some(0),
        selectors: vec![SelectorRecord {
            channel: 0,
            track: None,
            keys: Some(keys),
            time_ms: None,
        }],
    }
}

fn entry(number: u32, parts: Vec<PartRecord>) -> SongEntry {
    SongEntry {
        number,
        title: format!("Song {number}"),
        artist: Some("Someone".to_owned()),
        language: None,
        file: String::new(),
        duration_ms: 0,
        content_hash: None,
        default_transpose: 0,
        fixes: Vec::new(),
        tags: Vec::new(),
        suitability: None,
        parts,
    }
}

fn meta() -> PackageMeta {
    PackageMeta {
        id: "test".to_owned(),
        name: "Test songs".to_owned(),
        version: "1".to_owned(),
        publisher: None,
        created: None,
    }
}

#[test]
fn a_built_package_opens_and_its_songs_load_with_their_parts() {
    let dir = std::env::temp_dir().join(format!("pm-pkg-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("hands.pmpkg");

    let mut builder = PackageBuilder::new(meta());
    builder
        .add(
            entry(
                1,
                vec![part("Left hand", [0, 59]), part("Right hand", [60, 127])],
            ),
            two_hands(),
        )
        .unwrap();
    builder
        .add(entry(2, vec![part("Both", [0, 127])]), two_hands())
        .unwrap();
    builder.write(&path).unwrap();

    let package = Package::open(&path).unwrap();
    assert_eq!(package.manifest.songs.len(), 2);
    let first = &package.manifest.songs[0];
    assert_eq!(first.file, "midi/1.mid");
    assert_eq!(first.duration_ms, 1000);
    assert!(
        first
            .content_hash
            .as_deref()
            .unwrap()
            .starts_with("sha256:")
    );

    let loaded = package.load(1).unwrap();
    assert_eq!(loaded.parts.parts.len(), 2);
    let keys_of = |part: u8| -> Vec<u8> {
        loaded
            .song
            .notes
            .iter()
            .zip(&loaded.parts.note_part)
            .filter(|(_, p)| **p == part)
            .map(|(n, _)| n.key)
            .collect()
    };
    assert_eq!(keys_of(0), [40]);
    assert_eq!(keys_of(1), [72]);
    assert!(matches!(package.load(3), Err(PackageError::NoSong(3))));

    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn overlapping_or_empty_parts_are_refused_by_the_builder() {
    let mut builder = PackageBuilder::new(meta());
    let Err(PackageError::Refused(problems)) = builder.add(
        entry(
            1,
            vec![
                part("Everything", [0, 127]),
                part("High", [60, 127]),
                part("Nothing", [0, 10]),
            ],
        ),
        two_hands(),
    ) else {
        panic!("overlapping parts were accepted");
    };
    assert!(
        problems[0].contains("\"Everything\" and \"High\" both select key 72"),
        "{problems:?}"
    );
    assert!(
        problems
            .iter()
            .any(|p| p.contains("\"Nothing\" selects no notes")),
        "{problems:?}"
    );
}
