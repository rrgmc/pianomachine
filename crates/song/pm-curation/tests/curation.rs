//! A synthetic corpus curated end to end: scanned, browsed, filed, packaged and built.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use midly::num::{u4, u7, u15, u28};
use midly::{Format, Header, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind};
use pm_curation::db::{Db, Filter};
use pm_curation::{build, scan, workspace};

fn midi(channel: u8, delta: u32, message: MidiMessage) -> TrackEvent<'static> {
    TrackEvent {
        delta: u28::new(delta),
        kind: TrackEventKind::Midi {
            channel: u4::new(channel),
            message,
        },
    }
}

/// `notes` notes a quarter long on channels 0 and 1 (programs `program` and 48), from `base`.
fn song(notes: u8, base: u8, program: u8) -> Vec<u8> {
    let mut tracks = Vec::new();
    for (channel, prog) in [(0u8, program), (1, 48)] {
        let mut track = vec![midi(
            channel,
            0,
            MidiMessage::ProgramChange {
                program: u7::new(prog),
            },
        )];
        for i in 0..notes {
            let key = u7::new(base + channel * 12 + i % 12);
            track.push(midi(
                channel,
                0,
                MidiMessage::NoteOn {
                    key,
                    vel: u7::new(90),
                },
            ));
            track.push(midi(
                channel,
                240,
                MidiMessage::NoteOff {
                    key,
                    vel: u7::new(0),
                },
            ));
        }
        tracks.push(track);
    }
    let smf = Smf {
        header: Header::new(Format::Parallel, Timing::Metrical(u15::new(480))),
        tracks,
    };
    let mut out = Vec::new();
    smf.write_std(&mut out).expect("write");
    out
}

/// Sixteen bars of C major, then sixteen of A minor, as whole-note triads on a piano, with the
/// file's chord marks `%C` and `%Am` on every bar's first beat, written `as` the chart says them.
fn chordal(chart: [&str; 2]) -> Vec<u8> {
    use midly::MetaMessage;
    const BAR: u32 = 4 * 480;
    let mut piano = Vec::new();
    for (bars, keys) in [(16, [60u8, 64, 67]), (16, [57, 60, 64])] {
        for _ in 0..bars {
            for &key in &keys {
                let on = MidiMessage::NoteOn {
                    key: u7::new(key),
                    vel: u7::new(90),
                };
                piano.push(midi(0, 0, on));
            }
            for (i, &key) in keys.iter().enumerate() {
                let off = MidiMessage::NoteOff {
                    key: u7::new(key),
                    vel: u7::new(0),
                };
                piano.push(midi(0, if i == 0 { BAR } else { 0 }, off));
            }
        }
    }
    let mut words = Vec::new();
    for bar in 0..32u32 {
        let symbol: &'static [u8] = if bar < 16 {
            chart[0].as_bytes().to_vec().leak()
        } else {
            chart[1].as_bytes().to_vec().leak()
        };
        words.push(TrackEvent {
            delta: u28::new(if bar == 0 { 0 } else { BAR }),
            kind: TrackEventKind::Meta(MetaMessage::Lyric(symbol)),
        });
    }
    let smf = Smf {
        header: Header::new(Format::Parallel, Timing::Metrical(u15::new(480))),
        tracks: vec![piano, words],
    };
    let mut out = Vec::new();
    smf.write_std(&mut out).expect("write");
    out
}

#[test]
fn a_scan_counts_a_songs_chords_and_scores_them_against_its_chart() {
    let right = scan::analyze(&chordal(["%C", "%Am"]), "Chords.kar").unwrap();
    assert_eq!(right.chord_marks, 32);
    assert!(right.chord_coverage >= 90, "{}", right.chord_coverage);
    assert_eq!(right.chord_agreement, Some(100));
    // Nothing but the chords plays, so they are believed.
    assert!(
        right.chord_confidence >= Some(85),
        "{:?}",
        right.chord_confidence
    );
    // A chart in solfège reads as well; a wrong one agrees half the time.
    let solfege = scan::analyze(&chordal(["%DO", "%LA-"]), "Chords.kar").unwrap();
    assert_eq!(solfege.chord_agreement, Some(100));
    let wrong = scan::analyze(&chordal(["%C", "%F"]), "Chords.kar").unwrap();
    assert_eq!(wrong.chord_agreement, Some(50));
}

fn corpus(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pm-curation-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("Rock/Old")).unwrap();
    std::fs::create_dir_all(dir.join(workspace::OUT_DIR)).unwrap();
    let a = song(60, 48, 0);
    std::fs::write(dir.join("Queen - Bohemian Rhapsody.mid"), &a).unwrap();
    std::fs::write(dir.join("Rock/copy of bohemian.kar"), &a).unwrap();
    // The same notes on another piano: a near-identical version.
    std::fs::write(dir.join("Rock/Bohemian (piano 2).mid"), song(60, 48, 1)).unwrap();
    std::fs::write(dir.join("Rock/Old/Another One.mid"), song(40, 55, 0)).unwrap();
    std::fs::write(dir.join("Rock/broken.mid"), b"MThd garbage").unwrap();
    std::fs::write(dir.join("notes.txt"), b"not a song").unwrap();
    // The output folder is never read.
    std::fs::write(dir.join(workspace::OUT_DIR).join("x.mid"), &a).unwrap();
    dir
}

fn scan_all(root: &Path, force: bool) -> Arc<scan::Progress> {
    let progress = Arc::new(scan::Progress::default());
    scan::run(root, force, &progress);
    assert_eq!(*progress.error.lock().unwrap(), None);
    progress
}

#[test]
fn a_corpus_is_scanned_browsed_filed_and_packaged() {
    let root = corpus("flow");
    assert!(
        Db::open(&root, false).is_err(),
        "nothing is created unasked"
    );
    let db = Db::open(&root, true).unwrap();
    assert!(root.join(workspace::DB_FILE).is_file());

    let progress = scan_all(&root, false);
    assert_eq!(progress.found.load(std::sync::atomic::Ordering::Relaxed), 5);
    assert_eq!(
        progress.failed.load(std::sync::atomic::Ordering::Relaxed),
        1
    );

    let counts = db.counts().unwrap();
    assert_eq!(counts.files, 5);
    assert_eq!(counts.failed, 1);
    // Three distinct songs, one of which is a near-identical version set aside.
    assert_eq!(counts.songs, 2);
    let all = db
        .song_rows(&Filter::from_pairs([("versions", "all")]))
        .unwrap();
    assert_eq!(all.total, 3);

    let page = db.song_rows(&Filter::default()).unwrap();
    let titles: Vec<&str> = page.rows.iter().map(|r| r.title.as_str()).collect();
    assert_eq!(titles, vec!["Another One", "Bohemian Rhapsody"]);
    let bohemian = &page.rows[1];
    assert_eq!(bohemian.artist.as_deref(), Some("Queen"));
    assert_eq!(bohemian.file_count, 2);
    assert_eq!(bohemian.version_count, 2);
    assert_eq!(bohemian.part_count, 2);
    assert!(bohemian.suitability.is_some());
    // No words: the lyrics suitability says so, and leaves the suitability alone.
    assert_eq!(bohemian.lyrics_suitability, Some(0));
    let detail = db.song(&bohemian.id).unwrap().unwrap();
    assert_eq!(detail.lyrics_components, [Some(0), Some(0)]);
    let codes: Vec<String> = detail
        .parsed_lyrics_warnings()
        .into_iter()
        .map(|w| w.code)
        .collect();
    assert_eq!(codes, ["no_lyrics"]);
    assert!(page.rows[0].from_filename);

    // Filters.
    let only = |pairs: &[(&str, &str)]| {
        db.song_rows(&Filter::from_pairs(pairs.iter().copied()))
            .unwrap()
            .total
    };
    assert_eq!(only(&[("q", "bohem")]), 1);
    assert_eq!(only(&[("artist", "queen")]), 1);
    assert_eq!(only(&[("folder", "Rock/Old/")]), 1);
    assert_eq!(only(&[("copies", "2+")]), 1);
    assert_eq!(only(&[("initial", "A")]), 1);
    assert_eq!(only(&[("unpackaged", "1")]), 2);
    assert_eq!(only(&[("lyrics_suitability", "0-4")]), 2);
    assert_eq!(only(&[("lyrics_suitability", "8+")]), 0);
    assert_eq!(
        db.song_rows(&Filter::from_pairs([("sort", "lyrics_suitability")]))
            .unwrap()
            .total,
        2
    );
    // One note at a time names no chord, and no file carries a chart.
    assert_eq!(
        (
            detail.chord_marks,
            detail.chord_coverage,
            detail.chord_agreement
        ),
        (Some(0), Some(0), None)
    );
    assert_eq!(only(&[("chords", "few")]), 2);
    let (good, poor) = (only(&[("chords", "good")]), only(&[("chords", "poor")]));
    assert!(good + poor <= 2, "{good} and {poor}");
    assert_eq!(only(&[("chords", "shown")]), 0);
    assert_eq!(only(&[("chords", "chart")]), 0);
    assert_eq!(
        db.song_rows(&Filter::from_pairs([("sort", "chords")]))
            .unwrap()
            .total,
        2
    );

    // A rating is the score's fifth component.
    db.set_user_score(&bohemian.id, Some(10)).unwrap();
    let rated = db.song_row(&bohemian.id).unwrap().unwrap();
    assert_eq!(rated.user_score, Some(10));
    assert!(!rated.warnings.contains("not_rated"));
    assert_eq!(only(&[("user_score", "9")]), 1);

    // Renaming moves it in the alphabet.
    db.rename(&page.rows[0].id, "Zebra", "").unwrap();
    assert_eq!(only(&[("initial", "Z")]), 1);

    // Favorites.
    let fav = db.create_favorite("Piano").unwrap();
    assert!(db.create_favorite("Piano").is_err());
    assert!(db.toggle_favorite(&bohemian.id, fav).unwrap());
    let ids = db.song_ids(&Filter::default()).unwrap();
    assert_eq!(db.file_songs(&ids, fav, true).unwrap(), 1);
    assert_eq!(only(&[("favorite", &fav.to_string())]), 2);
    assert_eq!(only(&[("favorited", "out")]), 0);

    // A package sourced from the favorite, and built.
    let package = db.create_package("Piano Book", Some("Me"), "1", 1).unwrap();
    assert_eq!(package, "piano-book");
    db.set_package_source(&package, fav, true).unwrap();
    assert_eq!(db.sync_package(&package).unwrap(), 2);
    assert_eq!(db.sync_package(&package).unwrap(), 0);
    let members = db.members(&package).unwrap();
    assert_eq!(
        members.iter().map(|m| m.number).collect::<Vec<_>>(),
        vec![1, 2]
    );
    db.set_number(&package, &members[1].song_id, 7).unwrap();
    assert!(db.set_number(&package, &members[0].song_id, 7).is_err());
    db.renumber(&package).unwrap();
    assert_eq!(db.members(&package).unwrap()[1].number, 2);

    let out = workspace::out_dir(&root).join(build::file_name(&package, "1"));
    let built = build::build(&db, &package, &out).unwrap();
    assert_eq!(built.manifest.songs.len(), 2);
    assert!(
        built.manifest.songs.iter().all(|s| s
            .lyrics_suitability
            .as_ref()
            .is_some_and(|l| l["value"] == 0)),
        "every built song carries its lyrics suitability"
    );
    let opened = pm_pkg::Package::open(&out).unwrap();
    assert_eq!(opened.manifest.package.name, "Piano Book");
    assert!(db.package(&package).unwrap().unwrap().built_at.is_some());

    // Folders.
    let top = db.folders("", "name").unwrap();
    assert!(top[0].files_here && top[0].song_count == 1);
    assert_eq!(top[1].name, "Rock");
    assert_eq!(top[1].song_count, 3);

    // A scan that finds nothing changed reads nothing; deleting a file forgets it.
    let again = scan_all(&root, false);
    assert_eq!(again.to_read.load(std::sync::atomic::Ordering::Relaxed), 0);
    std::fs::remove_file(root.join("Rock/copy of bohemian.kar")).unwrap();
    scan_all(&root, false);
    assert_eq!(db.song_row(&bohemian.id).unwrap().unwrap().file_count, 1);

    // Failures can be set aside.
    assert_eq!(db.failures(false).unwrap()[0].status, "not_midi");
    db.dismiss_failures("not_midi", true).unwrap();
    assert!(db.failures(false).unwrap().is_empty());
    assert_eq!(db.counts().unwrap().failed, 0);

    // Thrown away, a song leaves the list.
    db.set_deleted(std::slice::from_ref(&bohemian.id), true)
        .unwrap();
    assert_eq!(only(&[]), 1);
    assert_eq!(only(&[("deleted", "only")]), 1);

    drop(db);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_database_from_before_the_lyrics_suitability_gains_it_and_is_read_again() {
    let root = corpus("migrate");
    drop(Db::open(&root, true).unwrap());
    scan_all(&root, false);
    // Take the database back to version 1: no lyrics columns, read by revision 1.
    {
        let conn = rusqlite::Connection::open(root.join(workspace::DB_FILE)).unwrap();
        conn.execute_batch(
            "DROP TRIGGER songs_stamp_update;
             DROP INDEX songs_chord_coverage;
             ALTER TABLE songs DROP COLUMN chord_marks;
             ALTER TABLE songs DROP COLUMN chord_coverage;
             ALTER TABLE songs DROP COLUMN chord_agreement;
             ALTER TABLE songs DROP COLUMN chord_confidence;
             ALTER TABLE songs DROP COLUMN parts;
             ALTER TABLE songs DROP COLUMN fixes;
             ALTER TABLE songs RENAME COLUMN det_parts TO parts;
             ALTER TABLE songs RENAME COLUMN det_fixes TO fixes;
             DROP INDEX songs_lyrics_suitability;
             ALTER TABLE songs DROP COLUMN lyrics_suitability;
             ALTER TABLE songs DROP COLUMN suitability_lyrics;
             ALTER TABLE songs DROP COLUMN suitability_sync;
             ALTER TABLE songs DROP COLUMN lyrics_warnings;
             ALTER TABLE favorites DROP COLUMN imported_from;
             ALTER TABLE favorites DROP COLUMN imported_id;
             ALTER TABLE favorites DROP COLUMN imported_at;
             ALTER TABLE songs DROP COLUMN melody_channel;
             ALTER TABLE songs DROP COLUMN melody_confidence;
             ALTER TABLE songs DROP COLUMN melody_abstained;
             ALTER TABLE songs DROP COLUMN melody_signals;
             UPDATE files SET analysis_revision = 1;
             PRAGMA user_version = 1;",
        )
        .unwrap();
    }
    let db = Db::open(&root, false).unwrap();
    let before = db.song_rows(&Filter::default()).unwrap();
    assert!(before.rows.iter().all(|r| r.lyrics_suitability.is_none()));
    // The scan reads every file again, as an older revision read them.
    let progress = scan_all(&root, false);
    assert_eq!(
        progress.to_read.load(std::sync::atomic::Ordering::Relaxed),
        5
    );
    let after = db.song_rows(&Filter::default()).unwrap();
    assert!(after.rows.iter().all(|r| r.lyrics_suitability == Some(0)));
    // And the favorites gained the mark of an import.
    let made = db.create_favorite("Mine").unwrap();
    assert!(!db.favorite(made).unwrap().unwrap().imported());
    // And the scan's parts are kept as the suggestion, none edited.
    let edits = db.edits(&after.rows[0].id).unwrap().unwrap();
    assert!(!edits.parts.is_empty() && !edits.edited());
    // And the chord stats, filled in by the scan.
    let detail = db.song(&after.rows[0].id).unwrap().unwrap();
    assert_eq!(detail.chord_coverage, Some(0));
}

#[test]
fn a_songs_parts_are_edited_kept_by_a_scan_and_packaged() {
    use pm_curation::parts::{PartOp, apply};
    use sm_locale::Locale;

    let root = corpus("edit");
    let db = Db::open(&root, true).unwrap();
    scan_all(&root, false);
    let only = |pairs: &[(&str, &str)]| {
        db.song_rows(&Filter::from_pairs(pairs.iter().copied()))
            .unwrap()
            .total
    };
    let id = db
        .song_rows(&Filter::from_pairs([("q", "bohem")]))
        .unwrap()
        .rows[0]
        .id
        .clone();
    let before = db.song_row(&id).unwrap().unwrap();
    assert!(!before.parts_edited);
    assert_eq!(only(&[("curated", "suggested")]), 2);
    assert_eq!(only(&[("curated", "edited")]), 0);

    // The piano, on keys 48-59, split at 54 into two hands.
    let edits = db.edits(&id).unwrap().unwrap();
    assert_eq!(edits.parts.len(), 2);
    let raw = db.raw_song(&id).unwrap().unwrap();
    let song = pm_curation::inspect::fixed(&raw, &edits.fixes);
    let mut parts = edits.parts.clone();
    let english = pm_curation::words::messages(Locale::English);
    apply(
        &mut parts,
        &song,
        &PartOp::SplitKey { part: 0, key: 54 },
        english,
    )
    .unwrap();
    assert_eq!(parts.len(), 3);
    assert!(parts[0].name.ends_with("below F#3"), "{}", parts[0].name);
    assert!(pm_curation::parts::problems(&song, &parts).is_empty());
    // An operation that cannot be done says why and changes nothing.
    let unchanged = parts.clone();
    let refused = apply(&mut parts, &song, &PartOp::SplitTrack { part: 0 }, english);
    assert_eq!(refused.unwrap_err().key, "part-refused-one-track");
    assert_eq!(parts, unchanged);
    db.set_parts(&id, Some(&parts)).unwrap();
    db.set_transpose(&id, Some(2)).unwrap();

    let edited = db.song_row(&id).unwrap().unwrap();
    assert!(edited.parts_edited);
    assert_eq!(edited.part_count, 3);
    assert_eq!(only(&[("curated", "edited")]), 1);

    // A scan, even one reading everything again, keeps the edits and scores with them.
    scan_all(&root, true);
    let kept = db.edits(&id).unwrap().unwrap();
    assert!(kept.parts_edited);
    assert_eq!(kept.parts, parts);
    assert_eq!(kept.transpose, 2);
    assert_eq!(db.song_row(&id).unwrap().unwrap().part_count, 3);

    // A package takes them.
    let package = db.create_package("Hands", None, "1", 1).unwrap();
    db.add_to_package(&package, std::slice::from_ref(&id))
        .unwrap();
    let out = workspace::out_dir(&root).join(build::file_name(&package, "1"));
    let built = build::build(&db, &package, &out).unwrap();
    assert_eq!(built.manifest.songs[0].parts, parts);
    assert_eq!(built.manifest.songs[0].default_transpose, 2);

    // Parts that overlap stop the build, with why.
    let mut overlapping = parts.clone();
    overlapping[1].selectors = overlapping[0].selectors.clone();
    overlapping[1].selectors[0].keys = None;
    db.set_parts(&id, Some(&overlapping)).unwrap();
    let Err(build::BuildError::Refused(problems)) = build::build(&db, &package, &out) else {
        panic!("overlapping parts were packaged");
    };
    assert!(problems.iter().any(|p| p.why.key == "problem-overlap"));

    // Back to the suggestion.
    db.back_to_suggestion(&id).unwrap();
    let back = db.edits(&id).unwrap().unwrap();
    assert!(!back.edited());
    assert_eq!(back.parts.len(), 2);
    assert_eq!(db.song_row(&id).unwrap().unwrap().part_count, 2);

    // The near-identical version takes this one's parts; parts naming a channel its file lacks
    // are refused.
    let other = db
        .song_rows(&Filter::from_pairs([("versions", "all"), ("q", "piano 2")]))
        .unwrap()
        .rows[0]
        .id
        .clone();
    db.set_parts(&id, Some(&parts)).unwrap();
    db.copy_parts(&id, &other).unwrap();
    assert_eq!(db.edits(&other).unwrap().unwrap().parts, parts);
    let mut foreign = parts.clone();
    foreign[0].selectors[0].channel = 5;
    db.set_parts(&id, Some(&foreign)).unwrap();
    assert!(db.copy_parts(&id, &other).is_err());

    drop(db);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn sung_words_are_scored_and_found() {
    let root = corpus("words");
    // Two minutes of a piano note every half second, a syllable on each from the fifth second, in
    // lines of eight, words of two.
    let mut track = vec![midi(
        0,
        0,
        MidiMessage::ProgramChange {
            program: u7::new(0),
        },
    )];
    let words: Vec<String> = (0..240)
        .map(|i| match i {
            16 => "/hel".to_owned(),
            17 => "lo ".to_owned(),
            _ if i % 8 == 0 => "/la".to_owned(),
            _ if i % 2 == 0 => "la".to_owned(),
            _ => "la ".to_owned(),
        })
        .collect();
    for (i, word) in words.iter().enumerate() {
        if i >= 10 {
            track.push(TrackEvent {
                delta: u28::new(0),
                kind: TrackEventKind::Meta(midly::MetaMessage::Lyric(word.as_bytes())),
            });
        }
        let key = u7::new(60);
        track.push(midi(
            0,
            0,
            MidiMessage::NoteOn {
                key,
                vel: u7::new(90),
            },
        ));
        track.push(midi(
            0,
            480,
            MidiMessage::NoteOff {
                key,
                vel: u7::new(0),
            },
        ));
    }
    let smf = Smf {
        header: Header::new(Format::SingleTrack, Timing::Metrical(u15::new(480))),
        tracks: vec![track],
    };
    let mut bytes = Vec::new();
    smf.write_std(&mut bytes).unwrap();
    std::fs::write(root.join("Sung.mid"), bytes).unwrap();
    let db = Db::open(&root, true).unwrap();
    scan_all(&root, false);

    let hits = db.lyric_hits("hello", 0).unwrap();
    assert_eq!(hits.total, 1);
    let hit = &hits.rows[0];
    assert!(hit.passage.contains("\u{1}hello\u{2}"), "{}", hit.passage);
    assert_eq!(hit.song.title, "Sung");
    // Words on every note, across the song: KaraokeMachine's full marks.
    let detail = db.song(&hit.song.id).unwrap().unwrap();
    assert_eq!(
        detail.lyrics_components,
        [Some(3), Some(3)],
        "{}",
        detail.lyrics_warnings
    );
    assert_eq!(hit.song.lyrics_suitability, Some(10));
    // One line, the words on each of its notes: the sung line, as KaraokeMachine finds it.
    assert_eq!(detail.melody_channel, Some(0));
    assert_eq!(detail.melody_abstained, None);
    assert!(
        detail
            .parsed_melody_signals()
            .contains(&"lyric_alignment".to_owned()),
        "{}",
        detail.melody_signals
    );
}

/// A `.kmbuild` in KaraokeMachine's shape, as far as an import reads it: song ids are the first
/// 32 hex digits of the hash.
fn kmbuild(
    path: &Path,
    names: &[(&str, Option<&str>, Option<&str>)],
    favorites: &[(&str, bool, &[&str])],
) {
    let conn = rusqlite::Connection::open(path).unwrap();
    conn.execute_batch(
        "CREATE TABLE songs (id TEXT PRIMARY KEY, title TEXT, artist TEXT, language TEXT,
                             notes TEXT, melody_channel INTEGER);
         CREATE TABLE favorites (id INTEGER PRIMARY KEY, name TEXT NOT NULL, temporary INTEGER NOT NULL DEFAULT 0);
         CREATE TABLE song_favorites (song_id TEXT NOT NULL, favorite_id INTEGER NOT NULL);",
    )
    .unwrap();
    for (id, title, artist) in names {
        conn.execute(
            "INSERT INTO songs(id, title, artist) VALUES (?1, ?2, ?3)",
            rusqlite::params![id, title, artist],
        )
        .unwrap();
    }
    for (name, temporary, songs) in favorites {
        conn.execute(
            "INSERT INTO favorites(name, temporary) VALUES (?1, ?2)",
            rusqlite::params![name, temporary],
        )
        .unwrap();
        let id = conn.last_insert_rowid();
        for song in *songs {
            conn.execute(
                "INSERT INTO song_favorites VALUES (?1, ?2)",
                rusqlite::params![song, id],
            )
            .unwrap();
        }
    }
}

#[test]
fn names_and_favorites_are_imported_from_karaokemachine() {
    use pm_curation::db::import::KmImport;

    let root = corpus("kmbuild");
    let db = Db::open(&root, true).unwrap();
    scan_all(&root, false);
    let rows = db.song_rows(&Filter::default()).unwrap().rows;
    let another = rows[0].id.clone();
    let bohemian = rows[1].id.clone();
    let km = |id: &str| id[..32].to_owned();
    let gone = "f".repeat(32);

    db.rename(&another, "Mine", "").unwrap();
    let piano = db.create_favorite("Piano").unwrap();
    let path = root.join("km-package-builder.kmbuild");
    kmbuild(
        &path,
        &[
            (
                &km(&bohemian),
                Some("Bohemian Rhapsody (Live)"),
                Some("Queen"),
            ),
            (&km(&another), Some("Theirs"), Some("Queen")),
            (&gone, Some("Not here"), None),
        ],
        &[
            ("Rock", false, &[&km(&bohemian), &gone]),
            ("TODO", true, &[&km(&another)]),
            ("Piano", false, &[&km(&another)]),
            ("Videos", false, &[&gone]),
        ],
    );
    assert_eq!(
        pm_curation::db::import::kmbuild_in(&root).as_deref(),
        Some(path.as_path())
    );
    let km_db = rusqlite::Connection::open(&path).unwrap();
    km_db
        .execute(
            "UPDATE songs SET language = 'en', notes = 'song book 12' WHERE id = ?1",
            [km(&bohemian)],
        )
        .unwrap();
    km_db
        .execute(
            "UPDATE songs SET language = 'English' WHERE id = ?1",
            [km(&another)],
        )
        .unwrap();
    db.set_notes(&another, "mine").unwrap();

    // Every list described, with what it is here.
    let lists = db.kmbuild_lists(&path).unwrap();
    let list = |name: &str| lists.iter().find(|l| l.name == name).unwrap().clone();
    assert_eq!((list("Rock").songs, list("Rock").here), (2, 1));
    assert!(!list("Piano").taken && list("Rock").imported.is_none());
    assert_eq!(list("Videos").here, 0);

    // Only the lists chosen; the fields fill blanks: the title typed here stays, the artist
    // beside it is filled, and a language that is not a code is passed over.
    let only_rock = KmImport {
        lists: Some(vec![list("Rock").km_id]),
        ..KmImport::default()
    };
    let first = db.import_kmbuild(&path, &only_rock).unwrap();
    assert_eq!((first.favorites_made, first.favorites_updated), (1, 0));
    assert!(db.favorites().unwrap().iter().all(|f| f.name != "KM: TODO"));
    assert_eq!((first.languages, first.languages_refused), (1, 1));
    assert_eq!(first.notes, 1);
    let detail = db.song(&bohemian).unwrap().unwrap();
    assert_eq!(detail.row.language.as_deref(), Some("en"));
    assert_eq!(detail.notes.as_deref(), Some("song book 12"));
    assert_eq!(
        db.song(&another).unwrap().unwrap().notes.as_deref(),
        Some("mine")
    );
    assert!(
        db.kmbuild_lists(&path)
            .unwrap()
            .iter()
            .any(|l| l.name == "Rock" && l.imported.is_some())
    );

    assert_eq!(
        pm_curation::db::import::kmbuild_offered(&db).unwrap(),
        Some(std::path::absolute(&path).unwrap()),
        "the file imported from is offered next"
    );
    let done = db.import_kmbuild(&path, &KmImport::default()).unwrap();
    assert_eq!(done.renamed, 0, "the names came with the first import");
    assert_eq!(done.songs_missing, 1);
    assert_eq!((done.favorites_made, done.favorites_updated), (2, 1));
    assert_eq!(done.filed, 3);
    assert_eq!(done.favorites_missing, 1);
    assert!(
        done.taken.is_empty(),
        "the prefix keeps it from Piano made here"
    );
    assert_eq!(done.favorites_empty, 1);
    let title = |id: &str| db.song_row(id).unwrap().unwrap().title;
    assert_eq!(title(&bohemian), "Bohemian Rhapsody (Live)");
    assert_eq!(title(&another), "Mine");
    assert_eq!(
        db.song_row(&another).unwrap().unwrap().artist.as_deref(),
        Some("Queen")
    );
    assert_eq!(
        db.song_rows(&Filter::from_pairs([("q", "live")]))
            .unwrap()
            .total,
        1,
        "the search finds the imported name"
    );

    // Imported favorites are read-only here; one made here is not.
    let favorites = db.favorites().unwrap();
    let rock = favorites.iter().find(|f| f.name == "KM: Rock").unwrap();
    assert!(rock.imported() && !rock.temporary && rock.song_count == 1);
    let todo = favorites.iter().find(|f| f.name == "KM: TODO").unwrap();
    assert!(todo.imported() && todo.temporary);
    assert!(!favorites.iter().find(|f| f.id == piano).unwrap().imported());
    assert!(db.toggle_favorite(&another, rock.id).is_err());
    assert!(db.toggle_favorite(&bohemian, rock.id).is_err());
    assert!(
        db.file_songs(std::slice::from_ref(&another), rock.id, true)
            .is_err()
    );
    assert!(db.rename_favorite(rock.id, "Rocks").is_err());
    assert!(db.set_favorite_temporary(rock.id, true).is_err());
    assert!(db.toggle_favorite(&another, piano).unwrap());
    // Only an imported favorite may carry the prefix.
    assert!(db.create_favorite("KM: Mine").is_err());
    assert!(db.create_favorite("km: mine").is_err());
    assert!(db.rename_favorite(piano, "KM: Piano").is_err());

    // Again, overwriting: KaraokeMachine's title replaces the one typed here, and the lists are
    // replaced rather than added to.
    let overwrite = KmImport {
        overwrite: true,
        ..KmImport::default()
    };
    // Renamed in KaraokeMachine: the same list, renamed here too.
    km_db
        .execute(
            "UPDATE favorites SET name = 'Rock Classics' WHERE name = 'Rock'",
            [],
        )
        .unwrap();
    let again = db.import_kmbuild(&path, &overwrite).unwrap();
    assert_eq!(again.renamed, 1);
    assert_eq!((again.favorites_made, again.favorites_updated), (0, 3));
    assert_eq!(title(&another), "Theirs");
    let renamed = db.favorite(rock.id).unwrap().unwrap();
    assert_eq!(
        (renamed.name.as_str(), renamed.song_count),
        ("KM: Rock Classics", 1)
    );
    assert_eq!(
        db.song(&another).unwrap().unwrap().notes.as_deref(),
        Some("mine")
    );

    // A deleted imported list goes, and the next import brings it back.
    db.delete_favorite(todo.id).unwrap();
    let back = db.import_kmbuild(&path, &KmImport::default()).unwrap();
    assert_eq!((back.favorites_made, back.favorites_updated), (1, 2));

    // This folder's own database is not a .kmbuild.
    assert!(
        db.import_kmbuild(&root.join(workspace::DB_FILE), &KmImport::default())
            .is_err()
    );
    assert!(
        db.import_kmbuild(&root.join("nothing.kmbuild"), &KmImport::default())
            .is_err()
    );
}
