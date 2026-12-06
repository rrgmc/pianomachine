//! Each song's lanes, remembered on the device and opened with next time.
//!
//! **A small file a song, `pocket-lanes/<song id>.json` beside Pocket's settings file**, the song
//! id being the hash of its MIDI file's bytes ([`pm_machine_core::prepared::song_hash`]), as the
//! full app keeps its views by. It is Pocket's own, like its settings: nothing is named, exported
//! or moved between devices, and a run that keeps no settings (`PM_SETTINGS` set and empty) keeps
//! no lanes either.
//!
//! **What is kept is each part's place and mute, by the part's name and program**, not by its
//! number: a package edited in the Package Builder can keep the song's bytes and change its parts.
//! When the lanes are read back, each part kept is matched to the song's first part not yet
//! matched with the same name and program, in order, so two parts of the same instrument keep
//! their order; a kept part no part matches is dropped, and a part nothing matches starts heard,
//! in no lane. With nothing matched, the song opens as new: one empty lane.
//!
//! **A song back as it starts has no file**: putting every part back heard and in no lane deletes
//! it, so the folder holds only songs set up. A file that does not read is no error: the lanes start
//! as new, and the next change writes it again.

use std::path::{Path, PathBuf};

use pm_display::chord_lane::{LaneBass, LaneType};
use pm_display::fretted::LaneInstrument;
use pm_display::staff_lane::LaneClef;
use pm_song::Parts;
use serde::{Deserialize, Serialize};

use crate::lanes::{LANES, Setup};

/// The folder of the songs' files, beside the settings file.
const FOLDER: &str = "pocket-lanes";

/// What a song's file holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Kept {
    /// Each part set up, in the song's order.
    parts: Vec<KeptPart>,
    /// Per-lane mode settings, by lane number from 1; empty when all lanes are at defaults.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    lanes: Vec<KeptLane>,
}

/// One lane's mode settings as kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct KeptLane {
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

impl Default for KeptLane {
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
struct KeptPart {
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

/// The lanes kept in `folder` for the song `hash` with `parts`, matched to them; a new setup when
/// none are kept, or none match.
#[must_use]
pub fn read(folder: &Path, hash: &str, parts: &Parts) -> Setup {
    let mut setup = Setup::new(parts.parts.len());
    let path = file(folder, hash);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return setup,
        Err(e) => {
            tracing::warn!(file = %path.display(), "cannot read the song's lanes: {e}");
            return setup;
        }
    };
    let kept: Kept = match serde_json::from_str(&text) {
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

/// Keeps `setup`, the lanes of the song `hash` with `parts`, in `folder`; a setup as a song starts
/// deletes the song's file. A failure is logged, not fatal.
pub fn write(folder: &Path, hash: &str, parts: &Parts, setup: &Setup) {
    let path = file(folder, hash);
    if setup.is_fresh() {
        match std::fs::remove_file(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => tracing::warn!(file = %path.display(), "cannot forget the song's lanes: {e}"),
        }
        return;
    }
    let lanes: Vec<KeptLane> = (0..LANES)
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
            (!is_default).then(|| KeptLane {
                lane: l + 1,
                hidden,
                kind: kind.name().to_owned(),
                instrument: instrument.name().to_owned(),
                bass: bass.name().to_owned(),
                clef: clef.name().to_owned(),
            })
        })
        .collect();
    let kept = Kept {
        parts: parts
            .parts
            .iter()
            .enumerate()
            .take(setup.len())
            .map(|(i, part)| KeptPart {
                name: part.name.clone(),
                program: part.program,
                lane: setup.lane_of(i).map(|l| l + 1),
                muted: setup.muted[i],
                solo: setup.solo[i],
            })
            .collect(),
        lanes,
    };
    let written = std::fs::create_dir_all(folder).and_then(|()| {
        let mut text = serde_json::to_string_pretty(&kept).map_err(std::io::Error::other)?;
        text.push('\n');
        let temporary = path.with_extension("json.tmp");
        std::fs::write(&temporary, text)?;
        std::fs::rename(&temporary, &path)
    });
    if let Err(e) = written {
        tracing::warn!(file = %path.display(), "cannot remember the song's lanes: {e}");
    }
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
