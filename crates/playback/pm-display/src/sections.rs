//! Fitting a column's keys to stretches of a song rather than to the whole of it, for the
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
    /// lowest and highest, and `idle` the keys of a section with no note in view, such as a long
    /// rest or the time after the column's last note. With no notes at all, one section of `whole`.
    pub fn new(
        notes: impl IntoIterator<Item = (u64, u64, u8)>,
        duration_us: u64,
        lookahead_us: u64,
        fit: impl Fn(u8, u8) -> KeyRange,
        (whole, idle): (KeyRange, KeyRange),
    ) -> Self {
        let need = needs(notes, duration_us, lookahead_us);
        if need.iter().all(Option::is_none) {
            return Self {
                starts: vec![0],
                ranges: vec![whole],
            };
        }
        let min_steps = (MIN_SECTION_US / STEP_US) as usize;
        let penalty = (CHANGE_COST_US / STEP_US) as f64;
        let range_of = |keys: Option<(u8, u8)>| keys.map_or(idle, |(lo, hi)| fit(lo, hi));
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
                if keys.is_some() && w >= full {
                    // Every longer section shows every key too: the best start among them at once.
                    // (Not so for one with no notes yet, whose `idle` keys may be wider.)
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

    /// The keys of the section at `now_us`.
    pub fn at(&self, now_us: u64) -> KeyRange {
        let i = self.starts.partition_point(|&start| start <= now_us);
        self.ranges[i.saturating_sub(1)]
    }

    /// The keys shown at `now_us`, gliding from one section's to the next's over [`GLIDE_US`]:
    /// a [`Glide`] whose `progress` is 0 outside a glide. A change that only adds keys glides
    /// in the time before its section starts, and any other after it, so the keys shown always
    /// hold those of the section on either side that the notes in view need.
    pub fn glide_at(&self, now_us: u64) -> Glide {
        let next = self.starts.partition_point(|&start| start <= now_us);
        let gliding = |change: Change| {
            let begin = change.glide_start();
            (begin..begin + GLIDE_US).contains(&now_us).then(|| Glide {
                from: change.from,
                to: change.to,
                progress: ease((now_us - begin) as f32 / GLIDE_US as f32),
            })
        };
        let steady = || Glide {
            from: self.at(now_us),
            to: self.at(now_us),
            progress: 0.0,
        };
        self.change(next)
            .and_then(gliding)
            .or_else(|| self.change(next.wrapping_sub(1)).and_then(gliding))
            .unwrap_or_else(steady)
    }

    /// The first change of keys after `now_us` and no later than `until_us`.
    pub fn change_within(&self, now_us: u64, until_us: u64) -> Option<Change> {
        let next = self.starts.partition_point(|&start| start <= now_us);
        self.change(next).filter(|change| change.at_us <= until_us)
    }

    /// The change into section `i`, the first having none.
    fn change(&self, i: usize) -> Option<Change> {
        (i >= 1 && i < self.ranges.len()).then(|| Change {
            at_us: self.starts[i],
            from: self.ranges[i - 1],
            to: self.ranges[i],
        })
    }

    /// The most white keys of a section lasting into `from_us..=until_us`.
    fn widest_within(&self, from_us: u64, until_us: u64) -> u16 {
        let first = self
            .starts
            .partition_point(|&start| start <= from_us)
            .saturating_sub(1);
        let last = self.starts.partition_point(|&start| start <= until_us);
        self.ranges[first..last.max(first + 1)]
            .iter()
            .map(KeyRange::white_keys)
            .max()
            .unwrap_or(0)
    }

    /// How many sections there are.
    #[cfg(test)]
    fn len(&self) -> usize {
        self.ranges.len()
    }
}

/// The most white keys `columns`, side by side, show together at any moment of the song. As a
/// column's keys change, it counts the wider of its sections on either side for a glide's length
/// around the change, so a glide on one column while another changes counts both ends.
pub fn widest_together(columns: &[Sections]) -> u16 {
    columns
        .iter()
        .flat_map(|column| column.starts.iter().copied())
        .map(|at_us| {
            let (from, until) = (at_us.saturating_sub(GLIDE_US), at_us + GLIDE_US);
            columns
                .iter()
                .map(|column| column.widest_within(from, until))
                .sum::<u16>()
        })
        .max()
        .unwrap_or(0)
}

/// How long the keys take to glide from one section's to the next's, in song time.
pub const GLIDE_US: u64 = 700_000;

/// Where the keys change from one section's to the next's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Change {
    /// When the next section starts, in microseconds.
    pub at_us: u64,
    /// The keys before.
    pub from: KeyRange,
    /// The keys after.
    pub to: KeyRange,
}

impl Change {
    /// Whether the change only adds keys.
    pub fn widens(&self) -> bool {
        self.to.first <= self.from.first && self.to.last >= self.from.last
    }

    /// When the keys start to glide: [`GLIDE_US`] before the section when the change only adds
    /// keys, so they are there as its notes arrive; at its start otherwise, once the notes
    /// needing the keys it drops are past.
    fn glide_start(&self) -> u64 {
        if self.widens() {
            self.at_us.saturating_sub(GLIDE_US)
        } else {
            self.at_us
        }
    }
}

/// The keys shown at a moment: `progress` of the way, eased, from `from` to `to`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glide {
    /// The keys gliding from.
    pub from: KeyRange,
    /// The keys gliding to.
    pub to: KeyRange,
    /// How far along, 0 to 1.
    pub progress: f32,
}

/// Smoothstep: slow at either end of a glide, so it starts and settles gently.
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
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
            (KeyRange::around(60, 60), KeyRange::around(60, 60)),
        )
    }

    #[test]
    fn a_long_rest_and_the_time_after_the_last_note_get_the_idle_keys() {
        // Four octaves for a minute, a minute's rest, four octaves again, then a minute of nothing.
        let idle = KeyRange::fitting(60, 72);
        let notes: Vec<_> = run(0, 60, 36)
            .chain(run(0, 60, 83))
            .chain(run(120, 180, 36))
            .chain(run(120, 180, 83))
            .collect();
        let whole = KeyRange::fitting(36, 83);
        let sections = Sections::new(notes, 240 * S, AHEAD, KeyRange::fitting, (whole, idle));
        assert_eq!(sections.at(30 * S), whole);
        assert_eq!(sections.at(90 * S), idle, "{sections:?}");
        assert_eq!(sections.at(150 * S), whole);
        assert_eq!(sections.at(210 * S), idle, "{sections:?}");
        // A short rest is not worth two changes.
        let notes: Vec<_> = run(0, 60, 36)
            .chain(run(0, 60, 83))
            .chain(run(65, 120, 36))
            .chain(run(65, 120, 83))
            .collect();
        let sections = Sections::new(notes, 120 * S, AHEAD, KeyRange::fitting, (whole, idle));
        assert_eq!(sections.len(), 1, "{sections:?}");
    }

    #[test]
    fn columns_together_count_the_widest_moment_not_each_columns_widest() {
        // One column wide first and narrow after, the other the other way round.
        let early: Vec<_> = run(0, 60, 36)
            .chain(run(0, 60, 83))
            .chain(run(60, 180, 60))
            .collect();
        let late: Vec<_> = run(0, 120, 60)
            .chain(run(120, 180, 36))
            .chain(run(120, 180, 83))
            .collect();
        let columns = [sections(early, 180), sections(late, 180)];
        let widest = |s: &Sections| s.ranges.iter().map(KeyRange::white_keys).max().unwrap_or(0);
        let together = widest_together(&columns);
        assert!(
            together < widest(&columns[0]) + widest(&columns[1]),
            "{together} {columns:?}"
        );
        assert!(together >= widest(&columns[0]).max(widest(&columns[1])));
        // A column alone: its widest section.
        assert_eq!(widest_together(&columns[..1]), widest(&columns[0]));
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
    fn the_keys_glide_before_a_change_that_adds_keys_and_after_one_that_drops_them() {
        // Four octaves for the whole song, two more up high in the middle minute.
        let notes: Vec<_> = run(0, 180, 36)
            .chain(run(0, 180, 72))
            .chain(run(60, 120, 96))
            .collect();
        let sections = sections(notes, 180);
        let first = sections.change_within(0, 180 * S).expect("a change");
        assert!(first.widens(), "{first:?}");
        let before = first.at_us - GLIDE_US;
        assert_eq!(sections.glide_at(before - 1).progress, 0.0);
        let mid = sections.glide_at(before + GLIDE_US / 2);
        assert_eq!((mid.from, mid.to), (first.from, first.to));
        assert!((mid.progress - 0.5).abs() < 1e-3, "{mid:?}");
        let settled = sections.glide_at(first.at_us);
        assert_eq!((settled.to, settled.progress), (first.to, 0.0));

        let second = sections
            .change_within(first.at_us, 180 * S)
            .expect("a second change");
        assert!(!second.widens(), "{second:?}");
        assert_eq!(sections.glide_at(second.at_us - 1).progress, 0.0);
        let after = sections.glide_at(second.at_us + GLIDE_US / 4);
        assert_eq!((after.from, after.to), (second.from, second.to));
        assert!(after.progress > 0.0 && after.progress < 0.5, "{after:?}");
    }

    #[test]
    fn a_change_is_seen_only_within_the_time_asked() {
        let notes: Vec<_> = run(0, 60, 60).chain(run(60, 120, 96)).collect();
        let sections = sections(notes, 120);
        let change = sections.change_within(0, 120 * S).expect("a change");
        assert_eq!(sections.change_within(0, change.at_us - 1), None);
        assert_eq!(
            sections.change_within(change.at_us - 1, change.at_us),
            Some(change)
        );
        if let Some(later) = sections.change_within(change.at_us, 120 * S) {
            assert!(later.at_us > change.at_us, "{later:?}");
        }
    }

    #[test]
    fn with_no_notes_there_is_one_section_of_the_whole_keys() {
        let sections = sections(Vec::new(), 60);
        assert_eq!(sections.len(), 1);
        assert_eq!(sections.at(0), KeyRange::around(60, 60));
    }
}
