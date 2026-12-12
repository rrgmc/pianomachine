//! Song views: a song's parts as the player set them, saved by name and put back with one pick.
//!
//! A view belongs to the song, the SHA-256 of its file's bytes (the Package Builder's song id), so
//! it follows the song into every package holding the same file and works for a loose file. The
//! views are the player's: one file a song, `<hash>.json`, in the views folder, never in a package.
//! The views folder is `PianoMachine/Views` in the person's documents unless they choose another,
//! so a folder a cloud drive syncs keeps their computers in step with nothing to export.
//! `PM_VIEWS` names another folder for the run, and set but empty keeps none, as `PM_SETTINGS`
//! does.
//!
//! A folder can still be copied to and from by hand: [`Store::export`] writes every song's file
//! into one, and [`Store::plan_import`] reads one. Where the views here of a song differ from the
//! folder's, the player chooses to append or to overwrite ([`Store::import`]); there is no
//! automatic merge.
//!
//! The files are written in views schema v3 ([`v3`]: lanes by letter, each part's lane or none);
//! v1 and v2 files are still read. Until the app keeps its parts on lanes, it holds a view in the
//! old shape ([`View`]): a v3 view read is turned into it and turned back into v3 when written.

pub mod v3;

use std::path::{Path, PathBuf};

use pm_display::color::Rgb;
use pm_display::{LaneShows, LaneType, Letter, LyricsPlace};
use pm_song::Part;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The environment variable naming the folder this run's views live in.
pub const ENV: &str = "PM_VIEWS";

/// The views shape this build writes: v3, lanes by letter ([`v3::View`]). v2 was the 4 × 4 grid's
/// cells, v1 a 3 × 3 grid's lanes in order.
pub const CURRENT_VIEWS_VERSION: u32 = 3;

/// Legacy version assumed when a views file predates the `views_version` key.
fn legacy_views_version() -> u32 {
    1
}

fn one() -> u8 {
    1
}

/// Serializes and deserializes an optional [`Rgb`] as a `#rrggbb` hex string, omitted when `None`.
mod opt_hex_color {
    use pm_display::color::Rgb;
    use serde::{Deserialize, Deserializer, Serializer, de};

    pub fn serialize<S: Serializer>(color: &Option<Rgb>, s: S) -> Result<S::Ok, S::Error> {
        match color {
            Some((r, g, b)) => s.serialize_str(&format!("#{r:02x}{g:02x}{b:02x}")),
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Rgb>, D::Error> {
        let Some(text) = Option::<String>::deserialize(d)? else {
            return Ok(None);
        };
        let hex = text
            .strip_prefix('#')
            .filter(|h| h.len() == 6)
            .ok_or_else(|| de::Error::custom(format!("expected #rrggbb color, got {text:?}")))?;
        let byte = |range: std::ops::Range<usize>| {
            u8::from_str_radix(&hex[range], 16)
                .map_err(|_| de::Error::custom(format!("invalid hex color {text:?}")))
        };
        Ok(Some((byte(0..2)?, byte(2..4)?, byte(4..6)?)))
    }
}

/// Whether every entry of `flags` is false, as hidden lanes left out when written.
fn all_false(flags: &[bool]) -> bool {
    flags.iter().all(|&f| !f)
}

/// Whether `n` is 0, as a lane left out when written.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes a reference"
)]
fn is_zero(n: &u8) -> bool {
    *n == 0
}

/// Where a view puts a song's lyrics: [`LyricsPlace`] as it is written, by name.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LyricsPlaceSetting {
    /// Where the View panel's switch puts them.
    #[default]
    Default,
    /// On a lane of their own.
    Lane,
    /// Nowhere.
    Off,
}

impl LyricsPlaceSetting {
    /// Whether it is the place a song opens with, which is left out when written.
    #[expect(
        clippy::trivially_copy_pass_by_ref,
        reason = "serde passes a reference"
    )]
    fn is_default(&self) -> bool {
        *self == Self::Default
    }
}

impl From<LyricsPlace> for LyricsPlaceSetting {
    fn from(place: LyricsPlace) -> Self {
        match place {
            LyricsPlace::Default => Self::Default,
            LyricsPlace::Lane => Self::Lane,
            LyricsPlace::Off => Self::Off,
        }
    }
}

impl From<LyricsPlaceSetting> for LyricsPlace {
    fn from(place: LyricsPlaceSetting) -> Self {
        match place {
            LyricsPlaceSetting::Default => Self::Default,
            LyricsPlaceSetting::Lane => Self::Lane,
            LyricsPlaceSetting::Off => Self::Off,
        }
    }
}

/// Whether `name` is a song id: 64 lowercase hex digits.
fn is_hash(name: &str) -> bool {
    name.len() == 64 && name.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// A song's views, as its file holds them. Read from v1, v2 or v3 (every field defaulted, and
/// fields this build does not know read past), and written as v3.
#[derive(Debug, Clone, PartialEq)]
pub struct SongViews {
    /// Which views shape the views are in: [`CURRENT_VIEWS_VERSION`] once read, and as written.
    pub views_version: u32,
    /// The song's title when last saved, for a person reading the folder; never matched.
    pub title: String,
    /// The views, in the order the list shows them.
    pub views: Vec<View>,
}

/// A views file as it is read: its views left as JSON until the version says how to read them.
#[derive(Deserialize)]
struct FileIn {
    #[serde(default = "legacy_views_version")]
    views_version: u32,
    #[serde(default)]
    title: String,
    #[serde(default)]
    views: Vec<serde_json::Value>,
}

/// A views file as it is written: v3.
#[derive(Serialize)]
struct FileOut<'a> {
    views_version: u32,
    title: &'a str,
    views: Vec<v3::View>,
}

impl<'de> Deserialize<'de> for SongViews {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let file = FileIn::deserialize(d)?;
        let views = file
            .views
            .into_iter()
            .map(|view| read_old_view(file.views_version, view))
            .collect::<Result<_, _>>()
            .map_err(serde::de::Error::custom)?;
        Ok(Self {
            views_version: CURRENT_VIEWS_VERSION,
            title: file.title,
            views,
        })
    }
}

impl Serialize for SongViews {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        FileOut {
            views_version: CURRENT_VIEWS_VERSION,
            title: &self.title,
            views: self.views.iter().map(v3::View::from_old).collect(),
        }
        .serialize(s)
    }
}

/// A view of a file written in views shape `version`, as v3: a v1 or v2 view converted by
/// [`v3::View::from_old`] (a v1 view's 3 × 3 lanes moved to 4 × 4 cells first). What the app
/// reads a view with once it keeps its parts on lanes.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the app reads v3 views once it keeps lanes")
)]
pub fn read_view(version: u32, view: serde_json::Value) -> serde_json::Result<v3::View> {
    if version >= 3 {
        return serde_json::from_value(view);
    }
    read_old_view(version, view).map(|old| v3::View::from_old(&old))
}

/// A view of a file written in views shape `version`, in the shape the app holds today: a v1
/// view's lanes moved to 4 × 4 cells, a v3 view's lanes put on cells by letter (A on cell 0).
fn read_old_view(version: u32, view: serde_json::Value) -> serde_json::Result<View> {
    if version >= 3 {
        let view: v3::View = serde_json::from_value(view)?;
        return Ok(View::from(&view));
    }
    let mut view: View = serde_json::from_value(view)?;
    if version < 2 {
        view.migrate_v1_to_v2();
    }
    Ok(view)
}

impl Default for SongViews {
    fn default() -> Self {
        Self {
            views_version: CURRENT_VIEWS_VERSION,
            title: String::new(),
            views: Vec::new(),
        }
    }
}

impl SongViews {
    /// The views as read: reading already moves a v1 view's lanes to 4 × 4 cells and puts a v3
    /// view in the shape the app holds, so nothing is left to do. Kept for its callers.
    #[must_use]
    pub fn migrate(self) -> Self {
        self
    }
}

/// One view as v1 and v2 kept it, and as the app holds it until it keeps its parts on lanes: how
/// the parts are grouped, each part's switches and 4 × 4 cell, and the drum tracks. Written as
/// [`v3::View`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    /// What the list calls it.
    pub name: String,
    /// Whether a packaged song's parts are by channel rather than curated.
    #[serde(default)]
    pub by_channel: bool,
    /// Legacy (v1): how many lanes there were; read for migration and never written.
    #[serde(default = "one", skip_serializing)]
    pub lanes: u8,
    /// Legacy (v1): how many lanes stood on a row; read for migration and never written.
    #[serde(default, skip_serializing)]
    pub row_lanes: u8,
    /// Legacy (v1): the 3 × 3 grid shape; read for migration and never written.
    #[serde(default, skip_serializing)]
    pub grid: Vec<u8>,
    /// How tall each active row is drawn, in percent of the height from the top; left out while
    /// the rows share it evenly, and read as even where it does not say one share a row.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub row_heights: Vec<u8>,
    /// Whether every lane is a box of the same width, its keys fitted inside, rather than as
    /// wide as its keys ask; left out while off.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub equal_boxes: bool,
    /// Each lane's name, indexed by 4 × 4 cell (`0..16`), trimmed of trailing empty entries;
    /// left out when no lane has one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lane_names: Vec<String>,
    /// Whether each lane is hidden on the stage, indexed by 4 × 4 cell (`0..16`), trimmed of
    /// trailing `false` entries; left out when every lane is shown.
    #[serde(default, skip_serializing_if = "all_false")]
    pub lane_hidden: Vec<bool>,
    /// What each lane shows, indexed by 4 × 4 cell (`0..16`), as `pm_display::LaneType` names it
    /// (`notes`, `chart`, `parts`, `chord-part`); left out when every lane shows its parts' notes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lane_types: Vec<String>,
    /// Whether each lane of chords shows a slash chord's bass, indexed by 4 × 4 cell (`0..16`),
    /// as `pm_display::LaneBass` names it (`auto`, `on`, `off`); empty while every lane follows
    /// the View panel.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lane_bass: Vec<String>,
    /// What each lane of chords is drawn as, indexed by 4 × 4 cell (`0..16`), as
    /// `pm_display::LaneInstrument` names it (`keys`, `guitar`, `ukulele`, `staff`, `names`); empty while
    /// every lane is drawn on keys.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lane_instruments: Vec<String>,
    /// Which clef each staff chord lane uses, indexed by 4 × 4 cell (`0..16`), as
    /// `pm_display::LaneClef` names it (`auto`, `treble`, `bass`); empty while every lane is auto.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lane_clefs: Vec<String>,
    /// Each part's switches, found again by its name and channels.
    #[serde(default)]
    pub parts: Vec<PartSetting>,
    /// The 4 × 4 cell the Lyrics line is on, from 0 (`0..16`); left out when the first.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub lyrics_lane: u8,
    /// Where the Lyrics line puts the lyrics; left out when the View panel's switch decides it.
    #[serde(default, skip_serializing_if = "LyricsPlaceSetting::is_default")]
    pub lyrics_place: LyricsPlaceSetting,
    /// Whether each drum track is muted, in the tracks' order.
    #[serde(default)]
    pub drum_muted: Vec<bool>,
    /// Whether each drum track is soloed, in the tracks' order.
    #[serde(default)]
    pub drum_solo: Vec<bool>,
}

impl View {
    /// Remaps legacy v1 sequential lane indices (on a 3 × 3 grid) into v2 4 × 4 cell indices
    /// (`row * 4 + col`).
    fn migrate_v1_to_v2(&mut self) {
        const OLD_SIDE: u8 = 3;
        const OLD_MAX: u8 = 9;
        let lanes = self.lanes.clamp(1, OLD_MAX);
        // Reconstruct the old 3 × 3 rows just as v1 `view_grid` did.
        let mut rows: Vec<u8> = if self.grid.is_empty() {
            let across = if self.row_lanes == 0
                || self.row_lanes > OLD_SIDE
                || lanes.div_ceil(self.row_lanes) > OLD_SIDE
            {
                lanes.div_ceil(lanes.div_ceil(OLD_SIDE))
            } else {
                self.row_lanes
            };
            let mut r = Vec::new();
            let mut left = lanes;
            while left > 0 {
                let take = left.min(across);
                r.push(take);
                left -= take;
            }
            r
        } else {
            let mut r = Vec::new();
            let mut left = OLD_MAX;
            for &row in &self.grid {
                let row = row.min(OLD_SIDE).min(left);
                if row == 0 || r.len() >= usize::from(OLD_SIDE) {
                    continue;
                }
                r.push(row);
                left -= row;
            }
            if r.is_empty() {
                r.push(1);
            }
            let mut have: u8 = r.iter().sum();
            while have < lanes {
                if let Some(slot) = r.iter_mut().rev().find(|w| **w < OLD_SIDE) {
                    *slot += 1;
                } else {
                    r.push(1);
                }
                have += 1;
            }
            while have > lanes {
                if let Some(last) = r.last_mut() {
                    *last -= 1;
                    if *last == 0 {
                        r.pop();
                    }
                }
                have -= 1;
            }
            r
        };
        if rows.is_empty() {
            rows.push(1);
        }
        let mut map = Vec::with_capacity(usize::from(lanes));
        for (r, &count) in rows.iter().enumerate() {
            for c in 0..count {
                map.push(r as u8 * pm_display::GRID_SIDE + c);
            }
        }
        let remap_idx = |old: u8| -> u8 {
            let idx = usize::from(old.min(lanes - 1));
            map.get(idx).copied().unwrap_or(0)
        };
        for part in &mut self.parts {
            part.lane = remap_idx(part.lane);
        }
        self.lyrics_lane = remap_idx(self.lyrics_lane);
        fn remap_vec<T: Default>(
            old: Vec<T>,
            map: &[u8],
            is_default: impl Fn(&T) -> bool,
        ) -> Vec<T> {
            if old.is_empty() {
                return Vec::new();
            }
            let mut out: Vec<T> = (0..usize::from(pm_display::Screen::MAX_LANES))
                .map(|_| T::default())
                .collect();
            for (i, val) in old.into_iter().enumerate() {
                if let Some(&dst) = map.get(i) {
                    out[usize::from(dst)] = val;
                }
            }
            while out.last().is_some_and(&is_default) {
                out.pop();
            }
            out
        }
        self.lane_names = remap_vec(std::mem::take(&mut self.lane_names), &map, String::is_empty);
        self.lane_hidden = remap_vec(std::mem::take(&mut self.lane_hidden), &map, |&b| !b);
        self.lane_types = remap_vec(std::mem::take(&mut self.lane_types), &map, |s| {
            s.is_empty() || s == "notes"
        });
        self.lane_bass = remap_vec(std::mem::take(&mut self.lane_bass), &map, |s| {
            s.is_empty() || s == "auto"
        });
        self.lane_instruments = remap_vec(std::mem::take(&mut self.lane_instruments), &map, |s| {
            s.is_empty() || s == "keys"
        });
        self.lane_clefs = remap_vec(std::mem::take(&mut self.lane_clefs), &map, |s| {
            s.is_empty() || s == "auto"
        });
        self.lanes = 1;
        self.row_lanes = 0;
        self.grid.clear();
    }
}

/// `list` without its trailing entries equal to `empty`.
fn trimmed<T: Clone + PartialEq>(list: &[T], empty: &T) -> Vec<T> {
    let keep = list.iter().rposition(|t| t != empty).map_or(0, |at| at + 1);
    list[..keep].to_vec()
}

/// A v3 view in the shape the app holds until it keeps its parts on lanes: lane A on cell 0, B on
/// cell 1 and so on; a part on a lane played on its cell, muted by its own Mute or the lane's I
/// play and soloed by its own Solo or the lane's; a part on none not played; a lane of chords
/// typed by its source; the lane of lyrics the Lyrics line's own cell. Goes once the app holds
/// [`v3::View`].
impl From<&v3::View> for View {
    fn from(view: &v3::View) -> Self {
        let lanes = view.lanes();
        let lane = |letter: Letter| {
            lanes
                .iter()
                .find(|(l, _)| *l == letter)
                .map(|(_, lane)| lane)
        };
        let mut names = vec![String::new(); Letter::COUNT];
        let mut hidden = [false; Letter::COUNT];
        let mut types = [LaneType::Notes; Letter::COUNT];
        let mut bass = [pm_display::LaneBass::Auto; Letter::COUNT];
        let mut drawn = [pm_display::LaneInstrument::Keys; Letter::COUNT];
        let mut clefs = [pm_display::LaneClef::Auto; Letter::COUNT];
        let mut lyrics = None;
        for (letter, lane) in &lanes {
            let i = letter.index();
            names[i].clone_from(&lane.name);
            hidden[i] = lane.hidden;
            if lane.shows == LaneShows::Chords {
                types[i] = lane.from.lane_type();
            }
            if lane.shows == LaneShows::Lyrics {
                lyrics = Some(i as u8);
            }
            bass[i] = lane.bass;
            drawn[i] = lane.drawn;
            clefs[i] = lane.clef;
        }
        let parts = view
            .parts
            .iter()
            .map(|part| {
                let on = part
                    .lane
                    .and_then(|letter| lane(letter).filter(|l| l.sounds()).map(|l| (letter, l)));
                PartSetting {
                    name: part.name.clone(),
                    channels: part.channels.clone(),
                    played: on.is_some(),
                    muted: part.muted || on.is_some_and(|(_, l)| l.i_play),
                    solo: part.solo || on.is_some_and(|(_, l)| l.solo),
                    lane: on.map_or(0, |(letter, _)| letter.index() as u8),
                    color: part.color,
                    chord_part: part.chord_part,
                }
            })
            .collect();
        let names_of = |list: Vec<&'static str>, empty: &'static str| -> Vec<String> {
            trimmed(&list, &empty)
                .into_iter()
                .map(str::to_owned)
                .collect()
        };
        Self {
            name: view.name.clone(),
            by_channel: view.by_channel,
            lanes: 1,
            row_lanes: 0,
            grid: Vec::new(),
            row_heights: Vec::new(),
            equal_boxes: false,
            lane_names: trimmed(&names, &String::new()),
            lane_hidden: trimmed(&hidden, &false),
            lane_types: names_of(types.iter().map(|t| t.name()).collect(), "notes"),
            lane_bass: names_of(bass.iter().map(|b| b.name()).collect(), "auto"),
            lane_instruments: names_of(drawn.iter().map(|d| d.name()).collect(), "keys"),
            lane_clefs: names_of(clefs.iter().map(|c| c.name()).collect(), "auto"),
            parts,
            lyrics_lane: lyrics.unwrap_or(0),
            lyrics_place: if lyrics.is_some() {
                LyricsPlaceSetting::Lane
            } else {
                LyricsPlaceSetting::Default
            },
            drum_muted: view.drum_muted.clone(),
            drum_solo: view.drum_solo.clone(),
        }
    }
}

/// A part's switches in a view, and what finds the part again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartSetting {
    /// The part's name when saved.
    pub name: String,
    /// The channels its selectors take notes from, sorted.
    #[serde(default)]
    pub channels: Vec<u8>,
    /// Whether the player plays it.
    #[serde(default)]
    pub played: bool,
    /// Whether it is silent.
    #[serde(default)]
    pub muted: bool,
    /// Whether it is soloed.
    #[serde(default)]
    pub solo: bool,
    /// The lane it falls on, from 0.
    #[serde(default)]
    pub lane: u8,
    /// The player's color override for this part, as `#rrggbb`; left out when using the part's
    /// automatic kind color.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "opt_hex_color"
    )]
    pub color: Option<Rgb>,
    /// Whether it is the song's chord part, chosen by the player; left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub chord_part: bool,
}

/// The channels `part`'s selectors take notes from, sorted and once each.
pub fn channels(part: &Part) -> Vec<u8> {
    let mut channels: Vec<u8> = part.selectors.iter().map(|s| s.channel).collect();
    channels.sort_unstable();
    channels.dedup();
    channels
}

/// A part as a view saved it: what finds it again in the song.
pub trait Saved {
    /// The part's name when saved.
    fn name(&self) -> &str;
    /// The channels its selectors took notes from, sorted.
    fn channels(&self) -> &[u8];
}

impl Saved for PartSetting {
    fn name(&self) -> &str {
        &self.name
    }

    fn channels(&self) -> &[u8] {
        &self.channels
    }
}

/// Whether a saved part (its name and channels) answers to a song part's, in one of
/// [`match_parts`]' passes.
type Same = fn(&str, &[u8], &str, &[u8]) -> bool;

/// Which of `parts` each of `saved` is, by what it is rather than by its place in the list: its
/// name and channels both, else its channels alone, else its name alone, each only when one part
/// left answers. A song part is taken once; `None` is a part the song no longer has.
pub fn match_parts<S: Saved>(saved: &[S], parts: &[Part]) -> Vec<Option<usize>> {
    let keys: Vec<(&str, Vec<u8>)> = parts
        .iter()
        .map(|p| (p.name.as_str(), channels(p)))
        .collect();
    let mut found: Vec<Option<usize>> = vec![None; saved.len()];
    let mut taken = vec![false; parts.len()];
    let passes: [Same; 3] = [
        |name, channels, their_name, theirs| name == their_name && channels == theirs,
        |_, channels, _, theirs| channels == theirs,
        |name, _, their_name, _| name == their_name,
    ];
    for same in passes {
        for (i, setting) in saved.iter().enumerate() {
            if found[i].is_some() {
                continue;
            }
            let mut candidates = keys.iter().enumerate().filter(|(p, (name, channels))| {
                !taken[*p] && same(setting.name(), setting.channels(), name, channels)
            });
            if let (Some((p, _)), None) = (candidates.next(), candidates.next()) {
                found[i] = Some(p);
                taken[p] = true;
            }
        }
    }
    found
}

/// `name`, or with " 2", " 3"… after it, so it is none of `used`.
pub fn unused_name(name: &str, used: &[&str]) -> String {
    if !used.contains(&name) {
        return name.to_owned();
    }
    (2..)
        .map(|n| format!("{name} {n}"))
        .find(|candidate| !used.contains(&candidate.as_str()))
        .unwrap_or_else(|| name.to_owned())
}

/// `path` short enough for a line of a list or a notice; shared with the song folders' list.
pub use pm_machine_core::song_folder::short_path;

/// "`word` N" for the next view (`word` is "View" in the language spoken), N one more than the
/// views there are, or past it when that name is used.
pub fn next_name(views: &SongViews, word: &str) -> String {
    let used: Vec<&str> = views.views.iter().map(|v| v.name.as_str()).collect();
    (views.views.len() + 1..)
        .map(|n| format!("{word} {n}"))
        .find(|candidate| !used.contains(&candidate.as_str()))
        .unwrap_or_else(|| word.to_owned())
}

/// What a folder brought, read when Import is pressed and written once the player has chosen.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImportPlan {
    /// Songs with no views on this device: taken as they are.
    pub new: Vec<(String, SongViews)>,
    /// Songs whose views here are the same as the folder's: nothing to do.
    pub same: usize,
    /// Songs whose views here differ from the folder's: append or overwrite.
    pub differ: Vec<(String, SongViews)>,
    /// Files in the folder that are not views, or do not parse.
    pub unreadable: usize,
}

/// What an import wrote.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Imported {
    /// Songs that had no views here.
    pub new: usize,
    /// Songs whose views here were appended to or overwritten.
    pub changed: usize,
}

/// What views read off a QR code did to a song's views here.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Received {
    /// Views of names the song had none of here: added after its views.
    pub added: usize,
    /// Views of names it had, which differed: replaced where they stood.
    pub replaced: usize,
    /// Views it had already, the same.
    pub same: usize,
}

impl Received {
    /// Whether anything here changed.
    pub fn changed(self) -> bool {
        self.added + self.replaced > 0
    }
}

/// The views folder, or none.
#[derive(Debug, Clone, Default)]
pub struct Store {
    dir: Option<PathBuf>,
}

/// This run's views folder: `PM_VIEWS` when set (empty keeps none), else `chosen`, the folder the
/// person chose, else [`default_folder`]; `None` when this run keeps none.
pub fn folder(chosen: Option<&str>) -> Option<PathBuf> {
    if let Some(named) = std::env::var_os(ENV) {
        return (!named.is_empty()).then(|| PathBuf::from(named));
    }
    if cfg!(test) {
        return None;
    }
    chosen
        .filter(|chosen| !chosen.is_empty())
        .map(PathBuf::from)
        .or_else(default_folder)
}

/// The views folder when the person has not chosen one: `PianoMachine/Views` in their documents,
/// which a cloud drive often syncs already; on a device `Views` in the folder the person can reach
/// ([`pm_machine_core::folders::device_dirs`]): the app's own documents on iOS, which the Files app
/// shows, and its external files folder on Android; none where there is no documents folder.
pub fn default_folder() -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    if let Some(dirs) = pm_machine_core::folders::device_dirs() {
        return Some(dirs.documents.join("Views"));
    }
    directories::UserDirs::new()
        .and_then(|dirs| dirs.document_dir().map(Path::to_path_buf))
        .map(|documents| documents.join("PianoMachine").join("Views"))
}

/// The views in `file`; none when it is missing, and when it does not parse, which moves it aside
/// as `.json.bad`. A v1 view's lanes are moved to 4 × 4 cells as it is read.
fn read_file(file: &Path) -> SongViews {
    match std::fs::read_to_string(file) {
        Ok(text) => serde_json::from_str::<SongViews>(&text)
            .map(SongViews::migrate)
            .unwrap_or_else(|error| {
                let broken = file.with_extension("json.bad");
                tracing::error!(%error, kept = %broken.display(), "a views file could not be read");
                let _ = std::fs::rename(file, &broken);
                SongViews::default()
            }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => SongViews::default(),
        Err(error) => {
            tracing::error!(%error, file = %file.display(), "a views file could not be opened");
            SongViews::default()
        }
    }
}

/// Writes `views` to `file`, stamped with this build's version: a temporary file and then a
/// rename, so an interrupted write cannot leave half a file.
fn write_file(file: &Path, views: &SongViews) -> std::io::Result<()> {
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let stamped = SongViews {
        views_version: CURRENT_VIEWS_VERSION,
        ..views.clone()
    };
    let mut text = serde_json::to_string_pretty(&stamped)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    text.push('\n');
    let temporary = file.with_extension("json.tmp");
    std::fs::write(&temporary, text)?;
    std::fs::rename(&temporary, file)
}

/// The song ids of the views files in `dir`.
fn hashes_in(dir: &Path) -> std::io::Result<Vec<String>> {
    let mut hashes = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "json")
            && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
            && is_hash(stem)
        {
            hashes.push(stem.to_owned());
        }
    }
    hashes.sort();
    Ok(hashes)
}

impl Store {
    /// This run's store: [`folder`]'s, with the folder the person chose.
    pub fn open(chosen: Option<&str>) -> Self {
        Self {
            dir: folder(chosen),
        }
    }

    /// A store in `dir`.
    pub fn at(dir: PathBuf) -> Self {
        Self { dir: Some(dir) }
    }

    /// The views folder, if this run keeps views.
    pub fn dir(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    /// Whether the folder holds any song's views.
    pub fn has_views(&self) -> bool {
        self.dir
            .as_deref()
            .and_then(|dir| hashes_in(dir).ok())
            .is_some_and(|hashes| !hashes.is_empty())
    }

    /// Whether this run keeps views at all.
    pub fn keeps(&self) -> bool {
        self.dir.is_some()
    }

    fn file(&self, hash: &str) -> Option<PathBuf> {
        self.dir
            .as_ref()
            .map(|dir| dir.join(format!("{hash}.json")))
    }

    /// The views of the song `hash`; none when it has none or the run keeps none.
    pub fn load(&self, hash: &str) -> SongViews {
        self.file(hash)
            .map_or_else(SongViews::default, |file| read_file(&file))
    }

    /// Keeps `views` as the song `hash`'s; with none left, its file goes.
    pub fn save(&self, hash: &str, views: &SongViews) -> std::io::Result<()> {
        let Some(file) = self.file(hash) else {
            return Ok(());
        };
        if views.views.is_empty() {
            return match std::fs::remove_file(&file) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            };
        }
        write_file(&file, views)
    }

    /// Writes every song's views into `to`, a file a song; says how many songs.
    pub fn export(&self, to: &Path) -> std::io::Result<usize> {
        let Some(dir) = &self.dir else {
            return Ok(0);
        };
        let hashes = match hashes_in(dir) {
            Ok(hashes) => hashes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(error),
        };
        let mut written = 0;
        for hash in hashes {
            let views = self.load(&hash);
            if !views.views.is_empty() {
                write_file(&to.join(format!("{hash}.json")), &views)?;
                written += 1;
            }
        }
        Ok(written)
    }

    /// Reads the views files in `from` and sorts their songs by what importing them would do.
    pub fn plan_import(&self, from: &Path) -> std::io::Result<ImportPlan> {
        let mut plan = ImportPlan::default();
        for entry in std::fs::read_dir(from)? {
            let path = entry?.path();
            if path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            let hash = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let theirs = std::fs::read_to_string(&path)
                .ok()
                .and_then(|text| serde_json::from_str::<SongViews>(&text).ok())
                .map(SongViews::migrate);
            let (true, Some(theirs)) = (is_hash(hash), theirs) else {
                plan.unreadable += 1;
                continue;
            };
            if theirs.views.is_empty() {
                continue;
            }
            let mine = self.load(hash);
            if mine.views.is_empty() {
                plan.new.push((hash.to_owned(), theirs));
            } else if mine.views == theirs.views {
                plan.same += 1;
            } else {
                plan.differ.push((hash.to_owned(), theirs));
            }
        }
        plan.new.sort_by(|a, b| a.0.cmp(&b.0));
        plan.differ.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(plan)
    }

    /// Takes the views of song `hash` read off a QR code: each replaces the view of its name here,
    /// or is added after the song's views when it has none of that name. **Nothing here is taken
    /// away**, so a view made on this device only stays, and the same code read twice changes
    /// nothing the second time.
    pub fn receive(&self, hash: &str, theirs: &SongViews) -> std::io::Result<Received> {
        let mut mine = self.load(hash);
        let mut done = Received::default();
        for view in &theirs.views {
            match mine.views.iter_mut().find(|v| v.name == view.name) {
                Some(here) if here == view => done.same += 1,
                Some(here) => {
                    *here = view.clone();
                    done.replaced += 1;
                }
                None => {
                    mine.views.push(view.clone());
                    done.added += 1;
                }
            }
        }
        if mine.title.is_empty() {
            mine.title.clone_from(&theirs.title);
        }
        if done.changed() {
            self.save(hash, &mine)?;
        }
        Ok(done)
    }

    /// Writes what `plan` brought: the new songs as they are, and the songs that differ appended
    /// to (a view already here is not added twice, and a name already used gets " 2") or, with
    /// `overwrite`, replaced.
    pub fn import(&self, plan: &ImportPlan, overwrite: bool) -> std::io::Result<Imported> {
        let mut done = Imported::default();
        for (hash, theirs) in &plan.new {
            self.save(hash, theirs)?;
            done.new += 1;
        }
        for (hash, theirs) in &plan.differ {
            let merged = if overwrite {
                theirs.clone()
            } else {
                let mut mine = self.load(hash);
                for view in &theirs.views {
                    if mine.views.contains(view) {
                        continue;
                    }
                    let used: Vec<&str> = mine.views.iter().map(|v| v.name.as_str()).collect();
                    let name = unused_name(&view.name, &used);
                    mine.views.push(View {
                        name,
                        ..view.clone()
                    });
                }
                if mine.title.is_empty() {
                    mine.title.clone_from(&theirs.title);
                }
                mine
            };
            self.save(hash, &merged)?;
            done.changed += 1;
        }
        Ok(done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pm_song::Selector;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pm-views-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn part(name: &str, channels: &[u8]) -> Part {
        Part {
            name: name.to_owned(),
            program: Some(0),
            selectors: channels.iter().map(|&c| Selector::channel(c)).collect(),
        }
    }

    fn setting(name: &str, channels: &[u8]) -> PartSetting {
        PartSetting {
            name: name.to_owned(),
            channels: channels.to_vec(),
            played: true,
            muted: false,
            solo: false,
            lane: 0,
            color: None,
            chord_part: false,
        }
    }

    fn view(name: &str) -> View {
        View {
            name: name.to_owned(),
            by_channel: false,
            lanes: 1,
            row_lanes: 0,
            grid: Vec::new(),
            row_heights: Vec::new(),
            equal_boxes: false,
            lane_names: Vec::new(),
            lane_hidden: Vec::new(),
            lane_types: Vec::new(),
            lane_bass: Vec::new(),
            lane_instruments: Vec::new(),
            lane_clefs: Vec::new(),
            parts: vec![setting("Piano", &[0])],
            lyrics_lane: 0,
            lyrics_place: LyricsPlaceSetting::Default,
            drum_muted: Vec::new(),
            drum_solo: Vec::new(),
        }
    }

    fn views(list: &[View]) -> SongViews {
        SongViews {
            title: "A song".into(),
            views: list.to_vec(),
            ..SongViews::default()
        }
    }

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const C: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

    #[test]
    fn a_song_hash_is_a_song_id() {
        use pm_machine_core::prepared::song_hash;
        assert!(is_hash(&song_hash(b"MThd")));
        assert!(!is_hash("not a hash"));
    }

    #[test]
    fn parts_are_found_by_name_and_channels_wherever_they_moved() {
        let parts = [
            part("Bass", &[1]),
            part("Piano", &[0]),
            part("Strings", &[2]),
        ];
        let saved = [setting("Piano", &[0]), setting("Bass", &[1])];
        assert_eq!(match_parts(&saved, &parts), [Some(1), Some(0)]);
    }

    #[test]
    fn a_renamed_part_is_found_by_its_channels_and_a_moved_one_by_its_name() {
        let parts = [part("Grand Piano", &[0]), part("Bass", &[3])];
        let saved = [setting("Piano", &[0]), setting("Bass", &[1])];
        assert_eq!(match_parts(&saved, &parts), [Some(0), Some(1)]);
    }

    #[test]
    fn a_part_the_song_no_longer_has_is_not_found() {
        let parts = [part("Piano", &[0])];
        let saved = [setting("Piano", &[0]), setting("Flute", &[5])];
        assert_eq!(match_parts(&saved, &parts), [Some(0), None]);
    }

    #[test]
    fn two_parts_that_answer_alike_are_not_guessed() {
        let parts = [part("Drums", &[9]), part("Drums", &[9])];
        let saved = [setting("Kit", &[9])];
        assert_eq!(match_parts(&saved, &parts), [None]);
    }

    #[test]
    fn a_long_folder_is_shown_by_its_last_three_names() {
        assert_eq!(short_path(Path::new("views")), "views");
        let long = Path::new("a-long-root-folder")
            .join("with-many-levels-of-folders")
            .join("Documents")
            .join("PianoMachine")
            .join("Views");
        let sep = std::path::MAIN_SEPARATOR;
        assert_eq!(
            short_path(&long),
            format!("\u{2026}{sep}Documents{sep}PianoMachine{sep}Views")
        );
    }

    #[test]
    fn a_name_already_used_gets_a_number() {
        assert_eq!(unused_name("Hands", &["Bass"]), "Hands");
        assert_eq!(unused_name("Hands", &["Hands", "Hands 2"]), "Hands 3");
        assert_eq!(next_name(&views(&[view("Guitar")]), "View"), "View 2");
        let list = views(&[view("View 1"), view("View 3")]);
        assert_eq!(next_name(&list, "View"), "View 4");
    }

    #[test]
    fn views_saved_are_loaded_back_and_none_left_removes_the_file() {
        let dir = folder("round");
        let store = Store::at(dir.clone());
        assert!(store.load(A).views.is_empty());
        let list = views(&[view("Hands")]);
        store.save(A, &list).unwrap();
        assert_eq!(store.load(A), list);
        store.save(A, &SongViews::default()).unwrap();
        assert!(!dir.join(format!("{A}.json")).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_folder_has_views_once_a_song_has_some() {
        let dir = folder("has");
        let store = Store::at(dir.clone());
        assert!(!store.has_views(), "a folder not made yet");
        store.save(A, &views(&[view("Hands")])).unwrap();
        assert!(store.has_views());
        assert_eq!(store.dir(), Some(dir.as_path()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_broken_views_file_is_kept_aside() {
        let dir = folder("broken");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("{A}.json")), "{ not json").unwrap();
        let store = Store::at(dir.clone());
        assert!(store.load(A).views.is_empty());
        assert!(dir.join(format!("{A}.json.bad")).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_keys_take_their_defaults() {
        let dir = folder("partial");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(format!("{A}.json")),
            r#"{"views": [{"name": "Hands", "parts": [{"name": "Piano"}]}], "unknown": 1}"#,
        )
        .unwrap();
        let loaded = Store::at(dir.clone()).load(A);
        assert_eq!(loaded.views_version, CURRENT_VIEWS_VERSION);
        assert!(!loaded.views[0].parts[0].played);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn v1_views_migrate_3x3_grid_lanes_to_4x4_cells() {
        let dir = folder("migrate-v1");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(format!("{A}.json")),
            r#"{
                "views_version": 1,
                "title": "Demo",
                "views": [{
                    "name": "2x2",
                    "lanes": 4,
                    "grid": [2, 2],
                    "row_heights": [60, 40],
                    "equal_boxes": true,
                    "lane_names": ["Top L", "Top R", "Bot L", "Bot R"],
                    "lane_types": ["notes", "notes", "chart", "parts"],
                    "lane_hidden": [false, false, false, true],
                    "lyrics_lane": 2,
                    "lyrics_place": "lane",
                    "parts": [
                        {"name": "Piano", "played": true, "lane": 0},
                        {"name": "Synth", "played": true, "lane": 1},
                        {"name": "Bass", "played": true, "lane": 2},
                        {"name": "Guitar", "played": true, "lane": 3}
                    ]
                }]
            }"#,
        )
        .unwrap();
        let loaded = Store::at(dir.clone()).load(A);
        assert_eq!(loaded.views_version, CURRENT_VIEWS_VERSION);
        let v = &loaded.views[0];
        // Old 2x2: (0,0)->0, (0,1)->1, (1,0)->4, (1,1)->5.
        assert_eq!(v.parts[0].lane, 0);
        assert_eq!(v.parts[1].lane, 1);
        assert_eq!(v.parts[2].lane, 4);
        assert_eq!(v.parts[3].lane, 5);
        assert_eq!(v.lyrics_lane, 4);
        assert_eq!(v.row_heights, [60, 40]);
        assert!(v.equal_boxes);
        assert_eq!(v.lane_names.first().map(String::as_str), Some("Top L"));
        assert_eq!(v.lane_names.get(1).map(String::as_str), Some("Top R"));
        assert_eq!(v.lane_names.get(4).map(String::as_str), Some("Bot L"));
        assert_eq!(v.lane_names.get(5).map(String::as_str), Some("Bot R"));
        assert_eq!(v.lane_types.get(4).map(String::as_str), Some("chart"));
        assert_eq!(v.lane_types.get(5).map(String::as_str), Some("parts"));
        assert_eq!(v.lane_hidden.get(5).copied(), Some(true));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn views_received_replace_by_name_add_the_rest_and_take_nothing_away() {
        let dir = folder("receive");
        let here = Store::at(dir.clone());
        let mut changed = view("Hands");
        changed.parts[0].muted = true;
        here.save(A, &views(&[view("Hands"), view("Mine"), view("Bass")]))
            .unwrap();
        let theirs = views(&[changed.clone(), view("Bass"), view("Drums")]);
        let done = here.receive(A, &theirs).unwrap();
        assert_eq!(
            done,
            Received {
                added: 1,
                replaced: 1,
                same: 1
            }
        );
        let names: Vec<String> = here.load(A).views.into_iter().map(|v| v.name).collect();
        assert_eq!(names, ["Hands", "Mine", "Bass", "Drums"], "Mine stays");
        assert_eq!(here.load(A).views[0], changed, "replaced where it stood");
        assert!(
            !here.receive(A, &theirs).unwrap().changed(),
            "twice is once"
        );
        let fresh = here.receive(B, &theirs).unwrap();
        assert_eq!(fresh.added, 3, "a song with none here takes them all");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_import_sorts_new_same_and_different_songs() {
        let here = Store::at(folder("plan-here"));
        let there_dir = folder("plan-there");
        let there = Store::at(there_dir.clone());
        here.save(A, &views(&[view("Hands")])).unwrap();
        here.save(B, &views(&[view("Hands")])).unwrap();
        there.save(A, &views(&[view("Hands")])).unwrap();
        there.save(B, &views(&[view("Bass")])).unwrap();
        there.save(C, &views(&[view("Drums")])).unwrap();
        std::fs::write(there_dir.join("notes.json"), "{}").unwrap();
        std::fs::write(there_dir.join("readme.txt"), "hi").unwrap();
        let plan = here.plan_import(&there_dir).unwrap();
        assert_eq!(plan.same, 1);
        assert_eq!(plan.new.len(), 1);
        assert_eq!(plan.new[0].0, C);
        assert_eq!(plan.differ.len(), 1);
        assert_eq!(plan.differ[0].0, B);
        assert_eq!(plan.unreadable, 1);
        let _ = std::fs::remove_dir_all(folder("plan-here"));
        let _ = std::fs::remove_dir_all(&there_dir);
    }

    #[test]
    fn append_keeps_this_devices_views_and_numbers_a_name_used() {
        let here = Store::at(folder("append-here"));
        let there_dir = folder("append-there");
        let there = Store::at(there_dir.clone());
        let mut other = view("Hands");
        other.parts[0].solo = true;
        here.save(B, &views(&[view("Hands"), view("Bass")]))
            .unwrap();
        there
            .save(B, &views(&[other.clone(), view("Bass")]))
            .unwrap();
        there.save(C, &views(&[view("Drums")])).unwrap();
        let plan = here.plan_import(&there_dir).unwrap();
        let done = here.import(&plan, false).unwrap();
        assert_eq!(done, Imported { new: 1, changed: 1 });
        let names: Vec<String> = here.load(B).views.into_iter().map(|v| v.name).collect();
        assert_eq!(names, ["Hands", "Bass", "Hands 2"]);
        assert_eq!(here.load(C).views[0].name, "Drums");
        let _ = std::fs::remove_dir_all(folder("append-here"));
        let _ = std::fs::remove_dir_all(&there_dir);
    }

    #[test]
    fn overwrite_replaces_this_devices_views() {
        let here = Store::at(folder("over-here"));
        let there_dir = folder("over-there");
        let there = Store::at(there_dir.clone());
        here.save(B, &views(&[view("Hands")])).unwrap();
        there.save(B, &views(&[view("Bass")])).unwrap();
        let plan = here.plan_import(&there_dir).unwrap();
        here.import(&plan, true).unwrap();
        assert_eq!(here.load(B), views(&[view("Bass")]));
        let _ = std::fs::remove_dir_all(folder("over-here"));
        let _ = std::fs::remove_dir_all(&there_dir);
    }

    #[test]
    fn export_writes_a_file_a_song_that_imports_back() {
        let here_dir = folder("export-here");
        let here = Store::at(here_dir.clone());
        here.save(A, &views(&[view("Hands")])).unwrap();
        here.save(B, &views(&[view("Bass")])).unwrap();
        let out = folder("export-out");
        assert_eq!(here.export(&out).unwrap(), 2);
        let fresh = Store::at(folder("export-fresh"));
        let plan = fresh.plan_import(&out).unwrap();
        assert_eq!(plan.new.len(), 2);
        fresh.import(&plan, false).unwrap();
        assert_eq!(fresh.load(A), here.load(A));
        for dir in [here_dir, out, folder("export-fresh")] {
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn views_are_written_as_v3_and_read_back_as_they_were() {
        let dir = folder("v3");
        let store = Store::at(dir.clone());
        let mut hands = view("Hands");
        hands.parts = vec![
            PartSetting {
                color: Some((254, 111, 106)),
                muted: true,
                ..setting("Piano", &[0])
            },
            PartSetting {
                lane: 1,
                ..setting("Bass", &[1])
            },
            PartSetting {
                played: false,
                solo: true,
                chord_part: true,
                ..setting("Strings", &[2])
            },
        ];
        hands.lane_names = vec!["Right hand".into()];
        hands.lane_types = vec!["notes".into(), "notes".into(), "chart".into()];
        hands.lane_instruments = vec!["keys".into(), "keys".into(), "guitar".into()];
        hands.lyrics_lane = 3;
        hands.lyrics_place = LyricsPlaceSetting::Lane;
        let list = views(&[hands]);
        store.save(A, &list).unwrap();
        let text = std::fs::read_to_string(dir.join(format!("{A}.json"))).unwrap();
        let json: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(json["views_version"], 3);
        let written = &json["views"][0];
        assert_eq!(written["lanes"][0]["letter"], "A");
        assert_eq!(written["lanes"][0]["i_play"], true);
        assert_eq!(written["lanes"][2]["shows"], "chords");
        assert_eq!(written["lanes"][3]["shows"], "lyrics");
        assert_eq!(written["parts"][0]["color"], "#fe6f6a");
        assert!(
            written["parts"][0].get("muted").is_none(),
            "silent by I play"
        );
        assert_eq!(written["parts"][2]["lane"], serde_json::Value::Null);
        assert!(written.get("lane_types").is_none() && written.get("row_heights").is_none());
        assert_eq!(store.load(A), list, "cells 0 to 3 are lanes A to D");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unknown_fields_of_a_v3_file_are_read_past() {
        let dir = folder("v3-unknown");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(format!("{A}.json")),
            r#"{"views_version": 3, "later": true, "views": [{"name": "Hands", "tree": "A|B",
                "lanes": [{"letter": "B", "width": 40}],
                "parts": [{"name": "Piano", "lane": "B", "glow": 1}]}]}"#,
        )
        .unwrap();
        let loaded = Store::at(dir.clone()).load(A);
        assert_eq!(loaded.views[0].parts[0].lane, 1, "lane B is cell 1");
        assert!(loaded.views[0].parts[0].played);
        assert!(!dir.join(format!("{A}.json.bad")).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_v3_file_that_does_not_parse_is_kept_aside() {
        let dir = folder("v3-broken");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(format!("{A}.json")),
            r#"{"views_version": 3, "views": [{"name": "Hands", "lanes": [{"letter": 7}]}]}"#,
        )
        .unwrap();
        let store = Store::at(dir.clone());
        assert!(store.load(A).views.is_empty());
        assert!(dir.join(format!("{A}.json.bad")).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
