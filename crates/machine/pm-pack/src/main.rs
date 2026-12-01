//! Builds and describes `.pmpkg` packages until the Package Builder (milestone 4) exists.
//!
//! ```text
//! pm-pack spec SPEC.json SONG.mid...      a spec for these songs, one automatic part per channel
//! pm-pack build SPEC.json OUT.pmpkg       a package from a spec
//! pm-pack describe PACKAGE.pmpkg          a package's manifest
//! ```
//!
//! A spec is a manifest whose songs name a `midi` path, relative to the spec, instead of a `file`;
//! `file`, `duration_ms` and `content_hash` are filled in from the MIDI. Edit the parts `spec`
//! writes (rename, split by `keys`, `track` or `time_ms`) and build.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use pm_pkg::{Package, PackageBuilder, PackageMeta, PartRecord, SelectorRecord, SongEntry};
use pm_song::{Parts, Song};
use serde::{Deserialize, Serialize};

const USAGE: &str = "usage: pm-pack spec SPEC.json SONG.mid...\n       \
                     pm-pack build SPEC.json OUT.pmpkg\n       \
                     pm-pack describe PACKAGE.pmpkg";

/// What `build` reads: the package, and each song with the path of its MIDI file.
#[derive(Debug, Serialize, Deserialize)]
struct Spec {
    package: PackageMeta,
    songs: Vec<SpecSong>,
}

#[derive(Debug, Serialize, Deserialize)]
struct SpecSong {
    /// The MIDI or KAR file, relative to the spec.
    midi: PathBuf,
    #[serde(flatten)]
    entry: SongEntry,
}

fn main() {
    if let Err(error) = run(std::env::args().skip(1).collect()) {
        eprintln!("pm-pack: {error:#}");
        std::process::exit(1);
    }
}

fn run(args: Vec<String>) -> Result<()> {
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["spec", spec, songs @ ..] if !songs.is_empty() => write_spec(Path::new(spec), songs),
        ["build", spec, out] => build(Path::new(spec), Path::new(out)),
        ["describe", package] => describe(Path::new(package)),
        _ => bail!("{USAGE}"),
    }
}

/// Writes a spec for `songs`, titled by file name, with one automatic part per channel.
fn write_spec(spec: &Path, songs: &[&str]) -> Result<()> {
    let base = spec.parent().unwrap_or(Path::new(""));
    let mut out = Vec::new();
    for (i, path) in songs.iter().enumerate() {
        let path = Path::new(path);
        let song = Song::load(path).with_context(|| path.display().to_string())?;
        let parts = Parts::automatic(&song);
        let title = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let midi = std::path::absolute(path)?;
        out.push(SpecSong {
            // Relative to the spec when it lies below it, so a spec can move with its songs.
            midi: std::path::absolute(base)
                .ok()
                .and_then(|b| midi.strip_prefix(b).ok().map(Path::to_owned))
                .unwrap_or(midi),
            entry: SongEntry {
                number: i as u32 + 1,
                title,
                artist: None,
                language: None,
                file: String::new(),
                duration_ms: 0,
                content_hash: None,
                default_transpose: 0,
                fixes: Vec::new(),
                tags: Vec::new(),
                suitability: None,
                parts: parts
                    .parts
                    .iter()
                    .map(|p| PartRecord {
                        name: p.name.clone(),
                        program: p.program,
                        selectors: p
                            .selectors
                            .iter()
                            .map(|s| SelectorRecord {
                                channel: s.channel,
                                track: s.track,
                                keys: s.keys.map(|(lo, hi)| [lo, hi]),
                                time_ms: s.time_us.map(|(from, to)| [from / 1000, to / 1000]),
                            })
                            .collect(),
                    })
                    .collect(),
            },
        });
    }
    let name = spec
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Songs".to_owned());
    let spec_json = Spec {
        package: PackageMeta {
            id: name.to_lowercase().replace(char::is_whitespace, "-"),
            name,
            version: "1".to_owned(),
            publisher: None,
            created: None,
        },
        songs: out,
    };
    std::fs::write(spec, serde_json::to_string_pretty(&spec_json)? + "\n")
        .with_context(|| spec.display().to_string())?;
    println!("wrote {} with {} songs", spec.display(), songs.len());
    Ok(())
}

fn build(spec_path: &Path, out: &Path) -> Result<()> {
    let text =
        std::fs::read_to_string(spec_path).with_context(|| spec_path.display().to_string())?;
    let spec: Spec =
        serde_json::from_str(&text).with_context(|| spec_path.display().to_string())?;
    let base = spec_path.parent().unwrap_or(Path::new(""));
    let mut builder = PackageBuilder::new(spec.package);
    for song in spec.songs {
        let path = base.join(&song.midi);
        let midi = std::fs::read(&path).with_context(|| path.display().to_string())?;
        builder.add(song.entry, midi)?;
    }
    let manifest = builder.write(out)?;
    println!(
        "wrote {} with {} songs",
        out.display(),
        manifest.songs.len()
    );
    Ok(())
}

fn describe(path: &Path) -> Result<()> {
    let package = Package::open(path).with_context(|| path.display().to_string())?;
    println!("{}", serde_json::to_string_pretty(&package.manifest)?);
    Ok(())
}
