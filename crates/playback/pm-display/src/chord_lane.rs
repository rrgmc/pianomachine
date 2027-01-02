//! A lane of chords: a lane's own setting that shows, in place of its parts' notes, the song's
//! chords as a pianist's left hand would play them, each a chord diagram falling onto the keys (a
//! strip of them with the chord's keys lit, its name over it; see [`card_heights`]) and lighting
//! those keys as it sounds, until the next.
//!
//! The chords come from one of three sources ([`LaneType`]): the song's own chart
//! ([`pm_song::read_chart`]), those detected from the notes of the lane's parts together
//! (`Screen::parts_voicing`), or those detected from the song's chord part alone. Either way they are transposed with the song, since
//! the keys pressed are the keys that sound, and named in English from what was read
//! (`Am7`, `C/E`).
//!
//! **Each chord is voiced in the inversion nearest the one before** ([`voice`]), as a player
//! moves from chord to chord with the least travel, its lowest key kept in the octave from
//! [`LOW`], the left hand's octave under middle C. A slash chord's bass is one more key under the
//! rest, so `C/E` is an E below a C chord. The same chord twice in a row is held as one.
//!
//! The lane's keys are fitted to every chord of the song at once ([`Voicing::range`]), so they
//! stay still and as wide as they can be.

use std::borrow::Cow;

use pm_song::{Chord, ChordSpan, ChordSymbol, Song, read_chart};

use crate::fretted::LaneCapo;
use crate::keyboard::KeyRange;

/// What a lane shows: its parts' notes, or chords. A lane of drums and one the lyrics have to
/// themselves are what their parts make them, whatever this says.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LaneType {
    /// The notes of the parts falling on it, as played.
    #[default]
    Notes,
    /// The song's own chart, voiced on its keys.
    Chart,
    /// The chords detected from every melodic part of the song together, voiced on its keys, on
    /// a lane with no part of its own (one with parts shows theirs).
    Detected,
    /// The chords detected from [the song's chord part](crate::Shown::chord_part), voiced on its
    /// keys, on a lane with no part of its own (one with parts shows theirs).
    ChordPart,
}

impl LaneType {
    /// Every type, in the order the Lanes panel offers them.
    pub const ALL: [LaneType; 4] = [
        LaneType::Notes,
        LaneType::Chart,
        LaneType::Detected,
        LaneType::ChordPart,
    ];

    /// The type's name in the song's views and for `--lane-type`.
    pub fn name(self) -> &'static str {
        match self {
            LaneType::Notes => "notes",
            LaneType::Chart => "chart",
            LaneType::Detected => "detected",
            LaneType::ChordPart => "chord-part",
        }
    }

    /// The type named `name`, as [`LaneType::name`] gives it. A lane of `parts`, the chords of
    /// its own parts' notes, which a view saved before the lanes were lettered may name, reads
    /// as [`LaneType::Detected`]: a lane of chords with parts shows theirs whatever its type.
    pub fn from_name(name: &str) -> Option<Self> {
        if name == "parts" {
            return Some(LaneType::Detected);
        }
        Self::ALL.into_iter().find(|t| t.name() == name)
    }

    /// Whether the lane shows chords rather than notes.
    pub fn chords(self) -> bool {
        self != LaneType::Notes
    }
}

/// Whether a lane of chords shows a slash chord's bass, the key under the chord: as the View
/// panel's switch says, or always or never on this lane. The name keeps the bass either way.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LaneBass {
    /// As [the View panel's switch](crate::Shown::chord_bass) says.
    #[default]
    Auto,
    /// Always shown on this lane.
    On,
    /// Never shown on this lane.
    Off,
}

impl LaneBass {
    /// Every setting, in the order the Lanes panel offers them.
    pub const ALL: [LaneBass; 3] = [LaneBass::Auto, LaneBass::On, LaneBass::Off];

    /// The setting's name in the song's views and for `--lane-bass`.
    pub fn name(self) -> &'static str {
        match self {
            LaneBass::Auto => "auto",
            LaneBass::On => "on",
            LaneBass::Off => "off",
        }
    }

    /// The setting named `name`, as [`LaneBass::name`] gives it.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|b| b.name() == name)
    }

    /// Whether the bass is shown, `global` being the View panel's switch.
    pub fn shows(self, global: bool) -> bool {
        match self {
            LaneBass::Auto => global,
            LaneBass::On => true,
            LaneBass::Off => false,
        }
    }
}

/// The lowest key a voicing's lowest chord tone may take, C3, an octave under middle C; the
/// highest is the B above, just under middle C.
const LOW: u8 = 48;
/// The key a voicing is drawn toward, its keys' middle, so a run of chords does not wander to
/// either end of the octave: A3.
const CENTER: f32 = 57.0;
/// How much the pull toward [`CENTER`] counts against the travel from the chord before, per
/// semitone: a little, so it only breaks ties.
const PULL: f32 = 0.25;

/// A chord's card's height against the falling area's: a strip of keys, short enough that
/// several chords to come show at once.
pub(crate) const CARD_SHARE: f32 = 0.09;
/// The shortest a card is drawn, in pixels, however quick the changes: still a strip of keys.
pub(crate) const CARD_LEAST: f32 = 14.0;
/// The tallest a card is drawn, in pixels.
pub(crate) const CARD_MOST: f32 = 56.0;

/// The height of each card whose lower edge is at `bottoms` (by time, so each above the one
/// before), `want` tall where it has room: shorter where the next card comes sooner, so a card
/// and the `above` kept over it for its name end where the next card starts, but never shorter
/// than `least`.
pub(crate) fn card_heights(bottoms: &[f32], want: f32, least: f32, above: f32) -> Vec<f32> {
    bottoms
        .iter()
        .enumerate()
        .map(|(i, &bottom)| {
            let room = bottoms
                .get(i + 1)
                .map_or(want, |&next| bottom - next - above);
            room.min(want).max(least)
        })
        .collect()
}

/// The keys a chord's card shows for `keys`: a key more on either side, widened to the gaps
/// between the groups of black keys (E to F, B to C), as chord diagrams cut a keyboard, so the
/// twos and threes of black keys read at a glance.
pub(crate) fn card_keys(keys: &[u8]) -> (u8, u8) {
    let (Some(&lo), Some(&hi)) = (keys.iter().min(), keys.iter().max()) else {
        return (0, 0);
    };
    let mut first = lo.saturating_sub(1);
    while !matches!(first % 12, 0 | 5) && first > 0 {
        first -= 1;
    }
    let mut last = hi.saturating_add(1).min(127);
    while !matches!(last % 12, 4 | 11) && last < 127 {
        last += 1;
    }
    (first, last)
}

/// One chord as a lane of chords plays it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Voiced {
    /// When it starts, in microseconds.
    pub start_us: u64,
    /// When it ends.
    pub end_us: u64,
    /// The chord's own keys, lowest first.
    pub keys: Vec<u8>,
    /// A slash chord's bass, the key under the chord; `None` when the root is the bass.
    pub bass: Option<u8>,
    /// Its name, a slash chord's bass in it whether the key is shown or not.
    pub name: String,
    /// The chord itself, transposed, for a lane that holds it on strings.
    pub chord: Chord,
}

impl Voiced {
    /// The keys to light, lowest first: with `bass`, a slash chord's bass under the chord.
    pub fn played(&self, bass: bool) -> Vec<u8> {
        self.bass
            .filter(|_| bass)
            .into_iter()
            .chain(self.keys.iter().copied())
            .collect()
    }

    /// Its name on a lane with `capo`: with one, the name of the shape held.
    pub fn held_name(&self, capo: LaneCapo) -> Cow<'_, str> {
        if capo.is_on() {
            Cow::Owned(capo.shape(self.chord).to_string())
        } else {
            Cow::Borrowed(&self.name)
        }
    }
}

/// A song's chords as a lane of chords plays them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Voicing {
    /// The chords, by time.
    pub chords: Vec<Voiced>,
    /// The keys every chord fits in, C to C.
    pub range: KeyRange,
}

impl Voicing {
    /// The chords sounding between `from_us` and `until_us`.
    pub fn between(&self, from_us: u64, until_us: u64) -> impl Iterator<Item = &Voiced> {
        let first = self.chords.partition_point(|c| c.end_us <= from_us);
        self.chords[first..]
            .iter()
            .take_while(move |c| c.start_us <= until_us)
    }

    /// The last chord to start at or before `now_us`, as the lanes' corner names it
    /// ([`roll_chords::last_passed`](crate::roll_chords::last_passed)): sounding or not, `None`
    /// before the first and once it ended more than `linger_us` ago.
    pub fn last_passed(&self, now_us: u64, linger_us: u64) -> Option<&Voiced> {
        let passed = self.chords.partition_point(|c| c.start_us <= now_us);
        passed
            .checked_sub(1)
            .map(|i| &self.chords[i])
            .filter(|c| now_us <= c.end_us.saturating_add(linger_us))
    }
}

/// The song's chart as chords, transposed by `transpose`: each lasting until the next symbol, the
/// last until the song ends, and none where the chart says `N.C.`. Empty with no chart.
pub(crate) fn chart_spans(song: &Song, transpose: i8) -> Vec<ChordSpan> {
    let Some(chart) = read_chart(&song.chord_marks) else {
        return Vec::new();
    };
    chart
        .iter()
        .enumerate()
        .filter_map(|(i, &(start_us, symbol))| {
            let ChordSymbol::Chord(chord) = symbol else {
                return None;
            };
            let end_us = chart.get(i + 1).map_or(song.duration_us, |n| n.0);
            (end_us > start_us).then(|| ChordSpan {
                start_us,
                end_us,
                chord: chord.transposed(transpose),
            })
        })
        .collect()
}

/// Voices `spans` (by time) on the keys, each in the inversion nearest the chord before; `None`
/// when there is no chord to voice.
pub(crate) fn voice(spans: &[ChordSpan]) -> Option<Voicing> {
    let mut chords: Vec<Voiced> = Vec::new();
    let mut before: Option<(Chord, Vec<u8>)> = None;
    for span in spans {
        // The same chord again straight after: held on, as one.
        if let (Some(last), Some((chord, _))) = (chords.last_mut(), &before)
            && *chord == span.chord
            && last.end_us == span.start_us
        {
            last.end_us = span.end_us;
            continue;
        }
        let keys = nearest(span.chord, before.as_ref().map(|(_, keys)| keys.as_slice()));
        let bass =
            (span.chord.bass != span.chord.root).then(|| bass_under(span.chord.bass, keys[0]));
        chords.push(Voiced {
            start_us: span.start_us,
            end_us: span.end_us,
            keys: keys.clone(),
            bass,
            name: span.chord.to_string(),
            chord: span.chord,
        });
        before = Some((span.chord, keys));
    }
    // The keys fit the bass whether it is shown or not, so turning it off does not move them.
    let lo = chords
        .iter()
        .filter_map(|c| c.played(true).first().copied())
        .min()?;
    let hi = chords.iter().filter_map(|c| c.keys.last()).max()?;
    Some(Voicing {
        range: KeyRange::fitting(lo, *hi),
        chords,
    })
}

/// The chord's tones as pitch classes, root position.
fn pitch_classes(chord: Chord) -> Vec<u8> {
    chord
        .kind
        .tones()
        .iter()
        .map(|t| (chord.root + t) % 12)
        .collect()
}

/// Every close voicing of `chord` whose lowest key is in the octave from [`LOW`]: one for each
/// of its tones at the bottom, the rest stacked each on the next key of its pitch class above.
fn voicings(chord: Chord) -> Vec<Vec<u8>> {
    let pcs = pitch_classes(chord);
    (0..pcs.len())
        .map(|inversion| {
            let bottom = pcs[inversion];
            let mut key = LOW + (bottom + 12 - LOW % 12) % 12;
            let mut keys = vec![key];
            for step in 1..pcs.len() {
                let pc = pcs[(inversion + step) % pcs.len()];
                key += (pc + 12 - key % 12) % 12;
                keys.push(key);
            }
            keys
        })
        .collect()
}

/// How far a hand moves from `from` to `to`: each key's distance to the nearest of the other's,
/// both ways, so a chord of three and one of four compare fairly.
fn travel(from: &[u8], to: &[u8]) -> f32 {
    let nearest = |key: u8, among: &[u8]| {
        among
            .iter()
            .map(|&k| u32::from(key.abs_diff(k)))
            .min()
            .unwrap_or(0)
    };
    let there: u32 = to.iter().map(|&k| nearest(k, from)).sum();
    let back: u32 = from.iter().map(|&k| nearest(k, to)).sum();
    (there + back) as f32
}

/// The voicing of `chord` nearest `before`, the chord played last, with a slight pull toward
/// [`CENTER`]; the first chord in root position, as a player starts.
fn nearest(chord: Chord, before: Option<&[u8]>) -> Vec<u8> {
    let all = voicings(chord);
    let Some(before) = before else {
        return all.into_iter().next().unwrap_or_default();
    };
    let cost = |keys: &[u8]| {
        let middle = keys.iter().map(|&k| f32::from(k)).sum::<f32>() / keys.len() as f32;
        travel(before, keys) + (middle - CENTER).abs() * PULL
    };
    all.into_iter()
        .min_by(|a, b| cost(a).total_cmp(&cost(b)))
        .unwrap_or_default()
}

/// The key of pitch class `bass` under `lowest`: the nearest below it.
fn bass_under(bass: u8, lowest: u8) -> u8 {
    let down = (lowest % 12 + 12 - bass % 12) % 12;
    lowest.saturating_sub(if down == 0 { 12 } else { down })
}

#[cfg(test)]
mod tests {
    use super::*;
    use pm_song::ChordKind;

    fn chord(root: u8, kind: ChordKind) -> Chord {
        Chord {
            root,
            kind,
            bass: root,
        }
    }

    fn span(start_us: u64, end_us: u64, chord: Chord) -> ChordSpan {
        ChordSpan {
            start_us,
            end_us,
            chord,
        }
    }

    #[test]
    fn every_inversion_starts_in_the_left_hands_octave() {
        for root in 0..12 {
            for kind in ChordKind::DETECTED {
                for keys in voicings(chord(root, kind)) {
                    assert!((LOW..LOW + 12).contains(&keys[0]), "{keys:?}");
                    assert!(keys.windows(2).all(|w| w[0] < w[1] && w[1] - w[0] < 12));
                }
            }
        }
    }

    #[test]
    fn the_next_chord_takes_the_inversion_nearest_the_last() {
        // C (C E G) then F: the F under the hand is C F A, not F A C a fourth away.
        let c = nearest(chord(0, ChordKind::Maj), None);
        let f = nearest(chord(5, ChordKind::Maj), Some(&c));
        assert_eq!(c, vec![48, 52, 55], "the first chord in root position");
        assert_eq!(f, vec![48, 53, 57], "F with its fifth at the bottom");
        // And G from there: B D G, the hand moving the least.
        let g = nearest(chord(7, ChordKind::Maj), Some(&f));
        assert_eq!(g, vec![50, 55, 59]);
    }

    #[test]
    fn a_slash_chords_bass_goes_under_the_chord() {
        let c_over_e = Chord {
            root: 0,
            kind: ChordKind::Maj,
            bass: 4,
        };
        let voiced = voice(&[span(0, 1_000, c_over_e)]).unwrap();
        let keys = voiced.chords[0].played(true);
        assert_eq!(keys[0] % 12, 4, "an E at the bottom");
        assert!(keys[0] < keys[1]);
        assert_eq!(voiced.chords[0].name, "C/E");
        // Without the bass, the chord alone, still named for its bass.
        assert_eq!(voiced.chords[0].played(false), voiced.chords[0].keys);
        assert_eq!(voiced.chords[0].played(false).len(), 3);
    }

    #[test]
    fn the_last_chord_is_the_last_to_start() {
        let voiced = voice(&[
            span(100, 200, chord(0, ChordKind::Maj)),
            span(300, 400, chord(7, ChordKind::Maj)),
        ])
        .unwrap();
        let last = |now| voiced.last_passed(now, 50).map(|c| c.name.as_str());
        assert_eq!(last(50), None, "before the first");
        assert_eq!(last(100), Some("C"), "as it starts");
        assert_eq!(last(250), Some("C"), "kept a while past its end");
        assert_eq!(last(299), None, "gone once the while is over");
        assert_eq!(last(300), Some("G"));
        assert_eq!(last(451), None);
    }

    #[test]
    fn the_same_chord_twice_is_held_as_one() {
        let am = chord(9, ChordKind::Min);
        let voiced = voice(&[
            span(0, 500, am),
            span(500, 1_000, am),
            span(1_500, 2_000, am),
        ])
        .unwrap();
        assert_eq!(
            voiced.chords.len(),
            2,
            "held across the join, struck again after a gap"
        );
        assert_eq!(
            (voiced.chords[0].start_us, voiced.chords[0].end_us),
            (0, 1_000)
        );
    }

    #[test]
    fn the_keys_fit_every_chord_c_to_c() {
        let voiced = voice(&[
            span(0, 1, chord(0, ChordKind::Maj)),
            span(1, 2, chord(11, ChordKind::Dim7)),
        ])
        .unwrap();
        let range = voiced.range;
        assert_eq!(range.first % 12, 0);
        assert_eq!(range.last % 12, 0);
        for c in &voiced.chords {
            assert!(c.played(true).iter().all(|&k| range.contains(k)));
        }
        assert!(voice(&[]).is_none());
    }

    #[test]
    fn chords_in_view() {
        let voiced = voice(&[
            span(0, 1_000, chord(0, ChordKind::Maj)),
            span(1_000, 2_000, chord(7, ChordKind::Maj)),
            span(2_000, 3_000, chord(9, ChordKind::Min)),
        ])
        .unwrap();
        let names: Vec<_> = voiced
            .between(1_500, 2_500)
            .map(|c| c.name.as_str())
            .collect();
        assert_eq!(names, ["G", "Am"]);
    }

    #[test]
    fn a_card_gives_way_to_the_next_but_stays_a_strip_of_keys() {
        // Far apart, close, very close: the last has the room above it.
        let heights = card_heights(&[500.0, 300.0, 260.0, 255.0], 40.0, 14.0, 10.0);
        assert_eq!(heights, [40.0, 30.0, 14.0, 40.0]);
    }

    #[test]
    fn a_card_shows_the_chords_keys_to_the_gaps_between_black_keys() {
        // C E G: from the B under it, back to F; from the G# past it, on to B.
        assert_eq!(card_keys(&[48, 52, 55]), (41, 59));
        // F A C: from the E under it, back to C; from the C# past it, on to E.
        assert_eq!(card_keys(&[53, 57, 60]), (48, 64));
        // E G B: from the D# under it, back to C; from the C past it, on to E.
        assert_eq!(card_keys(&[52, 55, 59]), (48, 64));
    }

    #[test]
    fn lane_settings_read_back_by_name() {
        for t in LaneType::ALL {
            assert_eq!(LaneType::from_name(t.name()), Some(t));
        }
        for b in LaneBass::ALL {
            assert_eq!(LaneBass::from_name(b.name()), Some(b));
        }
        assert!(LaneBass::Auto.shows(true) && !LaneBass::Auto.shows(false));
        assert!(LaneBass::On.shows(false) && !LaneBass::Off.shows(true));
    }
}
