//! Suggests parts for every MIDI/KAR file under a folder and scores them, to check the suggestions
//! and the rubric against a real library.
//!
//! ```text
//! cargo run --release -p pm-suitability --example score_survey -- DIR [LIMIT]
//! ```
//!
//! Prints how many files were read, how many suggestions broke a promise (a note in two parts, a
//! part with no notes), how many panicked, and the spread of scores and warnings, the lyrics
//! suitability's among them; the files of each `no_melody` warning go to standard error.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use pm_song::{Parts, Song, automatic_fixes, suggest_parts};

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(dir) = args.next() else {
        eprintln!("usage: score_survey DIR [LIMIT]");
        std::process::exit(2);
    };
    let limit: usize = args
        .next()
        .and_then(|l| l.parse().ok())
        .unwrap_or(usize::MAX);
    let mut files = Vec::new();
    collect(Path::new(&dir), limit, &mut files);

    let (mut read, mut unreadable, mut broken, mut panicked) = (0usize, 0usize, 0usize, 0usize);
    let mut values = [0usize; 11];
    let mut components: BTreeMap<&str, [usize; 3]> = BTreeMap::new();
    let mut warnings: BTreeMap<String, usize> = BTreeMap::new();
    let mut parts_total = 0usize;
    let mut melody: BTreeMap<String, usize> = BTreeMap::new();
    for path in &files {
        let Ok(mut song) = Song::load(path) else {
            unreadable += 1;
            continue;
        };
        read += 1;
        let outcome = std::panic::catch_unwind(move || {
            let fixes = automatic_fixes(&song);
            song.apply_fixes(&fixes);
            let parts = suggest_parts(&song);
            let sound = promises_kept(&song, &parts);
            (
                parts.len(),
                sound,
                pm_suitability::assess(&song, &parts, 0, None),
                pm_suitability::assess_lyrics(&song),
                pm_suitability::detect_melody(&song),
            )
        });
        let Ok((count, sound, s, sung, found)) = outcome else {
            panicked += 1;
            eprintln!("panic: {}", path.display());
            continue;
        };
        parts_total += count;
        if !sound {
            broken += 1;
            eprintln!("broken suggestion: {}", path.display());
        }
        values[usize::from(s.value.min(10))] += 1;
        let said = match &found {
            pm_suitability::MelodyOutcome::Found(m) => {
                format!("found on channel {}", m.channel + 1)
            }
            pm_suitability::MelodyOutcome::Abstained { abstained } => format!("{abstained:?}"),
        };
        *melody
            .entry(said.split(" on ").next().unwrap_or_default().to_owned())
            .or_default() += 1;
        if said.starts_with("found") {
            *melody.entry(format!("  {said}")).or_default() += 1;
        }
        let b = s.breakdown;
        for (name, v) in [
            ("arrangement", b.arrangement),
            ("channels", b.channels),
            ("selectors", b.selectors),
            ("range", b.range),
        ] {
            components.entry(name).or_default()[usize::from(v.min(2))] += 1;
        }
        for w in &s.warnings {
            *warnings.entry(format!("{:?}", w.code)).or_default() += 1;
        }
        for w in &sung.warnings {
            *warnings.entry(format!("lyrics {:?}", w.code)).or_default() += 1;
            if w.code == pm_suitability::LyricsWarningCode::NoMelody {
                eprintln!("no melody: {}", path.display());
            }
        }
    }

    println!(
        "{} files, {read} read, {unreadable} unreadable",
        files.len()
    );
    println!("{broken} broken suggestions, {panicked} panics");
    if read > 0 {
        println!("{:.1} parts a song", parts_total as f64 / read as f64);
    }
    println!("value: {values:?}");
    for (name, counts) in &components {
        println!("{name}: 0={} 1={} 2={}", counts[0], counts[1], counts[2]);
    }
    for (code, count) in &warnings {
        println!("warning {code}: {count}");
    }
    for (said, count) in &melody {
        println!("melody {said}: {count}");
    }
}

/// Whether no note is in two parts and every part has a note.
fn promises_kept(song: &Song, parts: &[pm_song::Part]) -> bool {
    let shared = song.notes.iter().any(|n| {
        parts
            .iter()
            .filter(|p| {
                p.selectors
                    .iter()
                    .any(|s| s.matches(n.track, n.channel, n.key, n.start_us))
            })
            .count()
            != 1
    });
    let counts = Parts::new(song, parts.to_vec()).note_counts();
    !shared && counts.iter().all(|&c| c > 0)
}

/// Every `.mid`, `.midi` and `.kar` under `dir`, at most `limit`, in name order.
fn collect(dir: &Path, limit: usize, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        if out.len() >= limit {
            return;
        }
        if path.is_dir() {
            collect(&path, limit, out);
        } else if path.extension().is_some_and(|e| {
            let e = e.to_ascii_lowercase();
            e == "mid" || e == "midi" || e == "kar"
        }) {
            out.push(path);
        }
    }
}
