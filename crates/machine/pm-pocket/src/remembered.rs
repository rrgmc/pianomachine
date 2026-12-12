//! Each song's lanes, remembered on the device and opened with next time.
//!
//! **A small file a song, `pocket-lanes/<song id>.json` beside Pocket's settings file**, the song
//! id being the hash of its MIDI file's bytes ([`pm_machine_core::prepared::song_hash`]), as the
//! full app keeps its views by. It is Pocket's own, like its settings: nothing is named, exported
//! or moved between devices, and a run that keeps no settings (`PM_SETTINGS` set and empty) keeps
//! no lanes either ([`folder`] is `None`).
//!
//! **What is kept is the song's [`Lanes`], each part's own Mute and Solo, and where the lanes
//! stand**, in the file's form 2 (`"version": 2`), read by [`load`] and written by [`save`]: the
//! lanes by letter with the settings the full app's views keep for a lane (name, what it shows,
//! from, drawn as, bass, clef, I play, Solo, Hide), the layout as [`Layout::to_text`] writes it,
//! and each part's lane letter (or none) with its Mute and Solo. See [the
//! decision](../../../docs/decisions/interface.md#pockets-lanes-follow-the-full-apps-one-lanes-dialog-up-to-three-lanes-in-a-shape).
//!
//! **Parts are kept by name and program**, not by number: a package edited in the Package Builder
//! can keep the song's bytes and change its parts. When the lanes are read back, each part kept is
//! matched to the song's first part not yet matched with the same name and program, in order, so
//! two parts of the same instrument keep their order; a kept part no part matches is dropped, and
//! a part nothing matches starts on no lane, neither muted nor soloed.
//!
//! **A file of the old form** (from before the lanes were lettered: lanes 1 and 2, no version)
//! **is read as nothing kept**: the song starts as new, and the next change writes the new form.
//! Until the app moves to [`load`] and [`save`], [`read`] and [`write`] still read and write the
//! old form for the Parts dialog's [`Setup`].
//!
//! **A song back as it starts has no file**: no lanes and nothing muted or soloed deletes it, so
//! the folder holds only songs set up. A file that does not read is no error: the lanes start as
//! new, and the next change writes it again.

use std::path::{Path, PathBuf};

use pm_display::chord_lane::{LaneBass, LaneType};
use pm_display::fretted::LaneInstrument;
use pm_display::staff_lane::LaneClef;
use pm_display::{ChordsFrom, LaneShows, Layout, Letter};
use pm_machine_core::lanes::{Lane, Lanes};
use pm_song::Parts;
use serde::{Deserialize, Serialize};

use crate::lanes::{LANES, Setup};

/// The folder of the songs' files, beside the settings file.
const FOLDER: &str = "pocket-lanes";

/// The form of the file [`save`] writes and [`load`] reads.
const VERSION: u32 = 2;

/// A song's lanes as [`load`] gives them back.
#[derive(Debug, Clone, PartialEq)]
pub struct Kept {
    /// The lanes, each part's lane, and where the lanes stand ([`Lanes::layout`]): the layout
    /// kept, or empty when none was (or it did not read), for [`Lanes::sync_layout`] to give the
    /// lanes the default shape.
    pub lanes: Lanes,
    /// Each part's own Mute, by part number.
    pub muted: Vec<bool>,
    /// Each part's own Solo, by part number.
    pub solo: Vec<bool>,
}

/// A setting kept by its name, as `pm-display` names it (`"chords"`, `"guitar"`); a name this
/// build does not know reads as the setting's default, so a newer build's file still opens. The
/// same names as the full app's views.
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

named!(LaneShows, ChordsFrom, LaneInstrument, LaneBass, LaneClef);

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

/// Serializes a lane's letter as `"A"` to `"F"`, or `null` for none; a letter this build does not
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

/// Only the file's form, to tell the old form (none) from the new.
#[derive(Deserialize)]
struct Form {
    /// The form; 0 for the old one, which wrote none.
    #[serde(default)]
    version: u32,
}

/// What a song's file holds, form 2.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct File {
    /// The file's form: [`VERSION`].
    version: u32,
    /// The lanes there are, in letter order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    lanes: Vec<FileLane>,
    /// Where the lanes stand, as [`Layout::to_text`] writes it; left out with no lanes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    layout: Option<String>,
    /// Each of the song's parts, in its order.
    #[serde(default)]
    parts: Vec<FilePart>,
}

/// A lane as kept: its letter and its settings, the defaults left out, as the full app's views
/// keep a lane.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct FileLane {
    /// Its letter, A to F; `None` for one this build does not know, which is dropped.
    #[serde(with = "opt_letter")]
    letter: Option<Letter>,
    /// Its name; empty for none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    name: String,
    /// What it shows: `notes`, `chords` or `lyrics`.
    #[serde(default, with = "by_name", skip_serializing_if = "is_default")]
    shows: LaneShows,
    /// Where a lane of chords takes them from: `chart`, `detected` or `chord-part`.
    #[serde(default, with = "by_name", skip_serializing_if = "is_default")]
    from: ChordsFrom,
    /// What a lane of chords is drawn as: `keys`, `guitar`, `ukulele`, `staff` or `names`.
    #[serde(default, with = "by_name", skip_serializing_if = "is_default")]
    drawn: LaneInstrument,
    /// Whether a lane of chords on keys shows a slash chord's bass: `auto`, `on` or `off`.
    #[serde(default, with = "by_name", skip_serializing_if = "is_default")]
    bass: LaneBass,
    /// Which clef a lane of chords on a staff uses: `auto`, `treble` or `bass`.
    #[serde(default, with = "by_name", skip_serializing_if = "is_default")]
    clef: LaneClef,
    /// I play: the lane's parts fall and are silent, for the player.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    i_play: bool,
    /// Soloed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    solo: bool,
    /// Taken off the stage.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    hidden: bool,
}

impl FileLane {
    /// Lane `letter` as kept.
    fn new(letter: Letter, lane: &Lane) -> Self {
        Self {
            letter: Some(letter),
            name: lane.name.clone(),
            shows: lane.shows,
            from: lane.from,
            drawn: lane.drawn,
            bass: lane.bass,
            clef: lane.clef,
            i_play: lane.i_play,
            solo: lane.solo,
            hidden: lane.hidden,
        }
    }

    /// The lane it keeps.
    fn lane(&self) -> Lane {
        Lane {
            name: self.name.clone(),
            shows: self.shows,
            from: self.from,
            drawn: self.drawn,
            bass: self.bass,
            clef: self.clef,
            i_play: self.i_play,
            solo: self.solo,
            hidden: self.hidden,
        }
    }
}

/// A part as kept: what tells it, its lane and its own switches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct FilePart {
    /// Its name, as the song has it (not translated).
    name: String,
    /// Its GM program; `None` for percussion.
    program: Option<u8>,
    /// The lane it is on, `"A"` to `"F"`, or `null` for none.
    #[serde(default, with = "opt_letter")]
    lane: Option<Letter>,
    /// Muted on its own.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    muted: bool,
    /// Soloed on its own.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    solo: bool,
}

/// What a song's file of the old form holds, read and written by [`read`] and [`write`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct OldKept {
    /// Each part set up, in the song's order.
    parts: Vec<OldKeptPart>,
    /// Per-lane mode settings, by lane number from 1; empty when all lanes are at defaults.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    lanes: Vec<OldKeptLane>,
}

/// One lane's mode settings as kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct OldKeptLane {
    /// The lane number, from 1.
    lane: u8,
    /// Whether this lane is hidden on the stage.
    hidden: bool,
    /// What it shows (`notes`, `chart`, `parts`).
    kind: String,
    /// What a chord lane is drawn as (`keys`, `guitar`, `ukulele`, `staff`).
    instrument: String,
    /// Slash chord bass (`auto`, `on`, `off`).
    bass: String,
    /// Staff clef (`auto`, `treble`, `bass`).
    clef: String,
}

impl Default for OldKeptLane {
    fn default() -> Self {
        Self {
            lane: 1,
            hidden: false,
            kind: LaneType::default().name().to_owned(),
            instrument: LaneInstrument::default().name().to_owned(),
            bass: LaneBass::default().name().to_owned(),
            clef: LaneClef::default().name().to_owned(),
        }
    }
}

/// A part as kept: what tells it, and its place and mute.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct OldKeptPart {
    /// Its name, as the song has it (not translated).
    name: String,
    /// Its GM program; `None` for percussion.
    program: Option<u8>,
    /// Its lane, from 1; `None` for none.
    lane: Option<u8>,
    /// Whether it is muted.
    muted: bool,
    /// Whether it is soloed.
    #[serde(default)]
    solo: bool,
}

/// The folder this run keeps the songs' lanes in, beside its settings file; `None` when it keeps
/// none.
#[must_use]
pub fn folder() -> Option<PathBuf> {
    pm_machine_core::settings::file().and_then(|file| file.parent().map(|dir| dir.join(FOLDER)))
}

/// The file of the song `hash` in `folder`.
fn file(folder: &Path, hash: &str) -> PathBuf {
    folder.join(format!("{hash}.json"))
}

/// The lanes kept in `folder` for the song `hash` with `parts` in the old form, matched to them; a
/// new setup when none are kept, or none match. The Parts dialog's, until the app moves to
/// [`load`].
#[must_use]
pub fn read(folder: &Path, hash: &str, parts: &Parts) -> Setup {
    let mut setup = Setup::new(parts.parts.len());
    let path = file(folder, hash);
    let Some(text) = text(&path) else {
        return setup;
    };
    let kept: OldKept = match serde_json::from_str(&text) {
        Ok(kept) => kept,
        Err(e) => {
            tracing::warn!(file = %path.display(), "the song's lanes do not read: {e}");
            return setup;
        }
    };
    let mut taken = vec![false; parts.parts.len()];
    let mut matched = 0;
    for part in &kept.parts {
        let found = parts
            .parts
            .iter()
            .enumerate()
            .find(|(i, p)| !taken[*i] && p.name == part.name && p.program == part.program);
        let Some((i, _)) = found else {
            continue;
        };
        taken[i] = true;
        matched += 1;
        let lane = part.lane.filter(|l| (1..=LANES).contains(l)).map(|l| l - 1);
        setup.put(i, lane);
        setup.muted[i] = part.muted;
        setup.solo[i] = part.solo;
    }
    for kept_lane in &kept.lanes {
        if !(1..=LANES).contains(&kept_lane.lane) {
            continue;
        }
        let lane = kept_lane.lane - 1;
        setup.lane_hidden[usize::from(lane)] = kept_lane.hidden;
        if let Some(kind) = LaneType::from_name(&kept_lane.kind) {
            setup.set_lane_type(lane, kind);
        }
        if let Some(instrument) = LaneInstrument::from_name(&kept_lane.instrument) {
            setup.set_lane_instrument(lane, instrument);
        }
        if let Some(bass) = LaneBass::from_name(&kept_lane.bass) {
            setup.set_lane_bass(lane, bass);
        }
        if let Some(clef) = LaneClef::from_name(&kept_lane.clef) {
            setup.set_lane_clef(lane, clef);
        }
    }
    if matched < kept.parts.len() {
        tracing::info!(
            kept = kept.parts.len(),
            matched,
            "the song's parts changed since its lanes were kept"
        );
    }
    setup
}

/// Keeps `setup`, the lanes of the song `hash` with `parts`, in `folder` in the old form; a setup
/// as a song starts deletes the song's file. A failure is logged, not fatal. The Parts dialog's,
/// until the app moves to [`save`].
pub fn write(folder: &Path, hash: &str, parts: &Parts, setup: &Setup) {
    let path = file(folder, hash);
    if setup.is_fresh() {
        forget(&path);
        return;
    }
    let lanes: Vec<OldKeptLane> = (0..LANES)
        .filter_map(|l| {
            let idx = usize::from(l);
            let hidden = setup.lane_hidden[idx];
            let kind = setup.lane_types[idx];
            let instrument = setup.lane_instruments[idx];
            let bass = setup.lane_bass[idx];
            let clef = setup.lane_clefs[idx];
            let is_default = !hidden
                && kind == LaneType::Notes
                && instrument == LaneInstrument::Keys
                && bass == LaneBass::Auto
                && clef == LaneClef::Auto;
            (!is_default).then(|| OldKeptLane {
                lane: l + 1,
                hidden,
                kind: kind.name().to_owned(),
                instrument: instrument.name().to_owned(),
                bass: bass.name().to_owned(),
                clef: clef.name().to_owned(),
            })
        })
        .collect();
    let kept = OldKept {
        parts: parts
            .parts
            .iter()
            .enumerate()
            .take(setup.len())
            .map(|(i, part)| OldKeptPart {
                name: part.name.clone(),
                program: part.program,
                lane: setup.lane_of(i).map(|l| l + 1),
                muted: setup.muted[i],
                solo: setup.solo[i],
            })
            .collect(),
        lanes,
    };
    keep(folder, &path, &kept);
}

/// The text of the song's file at `path`; `None` when there is none, or it cannot be read (logged).
fn text(path: &Path) -> Option<String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            tracing::warn!(file = %path.display(), "cannot read the song's lanes: {e}");
            None
        }
    }
}

/// Deletes the song's file at `path`, if there is one; a failure is logged.
fn forget(path: &Path) {
    match std::fs::remove_file(path) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => tracing::warn!(file = %path.display(), "cannot forget the song's lanes: {e}"),
    }
}

/// Writes `kept` as the song's file at `path` in `folder`, whole or not at all; a failure is
/// logged.
fn keep(folder: &Path, path: &Path, kept: &impl Serialize) {
    let written = std::fs::create_dir_all(folder).and_then(|()| {
        let mut text = serde_json::to_string_pretty(kept).map_err(std::io::Error::other)?;
        text.push('\n');
        let temporary = path.with_extension("json.tmp");
        std::fs::write(&temporary, text)?;
        std::fs::rename(&temporary, path)
    });
    if let Err(e) = written {
        tracing::warn!(file = %path.display(), "cannot remember the song's lanes: {e}");
    }
}

/// The lanes kept in `folder` for the song `hash` with `parts`, matched to them, up to `max` lanes
/// ([`Lanes::with_max`]: Pocket's three); `None` when nothing is kept for the song: no file, one
/// that does not read, or one of the old form (or a newer one), so the song starts as new.
///
/// Each part kept goes to the song's first part not yet matched with the same name and program;
/// a song part nothing matches is on no lane, neither muted nor soloed. A lane past `max`, or a
/// lane of notes none of whose parts is matched, is not made ([`Lanes::restore`]). The layout kept
/// is put back with [`Lanes::set_layout`]; with none, or text that does not read, it is left empty,
/// for [`Lanes::sync_layout`] to give the lanes the default shape.
#[must_use]
pub fn load(folder: &Path, hash: &str, parts: &Parts, max: usize) -> Option<Kept> {
    let path = file(folder, hash);
    let text = text(&path)?;
    let form: Form = match serde_json::from_str(&text) {
        Ok(form) => form,
        Err(e) => {
            tracing::warn!(file = %path.display(), "the song's lanes do not read: {e}");
            return None;
        }
    };
    if form.version != VERSION {
        tracing::info!(
            file = %path.display(),
            version = form.version,
            "the song's lanes are of another form: it starts as new"
        );
        return None;
    }
    let kept: File = match serde_json::from_str(&text) {
        Ok(kept) => kept,
        Err(e) => {
            tracing::warn!(file = %path.display(), "the song's lanes do not read: {e}");
            return None;
        }
    };
    let count = parts.parts.len();
    let mut part_lanes = vec![None; count];
    let mut muted = vec![false; count];
    let mut solo = vec![false; count];
    let mut taken = vec![false; count];
    let mut matched = 0;
    for part in &kept.parts {
        let found = parts
            .parts
            .iter()
            .enumerate()
            .find(|(i, p)| !taken[*i] && p.name == part.name && p.program == part.program);
        let Some((i, _)) = found else {
            continue;
        };
        taken[i] = true;
        matched += 1;
        part_lanes[i] = part.lane;
        muted[i] = part.muted;
        solo[i] = part.solo;
    }
    if matched < kept.parts.len() {
        tracing::info!(
            kept = kept.parts.len(),
            matched,
            "the song's parts changed since its lanes were kept"
        );
    }
    // A letter given twice counts once, the first.
    let mut lanes_kept: Vec<(Letter, Lane)> = Vec::with_capacity(kept.lanes.len());
    for lane in &kept.lanes {
        if let Some(letter) = lane.letter
            && !lanes_kept.iter().any(|(l, _)| *l == letter)
        {
            lanes_kept.push((letter, lane.lane()));
        }
    }
    let mut lanes = Lanes::with_max(count, max);
    lanes.restore(lanes_kept, &part_lanes);
    if let Some(layout) = kept.layout.as_deref().and_then(|t| Layout::parse(t).ok()) {
        lanes.set_layout(layout);
    }
    Some(Kept { lanes, muted, solo })
}

/// Keeps the song `hash`'s lanes in `folder`, in the new form: `lanes` (with where they stand,
/// [`Lanes::layout`], only the boxes of the lanes there are), and each of `parts`' lane and own
/// `muted` and `solo`, by part number. A song as it starts, with no lanes and nothing muted or
/// soloed, deletes the song's file. A failure is logged, not fatal.
pub fn save(
    folder: &Path,
    hash: &str,
    parts: &Parts,
    lanes: &Lanes,
    muted: &[bool],
    solo: &[bool],
) {
    let path = file(folder, hash);
    if lanes.count() == 0 && !muted.contains(&true) && !solo.contains(&true) {
        forget(&path);
        return;
    }
    let mut layout = lanes.layout().clone();
    for letter in layout.letters() {
        if lanes.lane(letter).is_none() {
            layout.remove(letter);
        }
    }
    let kept = File {
        version: VERSION,
        lanes: lanes
            .iter()
            .map(|(letter, lane)| FileLane::new(letter, lane))
            .collect(),
        layout: (!layout.is_empty()).then(|| layout.to_text()),
        parts: parts
            .parts
            .iter()
            .enumerate()
            .map(|(i, part)| FilePart {
                name: part.name.clone(),
                program: part.program,
                lane: lanes.part_lane(i),
                muted: muted.get(i).copied().unwrap_or(false),
                solo: solo.get(i).copied().unwrap_or(false),
            })
            .collect(),
    };
    keep(folder, &path, &kept);
}

#[cfg(test)]
mod tests {
    use super::*;
    use pm_display::Role;
    use pm_song::Part;

    fn parts(names: &[(&str, Option<u8>)]) -> Parts {
        Parts {
            parts: names
                .iter()
                .map(|&(name, program)| Part {
                    name: name.into(),
                    program,
                    selectors: Vec::new(),
                })
                .collect(),
            ..Parts::default()
        }
    }

    fn folder(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("pm-pocket-lanes-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn letter(c: &str) -> Letter {
        Letter::parse(c).unwrap()
    }

    /// Pocket's cap, three lanes.
    const MAX: usize = 3;

    #[test]
    fn the_lanes_come_back_as_they_were_left() {
        let dir = folder("new-back");
        let song = parts(&[
            ("Piano", Some(0)),
            ("Bass", Some(33)),
            ("Drums", None),
            ("Strings", Some(48)),
        ]);
        assert_eq!(load(&dir, "h", &song, MAX), None, "nothing kept yet");
        let mut lanes = Lanes::with_max(4, MAX);
        let a = lanes.put_on_new(0).unwrap();
        lanes.put(3, Some(a));
        let b = lanes.put_on_new(1).unwrap();
        lanes.edit(a, |lane| {
            lane.name = "Right hand".into();
            lane.i_play = true;
        });
        lanes.edit(b, |lane| {
            lane.solo = true;
            lane.hidden = true;
        });
        let c = lanes.add(LaneShows::Chords).unwrap();
        lanes.edit(c, |lane| {
            lane.from = ChordsFrom::Detected;
            lane.drawn = LaneInstrument::Staff;
            lane.bass = LaneBass::Off;
            lane.clef = LaneClef::Bass;
        });
        lanes.set_layout(Layout::parse("A:40/(B|C)").unwrap());
        let muted = [false, false, true, false];
        let solo = [false, false, false, true];
        save(&dir, "h", &song, &lanes, &muted, &solo);
        let text = std::fs::read_to_string(file(&dir, "h")).unwrap();
        assert!(text.contains("\"version\": 2"), "{text}");
        let kept = load(&dir, "h", &song, MAX).unwrap();
        assert_eq!(kept.lanes, lanes);
        assert_eq!(kept.muted, muted);
        assert_eq!(kept.solo, solo);
        assert_eq!(kept.lanes.layout().to_text(), "A:40/(B|C)");
        assert_eq!(kept.lanes.max(), MAX);
        assert_eq!(load(&dir, "other", &song, MAX), None, "kept by song");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_old_file_starts_the_song_as_new_and_the_next_change_writes_the_new_form() {
        let dir = folder("new-old");
        let song = parts(&[("Piano", Some(0)), ("Bass", Some(33))]);
        let mut setup = Setup::new(2);
        setup.put(0, Some(0));
        setup.toggle_mute(1);
        write(&dir, "h", &song, &setup);
        assert!(file(&dir, "h").is_file());
        assert_eq!(load(&dir, "h", &song, MAX), None);
        // A newer form is not read either.
        std::fs::write(file(&dir, "h"), "{ \"version\": 3, \"parts\": [] }").unwrap();
        assert_eq!(load(&dir, "h", &song, MAX), None);
        let mut lanes = Lanes::with_max(2, MAX);
        lanes.put_on_new(1).unwrap();
        save(&dir, "h", &song, &lanes, &[false; 2], &[false; 2]);
        let kept = load(&dir, "h", &song, MAX).unwrap();
        assert_eq!(kept.lanes.part_lane(1), Some(letter("A")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn parts_are_matched_by_name_and_program_in_order_and_the_rest_start_on_no_lane() {
        let dir = folder("new-changed");
        let before = parts(&[
            ("Piano", Some(0)),
            ("Piano", Some(0)),
            ("Strings", Some(48)),
        ]);
        let mut lanes = Lanes::with_max(3, MAX);
        let a = lanes.put_on_new(1).unwrap();
        let b = lanes.put_on_new(2).unwrap();
        save(
            &dir,
            "h",
            &before,
            &lanes,
            &[true, false, false],
            &[false; 3],
        );
        // The first piano split in two, the strings gone, a flute added before them, and an
        // organ with a piano's name.
        let after = parts(&[
            ("Flute", Some(73)),
            ("Piano", Some(0)),
            ("Piano", Some(19)),
            ("Piano", Some(0)),
            ("Piano", Some(0)),
        ]);
        let kept = load(&dir, "h", &after, MAX).unwrap();
        assert_eq!(kept.lanes.part_lane(0), None, "new");
        assert!(!kept.muted[0] && !kept.solo[0]);
        assert_eq!(kept.lanes.part_lane(1), None, "the first piano as it was");
        assert!(kept.muted[1], "with its own Mute");
        assert_eq!(kept.lanes.part_lane(2), None, "another program");
        assert!(!kept.muted[2]);
        assert_eq!(
            kept.lanes.part_lane(3),
            Some(a),
            "the second piano, in order"
        );
        assert_eq!(kept.lanes.part_lane(4), None);
        assert_eq!(
            kept.lanes.lane(b),
            None,
            "a lane of notes none of whose parts is matched is not made"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn lanes_past_the_cap_are_not_made() {
        let dir = folder("new-cap");
        let song = parts(&[("Piano", Some(0)), ("Bass", Some(33))]);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            file(&dir, "h"),
            r#"{ "version": 2,
                 "lanes": [ { "letter": "A" }, { "letter": "E" }, { "letter": "Z" } ],
                 "layout": "A|E",
                 "parts": [ { "name": "Piano", "program": 0, "lane": "E" },
                            { "name": "Bass", "program": 33, "lane": "A" } ] }"#,
        )
        .unwrap();
        let kept = load(&dir, "h", &song, MAX).unwrap();
        assert_eq!(kept.lanes.part_lane(0), None);
        assert_eq!(kept.lanes.part_lane(1), Some(letter("A")));
        assert_eq!(kept.lanes.count(), 1);
        assert_eq!(kept.lanes.layout().to_text(), "A");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_song_back_as_it_starts_forgets_its_file_and_a_broken_one_starts_new() {
        let dir = folder("new-forget");
        let song = parts(&[("Piano", Some(0)), ("Bass", Some(33))]);
        let mut lanes = Lanes::with_max(2, MAX);
        lanes.put_on_new(0).unwrap();
        lanes.sync_layout((800.0, 400.0));
        save(&dir, "h", &song, &lanes, &[false; 2], &[false; 2]);
        assert!(file(&dir, "h").is_file());
        // Only a part's own Mute or Solo is kept too.
        lanes.put(0, None);
        save(&dir, "h", &song, &lanes, &[false, true], &[false; 2]);
        let kept = load(&dir, "h", &song, MAX).unwrap();
        assert_eq!(kept.lanes.count(), 0);
        assert!(
            kept.lanes.layout().is_empty(),
            "no shape kept with no lanes"
        );
        assert_eq!(kept.muted, [false, true]);
        save(&dir, "h", &song, &lanes, &[false; 2], &[false, true]);
        assert!(file(&dir, "h").is_file());
        // Back as it starts: the file goes, though the gone lane's box is kept for its comeback.
        assert!(!lanes.layout().is_empty());
        save(&dir, "h", &song, &lanes, &[false; 2], &[false; 2]);
        assert!(!file(&dir, "h").exists());
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(file(&dir, "h"), "{ not json").unwrap();
        assert_eq!(load(&dir, "h", &song, MAX), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_song_s_lanes_come_back_as_they_were_left() {
        let dir = folder("back");
        let song = parts(&[("Piano", Some(0)), ("Bass", Some(33)), ("Drums", None)]);
        assert!(read(&dir, "h", &song).is_fresh(), "nothing kept yet");
        let mut setup = Setup::new(3);
        setup.put(0, Some(0));
        setup.toggle_mute(0);
        setup.put(1, Some(1));
        setup.toggle_mute(2);
        setup.set_lane_type(1, LaneType::Parts);
        setup.set_lane_instrument(1, LaneInstrument::Guitar);
        setup.set_lane_bass(0, LaneBass::Off);
        setup.set_lane_clef(1, LaneClef::Bass);
        setup.toggle_lane_hidden(0);
        setup.toggle_lane_solo(1);
        write(&dir, "h", &song, &setup);
        assert_eq!(read(&dir, "h", &song), setup);
        assert!(read(&dir, "other", &song).is_fresh(), "kept by song");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn parts_changed_in_the_package_are_matched_by_name_and_the_rest_start_heard() {
        let dir = folder("changed");
        let before = parts(&[
            ("Piano", Some(0)),
            ("Piano", Some(0)),
            ("Strings", Some(48)),
        ]);
        let mut setup = Setup::new(3);
        setup.put(1, Some(1));
        setup.toggle_mute(1);
        setup.put(2, Some(0));
        write(&dir, "h", &before, &setup);
        // The first piano split in two, the strings gone, a flute added before them.
        let after = parts(&[
            ("Flute", Some(73)),
            ("Piano", Some(0)),
            ("Piano", Some(0)),
            ("Piano", Some(0)),
        ]);
        let read = read(&dir, "h", &after);
        assert_eq!(read.role(0), Some(Role::Heard), "new");
        assert_eq!(read.role(1), Some(Role::Heard), "the first piano as it was");
        assert_eq!(read.lane_of(2), Some(1), "the second piano, in order");
        assert_eq!(read.role(2), Some(Role::Play));
        assert_eq!(read.role(3), Some(Role::Heard));
        assert_eq!(read.lanes(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_song_put_back_as_new_forgets_its_file_and_a_broken_one_starts_new() {
        let dir = folder("forget");
        let song = parts(&[("Piano", Some(0))]);
        let mut setup = Setup::new(1);
        setup.put(0, Some(0));
        write(&dir, "h", &song, &setup);
        assert!(file(&dir, "h").is_file());
        write(&dir, "h", &song, &Setup::new(1));
        assert!(!file(&dir, "h").exists());
        std::fs::write(file(&dir, "h"), "{ not json").unwrap();
        assert!(read(&dir, "h", &song).is_fresh());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
