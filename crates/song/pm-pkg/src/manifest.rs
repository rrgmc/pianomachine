//! `manifest.json`: what a package holds, song by song.

use pm_song::{Fix, Part, Selector};
use serde::{Deserialize, Serialize};

/// The manifest schema this build writes, and the newest it reads.
pub const FORMAT_VERSION: u32 = 1;

/// The schemas this build reads. An older one leaves this list when it is no longer supported.
pub const FORMAT_VERSIONS_READ: &[u32] = &[1];

/// The whole manifest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    /// The schema version: [`FORMAT_VERSION`] when written by this build. New optional fields do
    /// not raise it.
    pub format: u32,
    /// The package itself.
    pub package: PackageMeta,
    /// Its songs.
    pub songs: Vec<SongEntry>,
}

/// What a package is, apart from its songs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackageMeta {
    /// Stays the same across versions of one package.
    pub id: String,
    /// What the player sees, such as "Beatles songbook".
    pub name: String,
    /// The curator's version of the package.
    pub version: String,
    /// Who made it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    /// When it was built, as an ISO date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created: Option<String>,
}

impl PackageMeta {
    /// What a file holding this package is called, without its extension: the name folded by
    /// [`name_slug`], a dash and the id, as KaraokeMachine's `PackageMeta::file_stem`.
    ///
    /// The id is in it so two files of one package land on one name: a newer version added on top
    /// of an older one replaces it, whatever either file was called. A name that folds to nothing
    /// leaves the id alone.
    #[must_use]
    pub fn file_stem(&self) -> String {
        let id = nameable_id(&self.id);
        let Some(mut slug) = name_slug(&self.name) else {
            return id;
        };
        // Cut before the trim, so a cut landing mid-run cannot leave a stem ending in a dash. Every
        // character `name_slug` keeps is ASCII, so no index here can fall inside one.
        slug.truncate(MAX_STEM_CHARS.saturating_sub(id.chars().count() + 1));
        let slug = slug.trim_matches('-');
        if slug.is_empty() {
            return id;
        }
        format!("{slug}-{id}")
    }
}

/// The id, as something that can be part of a file name: as it stands when it is a name, folded
/// by [`name_slug`] when it is not (an id is a free string, and nothing refuses `a/b`).
fn nameable_id(id: &str) -> String {
    let usable = if is_safe_name(id) {
        id.to_owned()
    } else {
        name_slug(id).unwrap_or_else(|| UNNAMED_ID.to_owned())
    };
    usable.chars().take(MAX_STEM_CHARS).collect()
}

/// What an id folds to when it holds nothing that could be part of a name.
const UNNAMED_ID: &str = "package";

/// The longest stem [`PackageMeta::file_stem`] builds, in characters: Windows keeps `MAX_PATH` at
/// 260 for a path not prefixed `\\?\`, and the data folder has spent some of it.
const MAX_STEM_CHARS: usize = 80;

/// A name folded into something that survives as a file name on every platform: lower case, one
/// dash for a run of spaces and dashes, and only ASCII letters, digits, dots, dashes and
/// underscores kept. `None` when no letter or digit is left.
#[must_use]
pub fn name_slug(name: &str) -> Option<String> {
    let mut slug = String::new();
    for character in name.trim().to_lowercase().chars() {
        match character {
            'a'..='z' | '0'..='9' | '.' | '_' => slug.push(character),
            ' ' | '-' if !slug.ends_with('-') => slug.push('-'),
            _ => {}
        }
    }
    let slug = slug.trim_matches('-').to_owned();
    slug.chars()
        .any(|character| character.is_ascii_alphanumeric())
        .then_some(slug)
}

/// Whether `value` can be one component of a path as it stands: no separator, no drive colon, no
/// control character, and something left once the dots and spaces Win32 strips are gone (so `..`
/// is not a name).
#[must_use]
pub fn is_safe_name(value: &str) -> bool {
    !value.is_empty()
        && !value.contains(['/', '\\', ':'])
        && !value.chars().any(char::is_control)
        && value
            .trim_matches(|c: char| c == '.' || c.is_whitespace())
            .chars()
            .next()
            .is_some()
}

/// One song in a package.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SongEntry {
    /// Its number in the package, from 1, unique within it.
    pub number: u32,
    /// The song's title.
    pub title: String,
    /// Who performs it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    /// Its lyrics' language, as a BCP 47 tag such as `en`. Without a `lyrics_encoding`, it hints
    /// the detection of their encoding: a `pl`, `cs`, `tr` or `lt` song (and the like) in an 8-bit
    /// file is read in its language's legacy encoding rather than as Windows-1252.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The encoding its lyrics are written in, as a WHATWG label such as `windows-1251` or
    /// `Shift_JIS`, for a file whose words detection reads wrongly. Absent, the encoding is
    /// detected. Used by [`crate::prepare`]; a label that names no encoding is a problem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lyrics_encoding: Option<String>,
    /// The entry holding its MIDI file, unchanged from the source. Filled in by
    /// [`crate::PackageBuilder::add`].
    #[serde(default)]
    pub file: String,
    /// How long it plays. Filled in by [`crate::PackageBuilder::add`].
    #[serde(default)]
    pub duration_ms: u32,
    /// `sha256:` and the hex SHA-256 of the MIDI file, to trace it to its source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_hash: Option<String>,
    /// Semitones to transpose by when played, applied by [`crate::Package::load`] to every melodic
    /// note. Selectors still name the file's own keys.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub default_transpose: i8,
    /// Play-time corrections, as KM's `km-fixes`, applied by [`crate::Package::load`]. Written as
    /// `{"fix":"mute_channel","channel":3}`; a kind this build does not know is kept as it was.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        with = "crate::fixes::list"
    )]
    pub fixes: Vec<Fix>,
    /// Free tags, such as a genre.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// The suitability score and its breakdown; written by the Builder from milestone 4.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suitability: Option<serde_json::Value>,
    /// How well its words serve singing along (`pm_suitability::LyricsSuitability`), apart from the
    /// suitability; written by every build.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lyrics_suitability: Option<serde_json::Value>,
    /// The parts the player picks from. At least one.
    pub parts: Vec<PartRecord>,
}

fn is_zero(n: &i8) -> bool {
    *n == 0
}

/// A part as the manifest records it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartRecord {
    /// What the player sees, such as "Piano, right hand".
    pub name: String,
    /// The GM program it plays, 0–127; absent for percussion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<u8>,
    /// The notes it covers. At least one.
    pub selectors: Vec<SelectorRecord>,
}

/// A selector as the manifest records it: `(track?, channel, time range?, note range?)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectorRecord {
    /// MIDI channel, 0–15.
    pub channel: u8,
    /// The track the notes come from; absent for every track.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<u16>,
    /// Lowest and highest key, inclusive, 0–127; absent for every key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keys: Option<[u8; 2]>,
    /// `[from, to)` in milliseconds, by the note's start; absent for the whole song.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_ms: Option<[u64; 2]>,
}

impl From<&SelectorRecord> for Selector {
    fn from(record: &SelectorRecord) -> Self {
        Self {
            track: record.track,
            channel: record.channel,
            time_us: record
                .time_ms
                .map(|[from, to]| (from.saturating_mul(1000), to.saturating_mul(1000))),
            keys: record.keys.map(|[lo, hi]| (lo, hi)),
        }
    }
}

impl From<&Selector> for SelectorRecord {
    /// Times are rounded down to whole milliseconds, so ranges that met still meet.
    fn from(selector: &Selector) -> Self {
        Self {
            channel: selector.channel,
            track: selector.track,
            keys: selector.keys.map(|(lo, hi)| [lo, hi]),
            time_ms: selector.time_us.map(|(from, to)| [from / 1000, to / 1000]),
        }
    }
}

impl From<&Part> for PartRecord {
    fn from(part: &Part) -> Self {
        Self {
            name: part.name.clone(),
            program: part.program,
            selectors: part.selectors.iter().map(SelectorRecord::from).collect(),
        }
    }
}

impl From<&PartRecord> for Part {
    fn from(record: &PartRecord) -> Self {
        Self {
            name: record.name.clone(),
            program: record.program,
            selectors: record.selectors.iter().map(Selector::from).collect(),
        }
    }
}

impl Manifest {
    /// Everything wrong with it, in words a curator can act on; empty when it can be read.
    pub fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if !FORMAT_VERSIONS_READ.contains(&self.format) {
            problems.push(if self.format > FORMAT_VERSION {
                format!("needs a newer PianoMachine (schema {})", self.format)
            } else {
                format!(
                    "schema {} is no longer supported by this PianoMachine",
                    self.format
                )
            });
            // A schema this build does not know says nothing about what its fields mean.
            return problems;
        }
        if self.songs.is_empty() {
            problems.push("it holds no songs".to_owned());
        }
        let mut numbers = std::collections::BTreeSet::new();
        for song in &self.songs {
            let name = format!("song {} ({})", song.number, song.title);
            if song.number == 0 {
                problems.push(format!("{name}: song numbers start at 1"));
            }
            if !numbers.insert(song.number) {
                problems.push(format!("{name}: its number is used twice"));
            }
            if song.file.is_empty() {
                problems.push(format!("{name}: it names no MIDI file"));
            }
            if song.parts.is_empty() {
                problems.push(format!("{name}: it has no parts"));
            }
            // Playback falls back to detection on a label it does not know, so a typo here would
            // otherwise fix nothing and say nothing.
            if let Some(label) = &song.lyrics_encoding
                && !pm_song::is_known_encoding(label)
            {
                problems.push(format!(
                    "{name}: lyrics encoding \"{label}\" is no encoding (try windows-1251)"
                ));
            }
            if song.parts.len() > pm_song::MAX_PARTS {
                problems.push(format!(
                    "{name}: it has {} parts, more than the {} a song may have",
                    song.parts.len(),
                    pm_song::MAX_PARTS
                ));
            }
            for part in &song.parts {
                let name = format!("{name}, part \"{}\"", part.name);
                if part.selectors.is_empty() {
                    problems.push(format!("{name}: it has no selectors"));
                }
                if part.program.is_some_and(|p| p > 127) {
                    problems.push(format!("{name}: programs are 0-127"));
                }
                for s in &part.selectors {
                    if s.channel > 15 {
                        problems.push(format!("{name}: channel {} is not 0-15", s.channel));
                    }
                    if let Some([lo, hi]) = s.keys
                        && (lo > hi || hi > 127)
                    {
                        problems.push(format!("{name}: keys {lo}-{hi} are not a range of 0-127"));
                    }
                    if let Some([from, to]) = s.time_ms
                        && from >= to
                    {
                        problems.push(format!("{name}: time {from}-{to} ms is empty"));
                    }
                }
            }
        }
        problems
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(json: &str) -> Manifest {
        serde_json::from_str(json).unwrap()
    }

    const SONG: &str = r#"{
        "format": 1,
        "package": { "id": "p1", "name": "Test", "version": "1" },
        "songs": [{
            "number": 1, "title": "Song", "file": "midi/1.mid", "duration_ms": 1000,
            "parts": [{ "name": "Right hand", "program": 0,
                        "selectors": [{ "channel": 0, "keys": [60, 127], "time_ms": [0, 500] }] }]
        }]
    }"#;

    #[test]
    fn a_manifest_reads_and_its_selectors_become_microseconds() {
        let m = manifest(SONG);
        assert!(m.problems().is_empty(), "{:?}", m.problems());
        let part = Part::from(&m.songs[0].parts[0]);
        assert_eq!(part.selectors[0].time_us, Some((0, 500_000)));
        assert_eq!(part.selectors[0].keys, Some((60, 127)));
        assert_eq!(part.selectors[0].track, None);
        // Written back, the optional fields it lacks stay out.
        let json = serde_json::to_string(&m).unwrap();
        assert!(
            !json.contains("fixes") && !json.contains("artist"),
            "{json}"
        );
    }

    #[test]
    fn a_file_stem_is_the_name_folded_and_the_id() {
        let meta = |id: &str, name: &str| PackageMeta {
            id: id.into(),
            name: name.into(),
            version: "1".into(),
            publisher: None,
            created: None,
        };
        assert_eq!(
            meta("p1", "Beatles Songbook").file_stem(),
            "beatles-songbook-p1"
        );
        assert_eq!(
            meta("p1", "Músicas  - Vol 2").file_stem(),
            "msicas-vol-2-p1"
        );
        // A name that folds to nothing leaves the id; an id that is no name is folded.
        assert_eq!(meta("p1", "日本").file_stem(), "p1");
        assert_eq!(meta("../a b", "Songs").file_stem(), "songs-..a-b");
        assert_eq!(meta("..", "").file_stem(), "package");
        let long = meta("id", &"x".repeat(200)).file_stem();
        assert_eq!(long.len(), 80);
        assert!(long.ends_with("x-id"));
    }

    #[test]
    fn a_newer_schema_or_a_bad_part_is_a_problem() {
        let newer = manifest(&SONG.replace(r#""format": 1"#, r#""format": 9"#));
        assert_eq!(newer.problems(), ["needs a newer PianoMachine (schema 9)"]);
        let bad = manifest(
            &SONG
                .replace(r#""channel": 0"#, r#""channel": 16"#)
                .replace("[60, 127]", "[70, 60]"),
        );
        let problems = bad.problems();
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems[0].contains("channel 16"));
    }

    #[test]
    fn a_lyrics_encoding_must_name_one() {
        let with = |label: &str| {
            manifest(&SONG.replace(
                r#""duration_ms": 1000,"#,
                &format!(r#""duration_ms": 1000, "lyrics_encoding": "{label}","#),
            ))
        };
        let known = with("windows-1251");
        assert!(known.problems().is_empty(), "{:?}", known.problems());
        assert_eq!(
            known.songs[0].lyrics_encoding.as_deref(),
            Some("windows-1251")
        );
        let problems = with("cp-1251").problems();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("\"cp-1251\""), "{problems:?}");
    }
}
