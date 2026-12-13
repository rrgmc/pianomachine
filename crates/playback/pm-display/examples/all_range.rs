//! Measures what the compact layout's All parts needs over a folder of MIDI and KAR files: one lane
//! of every pitched part with auto-fit's keys, on a phone.
//!
//! - **The range**: the white keys of each auto-fit section ([`Sections`], as the screen fits a
//!   lane alone), weighted by how long each lasts, and the widest section of each song; and so how
//!   wide a white key is across a lane [`PORTRAIT_PT`] wide.
//! - **The density**: how tall the pitched notes are, in points, falling over [`FALL_PT`] with each
//!   lookahead tried, and how many notes are in view at once at the song's busiest.
//!
//! The files are sampled evenly over the whole folder (every n-th of those found), so a corpus
//! sorted by name is not read from its first letters only.
//!
//! ```text
//! cargo run --release -p pm-display --example all_range -- <folder> [sample] [found-limit]
//! ```

use std::path::{Path, PathBuf};

use pm_display::KeyRange;
use pm_display::sections::Sections;
use pm_song::Song;

/// An iPhone 15's width in portrait, in points: the lane's width there.
const PORTRAIT_PT: f64 = 393.0;
/// The narrowest white key the screen does not warn about, in points (`NARROW_WHITE`).
const NARROW_PT: f64 = 12.0;
/// The falling area tried, in points: about what a phone in landscape leaves.
const FALL_PT: f64 = 200.0;
/// The lookaheads tried, in microseconds: the screen's 3 s, and shorter.
const LOOKAHEADS: [u64; 3] = [3_000_000, 2_000_000, 1_500_000];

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

/// The value at `share` (0 to 1) of `values`, sorted in place.
fn percentile(values: &mut [f64], share: f64) -> f64 {
    if values.is_empty() {
        return f64::NAN;
    }
    values.sort_by(f64::total_cmp);
    let i = ((values.len() - 1) as f64 * share).round() as usize;
    values[i]
}

/// The 10th, 50th, 90th and 99th percentiles of `values`, as a line.
fn spread(values: &mut [f64]) -> String {
    format!(
        "p10 {:.1}  p50 {:.1}  p90 {:.1}  p99 {:.1}",
        percentile(values, 0.1),
        percentile(values, 0.5),
        percentile(values, 0.9),
        percentile(values, 0.99),
    )
}

/// One song's measures, at one lookahead.
#[derive(Default, Clone)]
struct Fit {
    /// White keys of the whole song's range (auto-fit off).
    whole: f64,
    /// White keys over the song, each section weighted by its length.
    mean: f64,
    /// White keys of the widest section.
    widest: f64,
    /// The share of the song's time whose white keys are narrower than [`NARROW_PT`] in portrait.
    narrow_share: f64,
}

fn fit(notes: &[(u64, u64, u8)], duration_us: u64, whole: KeyRange, lookahead_us: u64) -> Fit {
    let sections = Sections::new(
        notes.iter().copied(),
        duration_us,
        lookahead_us,
        KeyRange::around,
        (whole, whole),
    );
    let spans: Vec<(u64, KeyRange)> = sections.spans().collect();
    let mut weighted = 0.0;
    let mut narrow = 0.0;
    let mut widest = 0.0f64;
    for (i, (start, range)) in spans.iter().enumerate() {
        let end = spans.get(i + 1).map_or(duration_us, |(s, _)| *s);
        let length = end.saturating_sub(*start) as f64;
        let whites = f64::from(range.white_keys());
        weighted += whites * length;
        widest = widest.max(whites);
        if PORTRAIT_PT / whites < NARROW_PT {
            narrow += length;
        }
    }
    let total = duration_us.max(1) as f64;
    Fit {
        whole: f64::from(whole.white_keys()),
        mean: weighted / total,
        widest,
        narrow_share: narrow / total,
    }
}

/// The most notes starting in any window `window_us` long, sliding by a tenth of it.
fn busiest(notes: &[(u64, u64, u8)], window_us: u64) -> usize {
    let mut most = 0;
    let mut j = 0;
    for i in 0..notes.len() {
        while j < notes.len() && notes[j].0 < notes[i].0 + window_us {
            j += 1;
        }
        most = most.max(j - i);
    }
    most
}

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(root) = args.next() else {
        eprintln!("usage: all_range <folder> [sample] [found-limit]");
        std::process::exit(2);
    };
    let sample: usize = args.next().and_then(|l| l.parse().ok()).unwrap_or(3000);
    let found_limit: usize = args
        .next()
        .and_then(|l| l.parse().ok())
        .unwrap_or(usize::MAX);
    let mut files = Vec::new();
    walk(Path::new(&root), &mut files, found_limit);
    let step = (files.len() / sample.max(1)).max(1);
    let chosen: Vec<&PathBuf> = files.iter().step_by(step).take(sample).collect();
    eprintln!(
        "{} files found, {} sampled (every {step})",
        files.len(),
        chosen.len()
    );

    let mut fits: Vec<Vec<Fit>> = vec![Vec::new(); LOOKAHEADS.len()];
    let mut durations: Vec<f64> = Vec::new();
    let mut busiest_in_view: Vec<Vec<f64>> = vec![Vec::new(); LOOKAHEADS.len()];
    let mut read = 0usize;
    for path in chosen {
        let Ok(song) = std::fs::read(path)
            .map_err(drop)
            .and_then(|b| Song::from_bytes(&b).map_err(drop))
        else {
            continue;
        };
        let Some((lo, hi)) = song.shown_key_range() else {
            continue;
        };
        if song.duration_us < 10_000_000 {
            continue;
        }
        read += 1;
        // Every pitched note the lane shows: the drums are pads, and a stray key is left out.
        let notes: Vec<(u64, u64, u8)> = song
            .notes
            .iter()
            .filter(|n| !n.drums && (lo..=hi).contains(&n.key))
            .map(|n| (n.start_us, n.end_us, n.key))
            .collect();
        let whole = KeyRange::around(lo, hi);
        for (i, &lookahead) in LOOKAHEADS.iter().enumerate() {
            fits[i].push(fit(&notes, song.duration_us, whole, lookahead));
            busiest_in_view[i].push(busiest(&notes, lookahead) as f64);
        }
        // A sample of each song's note lengths, so a long song does not outweigh the rest.
        let every = (notes.len() / 200).max(1);
        durations.extend(
            notes
                .iter()
                .step_by(every)
                .map(|(s, e, _)| e.saturating_sub(*s) as f64),
        );
    }
    println!("{read} songs read (pitched notes, at least 10 s)");
    println!();
    println!("## White keys of the one lane (auto-fit, alone)");
    let mut whole: Vec<f64> = fits[0].iter().map(|f| f.whole).collect();
    println!("whole song, auto-fit off:      {}", spread(&mut whole));
    for (i, &lookahead) in LOOKAHEADS.iter().enumerate() {
        let secs = lookahead as f64 / 1e6;
        let mut mean: Vec<f64> = fits[i].iter().map(|f| f.mean).collect();
        let mut widest: Vec<f64> = fits[i].iter().map(|f| f.widest).collect();
        println!("lookahead {secs} s, time-weighted: {}", spread(&mut mean));
        println!(
            "lookahead {secs} s, widest section: {}",
            spread(&mut widest)
        );
        let narrow: f64 = fits[i].iter().map(|f| f.narrow_share).sum::<f64>() / read.max(1) as f64;
        let ever = fits[i].iter().filter(|f| f.narrow_share > 0.0).count();
        let mostly = fits[i].iter().filter(|f| f.narrow_share > 0.5).count();
        println!(
            "  portrait {PORTRAIT_PT} pt: a white key under {NARROW_PT} pt for {:.1}% of the time; in {:.1}% of songs at some point, over half the song in {:.1}%",
            narrow * 100.0,
            ever as f64 * 100.0 / read.max(1) as f64,
            mostly as f64 * 100.0 / read.max(1) as f64,
        );
    }
    let mut white_pt: Vec<f64> = fits[0].iter().map(|f| PORTRAIT_PT / f.mean).collect();
    println!(
        "white key in portrait, time-weighted keys at 3 s: {} pt",
        spread(&mut white_pt)
    );
    let mut white_pt: Vec<f64> = fits[0].iter().map(|f| PORTRAIT_PT / f.widest).collect();
    println!(
        "white key in portrait, widest section at 3 s:     {} pt",
        spread(&mut white_pt)
    );
    println!();
    println!("## Density: pitched notes falling over {FALL_PT} pt");
    let mut lengths_ms: Vec<f64> = durations.iter().map(|d| d / 1000.0).collect();
    println!("note length, ms:               {}", spread(&mut lengths_ms));
    for (i, &lookahead) in LOOKAHEADS.iter().enumerate() {
        let secs = lookahead as f64 / 1e6;
        let mut tall: Vec<f64> = durations
            .iter()
            .map(|d| d / lookahead as f64 * FALL_PT)
            .collect();
        let short = tall.iter().filter(|h| **h < 6.0).count() as f64 * 100.0 / tall.len() as f64;
        println!(
            "lookahead {secs} s: note height, pt: {}  ({short:.0}% under 6 pt)",
            spread(&mut tall)
        );
        println!(
            "lookahead {secs} s: notes in view at the busiest moment: {}",
            spread(&mut busiest_in_view[i])
        );
    }
}
