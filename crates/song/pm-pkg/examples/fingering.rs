//! Prototype ways of choosing a string and a fret for each note of a guitar or bass part, measured
//! side by side: the research behind `docs/research/fingering.md`.
//!
//! Each argument is a `.pmpkg` package, or a folder of MIDI and KAR files. The parts read are those
//! of a guitar's or a bass's General MIDI program with [`PART_NOTES`] notes or more. The notes of a
//! part that start together are a [`Group`], and a [`Method`] gives each of them a place on the neck.
//!
//! It prints, in this order:
//!
//! 1. Shapes every guitarist knows, as each method holds them.
//! 2. Guitars written with a channel for each string, which would hold the real answer.
//! 3. What the hand has to do for each method's frets ([`judge`]), for the guitars and the basses.
//! 4. How often each method finds the strings of a chord that can be held in one way only, when it
//!    is given part of that chord ([`hide`]), with 95% intervals drawn over the songs.
//!
//! A package is read whole. Of a folder, every file is searched for such guitars, identical files
//! once, and each one found is listed; the rest is measured on `FINGERING_SAMPLE` of its files
//! (3,000 by default), spread evenly over it, as the parts are all held in memory.
//!
//! ```text
//! cargo run --release -p pm-pkg --example fingering -- <package or folder>...
//! ```

use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use pm_pkg::{LoadedSong, Package};
use pm_song::{Note, Parts, Song};

/// The fewest notes a part is measured with.
const PART_NOTES: usize = 20;
/// Notes that start within this long of the first are struck together, in microseconds.
const TOGETHER_US: u64 = 35_000;
/// A note that sounds this far into the next group keeps its string, in seconds.
const RINGS: f64 = 0.08;
/// The fewest chords held one way only that a part needs for the hidden chords.
const HIDDEN_CHORDS: usize = 8;
/// How many of a folder's files are measured, when `FINGERING_SAMPLE` does not say.
const SAMPLE: usize = 3_000;
/// The most states kept for a group: the cheapest.
const STATES: usize = 160;
/// The most ways of holding one set of notes looked at.
const WAYS: usize = 4_000;
/// The highest place the hand is looked for at, above every fret.
const HIGHEST_HAND: usize = 24;

/// An instrument's open strings, low to high, and its frets.
struct Tuning {
    open: &'static [i32],
    frets: i32,
}

const GUITAR: Tuning = Tuning {
    open: &[40, 45, 50, 55, 59, 64],
    frets: 20,
};
const BASS: Tuning = Tuning {
    open: &[28, 33, 38, 43],
    frets: 20,
};
const BASS_FIVE: Tuning = Tuning {
    open: &[23, 28, 33, 38, 43],
    frets: 20,
};

/// Notes struck together.
#[derive(Clone)]
struct Group {
    /// When, in seconds.
    at: f64,
    /// Their keys, low to high, each once.
    keys: Vec<i32>,
    /// When each ends, in seconds.
    ends: Vec<f64>,
}

/// Each key's string and fret, `None` for one left out.
type Held = Vec<Option<(usize, i32)>>;

/// A part of a song, by its notes.
struct Part {
    package: usize,
    song: u32,
    bass: bool,
    groups: Vec<Group>,
    /// Its lowest key but for the lowest hundredth of its notes, which can be strays.
    low: i32,
}

impl Part {
    fn tuning(&self) -> &'static Tuning {
        match (self.bass, self.low < BASS.open[0]) {
            (false, _) => &GUITAR,
            (true, false) => &BASS,
            (true, true) => &BASS_FIVE,
        }
    }
}

// -- Holding notes --------------------------------------------------------------------------------

/// The lowest and highest fret pressed; `None` when every string is open.
fn span(held: &Held) -> Option<(i32, i32)> {
    let frets = || held.iter().flatten().map(|p| p.1).filter(|&f| f > 0);
    Some((frets().min()?, frets().max()?))
}

/// The fingers it takes, or `None` where a hand cannot hold it: past five frets or four fingers.
/// One finger may lie across the lowest fret, when no open string is under it.
fn fingers(held: &Held) -> Option<usize> {
    let Some((low, high)) = span(held) else {
        return Some(0);
    };
    if high - low > 4 {
        return None;
    }
    let places = || held.iter().flatten();
    let pressed = places().filter(|p| p.1 > 0).count();
    let lowest: Vec<usize> = places().filter(|p| p.1 == low).map(|p| p.0).collect();
    let (from, to) = (lowest.iter().min()?, lowest.iter().max()?);
    let open_under = places().any(|p| p.1 == 0 && p.0 > *from && p.0 < *to);
    let needed = if open_under {
        pressed
    } else {
        pressed - lowest.len() + 1
    };
    (needed <= 4).then_some(needed)
}

/// The strings left silent between two that sound.
fn skipped(held: &Held) -> usize {
    let strings = || held.iter().flatten().map(|p| p.0);
    match (strings().min(), strings().max()) {
        (Some(low), Some(high)) => high - low + 1 - strings().count(),
        _ => 0,
    }
}

/// Places `keys` from the first one not in `held` on, every way, into `out`. `any` allows what a
/// hand cannot hold.
fn place(keys: &[i32], tuning: &Tuning, any: bool, held: &mut Held, out: &mut Vec<Held>) {
    if out.len() >= WAYS {
        return;
    }
    let Some(key) = keys.get(held.len()) else {
        if any || fingers(held).is_some() {
            out.push(held.clone());
        }
        return;
    };
    for (string, open) in tuning.open.iter().enumerate() {
        let fret = key - open;
        let taken = held.iter().flatten().any(|p| p.0 == string);
        if taken || !(0..=tuning.frets).contains(&fret) {
            continue;
        }
        held.push(Some((string, fret)));
        if any || span(held).is_none_or(|(low, high)| high - low <= 4) {
            place(keys, tuning, any, held, out);
        }
        held.pop();
    }
}

/// Every way to hold `keys` that leaves out as few of them as can be.
fn ways(keys: &[i32], tuning: &Tuning, any: bool) -> Vec<Held> {
    // More keys than this at once are no guitar's, and every choice of them is tried.
    let keys = &keys[..keys.len().min(14)];
    for left_out in 0..=keys.len() {
        let mut out = Vec::new();
        for choice in 0u32..1 << keys.len() {
            if choice.count_ones() as usize != left_out {
                continue;
            }
            let out_of_it = |i: usize| choice >> i & 1 == 1;
            let kept: Vec<i32> = (0..keys.len())
                .filter(|&i| !out_of_it(i))
                .map(|i| keys[i])
                .collect();
            if kept.len() > tuning.open.len() {
                break;
            }
            let mut found = Vec::new();
            place(&kept, tuning, any, &mut Vec::new(), &mut found);
            out.extend(found.into_iter().map(|held| {
                let mut held = held.into_iter();
                (0..keys.len())
                    .map(|i| if out_of_it(i) { None } else { held.next()? })
                    .collect::<Held>()
            }));
        }
        if !out.is_empty() {
            return out;
        }
    }
    vec![vec![None; keys.len()]]
}

// -- The methods ----------------------------------------------------------------------------------

/// A way of choosing the frets of a whole part.
#[derive(Clone, Copy, PartialEq)]
enum Method {
    /// The lowest frets, each group alone.
    Lowest,
    /// The costs `docs/research/muskey.md` lists, against a running place of the hand.
    Running,
    /// The costs here, each group settled before the next is seen.
    Step,
    /// The costs here, over the whole part at once.
    Ahead,
}

impl Method {
    const ALL: [Method; 4] = [Method::Lowest, Method::Running, Method::Step, Method::Ahead];

    fn name(self) -> &'static str {
        match self {
            Method::Lowest => "lowest frets",
            Method::Running => "running hand",
            Method::Step => "our costs, by step",
            Method::Ahead => "our costs, ahead",
        }
    }

    fn hold(self, groups: &[Group], tuning: &Tuning) -> Vec<Held> {
        match self {
            Method::Lowest => groups.iter().map(|g| lowest(g, tuning)).collect(),
            Method::Running => running(groups, tuning),
            Method::Step => path(groups, tuning, false),
            Method::Ahead => path(groups, tuning, true),
        }
    }
}

fn lowest(group: &Group, tuning: &Tuning) -> Held {
    let frets = |h: &Held| h.iter().flatten().map(|p| p.1).sum::<i32>();
    (ways(&group.keys, tuning, true).into_iter())
        .min_by_key(frets)
        .unwrap_or_default()
}

fn running(groups: &[Group], tuning: &Tuning) -> Vec<Held> {
    let mut hand = 0.0;
    let middle = |held: &Held| {
        let pressed = || held.iter().flatten().map(|p| p.1).filter(|&f| f > 0);
        let count = pressed().count();
        (count > 0).then(|| f64::from(pressed().sum::<i32>()) / count as f64)
    };
    let hold = |group: &Group| {
        let cost = |held: &Held| match (middle(held), span(held)) {
            (Some(middle), Some((low, high))) => {
                (middle - hand).abs() + 4.0 * f64::from((high - low - 3).max(0)) + 0.08 * middle
            }
            _ => 0.0,
        };
        let held = (ways(&group.keys, tuning, true).into_iter())
            .min_by(|a, b| cost(a).total_cmp(&cost(b)))
            .unwrap_or_default();
        if let Some(middle) = middle(&held) {
            hand += 0.4 * (middle - hand);
        }
        held
    };
    groups.iter().map(hold).collect()
}

/// What [`path`] weighs, in frets of movement.
mod cost {
    /// A fret that the hand moves, and more of it the less time there is.
    pub const MOVE: f64 = 1.0;
    /// A fret that the hand is up the neck.
    pub const HEIGHT: f64 = 0.1;
    /// A chord past the four frets that a hand covers.
    pub const STRETCH: f64 = 1.5;
    /// A finger.
    pub const FINGER: f64 = 0.2;
    /// An open string while the hand is past the fourth fret.
    pub const OPEN_HIGH: f64 = 0.5;
    /// A string taken from a note still sounding.
    pub const RING: f64 = 3.0;
    /// A silent string between two that sound.
    pub const SKIP: f64 = 1.0;
}

/// A group held one way, with the first finger at one fret.
struct State {
    way: usize,
    hand: i32,
    cost: f64,
}

/// The places of the hand that reach `held`, its first finger on a fret and four frets covered.
fn hands(held: &Held, highest: i32) -> (i32, i32) {
    match span(held) {
        Some((low, high)) if high - low <= 3 => ((high - 3).max(1), low),
        Some((low, _)) => (low, low),
        None => (1, highest),
    }
}

fn states(ways: &[Held], tuning: &Tuning) -> Vec<State> {
    let mut out = Vec::new();
    for (way, held) in ways.iter().enumerate() {
        let open = held.iter().flatten().filter(|p| p.1 == 0).count() as f64;
        let wide = span(held).is_some_and(|(low, high)| high - low > 3);
        let base = cost::FINGER * fingers(held).unwrap_or(0) as f64
            + cost::SKIP * skipped(held) as f64
            + if wide { cost::STRETCH } else { 0.0 };
        let (from, to) = hands(held, tuning.frets - 3);
        out.extend((from..=to).map(|hand| State {
            way,
            hand,
            cost: base
                + cost::HEIGHT * f64::from(hand - 1)
                + if hand > 4 {
                    cost::OPEN_HIGH * open
                } else {
                    0.0
                },
        }));
    }
    if out.len() > STATES {
        out.sort_by(|a, b| a.cost.total_cmp(&b.cost));
        out.truncate(STATES);
    }
    out
}

/// How many notes of `a` lose their string to a note of `b` while they still sound.
fn clashes(a: &Group, held_a: &Held, b: &Group, held_b: &Held) -> usize {
    let lost = |i: usize, string: usize| {
        a.ends[i] - b.at > RINGS
            && (held_b.iter().zip(&b.keys))
                .any(|(p, key)| p.is_some_and(|p| p.0 == string) && *key != a.keys[i])
    };
    (held_a.iter().enumerate())
        .filter(|(i, p)| p.is_some_and(|p| lost(*i, p.0)))
        .count()
}

/// The cheapest way through the part (Viterbi), or with `ahead` unset the cheapest next step each
/// time.
fn path(groups: &[Group], tuning: &Tuning, ahead: bool) -> Vec<Held> {
    let ways: Vec<Vec<Held>> = (groups.iter())
        .map(|g| ways(&g.keys, tuning, false))
        .collect();
    let states: Vec<Vec<State>> = ways.iter().map(|w| states(w, tuning)).collect();
    let cheapest = |costs: &[f64]| {
        (0..costs.len())
            .min_by(|&a, &b| costs[a].total_cmp(&costs[b]))
            .unwrap_or(0)
    };
    let mut costs: Vec<f64> = match states.first() {
        Some(first) => first.iter().map(|s| s.cost).collect(),
        None => return Vec::new(),
    };
    let mut from: Vec<Vec<usize>> = vec![Vec::new()];
    for i in 1..groups.len() {
        if !ahead {
            let best = cheapest(&costs);
            for (k, cost) in costs.iter_mut().enumerate() {
                *cost = if k == best { 0.0 } else { f64::INFINITY };
            }
        }
        let (a, b) = (&groups[i - 1], &groups[i]);
        let apart = (b.at - a.at).max(0.02);
        let hurry = if apart > 1.5 {
            0.5
        } else {
            1.0 + (0.15 / apart).min(3.0)
        };
        let (next, back) = (states[i].iter())
            .map(|to| {
                let (mut best, mut best_from) = (f64::INFINITY, 0);
                for (k, state) in states[i - 1].iter().enumerate() {
                    if costs[k] >= best {
                        continue;
                    }
                    let moved = f64::from((state.hand - to.hand).abs());
                    let (held, held_next) = (&ways[i - 1][state.way], &ways[i][to.way]);
                    let cost = costs[k]
                        + cost::MOVE * moved * hurry
                        + cost::RING * clashes(a, held, b, held_next) as f64;
                    if cost < best {
                        (best, best_from) = (cost, k);
                    }
                }
                (best + to.cost, best_from)
            })
            .unzip();
        costs = next;
        from.push(back);
    }
    let mut at = cheapest(&costs);
    let mut out = Vec::with_capacity(groups.len());
    for i in (0..groups.len()).rev() {
        out.push(ways[i][states[i][at].way].clone());
        if i > 0 {
            at = from[i][at];
        }
    }
    out.reverse();
    out
}

// -- What the hand has to do ----------------------------------------------------------------------

/// What a method's frets ask of the player, as counts to be added over parts.
#[derive(Default)]
struct Asked {
    notes: f64,
    groups: f64,
    minutes: f64,
    left_out: f64,
    /// Frets the hand travels.
    travel: f64,
    /// Moves of three frets or more in under a fifth of a second.
    rushed: f64,
    /// Groups no hand can hold.
    unholdable: f64,
    /// Notes cut off by a note on their string.
    clashes: f64,
    open: f64,
    /// Notes past the twelfth fret.
    high: f64,
}

impl Asked {
    fn add(&mut self, o: &Asked) {
        self.notes += o.notes;
        self.groups += o.groups;
        self.minutes += o.minutes;
        self.left_out += o.left_out;
        self.travel += o.travel;
        self.rushed += o.rushed;
        self.unholdable += o.unholdable;
        self.clashes += o.clashes;
        self.open += o.open;
        self.high += o.high;
    }
}

/// Measures frets, whatever chose them, by the least a hand that covers four frets has to travel.
fn judge(groups: &[Group], held: &[Held]) -> Asked {
    let mut asked = Asked::default();
    let mut costs = vec![0; HIGHEST_HAND];
    let mut from: Vec<Vec<usize>> = Vec::new();
    for h in held {
        let (low, high) = hands(h, HIGHEST_HAND as i32 - 1);
        let (next, back) = (0..HIGHEST_HAND)
            .map(|to| {
                if !(low..=high).contains(&(to as i32)) {
                    return (usize::MAX / 2, 0);
                }
                let cost = |from: usize| costs[from] + from.abs_diff(to);
                let best = (1..HIGHEST_HAND).min_by_key(|&f| cost(f)).unwrap_or(1);
                (cost(best), best)
            })
            .unzip();
        costs = next;
        from.push(back);
    }
    let mut hand = (1..HIGHEST_HAND).min_by_key(|&h| costs[h]).unwrap_or(1);
    for i in (0..groups.len()).rev() {
        asked.groups += 1.0;
        asked.notes += held[i].len() as f64;
        asked.left_out += held[i].iter().filter(|p| p.is_none()).count() as f64;
        asked.open += held[i].iter().flatten().filter(|p| p.1 == 0).count() as f64;
        asked.high += held[i].iter().flatten().filter(|p| p.1 > 12).count() as f64;
        asked.unholdable += f64::from(u8::from(fingers(&held[i]).is_none()));
        if i == 0 {
            break;
        }
        let apart = groups[i].at - groups[i - 1].at;
        // A rest is not playing time.
        asked.minutes += apart.min(2.0) / 60.0;
        asked.clashes += clashes(&groups[i - 1], &held[i - 1], &groups[i], &held[i]) as f64;
        let before = from[i][hand];
        let moved = before.abs_diff(hand);
        asked.travel += moved as f64;
        asked.rushed += f64::from(u8::from(moved >= 3 && apart < 0.2));
        hand = before;
    }
    asked
}

// -- Hidden chords --------------------------------------------------------------------------------

/// How a chord is hidden.
#[derive(Clone, Copy)]
enum Hiding {
    /// Three neighbors of its notes, struck together.
    Three,
    /// Its notes one at a time, each cut short.
    Picked,
    /// Its notes one at a time, all ringing to the next group.
    Ringing,
}

const HIDINGS: [Hiding; 3] = [Hiding::Three, Hiding::Picked, Hiding::Ringing];

/// A part with its chords hidden, and the string of each note that was given: its group, its place
/// in the group and its string.
struct Hidden {
    groups: Vec<Group>,
    strings: Vec<(usize, usize, usize)>,
}

/// The chords of five or six notes that can be held whole in one way only, by group.
fn one_way(part: &Part) -> Vec<Option<Held>> {
    (part.groups.iter())
        .map(|g| {
            if !(5..=6).contains(&g.keys.len()) {
                return None;
            }
            let mut ways = ways(&g.keys, &GUITAR, false);
            let held = ways.pop()?;
            (ways.is_empty() && held.iter().all(Option::is_some)).then_some(held)
        })
        .collect()
}

fn hide(part: &Part, chords: &[Option<Held>], hiding: Hiding) -> Hidden {
    let mut out = Hidden {
        groups: Vec::new(),
        strings: Vec::new(),
    };
    for (i, (group, chord)) in part.groups.iter().zip(chords).enumerate() {
        let Some(chord) = chord else {
            out.groups.push(group.clone());
            continue;
        };
        let strings: Vec<usize> = chord.iter().flatten().map(|p| p.0).collect();
        let count = group.keys.len();
        if let Hiding::Three = hiding {
            // Which three changes from chord to chord, the same way each run.
            let from = (i * 7 + part.song as usize) % (count - 2);
            for (place, string) in strings[from..from + 3].iter().enumerate() {
                out.strings.push((out.groups.len(), place, *string));
            }
            out.groups.push(Group {
                at: group.at,
                keys: group.keys[from..from + 3].to_vec(),
                ends: group.ends[from..from + 3].to_vec(),
            });
            continue;
        }
        let next = (part.groups.get(i + 1)).map_or(group.at + 1.0, |g| g.at.min(group.at + 2.0));
        let each = (next - group.at) / count as f64;
        for (k, string) in strings.iter().enumerate() {
            let at = group.at + each * k as f64;
            out.strings.push((out.groups.len(), 0, *string));
            out.groups.push(Group {
                at,
                keys: vec![group.keys[k]],
                ends: vec![match hiding {
                    Hiding::Ringing => next,
                    _ => at + 0.9 * each,
                }],
            });
        }
    }
    out
}

/// The share of the hidden chords' notes that `method` puts on the right string, in percent.
fn found(hidden: &Hidden, method: Method) -> f64 {
    let held = method.hold(&hidden.groups, &GUITAR);
    let right = (hidden.strings.iter())
        .filter(|(group, place, string)| held[*group][*place].is_some_and(|p| p.0 == *string))
        .count();
    100.0 * right as f64 / hidden.strings.len() as f64
}

/// A part's score by method, for each way of hiding.
type Scores = [[f64; 3]; 4];

/// The mean score over the parts of `songs`.
fn mean(songs: &[&Vec<Scores>], method: usize, hiding: usize) -> f64 {
    let scores = || {
        songs
            .iter()
            .flat_map(|s| s.iter().map(|p| p[method][hiding]))
    };
    scores().sum::<f64>() / scores().count() as f64
}

fn print_hidden(guitars: &[&Part]) {
    let scored = each(guitars, |part| {
        let chords = one_way(part);
        let count = chords.iter().flatten().count();
        let scores = (count >= HIDDEN_CHORDS).then(|| {
            let hidden = HIDINGS.map(|h| hide(part, &chords, h));
            Method::ALL.map(|m| [0, 1, 2].map(|h| found(&hidden[h], m)))
        });
        (count, scores)
    });
    let chords: usize = scored.iter().map(|s| s.0).sum();
    let mut songs: BTreeMap<(usize, u32), Vec<Scores>> = BTreeMap::new();
    for (part, (_, scores)) in guitars.iter().zip(scored) {
        if let Some(scores) = scores {
            songs
                .entry((part.package, part.song))
                .or_default()
                .push(scores);
        }
    }
    let songs: Vec<&Vec<Scores>> = songs.values().collect();
    println!(
        "\nhidden chords: {chords} held one way only; {} parts of {} songs with {HIDDEN_CHORDS} or more",
        songs.iter().map(|s| s.len()).sum::<usize>(),
        songs.len()
    );
    if songs.is_empty() {
        return;
    }
    println!("{:<20} three notes     picked   ringing", "right string, %");
    for (m, method) in Method::ALL.iter().enumerate() {
        let [three, picked, ringing] = [0, 1, 2].map(|h| mean(&songs, m, h));
        println!(
            "{:<20} {three:>11.1} {picked:>10.1} {ringing:>9.1}",
            method.name()
        );
    }
    // Songs drawn again, whole, as the parts of one song are alike.
    let mut random = 12_345u64;
    let mut draw = |below: usize| {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        random as usize % below
    };
    let draws: Vec<Vec<&Vec<Scores>>> = (0..2_000)
        .map(|_| songs.iter().map(|_| songs[draw(songs.len())]).collect())
        .collect();
    println!("the lead of looking ahead, with its 95% interval");
    for (m, method) in Method::ALL.iter().enumerate().take(3) {
        print!("{:<20}", method.name());
        for h in 0..3 {
            let lead = |songs: &[&Vec<Scores>]| mean(songs, 3, h) - mean(songs, m, h);
            let mut leads: Vec<f64> = draws.iter().map(|d| lead(d)).collect();
            leads.sort_by(f64::total_cmp);
            print!(
                "  {:+.1} [{:+.1}, {:+.1}]",
                lead(&songs),
                leads[50],
                leads[1_949]
            );
        }
        println!();
    }
}

// -- The songs ------------------------------------------------------------------------------------

/// Runs `work` on every item, eight at once, and gives the results in order.
fn each<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::with_capacity(items.len()));
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                while let Some((i, item)) = {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    items.get(i).map(|item| (i, item))
                } {
                    let result = work(item);
                    done.lock().expect("no panic").push((i, result));
                }
            });
        }
    });
    let mut done = done.into_inner().expect("no panic");
    done.sort_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

fn group(notes: &[Note]) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    let mut first = 0;
    for note in notes {
        let (key, end) = (i32::from(note.key), note.end_us as f64 / 1e6);
        match out.last_mut() {
            Some(group) if note.start_us < first + TOGETHER_US => {
                match group.keys.binary_search(&key) {
                    Ok(i) => group.ends[i] = group.ends[i].max(end),
                    Err(i) => {
                        group.keys.insert(i, key);
                        group.ends.insert(i, end);
                    }
                }
            }
            _ => {
                first = note.start_us;
                out.push(Group {
                    at: first as f64 / 1e6,
                    keys: vec![key],
                    ends: vec![end],
                });
            }
        }
    }
    out
}

/// The guitar and bass parts of a song.
fn parts(package: usize, number: u32, loaded: &LoadedSong) -> Vec<Part> {
    let mut out = Vec::new();
    for (i, part) in loaded.parts.parts.iter().enumerate() {
        let Some(program @ 24..40) = part.program else {
            continue;
        };
        let notes: Vec<Note> = (loaded.song.notes.iter().zip(&loaded.parts.note_part))
            .filter(|(note, part)| usize::from(**part) == i && !note.drums)
            .map(|(note, _)| *note)
            .collect();
        if notes.len() < PART_NOTES {
            continue;
        }
        let mut keys: Vec<u8> = notes.iter().map(|n| n.key).collect();
        keys.sort_unstable();
        out.push(Part {
            package,
            song: number,
            bass: program >= 32,
            groups: group(&notes),
            low: i32::from(keys[keys.len() / 100]),
        });
    }
    out
}

/// Whether a guitar of the song looks written with a channel for each string: four channels or more
/// of one guitar program, each with one note at a time and within one string's reach.
fn string_channels(song: &Song) -> bool {
    let mut programs = [0u8; 16];
    let mut events = song.events.iter().peekable();
    let mut by_channel: BTreeMap<(u8, u8), Vec<&Note>> = BTreeMap::new();
    for note in song.notes.iter().filter(|n| !n.drums) {
        while let Some(event) = events.next_if(|e| e.time_us <= note.start_us) {
            if event.command == 0xC0 {
                programs[usize::from(event.channel)] = event.data1;
            }
        }
        let program = programs[usize::from(note.channel)];
        if (24..32).contains(&program) {
            by_channel
                .entry((program, note.channel))
                .or_default()
                .push(note);
        }
    }
    let mut strings: HashMap<u8, Vec<usize>> = HashMap::new();
    for ((program, _), notes) in by_channel {
        let together = (notes.windows(2))
            .filter(|w| w[1].start_us < w[0].start_us + 15_000)
            .count();
        let low = notes.iter().map(|n| i32::from(n.key)).min().unwrap_or(0);
        let high = notes.iter().map(|n| i32::from(n.key)).max().unwrap_or(0);
        if notes.len() < 8 || together * 100 > notes.len() * 3 {
            continue;
        }
        // The string it would be: the highest that reaches its lowest note.
        let string = (0..6).rev().find(|&s| GUITAR.open[s] <= low);
        if let Some(string) = string.filter(|&s| high <= GUITAR.open[s] + 22) {
            strings.entry(program).or_default().push(string);
        }
    }
    strings.into_values().any(|mut s| {
        s.sort_unstable();
        s.dedup();
        s.len() >= 4
    })
}

/// What was read of a package or a folder.
#[derive(Default)]
struct Read {
    songs: usize,
    /// The songs [`string_channels`] finds, by number or file.
    string_channels: Vec<String>,
    parts: Vec<Part>,
}

impl Read {
    fn of(songs: Vec<Option<(Option<String>, Vec<Part>)>>) -> Self {
        let mut read = Read::default();
        for (strings, parts) in songs.into_iter().flatten() {
            read.songs += 1;
            read.string_channels.extend(strings);
            read.parts.extend(parts);
        }
        read
    }
}

fn read_package(index: usize, path: &Path) -> Read {
    let package = Package::open(path).unwrap_or_else(|error| {
        eprintln!("{}: {error}", path.display());
        std::process::exit(1);
    });
    Read::of(each(&package.manifest.songs, |entry| {
        let loaded = package.load(entry.number).ok()?;
        let strings = string_channels(&loaded.song).then(|| format!("song {}", entry.number));
        Some((strings, parts(index, entry.number, &loaded)))
    }))
}

fn read_folder(index: usize, path: &Path) -> Read {
    let mut files = Vec::new();
    walk(path, &mut files);
    files.sort();
    let sample = (std::env::var("FINGERING_SAMPLE").ok())
        .and_then(|s| s.parse().ok())
        .unwrap_or(SAMPLE);
    let every = files.len().div_ceil(sample.max(1)).max(1);
    let files: Vec<(usize, PathBuf)> = files.into_iter().enumerate().collect();
    let seen = Mutex::new(HashSet::new());
    Read::of(each(&files, |(i, file)| {
        let bytes = std::fs::read(file).ok()?;
        let mut hasher = DefaultHasher::new();
        bytes.hash(&mut hasher);
        if !seen.lock().expect("no panic").insert(hasher.finish()) {
            return None;
        }
        let song = Song::from_bytes(&bytes).ok()?;
        let name = file.strip_prefix(path).unwrap_or(file);
        let strings = string_channels(&song).then(|| name.display().to_string());
        let measured = if i % every == 0 {
            let loaded = LoadedSong {
                parts: Parts::automatic(&song),
                song,
            };
            parts(index, *i as u32, &loaded)
        } else {
            Vec::new()
        };
        Some((strings, measured))
    }))
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for path in entries.flatten().map(|e| e.path()) {
        if path.is_dir() {
            walk(&path, out);
        } else if pm_pkg::is_song_file(&path) {
            out.push(path);
        }
    }
}

// -- The report -----------------------------------------------------------------------------------

fn print_known() {
    let tab = |held: &[Held]| -> String {
        let one = |held: &Held| {
            if let [Some((string, fret))] = held[..] {
                return format!("{}:{fret}", 6 - string);
            }
            let mut frets = ["x"; 6].map(String::from);
            for (string, fret) in held.iter().flatten() {
                frets[*string] = fret.to_string();
            }
            frets.join("-")
        };
        held.iter().map(one).collect::<Vec<_>>().join(" ")
    };
    let line = |keys: &[i32]| -> Vec<Vec<i32>> { keys.iter().map(|k| vec![*k]).collect() };
    let mut barre = vec![vec![41, 48, 53, 57, 60, 65]];
    barre.extend(line(&[41, 48, 53, 57, 60, 65]));
    let shapes = [
        ("C major scale", line(&[48, 50, 52, 53, 55, 57, 59, 60])),
        (
            "A minor pentatonic, two octaves and more",
            line(&[45, 48, 50, 52, 55, 57, 60, 62, 64, 67, 69, 72]),
        ),
        ("C major picked", line(&[48, 52, 55, 60, 64, 60, 55, 52])),
        ("F barre, then picked", barre),
        (
            "power chords on E, G and A",
            vec![vec![40, 47, 52], vec![43, 50, 55], vec![45, 52, 57]],
        ),
    ];
    println!("known shapes, four notes a second (string:fret, or the frets from the low string)");
    for (name, keys) in shapes {
        let groups: Vec<Group> = (keys.into_iter().enumerate())
            .map(|(i, keys)| Group {
                at: i as f64 * 0.25,
                ends: vec![i as f64 * 0.25 + 0.24; keys.len()],
                keys,
            })
            .collect();
        println!("  {name}");
        for method in [Method::Running, Method::Ahead] {
            println!(
                "    {:<18} {}",
                method.name(),
                tab(&method.hold(&groups, &GUITAR))
            );
        }
    }
}

fn print_asked(name: &str, parts: &[&Part]) {
    if parts.is_empty() {
        return;
    }
    let below = |p: &&&Part| p.low < if p.bass { BASS.open[0] } else { GUITAR.open[0] };
    println!(
        "\n{name}: {} parts, {} groups, {} parts go below the lowest string",
        parts.len(),
        parts.iter().map(|p| p.groups.len()).sum::<usize>(),
        parts.iter().filter(below).count()
    );
    println!(
        "{:<20} left out  travel/min  rushed/min  unholdable  clashes   open  past 12th  slowest",
        ""
    );
    for method in Method::ALL {
        let results = each(parts, |part| {
            let started = Instant::now();
            let held = method.hold(&part.groups, part.tuning());
            let took = started.elapsed();
            (judge(&part.groups, &held), took)
        });
        let mut all = Asked::default();
        results.iter().for_each(|r| all.add(&r.0));
        let slowest = results.iter().map(|r| r.1).max().unwrap_or_default();
        println!(
            "{:<20} {:>7.2}% {:>11.1} {:>11.2} {:>10.2}% {:>7.2}% {:>5.1}% {:>9.1}% {:>5} ms",
            method.name(),
            100.0 * all.left_out / all.notes,
            all.travel / all.minutes,
            all.rushed / all.minutes,
            100.0 * all.unholdable / all.groups,
            100.0 * all.clashes / all.groups,
            100.0 * all.open / all.notes,
            100.0 * all.high / all.notes,
            slowest.as_millis()
        );
    }
}

fn main() {
    print_known();
    let paths: Vec<String> = std::env::args().skip(1).collect();
    if paths.is_empty() {
        eprintln!("usage: fingering <package or folder>...");
        std::process::exit(2);
    }
    let mut all: Vec<Part> = Vec::new();
    for (i, path) in paths.iter().enumerate() {
        let path = Path::new(path);
        let read = if path.is_dir() {
            read_folder(i, path)
        } else {
            read_package(i, path)
        };
        println!(
            "\n{}: {} songs read, {} that may have a channel for each string",
            path.file_name().unwrap_or_default().display(),
            read.songs,
            read.string_channels.len()
        );
        for name in &read.string_channels {
            println!("  {name}");
        }
        all.extend(read.parts);
    }
    let guitars: Vec<&Part> = all.iter().filter(|p| !p.bass).collect();
    let basses: Vec<&Part> = all.iter().filter(|p| p.bass).collect();
    print_asked("guitar", &guitars);
    print_asked("bass", &basses);
    let chords = each(&guitars, |part| {
        let big = part.groups.iter().filter(|g| g.keys.len() >= 4);
        big.fold((0, 0), |(all, whole), g| {
            let held = &ways(&g.keys, &GUITAR, false)[0];
            (
                all + 1,
                whole + usize::from(held.iter().all(Option::is_some)),
            )
        })
    });
    let (big, whole) = (chords.iter()).fold((0, 0), |s, c| (s.0 + c.0, s.1 + c.1));
    println!("\n{whole} of {big} guitar chords of four notes or more can be held whole");
    print_hidden(&guitars);
}
