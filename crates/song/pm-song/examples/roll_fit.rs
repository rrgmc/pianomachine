//! Compares ways of resizing the piano roll's keys as a song plays, over every MIDI and KAR file
//! under a folder: how much larger the keys get than with one range for the whole song, and how
//! often the range changes. The roll shows the notes from now to [`LOOKAHEAD_US`] ahead, so a
//! range must hold every one of them; ranges are whole octaves, at least three, as the app's.
//!
//! Each song is tried twice: every melodic note (watching), and each melodic channel with enough
//! notes on its own (one player playing one part).
//!
//! ```text
//! cargo run --release -p pm-song --example roll_fit -- <folder> [limit]
//! ```

use std::path::{Path, PathBuf};

use pm_song::{DRUM_CHANNEL, Song};

/// How far ahead the roll shows notes, as `pm-display`'s screen.
const LOOKAHEAD_US: u64 = 3_000_000;
/// The time step of the simulation.
const STEP_US: u64 = 500_000;
/// Fewest notes a channel needs to be tried as a part of its own.
const PART_NOTES: usize = 100;
/// Fewest keys a range shows, as `KeyRange::around`.
const MIN_KEYS: u8 = 36;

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

/// Whole octaves around `lo..=hi`, at least three, ending on a C: `KeyRange::around`.
fn around(lo: u8, hi: u8) -> (u8, u8) {
    let mut first = lo - lo % 12;
    let mut last = (hi - hi % 12).saturating_add(11).min(127);
    while last - first + 1 < MIN_KEYS {
        if first >= 12 && (first + last) / 2 > 60 {
            first -= 12;
        } else if last <= 127 - 12 {
            last += 12;
        } else {
            first = first.saturating_sub(12);
        }
    }
    if last < 127 {
        last += 1;
    }
    (first, last)
}

fn whites((first, last): (u8, u8)) -> f64 {
    f64::from(WHITES_BELOW[usize::from(last) + 1] - WHITES_BELOW[usize::from(first)])
}

/// How many white keys lie below each key.
const WHITES_BELOW: [u8; 129] = {
    let mut t = [0u8; 129];
    let mut k = 0;
    while k < 128 {
        let black = matches!(k % 12, 1 | 3 | 6 | 8 | 10);
        t[k + 1] = t[k] + if black { 0 } else { 1 };
        k += 1;
    }
    t
};

fn union(a: Option<(u8, u8)>, b: Option<(u8, u8)>) -> Option<(u8, u8)> {
    match (a, b) {
        (Some((l, h)), Some((l2, h2))) => Some((l.min(l2), h.max(h2))),
        (a, None) => a,
        (None, b) => b,
    }
}

fn covers(range: (u8, u8), need: Option<(u8, u8)>) -> bool {
    need.is_none_or(|(lo, hi)| range.0 <= lo && hi <= range.1)
}

/// The keys each step must show: the notes sounding or starting within the lookahead, clipped to
/// `shown` (the stray-free range the static roll shows, as the app does).
fn needs(notes: &[(u64, u64, u8)], duration_us: u64, shown: (u8, u8)) -> Vec<Option<(u8, u8)>> {
    let steps = (duration_us / STEP_US + 1) as usize;
    let mut need = vec![None; steps];
    for &(start, end, key) in notes {
        if key < shown.0 || key > shown.1 {
            continue;
        }
        let from = (start.saturating_sub(LOOKAHEAD_US) / STEP_US) as usize;
        let to = ((end / STEP_US) as usize).min(steps - 1);
        for slot in &mut need[from.min(steps - 1)..=to] {
            *slot = union(*slot, Some((key, key)));
        }
    }
    need
}

/// A note: start, end and key.
type Span = (u64, u64, u8);

/// A strategy's run over one song: the range at each step.
type Run = Vec<(u8, u8)>;

/// A new range for every change of what the lookahead needs.
fn instant(need: &[Option<(u8, u8)>], start: (u8, u8)) -> Run {
    let mut range = start;
    need.iter()
        .map(|n| {
            if let Some((lo, hi)) = *n {
                range = around(lo, hi);
            }
            range
        })
        .collect()
}

/// Grows at once when a note would fall outside (to what the next `hold` needs), shrinks only to
/// what the next `hold` needs, only `hold` after the last change and only when that makes the
/// keys at least `min_gain` times as wide.
fn hold(need: &[Option<(u8, u8)>], start: (u8, u8), hold_steps: usize, min_gain: f64) -> Run {
    let mut range = start;
    let mut last_change: Option<usize> = None;
    let ahead = |i: usize| {
        need[i..(i + hold_steps).min(need.len())]
            .iter()
            .fold(None, |acc, n| union(acc, *n))
    };
    let mut out = Vec::with_capacity(need.len());
    for (i, &now) in need.iter().enumerate() {
        if !covers(range, now) {
            let (lo, hi) = ahead(i).unwrap();
            range = around(lo, hi);
            last_change = Some(i);
        } else if last_change.is_none_or(|c| i - c >= hold_steps)
            && let Some((lo, hi)) = ahead(i)
        {
            let narrower = around(lo, hi);
            if whites(narrower) * min_gain <= whites(range) && whites(narrower) < whites(range) {
                range = narrower;
                last_change = Some(i);
            }
        }
        out.push(range);
    }
    out
}

/// Splits the song into stretches of at least `min_steps`, each with the range its notes need,
/// minimizing the white keys shown over time plus `penalty` (white-key steps) for each change.
fn segments(need: &[Option<(u8, u8)>], start: (u8, u8), min_steps: usize, penalty: f64) -> Run {
    let n = need.len();
    let full = whites(start);
    // best[j]: the cost of steps 0..j; from[j]: where the last stretch starts.
    let mut best = vec![f64::INFINITY; n + 1];
    let mut from = vec![0usize; n + 1];
    // low[k]: the least of best[i] + penalty - full * i over 1 <= i <= k, and where.
    let mut low = vec![(f64::INFINITY, 0usize); n + 1];
    best[0] = 0.0;
    for j in 1..=n {
        let mut keys = None;
        let mut i = j;
        while i > 0 {
            i -= 1;
            keys = union(keys, need[i]);
            let range = keys.map_or(start, |(lo, hi)| around(lo, hi));
            let w = whites(range);
            let len = j - i;
            if !(len < min_steps && i > 0 && j < n) {
                let cost = best[i] + w * len as f64 + if i > 0 { penalty } else { 0.0 };
                if cost < best[j] {
                    best[j] = cost;
                    from[j] = i;
                }
            }
            if w >= full {
                // Every longer stretch shows the whole range too: take the best start at once.
                let last = if j < n {
                    i.min(j.saturating_sub(min_steps))
                } else {
                    i
                };
                if last >= 1 {
                    let (c, k) = low[last];
                    if c + full * (j as f64) < best[j] {
                        best[j] = c + full * (j as f64);
                        from[j] = k;
                    }
                }
                if full * (j as f64) < best[j] {
                    best[j] = full * (j as f64);
                    from[j] = 0;
                }
                break;
            }
        }
        let here = best[j] + penalty - full * j as f64;
        low[j] = if here < low[j - 1].0 {
            (here, j)
        } else {
            low[j - 1]
        };
    }
    let mut out = vec![start; n];
    let mut j = n;
    while j > 0 {
        let i = from[j];
        let keys = need[i..j].iter().fold(None, |acc, n| union(acc, *n));
        let range = keys.map_or(start, |(lo, hi)| around(lo, hi));
        out[i..j].fill(range);
        j = i;
    }
    out
}

#[derive(Default, Clone)]
struct Tally {
    runs: usize,
    /// Sum over runs of the average key width against the static roll's.
    zoom: f64,
    /// Sum over runs of the changes per minute.
    per_minute: f64,
    /// Runs with any change, and the sum of their shortest gap between changes, in seconds.
    changing: usize,
    shortest_gap: f64,
    /// Runs whose gaps between changes are all at least 10 s.
    calm: usize,
    /// Runs that get at least 25% larger keys.
    worth: usize,
}

impl Tally {
    fn add(&mut self, run: &Run, fixed: (u8, u8)) {
        let zoom = run.iter().map(|r| whites(fixed) / whites(*r)).sum::<f64>() / run.len() as f64;
        let changes: Vec<usize> = (1..run.len()).filter(|&i| run[i] != run[i - 1]).collect();
        let minutes = run.len() as f64 * STEP_US as f64 / 60e6;
        self.runs += 1;
        self.zoom += zoom;
        self.per_minute += changes.len() as f64 / minutes;
        let gap = changes
            .windows(2)
            .map(|w| w[1] - w[0])
            .min()
            .map(|s| s as f64 * STEP_US as f64 / 1e6);
        if !changes.is_empty() {
            self.changing += 1;
            self.shortest_gap += gap.unwrap_or(run.len() as f64 * STEP_US as f64 / 1e6);
        }
        if gap.is_none_or(|g| g >= 10.0) {
            self.calm += 1;
        }
        if zoom >= 1.25 {
            self.worth += 1;
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(root) = args.next() else {
        eprintln!("usage: roll_fit <folder> [limit]");
        std::process::exit(2);
    };
    let limit = args
        .next()
        .and_then(|l| l.parse().ok())
        .unwrap_or(usize::MAX);
    let mut files = Vec::new();
    walk(Path::new(&root), &mut files, limit);

    let s = |secs: u64| (secs * 1_000_000 / STEP_US) as usize;
    let names = [
        "static, whole song (today)",
        "static, these notes only",
        "instant",
        "hold 4s",
        "hold 8s",
        "hold 15s",
        "hold 15s, shrink by 30%+",
        "hold 30s, shrink by 30%+",
        "segments min 8s, cost 1 key x 4s",
        "segments min 8s, cost 1 key x 15s",
        "segments min 15s, cost 1 key x 15s",
        "segments min 15s, cost 1 key x 30s",
        "segments min 30s, cost 1 key x 30s",
    ];
    let mut tallies = [
        vec![Tally::default(); names.len()],
        vec![Tally::default(); names.len()],
    ];
    let mut read = 0;
    for path in &files {
        let Ok(song) = std::fs::read(path)
            .map_err(drop)
            .and_then(|b| Song::from_bytes(&b).map_err(drop))
        else {
            continue;
        };
        read += 1;
        let melodic: Vec<_> = song
            .notes
            .iter()
            .filter(|n| n.channel != DRUM_CHANNEL)
            .collect();
        let mut scenarios: Vec<(usize, Vec<Span>)> = vec![(
            0,
            melodic
                .iter()
                .map(|n| (n.start_us, n.end_us, n.key))
                .collect(),
        )];
        for channel in 0..16u8 {
            let notes: Vec<_> = melodic
                .iter()
                .filter(|n| n.channel == channel)
                .map(|n| (n.start_us, n.end_us, n.key))
                .collect();
            if notes.len() >= PART_NOTES {
                scenarios.push((1, notes));
            }
        }
        for (kind, notes) in scenarios {
            let Some(own) = stray_free(&notes) else {
                continue;
            };
            let Some(shown) = song.shown_key_range() else {
                continue;
            };
            // What the app shows today: the whole song's range, whatever is played.
            let fixed = around(shown.0, shown.1);
            let own = around(own.0, own.1);
            let need = needs(&notes, song.duration_us, own);
            if need.len() < s(30) {
                continue;
            }
            let runs: [Run; 13] = [
                vec![fixed; need.len()],
                vec![own; need.len()],
                instant(&need, own),
                hold(&need, own, s(4), 1.0),
                hold(&need, own, s(8), 1.0),
                hold(&need, own, s(15), 1.0),
                hold(&need, own, s(15), 1.3),
                hold(&need, own, s(30), 1.3),
                segments(&need, own, s(8), s(4) as f64),
                segments(&need, own, s(8), s(15) as f64),
                segments(&need, own, s(15), s(15) as f64),
                segments(&need, own, s(15), s(30) as f64),
                segments(&need, own, s(30), s(30) as f64),
            ];
            for (tally, run) in tallies[kind].iter_mut().zip(&runs) {
                tally.add(run, fixed);
            }
        }
    }
    println!("{} files, {read} read", files.len());
    for (kind, title) in ["every melodic note", "one channel at a time"]
        .iter()
        .enumerate()
    {
        let t = &tallies[kind];
        println!("\n{title}: {} runs", t[0].runs);
        println!(
            "{:<36} {:>8} {:>9} {:>11} {:>8} {:>8}",
            "strategy", "key size", "changes/m", "short gap s", "calm %", "+25% %"
        );
        for (name, t) in names.iter().zip(t) {
            let runs = t.runs.max(1) as f64;
            println!(
                "{:<36} {:>7.2}x {:>9.2} {:>11.1} {:>8.0} {:>8.0}",
                name,
                t.zoom / runs,
                t.per_minute / runs,
                t.shortest_gap / t.changing.max(1) as f64,
                100.0 * t.calm as f64 / runs,
                100.0 * t.worth as f64 / runs,
            );
        }
    }
}

/// `Song::shown_key_range` over these notes only.
fn stray_free(notes: &[(u64, u64, u8)]) -> Option<(u8, u8)> {
    let song = Song {
        notes: notes
            .iter()
            .map(|&(start_us, end_us, key)| pm_song::Note {
                start_us,
                end_us,
                key,
                velocity: 100,
                channel: 0,
                track: 0,
            })
            .collect(),
        ..Song::default()
    };
    song.shown_key_range()
}
