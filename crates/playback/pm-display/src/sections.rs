//! Fitting a piano roll's keys to stretches of a song rather than to the whole of it, for the
//! auto-fit switch: the song is split into sections of at least [`MIN_SECTION_US`], each showing
//! only the keys its notes need, chosen to show as few keys over the song as can be had without
//! changing more often than that. A section's keys hold every note that falls into view while it
//! lasts, so no note falls outside the keyboard.
//!
//! The `roll_fit` example of `pm-song` compared this with other ways (a new range as soon as the
//! notes allow one, or a minimum time between changes) over thousands of songs; these numbers are
//! what it settled on.

use crate::keyboard::KeyRange;

/// The time step sections are cut on.
const STEP_US: u64 = 500_000;
/// The shortest section, but for the last.
pub const MIN_SECTION_US: u64 = 15_000_000;
/// What a change costs, as one white key more shown for this long: keeps a section that would
/// save a key or two for a short while from splitting the song.
const CHANGE_COST_US: u64 = 30_000_000;

/// A song's keys, section by section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sections {
    /// Where each section starts, in microseconds; the first at 0.
    starts: Vec<u64>,
    /// Each section's keys.
    ranges: Vec<KeyRange>,
}

impl Sections {
    /// The sections of a song `duration_us` long whose notes, `(start_us, end_us, key)`, fall
    /// `lookahead_us` into view before they start, with `fit` making a section's keys from its
    /// lowest and highest. With no notes, one section of `fit` over nothing: `whole`.
    pub fn new(
        notes: impl IntoIterator<Item = (u64, u64, u8)>,
        duration_us: u64,
        lookahead_us: u64,
        fit: impl Fn(u8, u8) -> KeyRange,
        whole: KeyRange,
    ) -> Self {
        let need = needs(notes, duration_us, lookahead_us);
        let min_steps = (MIN_SECTION_US / STEP_US) as usize;
        let penalty = (CHANGE_COST_US / STEP_US) as f64;
        let range_of = |keys: Option<(u8, u8)>| keys.map_or(whole, |(lo, hi)| fit(lo, hi));
        let all = need.iter().fold(None, |acc, n| union(acc, *n));
        let full = f64::from(range_of(all).white_keys());
        let n = need.len();
        // best[j]: the least cost of steps 0..j, the last section starting at from[j].
        let mut best = vec![f64::INFINITY; n + 1];
        let mut from = vec![0usize; n + 1];
        // low[k]: the least of best[i] + penalty - full * i over 1 <= i <= k, and that i.
        let mut low = vec![(f64::INFINITY, 0usize); n + 1];
        best[0] = 0.0;
        for j in 1..=n {
            let mut keys = None;
            let mut i = j;
            while i > 0 {
                i -= 1;
                keys = union(keys, need[i]);
                let w = f64::from(range_of(keys).white_keys());
                let short = j - i < min_steps && i > 0 && j < n;
                if !short {
                    let cost = best[i] + w * (j - i) as f64 + if i > 0 { penalty } else { 0.0 };
                    if cost < best[j] {
                        (best[j], from[j]) = (cost, i);
                    }
                }
                if w >= full {
                    // Every longer section shows every key too: the best start among them at once.
                    let last = if j < n {
                        i.min(j.saturating_sub(min_steps))
                    } else {
                        i
                    };
                    if last >= 1 {
                        let (c, k) = low[last];
                        if c + full * (j as f64) < best[j] {
                            (best[j], from[j]) = (c + full * j as f64, k);
                        }
                    }
                    if full * (j as f64) < best[j] {
                        (best[j], from[j]) = (full * j as f64, 0);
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
        let mut cuts = Vec::new();
        let mut j = n;
        while j > 0 {
            let i = from[j];
            let keys = need[i..j].iter().fold(None, |acc, n| union(acc, *n));
            cuts.push((i as u64 * STEP_US, range_of(keys)));
            j = i;
        }
        cuts.reverse();
        let mut sections = Self {
            starts: Vec::new(),
            ranges: Vec::new(),
        };
        for (start, range) in cuts {
            if sections.ranges.last() != Some(&range) {
                sections.starts.push(start);
                sections.ranges.push(range);
            }
        }
        if sections.ranges.is_empty() {
            sections.starts.push(0);
            sections.ranges.push(range_of(None));
        }
        sections
    }

    /// The keys shown at `now_us`.
    pub fn at(&self, now_us: u64) -> KeyRange {
        let i = self.starts.partition_point(|&start| start <= now_us);
        self.ranges[i.saturating_sub(1)]
    }

    /// How many sections there are.
    #[cfg(test)]
    fn len(&self) -> usize {
        self.ranges.len()
    }
}

/// The lowest and highest key each step must show: of every note in view at some moment of it,
/// from `lookahead_us` before it starts to its end.
fn needs(
    notes: impl IntoIterator<Item = (u64, u64, u8)>,
    duration_us: u64,
    lookahead_us: u64,
) -> Vec<Option<(u8, u8)>> {
    let steps = (duration_us / STEP_US + 1) as usize;
    let mut need = vec![None; steps];
    for (start, end, key) in notes {
        let from = ((start.saturating_sub(lookahead_us) / STEP_US) as usize).min(steps - 1);
        let to = ((end / STEP_US) as usize).clamp(from, steps - 1);
        for slot in &mut need[from..=to] {
            *slot = union(*slot, Some((key, key)));
        }
    }
    need
}

fn union(a: Option<(u8, u8)>, b: Option<(u8, u8)>) -> Option<(u8, u8)> {
    match (a, b) {
        (Some((l, h)), Some((l2, h2))) => Some((l.min(l2), h.max(h2))),
        (a, None) => a,
        (None, b) => b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: u64 = 1_000_000;
    const AHEAD: u64 = 3 * S;

    /// A note every second from `from_s` to `to_s`, on `key`.
    fn run(from_s: u64, to_s: u64, key: u8) -> impl Iterator<Item = (u64, u64, u8)> {
        (from_s..to_s).map(move |t| (t * S, t * S + S / 2, key))
    }

    fn sections(notes: Vec<(u64, u64, u8)>, duration_s: u64) -> Sections {
        Sections::new(
            notes,
            duration_s * S,
            AHEAD,
            KeyRange::around,
            KeyRange::around(60, 60),
        )
    }

    #[test]
    fn a_long_stretch_high_up_gets_its_own_keys() {
        // A minute in the middle octave, a minute three octaves higher, a minute back.
        let notes: Vec<_> = run(0, 60, 60)
            .chain(run(60, 120, 96))
            .chain(run(120, 180, 60))
            .collect();
        let sections = sections(notes, 180);
        // Each move passes through a section wide enough for both, while both are in view.
        assert_eq!(sections.len(), 5, "{sections:?}");
        assert!(sections.at(60 * S).contains(60) && sections.at(60 * S).contains(96));
        assert_eq!(sections.at(30 * S), KeyRange::around(60, 60));
        assert_eq!(sections.at(90 * S), KeyRange::around(96, 96));
        assert_eq!(sections.at(150 * S), KeyRange::around(60, 60));
    }

    #[test]
    fn a_short_excursion_widens_the_keys_rather_than_changing_twice() {
        // Four seconds up high in the middle of three minutes.
        let notes: Vec<_> = run(0, 90, 60)
            .chain(run(90, 94, 96))
            .chain(run(94, 180, 60))
            .collect();
        let sections = sections(notes, 180);
        let starts = &sections.starts;
        for pair in starts.windows(2) {
            assert!(pair[1] - pair[0] >= MIN_SECTION_US, "{starts:?}");
        }
        // The excursion is shown whenever it is in view.
        for t in 87..94 {
            assert!(sections.at(t * S).contains(96), "at {t}s");
        }
    }

    #[test]
    fn every_note_is_inside_the_keys_while_it_is_in_view() {
        let notes: Vec<_> = (0..400u64)
            .map(|i| {
                // Twenty seconds low, twenty high, and a note now and then far from either.
                let key = match i {
                    _ if i % 97 == 0 => 30,
                    _ if i % 80 < 40 => 40 + (i % 7) as u8,
                    _ => 80 + (i % 5) as u8,
                };
                (i * S / 2, i * S / 2 + S / 4, key)
            })
            .collect();
        let sections = sections(notes.clone(), 200);
        for &(start, end, key) in &notes {
            let mut t = start.saturating_sub(AHEAD);
            while t <= end {
                assert!(sections.at(t).contains(key), "key {key} at {t}");
                t += STEP_US / 5;
            }
        }
    }

    #[test]
    fn with_no_notes_there_is_one_section_of_the_whole_keys() {
        let sections = sections(Vec::new(), 60);
        assert_eq!(sections.len(), 1);
        assert_eq!(sections.at(0), KeyRange::around(60, 60));
    }
}
