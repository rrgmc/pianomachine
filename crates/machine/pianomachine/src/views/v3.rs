//! A view as views schema v3 keeps it: the lanes by letter, each with its settings, where they
//! stand (their layout, as text: `A:40|(B/C)`), and each part's lane (or none), its own Mute and
//! Solo, its color and whether it is the chord part.
//!
//! A view's parts are kept in the order they were saved, with what finds them again (name and
//! channels); [`super::match_parts`] maps them onto the song's parts when the view is applied, and
//! [`View::song_lanes`] turns each saved part's lane into the song part's. A view of v1 or v2
//! (4 × 4 cells and roles) is converted by [`View::from_old`] in terms of its own part list, so the
//! same matching applies to it unchanged. Nothing of the old shape (row heights, equal boxes, the
//! grid, lanes a row) is kept: an old view has no layout, and its lanes take the default shape, as
//! do a view's whose layout cannot be read. See [the
//! decision](../../../../docs/decisions/parts.md#a-songs-parts-can-be-saved-as-views-kept-by-the-player).
//!
//! The wait lane is kept as `wait_lane`, its letter, while there is one; a view saved before it
//! was kept, or naming a lane that cannot wait, leaves the lanes' own choice: the lowest letter
//! that can wait ([`Lanes::wait`]). Waiting for both hands is kept as `both_hands`, and the second
//! wait lane as `second_wait_lane`, both left out with one hand.

use pm_display::color::Rgb;
use pm_display::{
    ChordsFrom, LaneBass, LaneCapo, LaneClef, LaneDrums, LaneInstrument, LaneShows, LaneSimplify,
    LaneType, Layout, Letter,
};
use pm_machine_core::lanes::{Lane, Lanes, OldRole};
use pm_song::Part;
use serde::{Deserialize, Serialize};

use super::{LyricsPlaceSetting, channels, opt_hex_color};

/// A setting kept in a view by its name, as `pm-display` names it (`"chart"`, `"guitar"`); a name
/// this build does not know reads as the setting's default, so a newer build's view still opens.
trait Named: Copy + Default + PartialEq {
    fn name(self) -> &'static str;
    fn from_name(name: &str) -> Option<Self>;
}

macro_rules! named {
    ($($kind:ty),*) => {$(
        impl Named for $kind {
            fn name(self) -> &'static str {
                <$kind>::name(self)
            }
            fn from_name(name: &str) -> Option<Self> {
                <$kind>::from_name(name)
            }
        }
    )*};
}

named!(
    LaneShows,
    ChordsFrom,
    LaneInstrument,
    LaneBass,
    LaneClef,
    LaneCapo,
    LaneDrums,
    LaneSimplify
);

/// Serializes a [`Named`] setting as its name.
mod by_name {
    use serde::{Deserialize, Deserializer, Serializer};

    use super::Named;

    pub fn serialize<T: Named, S: Serializer>(value: &T, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(value.name())
    }

    pub fn deserialize<'de, T: Named, D: Deserializer<'de>>(d: D) -> Result<T, D::Error> {
        let name = String::deserialize(d)?;
        Ok(T::from_name(&name).unwrap_or_default())
    }
}

/// Serializes a lane's [`Letter`] as `"A"` to `"F"`; anything else does not parse.
mod letter {
    use pm_display::Letter;
    use serde::{Deserialize, Deserializer, Serializer, de};

    pub fn serialize<S: Serializer>(letter: &Letter, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&letter.to_string())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Letter, D::Error> {
        let text = String::deserialize(d)?;
        Letter::parse(&text)
            .ok_or_else(|| de::Error::custom(format!("expected a lane from A to F, got {text:?}")))
    }
}

/// Serializes a part's lane as `"A"` to `"F"`, or `null` for none; a letter this build does not
/// know reads as none.
mod opt_letter {
    use pm_display::Letter;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(letter: &Option<Letter>, s: S) -> Result<S::Ok, S::Error> {
        match letter {
            Some(letter) => s.serialize_str(&letter.to_string()),
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Letter>, D::Error> {
        Ok(Option::<String>::deserialize(d)?.and_then(|text| Letter::parse(&text)))
    }
}

/// Whether `value` is its type's default, as a setting left out when written.
fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

/// A lane of a view: its letter and its settings, the defaults left out when written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewLane {
    /// Its letter, A to F.
    #[serde(with = "letter")]
    pub letter: Letter,
    /// Its name; empty for none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// What it shows: `notes`, `chords` or `lyrics`.
    #[serde(default, with = "by_name", skip_serializing_if = "is_default")]
    pub shows: LaneShows,
    /// Where a lane of chords takes them from: `chart`, `detected` or `chord-part`.
    #[serde(default, with = "by_name", skip_serializing_if = "is_default")]
    pub from: ChordsFrom,
    /// What a lane is drawn as: of chords, `keys`, `guitar`, `ukulele`, `staff` or `names`; of
    /// notes, `keys` or `staff`.
    #[serde(default, with = "by_name", skip_serializing_if = "is_default")]
    pub drawn: LaneInstrument,
    /// Whether a lane of chords on keys shows a slash chord's bass: `auto`, `on` or `off`.
    #[serde(default, with = "by_name", skip_serializing_if = "is_default")]
    pub bass: LaneBass,
    /// Which clef a lane on a staff uses: `auto`, `treble` or `bass`, and on a lane of notes
    /// `grand`.
    #[serde(default, with = "by_name", skip_serializing_if = "is_default")]
    pub clef: LaneClef,
    /// Its capo: `none`, or the fret it is on, `1` to `7`.
    #[serde(default, with = "by_name", skip_serializing_if = "is_default")]
    pub capo: LaneCapo,
    /// How a lane of drums splits its hits: `sounds` (a track per sound) or `drums` (per drum).
    #[serde(default, with = "by_name", skip_serializing_if = "is_default")]
    pub drums: LaneDrums,
    /// Whether a lane of notes draws them simplified: `off` (as written) or `on`.
    #[serde(default, with = "by_name", skip_serializing_if = "is_default")]
    pub simplify: LaneSimplify,
    /// I play: the lane's parts fall and are silent, for the player.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub i_play: bool,
    /// Soloed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub solo: bool,
    /// Taken off the stage.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
}

impl ViewLane {
    /// Lane `letter` as a view keeps it.
    #[must_use]
    pub fn new(letter: Letter, lane: &Lane) -> Self {
        Self {
            letter,
            name: lane.name.clone(),
            shows: lane.shows,
            from: lane.from,
            drawn: lane.drawn,
            bass: lane.bass,
            clef: lane.clef,
            capo: lane.capo,
            drums: lane.drums,
            simplify: lane.simplify,
            i_play: lane.i_play,
            solo: lane.solo,
            hidden: lane.hidden,
        }
    }

    /// The lane it keeps.
    #[must_use]
    pub fn lane(&self) -> Lane {
        Lane {
            name: self.name.clone(),
            shows: self.shows,
            from: self.from,
            drawn: self.drawn,
            bass: self.bass,
            clef: self.clef,
            capo: self.capo,
            drums: self.drums,
            simplify: self.simplify,
            i_play: self.i_play,
            solo: self.solo,
            hidden: self.hidden,
        }
    }
}

/// A part's settings in a view, and what finds the part again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartSetting {
    /// The part's name when saved.
    pub name: String,
    /// The channels its selectors take notes from, sorted.
    #[serde(default)]
    pub channels: Vec<u8>,
    /// The lane it is on, `"A"` to `"F"`, or `null` for none.
    #[serde(default, with = "opt_letter")]
    pub lane: Option<Letter>,
    /// Muted on its own (the Parts screen's Mute), whatever its lane.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub muted: bool,
    /// Soloed on its own (the Parts screen's Solo), whatever its lane.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub solo: bool,
    /// The player's color for it, as `#rrggbb`; left out for the part's automatic color.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "opt_hex_color"
    )]
    pub color: Option<Rgb>,
    /// Whether it is the song's chord part, chosen by the player.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub chord_part: bool,
}

impl super::Saved for PartSetting {
    fn name(&self) -> &str {
        &self.name
    }

    fn channels(&self) -> &[u8] {
        &self.channels
    }
}

/// One view, v3: the grouping, the lanes by letter, the parts and the drum tracks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    /// What the list calls it; empty, and left out, in a song's last setup ([`super::last`]).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Whether a packaged song's parts are by channel rather than curated.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_channel: bool,
    /// The lanes there are, in letter order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lanes: Vec<ViewLane>,
    /// Where the lanes stand, as [`Layout::to_text`] writes it; written when there are lanes.
    /// Read by [`View::layout`]: none, or text that does not read, leaves the lanes the default
    /// shape.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    /// The wait lane, `"A"` to `"F"`; left out when there is none. A view without it, or naming
    /// a lane that cannot wait, waits on the lowest letter that can ([`Lanes::restore`]).
    #[serde(default, skip_serializing_if = "Option::is_none", with = "opt_letter")]
    pub wait_lane: Option<Letter>,
    /// Whether the song waits for both hands ([`Lanes::both_hands`]); left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub both_hands: bool,
    /// The second wait lane, for both hands; left out when there is none. A view without it, or
    /// naming a lane that cannot wait, waits on the lowest other letter that can.
    #[serde(default, skip_serializing_if = "Option::is_none", with = "opt_letter")]
    pub second_wait_lane: Option<Letter>,
    /// Each part's settings, found again by its name and channels.
    #[serde(default)]
    pub parts: Vec<PartSetting>,
    /// Whether each drum track is muted, in the tracks' order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drum_muted: Vec<bool>,
    /// Whether each drum track is soloed, in the tracks' order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drum_solo: Vec<bool>,
}

/// What [`View::capture`] keeps: the app's lanes and each part's own switches, by part number.
#[derive(Debug, Clone, Copy)]
pub struct Capture<'a> {
    /// Whether the parts are by channel rather than curated.
    pub by_channel: bool,
    /// The song's parts, for their names and channels.
    pub parts: &'a [Part],
    /// The lanes, and each part's.
    pub lanes: &'a Lanes,
    /// Each part's own Mute.
    pub muted: &'a [bool],
    /// Each part's own Solo.
    pub solo: &'a [bool],
    /// Each part's color chosen by the player, `None` for its automatic one.
    pub colors: &'a [Option<Rgb>],
    /// The chord part the player chose, if any.
    pub chord_part: Option<usize>,
    /// Whether each drum track is muted.
    pub drum_muted: &'a [bool],
    /// Whether each drum track is soloed.
    pub drum_solo: &'a [bool],
}

impl View {
    /// The parts as they are set now, as a view called `name`.
    #[must_use]
    pub fn capture(name: String, now: &Capture<'_>) -> Self {
        Self {
            name,
            by_channel: now.by_channel,
            lanes: now
                .lanes
                .iter()
                .map(|(letter, lane)| ViewLane::new(letter, lane))
                .collect(),
            layout: layout_text(now.lanes),
            wait_lane: now.lanes.wait(),
            both_hands: now.lanes.both_hands(),
            second_wait_lane: now.lanes.second_wait(),
            parts: now
                .parts
                .iter()
                .enumerate()
                .map(|(i, part)| PartSetting {
                    name: part.name.clone(),
                    channels: channels(part),
                    lane: now.lanes.part_lane(i),
                    muted: now.muted.get(i).copied().unwrap_or(false),
                    solo: now.solo.get(i).copied().unwrap_or(false),
                    color: now.colors.get(i).copied().flatten(),
                    chord_part: now.chord_part == Some(i),
                })
                .collect(),
            drum_muted: now.drum_muted.to_vec(),
            drum_solo: now.drum_solo.to_vec(),
        }
    }

    /// The view's lanes by letter, for [`Lanes::restore`]; a letter given twice counts once, the
    /// first.
    #[must_use]
    pub fn lanes(&self) -> Vec<(Letter, Lane)> {
        let mut out: Vec<(Letter, Lane)> = Vec::with_capacity(self.lanes.len());
        for lane in &self.lanes {
            if !out.iter().any(|(letter, _)| *letter == lane.letter) {
                out.push((lane.letter, lane.lane()));
            }
        }
        out.sort_by_key(|(letter, _)| *letter);
        out
    }

    /// Each saved part's lane, in the view's own part order.
    #[cfg(test)]
    #[must_use]
    pub fn part_lanes(&self) -> Vec<Option<Letter>> {
        self.parts.iter().map(|part| part.lane).collect()
    }

    /// Each of the song's `count` parts' lane, by song part number, from `found`, what
    /// [`super::match_parts`] gave for the view's parts: a song part the view does not find goes
    /// on no lane.
    #[must_use]
    pub fn song_lanes(&self, found: &[Option<usize>], count: usize) -> Vec<Option<Letter>> {
        let mut out = vec![None; count];
        for (setting, part) in self.parts.iter().zip(found) {
            if let Some(slot) = part.and_then(|part| out.get_mut(part)) {
                *slot = setting.lane;
            }
        }
        out
    }

    /// Where the view's lanes stand; `None` when it keeps no layout or its text does not read,
    /// for the lanes to take the default shape.
    #[must_use]
    pub fn layout(&self) -> Option<Layout> {
        Layout::parse(self.layout.as_deref()?).ok()
    }

    /// Puts `lanes` as the view has them, its parts found by `found` ([`super::match_parts`]):
    /// [`Lanes::restore`] with [`View::lanes`] and [`View::song_lanes`], then the view's layout
    /// ([`Lanes::set_layout`]) and its wait lanes ([`Lanes::set_wait`]). The lanes it leaves out,
    /// or all of them when it has none, get their boxes at the next [`Lanes::sync_layout`].
    pub fn restore(&self, found: &[Option<usize>], lanes: &mut Lanes) {
        let parts = self.song_lanes(found, lanes.parts());
        lanes.restore(self.lanes(), &parts);
        lanes.set_both_hands(self.both_hands);
        if let Some(wait) = self.wait_lane {
            lanes.set_wait(wait);
        }
        if let Some(second) = self.second_wait_lane {
            lanes.set_second_wait(second);
        }
        if let Some(layout) = self.layout() {
            lanes.set_layout(layout);
        }
    }

    /// A view of v1 or v2, `old`, as v3, by [`Lanes::from_old`]; a v1 view must have been
    /// moved to 4 × 4 cells first ([`super::read_view`] does). Its parts stay in its own order
    /// with what finds them, so [`super::match_parts`] maps them as it did the old view's.
    ///
    /// Each part's role is its old play and mute ([`OldRole::of`]) and its lane number its cell.
    /// Each cell's old settings (its type, name, hidden, bass, instrument and clef) become a lane:
    /// a cell of `chart` a lane of chords from the chart, of `parts` (chords from the lane's own
    /// parts, which a lane of chords no longer holds) from every part (`detected`), of
    /// `chord-part` from the chord part. The lyrics, when on a lane, become a lane of lyrics: on
    /// their own cell, that cell's; on a cell parts were played on (or one showing chords), a lane
    /// of their own lettered right after it. Row heights, equal boxes and the grid are dropped.
    #[must_use]
    pub fn from_old(old: &super::OldView) -> Self {
        // Cell `c` is `2c`, so lyrics that shared a cell can take `2c + 1`, the lane right after.
        let last = pm_display::Screen::MAX_LANES - 1;
        let cell = |lane: u8| lane.min(last) * 2;
        let roles: Vec<OldRole> = old
            .parts
            .iter()
            .map(|part| OldRole::of(part.played, part.muted))
            .collect();
        let cells: Vec<u8> = old.parts.iter().map(|part| cell(part.lane)).collect();
        let mut settings: Vec<(u8, Lane)> = (0..=last)
            .filter_map(|c| old_lane(old, usize::from(c)).map(|lane| (cell(c), lane)))
            .collect();
        if old.lyrics_place == LyricsPlaceSetting::Lane {
            let at = old.lyrics_lane.min(last);
            let played_on = old.parts.iter().any(|part| part.played && part.lane == at);
            let own = settings.iter_mut().find(|(c, _)| *c == cell(at));
            match own {
                Some((_, lane)) if !played_on && lane.shows == LaneShows::Notes => {
                    lane.shows = LaneShows::Lyrics;
                }
                None if !played_on => settings.push((cell(at), Lane::new(LaneShows::Lyrics))),
                _ => settings.push((cell(at) + 1, Lane::new(LaneShows::Lyrics))),
            }
        }
        let (lanes, muted) = Lanes::from_old(&cells, &roles, &settings);
        Self {
            name: old.name.clone(),
            by_channel: old.by_channel,
            lanes: lanes
                .iter()
                .map(|(letter, lane)| ViewLane::new(letter, lane))
                .collect(),
            layout: None,
            wait_lane: lanes.wait(),
            both_hands: false,
            second_wait_lane: None,
            parts: old
                .parts
                .iter()
                .enumerate()
                .map(|(i, part)| PartSetting {
                    name: part.name.clone(),
                    channels: part.channels.clone(),
                    lane: lanes.part_lane(i),
                    muted: muted[i],
                    solo: part.solo,
                    color: part.color,
                    chord_part: part.chord_part,
                })
                .collect(),
            drum_muted: old.drum_muted.clone(),
            drum_solo: old.drum_solo.clone(),
        }
    }
}

/// The layout of `lanes` as a view writes it: only the lanes there are (a gone lane's box, kept for
/// its comeback, is left out); `None` with no lane, or before the layout was synced.
#[must_use]
pub fn layout_text(lanes: &Lanes) -> Option<String> {
    let mut layout = lanes.layout().clone();
    for letter in layout.letters() {
        if lanes.lane(letter).is_none() {
            layout.remove(letter);
        }
    }
    (lanes.count() > 0 && !layout.is_empty()).then(|| layout.to_text())
}

/// What the old view's cell `c` showed and how, as a lane; `None` when every setting is the
/// default (a cell of notes, unnamed and shown).
fn old_lane(old: &super::OldView, c: usize) -> Option<Lane> {
    fn named<T: Named>(list: &[String], c: usize) -> T {
        list.get(c)
            .and_then(|name| T::from_name(name))
            .unwrap_or_default()
    }
    let (shows, from) = match old
        .lane_types
        .get(c)
        .and_then(|name| LaneType::from_name(name))
        .unwrap_or_default()
    {
        LaneType::Notes => (LaneShows::Notes, ChordsFrom::default()),
        LaneType::Chart => (LaneShows::Chords, ChordsFrom::Chart),
        LaneType::Detected => (LaneShows::Chords, ChordsFrom::Detected),
        LaneType::ChordPart => (LaneShows::Chords, ChordsFrom::ChordPart),
    };
    let lane = Lane {
        name: old.lane_names.get(c).cloned().unwrap_or_default(),
        shows,
        from,
        drawn: named(&old.lane_instruments, c),
        bass: named(&old.lane_bass, c),
        clef: named(&old.lane_clefs, c),
        capo: LaneCapo::NONE,
        drums: LaneDrums::default(),
        simplify: LaneSimplify::default(),
        i_play: false,
        solo: false,
        hidden: old.lane_hidden.get(c).copied().unwrap_or(false),
    };
    (lane != Lane::default()).then_some(lane)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::{SongViews, read_view};
    use pm_song::Selector;

    fn letter(c: &str) -> Letter {
        Letter::parse(c).unwrap()
    }

    fn part(name: &str, channels: &[u8]) -> Part {
        Part {
            name: name.to_owned(),
            program: Some(0),
            selectors: channels.iter().map(|&c| Selector::channel(c)).collect(),
        }
    }

    /// Reads the first view of a views file's text as v3, as the store will.
    fn first_view(text: &str) -> View {
        let file: serde_json::Value = serde_json::from_str(text).unwrap();
        let version = file["views_version"].as_u64().unwrap_or(1) as u32;
        read_view(version, file["views"][0].clone()).unwrap()
    }

    #[test]
    fn a_v3_view_round_trips_and_leaves_its_defaults_out() {
        let view = View {
            name: "Hands".into(),
            by_channel: false,
            lanes: vec![
                ViewLane {
                    name: "Right hand".into(),
                    i_play: true,
                    ..ViewLane::new(letter("A"), &Lane::default())
                },
                ViewLane::new(
                    letter("B"),
                    &Lane {
                        drums: LaneDrums::Sounds,
                        simplify: LaneSimplify::On,
                        drawn: LaneInstrument::Staff,
                        clef: LaneClef::Grand,
                        ..Lane::default()
                    },
                ),
                ViewLane::new(
                    letter("C"),
                    &Lane {
                        shows: LaneShows::Chords,
                        from: ChordsFrom::Detected,
                        drawn: LaneInstrument::Guitar,
                        capo: LaneCapo::ALL[3],
                        hidden: true,
                        ..Lane::default()
                    },
                ),
            ],
            layout: Some("A:40|C".into()),
            wait_lane: Some(letter("B")),
            both_hands: false,
            second_wait_lane: None,
            parts: vec![
                PartSetting {
                    name: "Piano".into(),
                    channels: vec![0],
                    lane: Some(letter("A")),
                    muted: false,
                    solo: true,
                    color: Some((254, 111, 106)),
                    chord_part: true,
                },
                PartSetting {
                    name: "Bass".into(),
                    channels: vec![1],
                    lane: None,
                    muted: true,
                    solo: false,
                    color: None,
                    chord_part: false,
                },
            ],
            drum_muted: vec![false, true],
            drum_solo: vec![false, false],
        };
        let text = serde_json::to_string(&view).unwrap();
        assert_eq!(serde_json::from_str::<View>(&text).unwrap(), view);
        let json: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            json["lanes"][0],
            serde_json::json!({"letter": "A", "name": "Right hand", "i_play": true})
        );
        assert_eq!(
            json["lanes"][1],
            serde_json::json!({"letter": "B", "drums": "sounds", "simplify": "on", "drawn": "staff", "clef": "grand"})
        );
        assert_eq!(
            json["lanes"][2],
            serde_json::json!({
                "letter": "C", "shows": "chords", "from": "detected", "drawn": "guitar",
                "capo": "3", "hidden": true
            })
        );
        assert_eq!(
            json["parts"][0],
            serde_json::json!({
                "name": "Piano", "channels": [0], "lane": "A", "solo": true, "color": "#fe6f6a",
                "chord_part": true
            })
        );
        assert_eq!(
            json["parts"][1],
            serde_json::json!({"name": "Bass", "channels": [1], "lane": null, "muted": true})
        );
        assert!(json.get("by_channel").is_none());
        assert_eq!(json["layout"], "A:40|C");
        assert_eq!(json["wait_lane"], "B");
        assert_eq!(json["drum_solo"], serde_json::json!([false, false]));
        assert_eq!(json["drum_muted"], serde_json::json!([false, true]));
    }

    #[test]
    fn unknown_fields_and_names_are_read_past() {
        let view: View = serde_json::from_str(
            r#"{"name": "New", "future": 1, "lanes": [
                {"letter": "b", "shows": "hologram", "drawn": "banjo", "later": true}
            ], "parts": [{"name": "Piano", "lane": "Z", "glow": 3}]}"#,
        )
        .unwrap();
        assert_eq!(
            view.lanes(),
            [(letter("B"), Lane::default())],
            "unknown settings read as their defaults"
        );
        assert_eq!(view.parts[0].lane, None, "a lane it cannot read is none");
        assert!(
            serde_json::from_str::<View>(r#"{"name": "X", "lanes": [{"letter": "1"}]}"#).is_err()
        );
    }

    #[test]
    fn a_captured_view_puts_the_lanes_back_on_the_parts_it_finds() {
        let song = [part("Piano", &[0]), part("Bass", &[1]), part("Drums", &[9])];
        let mut lanes = Lanes::new(3);
        let a = lanes.put_on_new(0).unwrap();
        lanes.edit(a, |lane| {
            lane.name = "Right hand".into();
            lane.i_play = true;
        });
        let chords = lanes.add(LaneShows::Chords).unwrap();
        lanes.edit(chords, |lane| lane.from = ChordsFrom::Detected);
        let view = View::capture(
            "Hands".into(),
            &Capture {
                by_channel: true,
                parts: &song,
                lanes: &lanes,
                muted: &[false, true, false],
                solo: &[false, false, true],
                colors: &[None, Some((1, 2, 3)), None],
                chord_part: Some(1),
                drum_muted: &[true],
                drum_solo: &[false],
            },
        );
        assert!(view.by_channel);
        assert_eq!(view.part_lanes(), [Some(a), None, None]);
        assert!(view.parts[1].muted && view.parts[1].chord_part);
        assert_eq!(view.parts[1].color, Some((1, 2, 3)));
        assert!(view.parts[2].solo);
        assert_eq!(view.lanes().len(), 2);

        // The song since lists its parts the other way round and lost the drums.
        let later = [part("Bass", &[1]), part("Piano", &[0])];
        let found = crate::views::match_parts(&view.parts, &later);
        assert_eq!(found, [Some(1), Some(0), None]);
        assert_eq!(view.song_lanes(&found, 2), [None, Some(a)]);
        let mut back = Lanes::new(2);
        view.restore(&found, &mut back);
        assert_eq!(back.part_lane(1), Some(a));
        assert_eq!(back.lane(a), lanes.lane(a));
        assert_eq!(back.lane(chords), lanes.lane(chords));
    }

    #[test]
    fn a_view_keeps_both_hands_and_the_second_wait_lane() {
        let song = [part("Piano", &[0]), part("Bass", &[1]), part("Pad", &[2])];
        let mut lanes = Lanes::new(3);
        for p in 0..3 {
            lanes.put_on_new(p).unwrap();
        }
        lanes.set_both_hands(true);
        assert!(lanes.set_wait(letter("B")));
        assert!(lanes.set_second_wait(letter("C")));
        let view = captured(&song, &lanes);
        assert!(view.both_hands);
        assert_eq!(view.second_wait_lane, Some(letter("C")));
        let text = serde_json::to_string(&view).unwrap();
        let read: View = serde_json::from_str(&text).unwrap();
        let found = crate::views::match_parts(&read.parts, &song);
        let mut back = Lanes::new(3);
        read.restore(&found, &mut back);
        assert!(back.both_hands());
        assert_eq!(back.waits(), [Some(letter("B")), Some(letter("C"))]);
        // One hand writes neither.
        lanes.set_both_hands(false);
        let one = serde_json::to_string(&captured(&song, &lanes)).unwrap();
        assert!(
            !one.contains("both_hands") && !one.contains("second_wait_lane"),
            "{one}"
        );
        // Without the second lane named, the lowest other letter.
        let mut json: serde_json::Value = serde_json::from_str(&text).unwrap();
        json.as_object_mut().unwrap().remove("second_wait_lane");
        let older: View = serde_json::from_value(json).unwrap();
        let mut back = Lanes::new(3);
        older.restore(&found, &mut back);
        assert_eq!(back.waits(), [Some(letter("B")), Some(letter("A"))]);
    }

    #[test]
    fn a_view_keeps_the_wait_lane_and_an_older_one_waits_on_the_lowest_letter() {
        let song = [part("Piano", &[0]), part("Bass", &[1]), part("Pad", &[2])];
        let mut lanes = Lanes::new(3);
        lanes.add(LaneShows::Chords).unwrap();
        for p in 0..3 {
            lanes.put_on_new(p).unwrap();
        }
        assert!(lanes.set_wait(letter("C")));
        let view = View::capture(
            "Waits".into(),
            &Capture {
                by_channel: true,
                parts: &song,
                lanes: &lanes,
                muted: &[],
                solo: &[],
                colors: &[],
                chord_part: None,
                drum_muted: &[],
                drum_solo: &[],
            },
        );
        assert_eq!(view.wait_lane, Some(letter("C")));
        let text = serde_json::to_string(&view).unwrap();
        let read: View = serde_json::from_str(&text).unwrap();
        assert_eq!(read, view);
        let found = crate::views::match_parts(&read.parts, &song);
        let mut back = Lanes::new(3);
        read.restore(&found, &mut back);
        assert_eq!(back.wait(), Some(letter("C")));

        // Saved before the wait lane was kept: the lowest letter that can wait, not the chords.
        let mut json: serde_json::Value = serde_json::from_str(&text).unwrap();
        json.as_object_mut().unwrap().remove("wait_lane");
        let older: View = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(older.wait_lane, None);
        let mut back = Lanes::new(3);
        older.restore(&found, &mut back);
        assert_eq!(back.wait(), Some(letter("B")));

        // Naming a lane that cannot wait, or none there is, likewise.
        for named in ["A", "F", "Z"] {
            json["wait_lane"] = named.into();
            let view: View = serde_json::from_value(json.clone()).unwrap();
            let mut back = Lanes::new(3);
            view.restore(&found, &mut back);
            assert_eq!(back.wait(), Some(letter("B")), "{named}");
        }

        // No lane that can wait, none written.
        let mut chords = Lanes::new(3);
        chords.add(LaneShows::Chords).unwrap();
        let none = captured(&song, &chords);
        assert_eq!(none.wait_lane, None);
        assert!(!serde_json::to_string(&none).unwrap().contains("wait_lane"));
    }

    #[test]
    fn an_old_view_waits_on_its_lowest_lane_of_notes() {
        let view = first_view(V2);
        assert_eq!(view.wait_lane, Some(letter("A")));
    }

    /// A v2 file as the app's capture wrote it: Play, View, Hear and Off parts on cells 0, 2
    /// and 5, a chart on cell 6 drawn as a guitar, the lyrics alone on cell 8.
    const V2: &str = r##"{
        "views_version": 2,
        "title": "Demo",
        "views": [{
            "name": "Practice",
            "by_channel": false,
            "row_heights": [60, 40],
            "equal_boxes": true,
            "lane_names": ["Right hand", "", "Band"],
            "lane_hidden": [false, false, false, false, false, true],
            "lane_types": ["notes", "notes", "notes", "notes", "notes", "notes", "chart"],
            "lane_instruments": ["keys", "keys", "keys", "keys", "keys", "keys", "guitar"],
            "parts": [
                {"name": "Piano", "channels": [0], "played": true, "muted": true, "solo": false, "lane": 0},
                {"name": "Strings", "channels": [2], "played": true, "muted": false, "solo": false, "lane": 2, "color": "#fe6f6a"},
                {"name": "Guitar", "channels": [3], "played": true, "muted": true, "solo": false, "lane": 2},
                {"name": "Bass", "channels": [1], "played": false, "muted": false, "solo": true, "lane": 0, "chord_part": true},
                {"name": "Pad", "channels": [4], "played": false, "muted": true, "solo": false, "lane": 3},
                {"name": "Lead", "channels": [5], "played": true, "muted": false, "solo": false, "lane": 5}
            ],
            "lyrics_lane": 8,
            "lyrics_place": "lane",
            "drum_muted": [false, true],
            "drum_solo": [false, false]
        }]
    }"##;

    #[test]
    fn a_v2_view_puts_its_parts_on_lanes_lettered_in_cell_order() {
        let view = first_view(V2);
        let (a, b, c, d, e) = (
            letter("A"),
            letter("B"),
            letter("C"),
            letter("D"),
            letter("E"),
        );
        let lanes = view.lanes();
        let letters: Vec<Letter> = lanes.iter().map(|(l, _)| *l).collect();
        assert_eq!(letters, [a, b, c, d, e], "cells 0, 2, 5, 6 and 8");
        // Cell 0: Piano, Play alone: a lane the player plays, named.
        assert_eq!(lanes[0].1.name, "Right hand");
        assert!(lanes[0].1.i_play);
        // Cell 2: Strings (View) with Guitar (Play): not the player's; Guitar keeps its own Mute.
        assert_eq!(lanes[1].1.name, "Band");
        assert!(!lanes[1].1.i_play);
        // Cell 5: Lead, hidden.
        assert!(lanes[2].1.hidden && !lanes[2].1.i_play);
        // Cell 6: the chart, a lane of chords drawn as a guitar.
        assert_eq!(lanes[3].1.shows, LaneShows::Chords);
        assert_eq!(lanes[3].1.from, ChordsFrom::Chart);
        assert_eq!(lanes[3].1.drawn, LaneInstrument::Guitar);
        // Cell 8: the lyrics.
        assert_eq!(lanes[4].1.shows, LaneShows::Lyrics);

        assert_eq!(
            view.part_lanes(),
            [Some(a), Some(b), Some(b), None, None, Some(c)]
        );
        let muted: Vec<bool> = view.parts.iter().map(|p| p.muted).collect();
        assert_eq!(muted, [false, false, true, false, true, false]);
        assert!(
            view.parts[3].solo && view.parts[3].chord_part,
            "Hear keeps its Solo"
        );
        assert_eq!(view.parts[1].color, Some((254, 111, 106)));
        assert_eq!(view.drum_muted, [false, true]);
        // Nothing of the old shape is written back.
        let text = serde_json::to_string(&view).unwrap();
        for gone in [
            "row_heights",
            "equal_boxes",
            "lane_types",
            "lyrics_lane",
            "played",
        ] {
            assert!(!text.contains(gone), "{gone} in {text}");
        }
    }

    #[test]
    fn lyrics_on_a_cell_with_parts_take_the_lane_after_it() {
        let view = first_view(
            r#"{"views_version": 2, "views": [{"name": "Shared",
                "lyrics_lane": 1, "lyrics_place": "lane",
                "parts": [
                    {"name": "Piano", "played": true, "lane": 1},
                    {"name": "Bass", "played": true, "lane": 3}
                ]}]}"#,
        );
        let shows: Vec<LaneShows> = view.lanes().iter().map(|(_, l)| l.shows).collect();
        assert_eq!(
            shows,
            [LaneShows::Notes, LaneShows::Lyrics, LaneShows::Notes]
        );
        assert_eq!(view.part_lanes(), [Some(letter("A")), Some(letter("C"))]);
    }

    #[test]
    fn lyrics_left_to_the_view_panel_take_no_lane() {
        let view = first_view(
            r#"{"views_version": 2, "views": [{"name": "Plain", "lyrics_lane": 4,
                "parts": [{"name": "Piano", "played": true, "lane": 0}]}]}"#,
        );
        assert_eq!(view.lanes().len(), 1);
    }

    #[test]
    fn old_chord_lanes_keep_their_parts() {
        let view = first_view(
            r#"{"views_version": 2, "views": [{"name": "Chords",
                "lane_types": ["parts", "chord-part"],
                "lane_bass": ["off"], "lane_clefs": ["auto", "bass"],
                "parts": [
                    {"name": "Piano", "played": true, "muted": true, "lane": 0},
                    {"name": "Bass", "played": true, "lane": 1}
                ]}]}"#,
        );
        let lanes = view.lanes();
        assert_eq!(lanes[0].1.from, ChordsFrom::Detected);
        assert_eq!(lanes[0].1.bass, LaneBass::Off);
        assert_eq!(lanes[1].1.from, ChordsFrom::ChordPart);
        assert_eq!(lanes[1].1.clef, LaneClef::Bass);
        assert_eq!(view.part_lanes(), [Some(letter("A")), Some(letter("B"))]);
        // Play stays silent, now by its lane's I play.
        assert!(view.lanes()[0].1.i_play);
        assert!(!view.parts[0].muted);
        assert!(!view.parts[1].muted);
    }

    #[test]
    fn a_v1_view_is_read_through_its_3_by_3_cells() {
        // A 2 × 2 grid: old lanes 0, 1, 2, 3 stood on cells 0, 1, 4, 5.
        let view = first_view(
            r#"{"title": "Demo", "views": [{"name": "2x2", "lanes": 4, "grid": [2, 2],
                "lane_names": ["Top L", "Top R", "Bot L", "Bot R"],
                "lane_types": ["notes", "notes", "chart", "notes"],
                "lane_hidden": [false, false, false, true],
                "parts": [
                    {"name": "Piano", "played": true, "lane": 0},
                    {"name": "Synth", "played": true, "lane": 3},
                    {"name": "Bass", "played": true, "muted": true, "lane": 1},
                    {"name": "Guitar", "played": false, "lane": 2}
                ]}]}"#,
        );
        let lanes = view.lanes();
        let names: Vec<&str> = lanes.iter().map(|(_, l)| l.name.as_str()).collect();
        assert_eq!(names, ["Top L", "Top R", "Bot L", "Bot R"]);
        assert_eq!(lanes[2].1.shows, LaneShows::Chords);
        assert!(lanes[1].1.i_play);
        assert!(lanes[3].1.hidden);
        assert_eq!(
            view.part_lanes(),
            [
                Some(letter("A")),
                Some(letter("D")),
                Some(letter("B")),
                None
            ]
        );
    }

    #[test]
    fn past_six_lanes_parts_go_on_none() {
        let parts: Vec<String> = (0..8)
            .map(|i| format!(r#"{{"name": "P{i}", "played": true, "lane": {}}}"#, i * 2))
            .collect();
        let view = first_view(&format!(
            r#"{{"views_version": 2, "views": [{{"name": "Many", "parts": [{}]}}]}}"#,
            parts.join(",")
        ));
        assert_eq!(view.lanes().len(), 6);
        assert_eq!(view.part_lanes()[5], Some(letter("F")));
        assert_eq!(view.part_lanes()[6..], [None, None]);
    }

    /// The stage the layout tests sync on.
    const STAGE: (f32, f32) = (1200.0, 600.0);

    /// A view captured of `lanes` on the parts of `song`, nothing else switched.
    fn captured(song: &[Part], lanes: &Lanes) -> View {
        View::capture(
            "Layout".into(),
            &Capture {
                by_channel: true,
                parts: song,
                lanes,
                muted: &[],
                solo: &[],
                colors: &[],
                chord_part: None,
                drum_muted: &[],
                drum_solo: &[],
            },
        )
    }

    #[test]
    fn a_views_layout_round_trips() {
        let song = [part("Piano", &[0]), part("Bass", &[1]), part("Pad", &[2])];
        let mut lanes = Lanes::new(3);
        for p in 0..3 {
            lanes.put_on_new(p).unwrap();
        }
        lanes.set_layout(Layout::parse("A:30|(B/C)").unwrap());
        lanes.sync_layout(STAGE);
        // A gone lane's box, kept for its comeback, is not written.
        lanes.put(2, None);
        lanes.sync_layout(STAGE);
        assert!(lanes.layout().contains(letter("C")));
        let view = captured(&song, &lanes);
        assert_eq!(view.layout.as_deref(), Some("A:30|B"));

        let text = serde_json::to_string(&view).unwrap();
        let read: View = serde_json::from_str(&text).unwrap();
        assert_eq!(read, view);
        let found = crate::views::match_parts(&read.parts, &song);
        let mut back = Lanes::new(3);
        read.restore(&found, &mut back);
        assert_eq!(back.layout().to_text(), "A:30|B");
        back.sync_layout(STAGE);
        assert_eq!(back.layout().to_text(), "A:30|B", "in step already");

        // No lane, no layout written.
        assert_eq!(captured(&song, &Lanes::new(3)).layout, None);
    }

    #[test]
    fn a_layout_that_does_not_read_leaves_the_default_shape() {
        let view: View = serde_json::from_str(
            r#"{"name": "Bad", "layout": "A|1",
                "lanes": [{"letter": "A"}, {"letter": "B"}],
                "parts": [{"name": "Piano", "lane": "A"}, {"name": "Bass", "lane": "B"}]}"#,
        )
        .unwrap();
        assert_eq!(view.layout(), None);
        let song = [part("Piano", &[]), part("Bass", &[])];
        let found = crate::views::match_parts(&view.parts, &song);
        let mut lanes = Lanes::new(2);
        view.restore(&found, &mut lanes);
        assert!(lanes.layout().is_empty());
        lanes.sync_layout(STAGE);
        assert_eq!(lanes.layout().to_text(), "A|B");
    }

    #[test]
    fn an_old_view_takes_the_default_shape() {
        let view = first_view(V2);
        assert_eq!(view.layout, None);
        let text = serde_json::to_string(&view).unwrap();
        assert!(!text.contains("layout"), "{text}");
        let song = [
            part("Piano", &[0]),
            part("Strings", &[2]),
            part("Lead", &[5]),
        ];
        let found = crate::views::match_parts(&view.parts, &song);
        let mut lanes = Lanes::new(3);
        view.restore(&found, &mut lanes);
        lanes.sync_layout(STAGE);
        let mut default = Layout::default();
        for (letter, _) in lanes.iter() {
            default.add(letter, STAGE);
        }
        assert_eq!(lanes.layout(), &default);
        assert_eq!(lanes.layout().letters().len(), lanes.count());
    }

    #[test]
    fn a_views_file_is_written_as_v3() {
        let read: SongViews = serde_json::from_str(V2).unwrap();
        let text = serde_json::to_string(&read).unwrap();
        let json: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(json["views_version"], 3);
        assert_eq!(json["views"][0]["lanes"][0]["letter"], "A");
        assert_eq!(json["views"][0]["parts"][0]["lane"], "A");
        assert_eq!(
            first_view(&text),
            first_view(V2),
            "the file written reads back as the old file did"
        );
    }
}
