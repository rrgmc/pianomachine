//! Reads every MIDI and KAR file under a folder and reports what failed and why, and how many
//! have lyrics and chord marks. `SURVEY_LIST` lists every failure; `SURVEY_LYRICS` lists every
//! file with lyrics, its line count and first line, and every file with chord marks and its first
//! eight. `SURVEY_ENCODINGS` counts the encodings lyrics are decoded in
//! and lists every file not in UTF-8 (which plain ASCII also is), with its first line of lyrics
//! past ASCII, so that two runs can be compared.
//!
//! ```text
//! cargo run --release -p pm-song --example survey -- <folder> [limit]
//! ```

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use pm_song::{LyricsHints, Song, SongError};

fn walk(dir: &Path, out: &mut Vec<PathBuf>, limit: usize) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= limit {
            return;
        }
        let path = entry.path();
        if path.is_dir() {
            walk(&path, out, limit);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "mid" | "midi" | "kar"))
        {
            out.push(path);
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(root) = args.next() else {
        eprintln!("usage: survey <folder> [limit]");
        std::process::exit(2);
    };
    let limit = args
        .next()
        .and_then(|l| l.parse().ok())
        .unwrap_or(usize::MAX);

    let mut files = Vec::new();
    walk(Path::new(&root), &mut files, limit);
    let started = Instant::now();
    let (mut ok, mut notes, mut longest) = (0usize, 0usize, (0u64, PathBuf::new()));
    let (mut with_lyrics, mut lyric_lines) = (0usize, 0usize);
    let (mut with_chords, mut chord_marks) = (0usize, 0usize);
    let list_lyrics = std::env::var_os("SURVEY_LYRICS").is_some();
    let list_encodings = std::env::var_os("SURVEY_ENCODINGS").is_some();
    let mut encodings: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut failures: BTreeMap<String, (usize, PathBuf)> = BTreeMap::new();
    for path in &files {
        let read = std::fs::read(path).map_err(SongError::from);
        match read.and_then(|bytes| Ok((Song::from_bytes(&bytes)?, bytes))) {
            Ok((song, bytes)) => {
                ok += 1;
                if list_encodings
                    && let Ok(encoding) = Song::lyrics_encoding(&bytes, LyricsHints::default())
                {
                    *encodings.entry(encoding).or_default() += 1;
                    if encoding != "UTF-8" {
                        let sample = song
                            .lyrics
                            .iter()
                            .map(|line| line.text())
                            .find(|text| !text.is_ascii())
                            .unwrap_or_default();
                        println!("encoding: {encoding}\t{}\t{sample}", path.display());
                    }
                }
                notes += song.notes.len();
                if !song.lyrics.is_empty() {
                    with_lyrics += 1;
                    lyric_lines += song.lyrics.len();
                    if list_lyrics {
                        println!(
                            "lyrics: {} lines, {:?}: {}",
                            song.lyrics.len(),
                            song.lyrics[0].text(),
                            path.display()
                        );
                    }
                }
                if !song.chord_marks.is_empty() {
                    with_chords += 1;
                    chord_marks += song.chord_marks.len();
                    if list_lyrics {
                        let first: Vec<&str> = song
                            .chord_marks
                            .iter()
                            .take(8)
                            .map(|m| m.symbol.as_str())
                            .collect();
                        println!(
                            "chords: {} marks, {first:?}: {}",
                            song.chord_marks.len(),
                            path.display()
                        );
                    }
                }
                if song.duration_us > longest.0 {
                    longest = (song.duration_us, path.clone());
                }
            }
            Err(e) => {
                let kind = match &e {
                    SongError::Io(_) => "io".to_string(),
                    SongError::NoNotes => "no notes".to_string(),
                    SongError::Parse(p) => format!("parse: {p}"),
                };
                if std::env::var_os("SURVEY_LIST").is_some() {
                    println!("{kind}: {}", path.display());
                }
                let entry = failures.entry(kind).or_insert((0, path.clone()));
                entry.0 += 1;
            }
        }
    }
    let elapsed = started.elapsed();
    println!(
        "{} files, {ok} read ({notes} notes) in {:.1}s",
        files.len(),
        elapsed.as_secs_f64()
    );
    println!("{with_lyrics} with lyrics ({lyric_lines} lines)");
    println!("{with_chords} with chord marks ({chord_marks} marks)");
    println!(
        "longest: {}s {}",
        longest.0 / 1_000_000,
        longest.1.display()
    );
    for (encoding, count) in encodings {
        println!("{count:6}  {encoding}");
    }
    for (kind, (count, example)) in failures {
        println!("{count:6}  {kind}  e.g. {}", example.display());
    }
}
