//! What the page shows of a song: its problems, its score, its parts' notes and its channels.
//!
//! Everything here is worked out from the song's MIDI as it will play (its fixes applied, its
//! selectors on the file's own keys) every time the song is edited, so the page never shows a
//! stale problem or score.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use pm_pkg::spec::{SpecSong, rating};
use pm_pkg::{FORMAT_VERSION, Manifest, PackageMeta, SongEntry, empty_parts, missing_sources};
use pm_song::{NO_PART, Part, Parts, Song, automatic_fixes};
use pm_suitability::Suitability;
use serde::Serialize;

/// A MIDI file as read from disk: its bytes and the song they parse to, before any fix.
#[derive(Debug)]
pub struct Source {
    /// The file's bytes.
    pub bytes: Arc<Vec<u8>>,
    /// The song, as the file has it.
    pub song: Song,
}

/// A MIDI file read, or why it does not read.
pub type Read = Result<Arc<Source>, String>;

/// MIDI files read so far, by path, kept until the file changes on disk.
#[derive(Debug, Default)]
pub struct Sources {
    read: BTreeMap<PathBuf, (Option<SystemTime>, Read)>,
}

impl Sources {
    /// The file at `path`, or why it cannot be played.
    pub fn get(&mut self, path: &Path) -> Read {
        let modified = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        if let Some((when, read)) = self.read.get(path)
            && *when == modified
            && modified.is_some()
        {
            return read.clone();
        }
        let read = std::fs::read(path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))
            .and_then(|bytes| {
                let song = Song::from_bytes(&bytes).map_err(|e| e.to_string())?;
                Ok(Arc::new(Source {
                    bytes: Arc::new(bytes),
                    song,
                }))
            });
        self.read.insert(path.to_owned(), (modified, read.clone()));
        read
    }
}

/// A song in the songs list.
#[derive(Debug, Clone, Serialize)]
pub struct SongSummary {
    /// Its number in the package.
    pub number: u32,
    /// Its title.
    pub title: String,
    /// Who performs it.
    pub artist: Option<String>,
    /// How many parts it has.
    pub parts: usize,
    /// Its suitability, 0–10, when its file reads.
    pub value: Option<u8>,
    /// Everything that would stop it being packaged.
    pub problems: Vec<String>,
}

/// One song, in full, for the song editor.
#[derive(Debug, Clone, Serialize)]
pub struct SongView {
    /// The song as the spec holds it.
    pub song: SpecSong,
    /// Where its MIDI file is.
    pub midi_path: PathBuf,
    /// How long it plays, in milliseconds (0 when the file does not read).
    pub duration_ms: u64,
    /// Everything that would stop it being packaged.
    pub problems: Vec<String>,
    /// Its score as it stands, when the file reads.
    pub suitability: Option<Suitability>,
    /// Per part, in order: what it selects.
    pub parts: Vec<PartInfo>,
    /// Notes in no part.
    pub unassigned: usize,
    /// What each channel and track of the file plays.
    pub channels: Vec<ChannelRow>,
    /// The fixes the file calls for by itself, as JSON.
    pub automatic_fixes: Vec<serde_json::Value>,
}

/// What a part selects.
#[derive(Debug, Clone, Serialize)]
pub struct PartInfo {
    /// How many notes.
    pub notes: usize,
    /// The tracks they come from.
    pub tracks: Vec<u16>,
    /// The channels they are on.
    pub channels: Vec<u8>,
    /// Their lowest and highest key, on the file's own keys.
    pub keys: Option<[u8; 2]>,
}

/// What one channel plays on one track.
#[derive(Debug, Clone, Serialize)]
pub struct ChannelRow {
    /// MIDI channel, 0–15.
    pub channel: u8,
    /// The track.
    pub track: u16,
    /// Whether it is the drum channel.
    pub drums: bool,
    /// How many notes.
    pub notes: usize,
    /// Lowest and highest key.
    pub keys: [u8; 2],
    /// The most notes sounding at once.
    pub polyphony: usize,
    /// The programs the channel is set to, with when (on any track, as the synthesizer hears it).
    pub programs: Vec<ProgramAt>,
    /// Which parts its notes go to, with how many each; `None` is no part.
    pub parts: Vec<(Option<usize>, usize)>,
}

/// A program change.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct ProgramAt {
    /// When, in milliseconds.
    pub time_ms: u64,
    /// The GM program, 0–127.
    pub program: u8,
}

/// The problems a spec's songs have between them, such as a number used twice.
pub fn spec_problems(meta: &PackageMeta, songs: &[SpecSong]) -> Vec<String> {
    let manifest = Manifest {
        format: FORMAT_VERSION,
        package: meta.clone(),
        songs: songs
            .iter()
            .map(|s| SongEntry {
                file: s.midi.display().to_string(),
                ..s.entry.clone()
            })
            .collect(),
    };
    let mut problems = manifest.problems();
    if meta.id.trim().is_empty() {
        problems.push("the package has no id".to_owned());
    }
    if meta.name.trim().is_empty() {
        problems.push("the package has no name".to_owned());
    }
    problems
}

/// The problems of one song: the manifest's checks, then what its file says of its parts.
fn entry_problems(song: &SpecSong, fixed: Option<&Song>) -> Vec<String> {
    let meta = PackageMeta {
        id: "-".to_owned(),
        name: "-".to_owned(),
        version: "-".to_owned(),
        publisher: None,
        created: None,
    };
    let prefix = format!("song {} ({}): ", song.entry.number, song.entry.title);
    let mut problems: Vec<String> = spec_problems(&meta, std::slice::from_ref(song))
        .into_iter()
        .map(|p| p.strip_prefix(&prefix).map(str::to_owned).unwrap_or(p))
        .collect();
    if let Some(fixed) = fixed {
        let parts: Vec<Part> = song.entry.parts.iter().map(Part::from).collect();
        problems.extend(missing_sources(fixed, &parts));
        problems.extend(pm_pkg::overlaps(fixed, &parts));
        problems.extend(
            empty_parts(fixed, &parts)
                .into_iter()
                .map(|name| format!("part \"{name}\" selects no notes")),
        );
    }
    problems
}

/// A song for the songs list.
pub fn summary(song: &SpecSong, source: &Read) -> SongSummary {
    let (problems, value) = match source {
        Ok(source) => {
            let fixed = fixed(&source.song, &song.entry);
            let parts: Vec<Part> = song.entry.parts.iter().map(Part::from).collect();
            let value = pm_suitability::assess(
                &fixed,
                &parts,
                song.entry.default_transpose,
                rating(&song.entry),
            )
            .value;
            (entry_problems(song, Some(&fixed)), Some(value))
        }
        Err(why) => {
            let mut problems = vec![why.clone()];
            problems.extend(entry_problems(song, None));
            (problems, None)
        }
    };
    SongSummary {
        number: song.entry.number,
        title: song.entry.title.clone(),
        artist: song.entry.artist.clone(),
        parts: song.entry.parts.len(),
        value,
        problems,
    }
}

/// The song with its fixes applied: what its selectors are matched against.
fn fixed(raw: &Song, entry: &SongEntry) -> Song {
    let mut song = raw.clone();
    song.apply_fixes(&entry.fixes);
    song
}

/// A song in full, for the editor.
pub fn song_view(song: &SpecSong, midi_path: PathBuf, source: &Read) -> SongView {
    let source = match source {
        Ok(source) => source,
        Err(why) => {
            let mut problems = vec![why.clone()];
            problems.extend(entry_problems(song, None));
            return SongView {
                song: song.clone(),
                midi_path,
                duration_ms: 0,
                problems,
                suitability: None,
                parts: Vec::new(),
                unassigned: 0,
                channels: Vec::new(),
                automatic_fixes: Vec::new(),
            };
        }
    };
    let fixed = fixed(&source.song, &song.entry);
    let parts: Vec<Part> = song.entry.parts.iter().map(Part::from).collect();
    let suitability = pm_suitability::assess(
        &fixed,
        &parts,
        song.entry.default_transpose,
        rating(&song.entry),
    );
    let assigned = Parts::new(&fixed, parts);

    let mut infos: Vec<PartInfo> = song
        .entry
        .parts
        .iter()
        .map(|_| PartInfo {
            notes: 0,
            tracks: Vec::new(),
            channels: Vec::new(),
            keys: None,
        })
        .collect();
    let mut unassigned = 0;
    for (note, &part) in fixed.notes.iter().zip(&assigned.note_part) {
        let Some(info) = (part != NO_PART)
            .then(|| infos.get_mut(usize::from(part)))
            .flatten()
        else {
            unassigned += 1;
            continue;
        };
        info.notes += 1;
        if !info.tracks.contains(&note.track) {
            info.tracks.push(note.track);
        }
        if !info.channels.contains(&note.channel) {
            info.channels.push(note.channel);
        }
        info.keys = Some(match info.keys {
            Some([lo, hi]) => [lo.min(note.key), hi.max(note.key)],
            None => [note.key, note.key],
        });
    }
    for info in &mut infos {
        info.tracks.sort_unstable();
        info.channels.sort_unstable();
    }

    SongView {
        song: song.clone(),
        midi_path,
        duration_ms: fixed.duration_us / 1000,
        problems: entry_problems(song, Some(&fixed)),
        suitability: Some(suitability),
        parts: infos,
        unassigned,
        channels: channels(&fixed, &assigned),
        automatic_fixes: automatic_fixes(&source.song)
            .iter()
            .map(pm_pkg::fixes::to_json)
            .collect(),
    }
}

/// What each channel plays on each track, in channel then track order.
fn channels(song: &Song, assigned: &Parts) -> Vec<ChannelRow> {
    let drum_channels = song.drum_channels();
    let mut programs: [Vec<ProgramAt>; 16] = Default::default();
    for e in &song.events {
        if e.command == 0xC0 {
            programs[usize::from(e.channel & 0x0F)].push(ProgramAt {
                time_ms: e.time_us / 1000,
                program: e.data1,
            });
        }
    }
    // Notes are sorted by start, so each row's are too.
    let mut rows: BTreeMap<(u8, u16), Vec<usize>> = BTreeMap::new();
    for (i, n) in song.notes.iter().enumerate() {
        rows.entry((n.channel, n.track)).or_default().push(i);
    }
    rows.into_iter()
        .map(|((channel, track), notes)| {
            let mut keys = [u8::MAX, 0];
            let mut by_part: BTreeMap<Option<usize>, usize> = BTreeMap::new();
            let mut ends: Vec<u64> = Vec::new();
            let mut polyphony = 0;
            for &i in &notes {
                let n = &song.notes[i];
                keys = [keys[0].min(n.key), keys[1].max(n.key)];
                let part = assigned.note_part.get(i).copied().unwrap_or(NO_PART);
                *by_part
                    .entry((part != NO_PART).then_some(usize::from(part)))
                    .or_default() += 1;
                ends.retain(|&end| end > n.start_us);
                ends.push(n.end_us);
                polyphony = polyphony.max(ends.len());
            }
            ChannelRow {
                channel,
                track,
                drums: pm_song::is_drums(drum_channels, channel),
                notes: notes.len(),
                keys,
                polyphony,
                programs: programs[usize::from(channel & 0x0F)].clone(),
                parts: by_part.into_iter().collect(),
            }
        })
        .collect()
}
