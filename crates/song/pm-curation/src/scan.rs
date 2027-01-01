//! The scan: every MIDI and KAR file under the root, read once and again only when it changes.
//!
//! As in KaraokeMachine, a file is a song by its bytes (the SHA-256 is the song's id), so identical
//! copies are one song with several files. Each song is read with its automatic fixes, given the
//! parts the Builder suggests, and scored with them ([`pm_suitability::assess`]); the curator's
//! rating, when there is one, is folded in as the score's fifth component. A file unchanged since the
//! last scan (same size and modification time, read by this rubric's revision) is skipped unless
//! the scan is asked to analyse everything again.
//!
//! The steps, as the Scan page lists them: look for files, read the new and changed ones, forget
//! the ones gone, group near-identical songs, count the folders. Files are read on every core; one
//! thread writes.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Instant, UNIX_EPOCH};

use pm_song::{Part, Song, automatic_fixes};
use sha2::{Digest, Sha256};

use crate::db::songs::{rescore, with_rated_warning};
use crate::db::{Db, DbError};
use crate::settings;
use crate::workspace;

/// The revision of what a scan stores about a song: raised with [`pm_suitability::REVISION`],
/// [`pm_suitability::LYRICS_REVISION`], or anything else read from a file that changes. A file read
/// by another revision is read again.
///
/// 2: the lyrics suitability. 3: the lyrics rubric's `no_melody` warning. 4: the melody channel.
/// 5: the suitability rubric's revision 2. 6: words on several singers' tracks read once.
/// 7: that, by KaraokeMachine's rule. 8: the chord stats. 9: a channel held at volume 0 is muted.
/// 10: a part that has proven it plays chords is named wherever it sounds. 11: how far the song's
/// detected chords can be believed.
pub const ANALYSIS_REVISION: u32 = 11;

/// The least time a detection must be compared with a song's chart over for their agreement to
/// be kept: less says little.
pub const MIN_CHORD_COMPARED_US: u64 = 20_000_000;

/// The extensions a song file has.
pub const SONG_EXTENSIONS: &[&str] = &["mid", "midi", "kar"];

/// The steps of a scan, in order, as `(name, the message key the page says it with)`.
pub const STEPS: &[(&str, &str)] = &[
    ("looking", "scan-step-looking"),
    ("reading", "scan-step-reading"),
    ("forgetting", "scan-step-forgetting"),
    ("grouping", "scan-step-grouping"),
    ("folders", "scan-step-folders"),
];

/// What reading a song found.
#[derive(Debug, Clone, Default)]
pub struct Analysis {
    /// The SHA-256 of its bytes, in hex.
    pub id: String,
    /// The title its file name gives.
    pub det_title: Option<String>,
    /// The artist its file name gives, when it is written `Artist - Title`.
    pub det_artist: Option<String>,
    /// Its file name without the extension.
    pub stem: String,
    /// The fixes that apply themselves, as the manifest writes them.
    pub fixes: String,
    /// How long it plays.
    pub duration_ms: u32,
    /// How many notes.
    pub note_count: u32,
    /// How many channels play notes.
    pub channel_count: u32,
    /// How many lines of words.
    pub line_count: u32,
    /// The suggested parts, as the manifest writes them.
    pub parts: String,
    /// How many.
    pub part_count: u32,
    /// Arrangement, channels, selectors, range: 0–2 each.
    pub components: [u8; 4],
    /// What is wrong, without the "not rated" warning: a JSON array.
    pub warnings: String,
    /// How well its words serve singing along, 0–10; it never moves the suitability.
    pub lyrics_suitability: u8,
    /// Its lyrics and sync components, 0–3 each.
    pub lyrics_components: [u8; 2],
    /// What is wrong with the words: a JSON array.
    pub lyrics_warnings: String,
    /// Its words, a line each; `None` without any.
    pub lyrics: Option<String>,
    /// The channel that plays the sung line, 0-based; `None` where detection abstained.
    pub melody_channel: Option<u8>,
    /// How sure detection is of it, 0.0 to 1.0.
    pub melody_confidence: Option<f32>,
    /// Why detection abstained, as KaraokeMachine stores it: `ambiguous`, `no_supporting_evidence`.
    pub melody_abstained: Option<String>,
    /// The signals that found it: a JSON array.
    pub melody_signals: String,
    /// Near-identical songs share it.
    pub fingerprint: Option<String>,
    /// How many chord marks its file carries ([`Song::chord_marks`]).
    pub chord_marks: u32,
    /// How much of the song, in percent, the suggested part naming chords longest names them
    /// (as its piano roll would show them, detected).
    pub chord_coverage: u8,
    /// Where the file carries a chart: how far that part's chords agree with it, in percent
    /// (root and major or minor); `None` without a chart, or with too little to compare.
    pub chord_agreement: Option<u8>,
    /// How far the chords detected over all its parts can be believed, in percent
    /// ([`pm_song::rate_chords`]); `None` when none are.
    pub chord_confidence: Option<u8>,
}

impl Analysis {
    /// The score and the warnings with the curator's rating, when given.
    pub fn scored_with(&self, rating: Option<u8>) -> (i64, String) {
        let components = self.components.map(i64::from);
        (
            rescore(components, rating),
            with_rated_warning(&self.warnings, rating.is_some()),
        )
    }
}

/// Why a file is not a song.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreadable {
    /// `unreadable` (the disk refused), `not_midi`, or `no_notes`.
    pub status: &'static str,
    /// What was wrong.
    pub error: String,
}

/// The message key the Scan page says a failure status with.
pub fn failure_reason(status: &str) -> &'static str {
    match status {
        "unreadable" => "failure-unreadable",
        "not_midi" => "failure-not-midi",
        "no_notes" => "failure-no-notes",
        _ => "failure-other",
    }
}

/// Reads one song from its bytes.
pub fn analyze(bytes: &[u8], file_name: &str) -> Result<Analysis, Unreadable> {
    let id = hex(&Sha256::digest(bytes));
    let mut song = Song::from_bytes(bytes).map_err(|e| Unreadable {
        status: "not_midi",
        error: e.to_string(),
    })?;
    if song.notes.is_empty() {
        return Err(Unreadable {
            status: "no_notes",
            error: "it plays no note".to_owned(),
        });
    }
    let fixes = automatic_fixes(&song);
    song.apply_fixes(&fixes);
    let records = pm_pkg::spec::suggested_parts(&song);
    let parts: Vec<Part> = records.iter().map(Part::from).collect();
    let scored = pm_suitability::assess(&song, &parts, 0, None);
    let warnings: Vec<_> = scored
        .warnings
        .iter()
        .filter(|w| w.code != pm_suitability::WarningCode::NotRated)
        .collect();
    let mut channels = [false; 16];
    for n in &song.notes {
        channels[usize::from(n.channel & 0x0F)] = true;
    }
    let lyrics: Vec<String> = song
        .lyrics
        .iter()
        .map(|line| line.text().trim().to_owned())
        .collect();
    let stem = Path::new(file_name)
        .file_stem()
        .map(|s| s.to_string_lossy().trim().to_owned())
        .unwrap_or_default();
    let (det_artist, det_title) = names_of(&stem);
    let b = scored.breakdown;
    let sung = pm_suitability::assess_lyrics(&song);
    let melody = pm_suitability::detect_melody(&song);
    let found = melody.channel();
    let (chord_coverage, chord_agreement) = chord_stats(&song, &parts);
    Ok(Analysis {
        id,
        det_title,
        det_artist,
        fixes: serde_json::to_string(&fixes.iter().map(pm_pkg::fixes::to_json).collect::<Vec<_>>())
            .expect("json serializes"),
        duration_ms: u32::try_from(song.duration_us / 1000).unwrap_or(u32::MAX),
        note_count: u32::try_from(song.notes.len()).unwrap_or(u32::MAX),
        channel_count: u32::try_from(channels.iter().filter(|c| **c).count()).unwrap_or(0),
        line_count: u32::try_from(lyrics.iter().filter(|l| !l.is_empty()).count()).unwrap_or(0),
        part_count: u32::try_from(records.len()).unwrap_or(0),
        parts: serde_json::to_string(&records).expect("json serializes"),
        components: [b.arrangement, b.channels, b.selectors, b.range],
        warnings: serde_json::to_string(&warnings).expect("json serializes"),
        lyrics_suitability: sung.value,
        lyrics_components: [sung.breakdown.lyrics, sung.breakdown.sync],
        lyrics_warnings: serde_json::to_string(&sung.warnings).expect("json serializes"),
        lyrics: (!lyrics.iter().all(String::is_empty)).then(|| lyrics.join("\n")),
        melody_channel: found.map(|m| m.channel),
        melody_confidence: found.map(|m| m.confidence),
        melody_abstained: match &melody {
            pm_suitability::MelodyOutcome::Abstained { abstained } => {
                serde_json::to_value(abstained)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_owned))
            }
            pm_suitability::MelodyOutcome::Found(_) => None,
        },
        melody_signals: serde_json::to_string(
            &found.map(|m| m.signals.as_slice()).unwrap_or_default(),
        )
        .expect("json serializes"),
        fingerprint: crate::dupes::fingerprint(&song),
        chord_marks: u32::try_from(song.chord_marks.len()).unwrap_or(u32::MAX),
        chord_coverage,
        chord_agreement,
        chord_confidence: pm_song::rate_chords(&song).confidence,
        stem,
    })
}

/// How much of `song` the part of `parts` naming chords longest names, in percent, and how far
/// its chords agree with the song's chart, when it carries one and there is enough to compare.
/// The parts are the suggested ones: a curator's own may name more or less.
pub fn chord_stats(song: &Song, parts: &[Part]) -> (u8, Option<u8>) {
    if song.duration_us == 0 {
        return (0, None);
    }
    let parts = pm_song::Parts::new(song, parts.to_vec());
    let named = |spans: &[pm_song::ChordSpan]| -> u64 {
        spans
            .iter()
            .map(|s| s.end_us.saturating_sub(s.start_us))
            .sum()
    };
    let detected = pm_song::detect_parts(song, &parts);
    let Some(best) = detected.iter().max_by_key(|spans| named(spans)) else {
        return (0, None);
    };
    let coverage = u8::try_from((named(best) * 100 / song.duration_us).min(100)).unwrap_or(100);
    let agreement = pm_song::read_chart(&song.chord_marks)
        .map(|chart| pm_song::agreement(&chart, best, song.duration_us))
        .filter(|a| a.compared_us >= MIN_CHORD_COMPARED_US)
        .and_then(pm_song::Agreement::percent);
    (coverage, agreement)
}

/// The artist and title a file name gives: `Artist - Title` is split, anything else is a title.
pub fn names_of(stem: &str) -> (Option<String>, Option<String>) {
    let clean = |s: &str| {
        let s = s.replace('_', " ");
        let s = s.trim();
        (!s.is_empty()).then(|| s.to_owned())
    };
    match stem.split_once(" - ") {
        Some((artist, title)) if clean(artist).is_some() && clean(title).is_some() => {
            (clean(artist), clean(title))
        }
        _ => (None, None),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Whether `path` is named like a song file.
pub fn is_song(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| SONG_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

/// A running or finished scan, as the Scan page polls it.
#[derive(Debug, Default)]
pub struct Progress {
    /// Which of [`STEPS`] is running (its index), or past the last when finished.
    pub step: AtomicUsize,
    /// Song files found.
    pub found: AtomicUsize,
    /// New or changed files to read.
    pub to_read: AtomicUsize,
    /// Of those, read so far.
    pub read: AtomicUsize,
    /// Of those, how many failed.
    pub failed: AtomicUsize,
    /// Asked to stop.
    pub stop: AtomicBool,
    /// Done, whether it finished, stopped or failed.
    pub finished: AtomicBool,
    /// Why it failed.
    pub error: Mutex<Option<String>>,
    /// When it started, and how long each step took.
    pub timing: Mutex<(Option<Instant>, Vec<std::time::Duration>)>,
}

impl Progress {
    /// Whether it is still going.
    pub fn running(&self) -> bool {
        !self.finished.load(Ordering::Relaxed)
    }

    /// Whether it was asked to stop.
    pub fn stopping(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    fn enter(&self, step: usize) {
        let mut timing = self.timing.lock().expect("timing lock");
        let now = Instant::now();
        let start = *timing.0.get_or_insert(now);
        let so_far: std::time::Duration = timing.1.iter().sum();
        if step > 0 {
            timing
                .1
                .push(now.duration_since(start).saturating_sub(so_far));
        }
        drop(timing);
        self.step.store(step, Ordering::Relaxed);
    }
}

/// Scans the root of `db`'s database: everything new or changed, or every file when `force`.
/// Opens its own connection, so the pages keep reading while it writes.
pub fn run(root: &Path, force: bool, progress: &Arc<Progress>) {
    let result = scan(root, force, progress);
    if let Err(e) = result {
        tracing::error!("scan of {}: {e}", root.display());
        *progress.error.lock().expect("error lock") = Some(e.to_string());
    }
    progress.finished.store(true, Ordering::Relaxed);
}

fn scan(root: &Path, force: bool, progress: &Arc<Progress>) -> Result<(), DbError> {
    let db = Db::open(root, false)?;
    progress.enter(0);
    let mut files = Vec::new();
    walk(root, root, &mut files, &mut HashSet::new(), progress);
    let known = db.known_files()?;
    let seen: HashSet<String> = files.iter().map(|(rel, _)| rel.clone()).collect();
    let changed: Vec<(String, PathBuf, u64, i64)> = files
        .into_iter()
        .filter_map(|(rel, path)| {
            let meta = std::fs::metadata(&path).ok()?;
            let size = meta.len();
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
            let unchanged = known.get(&rel).is_some_and(|k| {
                k.size == size
                    && k.mtime == mtime
                    && k.revision == Some(i64::from(ANALYSIS_REVISION))
            });
            (force || !unchanged).then_some((rel, path, size, mtime))
        })
        .collect();
    progress.to_read.store(changed.len(), Ordering::Relaxed);

    progress.enter(1);
    let wrote = !changed.is_empty();
    read_all(&db, changed, progress)?;
    if progress.stopping() {
        return Ok(());
    }

    progress.enter(2);
    let forgot = db.forget_missing(&seen)? > 0;
    if wrote || forgot || force {
        progress.enter(3);
        db.cluster()?;
        progress.enter(4);
        db.rebuild_folders()?;
    }
    progress.enter(STEPS.len());
    db.set_setting(settings::LAST_SCAN, &crate::timestamp())?;
    Ok(())
}

/// Reads the files on every core and writes each result from this thread.
fn read_all(
    db: &Db,
    files: Vec<(String, PathBuf, u64, i64)>,
    progress: &Arc<Progress>,
) -> Result<(), DbError> {
    let queue = Arc::new(Mutex::new(files.into_iter()));
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get().clamp(1, 8));
    let (tx, rx) = mpsc::sync_channel(64);
    std::thread::scope(|scope| -> Result<(), DbError> {
        for _ in 0..workers {
            let queue = Arc::clone(&queue);
            let tx = tx.clone();
            scope.spawn(move || {
                loop {
                    if progress.stopping() {
                        break;
                    }
                    let next = queue.lock().expect("queue lock").next();
                    let Some((rel, path, size, mtime)) = next else {
                        break;
                    };
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    let result = std::fs::read(&path)
                        .map_err(|e| Unreadable {
                            status: "unreadable",
                            error: e.to_string(),
                        })
                        .and_then(|bytes| analyze(&bytes, &name));
                    if tx.send((rel, size, mtime, result)).is_err() {
                        break;
                    }
                }
            });
        }
        drop(tx);
        for (rel, size, mtime, result) in rx {
            match result {
                Ok(analysis) => db.record_song(&rel, size, mtime, &analysis)?,
                Err(why) => {
                    progress.failed.fetch_add(1, Ordering::Relaxed);
                    db.record_failure(&rel, size, mtime, why.status, &why.error)?;
                }
            }
            progress.read.fetch_add(1, Ordering::Relaxed);
        }
        Ok(())
    })?;
    db.refold()?;
    Ok(())
}

/// Every song file under `dir`, as (path relative to the root with `/`, absolute path). The
/// output folder and hidden folders are passed over, and a folder reached twice (through a link)
/// is read once.
fn walk(
    root: &Path,
    dir: &Path,
    out: &mut Vec<(String, PathBuf)>,
    visited: &mut HashSet<PathBuf>,
    progress: &Progress,
) {
    if progress.stopping() {
        return;
    }
    if let Ok(real) = dir.canonicalize()
        && !visited.insert(real)
    {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if name.starts_with('.') || (dir == root && name == workspace::OUT_DIR) {
                continue;
            }
            walk(root, &path, out, visited, progress);
        } else if is_song(&path)
            && let Ok(rel) = path.strip_prefix(root)
        {
            let rel = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            out.push((rel, path));
            progress.found.fetch_add(1, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_come_from_artist_dash_title() {
        assert_eq!(
            names_of("Queen - Bohemian_Rhapsody"),
            (
                Some("Queen".to_owned()),
                Some("Bohemian Rhapsody".to_owned())
            )
        );
        assert_eq!(names_of("Bohemian Rhapsody"), (None, None));
        assert_eq!(names_of(" - x"), (None, None));
        assert!(is_song(Path::new("a/B.KAR")) && !is_song(Path::new("a.txt")));
    }

    #[test]
    fn something_that_is_not_midi_is_refused() {
        let why = analyze(b"not a midi file", "x.mid").unwrap_err();
        assert_eq!(why.status, "not_midi");
    }
}
