//! Measures the key estimate ([`pm_song::estimate_key`]) against the key signatures MIDI and KAR
//! files write: how many files write one, and where one is written, how often the estimate from
//! the song's melodic notes agrees with it, exactly (key and mode), by signature (the same sharps
//! or flats, so a minor key and its relative major agree), or a fifth away.
//!
//! The files are sampled evenly over the whole folder (every n-th of those found), so a corpus
//! sorted into folders is not read one folder deep. A written C major is counted apart too,
//! since many sequencers write it whatever the key.
//!
//! ```text
//! cargo run --release -p pm-song --example keys -- <folder> [sample]
//! ```

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use pm_song::{KeySignature, Song, estimate_key};

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, out);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "mid" | "midi" | "kar"))
        {
            out.push(path);
        }
    }
}

/// How the estimate compares with what a file writes.
#[derive(Default)]
struct Tally {
    files: usize,
    exact: usize,
    signature: usize,
    fifth_away: usize,
    none: usize,
}

impl Tally {
    fn add(&mut self, written: KeySignature, estimated: Option<KeySignature>) {
        self.files += 1;
        let Some(e) = estimated else {
            self.none += 1;
            return;
        };
        if e.fifths == written.fifths {
            self.signature += 1;
            if e.minor == written.minor {
                self.exact += 1;
            }
        } else if matches!(
            (i32::from(e.fifths) - i32::from(written.fifths)).rem_euclid(12),
            1 | 11
        ) {
            self.fifth_away += 1;
        }
    }

    fn print(&self, what: &str) {
        let share = |n: usize| 100.0 * n as f64 / self.files.max(1) as f64;
        println!(
            "{what}: {} files; exact {:.1}%, same signature {:.1}%, a fifth away {:.1}%, \
             no estimate {}",
            self.files,
            share(self.exact),
            share(self.signature),
            share(self.fifth_away),
            self.none
        );
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(root) = args.next() else {
        eprintln!("usage: keys <folder> [sample]");
        std::process::exit(2);
    };
    let sample: usize = args.next().and_then(|l| l.parse().ok()).unwrap_or(3000);

    let mut found = Vec::new();
    walk(Path::new(&root), &mut found);
    found.sort();
    let step = (found.len() / sample.max(1)).max(1);
    let files: Vec<&PathBuf> = found.iter().step_by(step).take(sample).collect();

    let (mut read, mut written, mut changing) = (0usize, 0usize, 0usize);
    let (mut all, mut not_c, mut minor) = (Tally::default(), Tally::default(), Tally::default());
    let mut written_keys: BTreeMap<(i8, bool), usize> = BTreeMap::new();
    for path in files.iter().copied() {
        let Ok(song) = std::fs::read(path)
            .map_err(pm_song::SongError::from)
            .and_then(|bytes| Song::from_bytes(&bytes))
        else {
            continue;
        };
        read += 1;
        let Some(key) = song.key_at(0) else {
            continue;
        };
        written += 1;
        let distinct =
            |a: &KeySignature, b: &KeySignature| (a.fifths, a.minor) != (b.fifths, b.minor);
        if song
            .tempo_map
            .key_signatures
            .windows(2)
            .any(|w| distinct(&w[0], &w[1]))
        {
            changing += 1;
        }
        *written_keys.entry((key.fifths, key.minor)).or_default() += 1;
        let estimated = estimate_key(
            song.notes
                .iter()
                .filter(|n| !n.drums)
                .map(|n| (n.key, n.end_us.saturating_sub(n.start_us))),
        );
        all.add(key, estimated);
        if key.fifths != 0 || key.minor {
            not_c.add(key, estimated);
        }
        if key.minor {
            minor.add(key, estimated);
        }
    }
    println!(
        "{} files found, {} sampled, {read} read; {written} write a key signature ({:.1}%), \
         {changing} of them change key",
        found.len(),
        files.len(),
        100.0 * written as f64 / read.max(1) as f64
    );
    all.print("all written");
    not_c.print("written other than C major");
    minor.print("written minor");
    let mut common: Vec<_> = written_keys.into_iter().collect();
    common.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
    let shown: Vec<String> = common
        .iter()
        .take(8)
        .map(|((fifths, minor), n)| format!("{fifths:+}{} {n}", if *minor { "m" } else { "" }))
        .collect();
    println!("most written: {}", shown.join(", "));
}
