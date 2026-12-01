//! A package written by `PackageBuilder` opens, and its songs load with their curated parts.

use midly::num::{u4, u7, u15, u28};
use midly::{Format, Header, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
use pm_pkg::{
    Fix, Grouping, Package, PackageBuilder, PackageError, PackageMeta, PartRecord, SelectorRecord,
    SongEntry,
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
        lyrics_encoding: None,
        file: String::new(),
        duration_ms: 0,
        content_hash: None,
        default_transpose: 0,
        fixes: Vec::new(),
        tags: Vec::new(),
        suitability: None,
        lyrics_suitability: None,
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

#[test]
fn fixes_are_kept_in_the_manifest_and_applied_when_a_song_loads() {
    let dir = std::env::temp_dir().join(format!("pm-pkg-fixes-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("fixes.pmpkg");

    let mut song = entry(1, vec![part("Both", [0, 127])]);
    let unknown: serde_json::Value =
        serde_json::from_str(r#"{"fix":"swap_channels","from":3,"to":11}"#).unwrap();
    song.fixes = vec![
        Fix::ForceProgram {
            channel: 0,
            program: 40,
        },
        pm_pkg::fixes::from_json(unknown.clone()).unwrap(),
    ];
    let mut builder = PackageBuilder::new(meta());
    builder.add(song, two_hands()).unwrap();
    builder.write(&path).unwrap();

    let package = Package::open(&path).unwrap();
    let fixes = &package.manifest.songs[0].fixes;
    assert_eq!(pm_pkg::fixes::to_json(&fixes[1]), unknown);
    let loaded = package.load(1).unwrap();
    let programs: Vec<_> = loaded
        .song
        .events
        .iter()
        .filter(|e| e.command == 0xC0)
        .map(|e| (e.channel, e.data1))
        .collect();
    assert_eq!(programs, [(0, 40)]);

    std::fs::remove_dir_all(&dir).unwrap();
}

/// `Ой, то не вечер` in Windows-1251: too short for detection to be sure of, so the declared
/// encoding is what decides.
const RUSSIAN: &[u8] = b"\xce\xe9, \xf2\xee \xed\xe5 \xe2\xe5\xf7\xe5\xf0";

/// A file with one lyric event, `words`, and a note.
fn with_lyric(words: &'static [u8]) -> Vec<u8> {
    let mut track = vec![TrackEvent {
        delta: u28::new(0),
        kind: TrackEventKind::Meta(midly::MetaMessage::Lyric(words)),
    }];
    track.extend([note(40, true, 0), note(40, false, 480)]);
    let smf = Smf {
        header: Header::new(Format::Parallel, Timing::Metrical(u15::new(480))),
        tracks: vec![track],
    };
    let mut midi = Vec::new();
    smf.write_std(&mut midi).expect("write");
    midi
}

#[test]
fn a_declared_lyrics_encoding_decodes_the_words() {
    let midi = with_lyric(RUSSIAN);
    let mut song = entry(1, vec![part("All", [0, 127])]);
    song.lyrics_encoding = Some("windows-1251".to_owned());
    let loaded = pm_pkg::prepare(&midi, &song).unwrap();
    assert_eq!(loaded.song.lyrics[0].text(), "Ой, то не вечер");
}

/// `Ağlama değmez hayat bu gözyaşlarına` in Windows-1254: read as Windows-1252 unless the song
/// says it is Turkish.
const TURKISH: &[u8] = b"A\xf0lama de\xf0mez hayat bu g\xf6zya\xfelar\xfdna";

#[test]
fn a_songs_language_hints_the_lyrics_encoding() {
    let midi = with_lyric(TURKISH);
    let mut song = entry(1, vec![part("All", [0, 127])]);
    let unhinted = pm_pkg::prepare(&midi, &song).unwrap();
    assert_ne!(
        unhinted.song.lyrics[0].text(),
        "Ağlama değmez hayat bu gözyaşlarına"
    );
    song.language = Some("tr".to_owned());
    let loaded = pm_pkg::prepare(&midi, &song).unwrap();
    assert_eq!(
        loaded.song.lyrics[0].text(),
        "Ağlama değmez hayat bu gözyaşlarına"
    );
}

#[test]
fn a_song_is_transposed_after_its_parts_are_worked_out_on_the_file_keys() {
    let dir = std::env::temp_dir().join(format!("pm-pkg-transpose-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("transpose.pmpkg");

    // The left hand ends at 40; transposed by 3 it would be 43, still below the split at 41.
    let mut song = entry(
        1,
        vec![part("Left hand", [0, 40]), part("Right hand", [41, 127])],
    );
    song.default_transpose = 3;
    let mut builder = PackageBuilder::new(meta());
    builder.add(song, two_hands()).unwrap();
    builder.write(&path).unwrap();

    let loaded = Package::open(&path).unwrap().load(1).unwrap();
    let notes: Vec<_> = loaded
        .song
        .notes
        .iter()
        .zip(&loaded.parts.note_part)
        .map(|(n, p)| (n.key, *p))
        .collect();
    assert_eq!(notes, [(43, 0), (75, 1)]);

    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn by_channel_a_song_gets_a_part_per_channel_with_its_fixes_and_transpose() {
    let dir = std::env::temp_dir().join(format!("pm-pkg-by-channel-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("by-channel.pmpkg");

    let mut song = entry(
        1,
        vec![part("Left hand", [0, 59]), part("Right hand", [60, 127])],
    );
    song.default_transpose = 2;
    song.fixes = vec![Fix::ForceProgram {
        channel: 0,
        program: 40,
    }];
    let mut builder = PackageBuilder::new(meta());
    builder.add(song, two_hands()).unwrap();
    builder.write(&path).unwrap();

    let package = Package::open(&path).unwrap();
    let (midi, entry) = package.read(1).unwrap();
    assert_eq!(entry.parts.len(), 2);
    let curated = pm_pkg::prepare_as(&midi, &entry, Grouping::Curated).unwrap();
    assert_eq!(curated.parts.parts.len(), 2);

    let loaded = pm_pkg::prepare_as(&midi, &entry, Grouping::ByChannel).unwrap();
    assert_eq!(loaded.parts.parts.len(), 1, "one channel, one part");
    assert_eq!(
        loaded.parts.parts[0].name, "Violin",
        "named by the forced program"
    );
    let keys: Vec<_> = loaded.song.notes.iter().map(|n| n.key).collect();
    assert_eq!(keys, [42, 74], "transposed");
    assert!(loaded.parts.note_part.iter().all(|&p| p == 0));
    assert!(matches!(package.read(3), Err(PackageError::NoSong(3))));

    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_selector_naming_a_channel_the_file_lacks_is_refused_by_the_builder() {
    let mut elsewhere = part("Elsewhere", [0, 127]);
    elsewhere.selectors[0].channel = 5;
    let mut ghost_track = part("Ghost", [0, 127]);
    ghost_track.selectors[0].track = Some(7);
    let mut builder = PackageBuilder::new(meta());
    let Err(PackageError::Refused(problems)) =
        builder.add(entry(1, vec![elsewhere, ghost_track]), two_hands())
    else {
        panic!("a selector on a missing channel was accepted");
    };
    assert!(
        problems
            .iter()
            .any(|p| p.contains("\"Elsewhere\": the file has no notes on channel 5")),
        "{problems:?}"
    );
    assert!(
        problems
            .iter()
            .any(|p| p.contains("\"Ghost\": the file has no notes on track 7")),
        "{problems:?}"
    );
}
