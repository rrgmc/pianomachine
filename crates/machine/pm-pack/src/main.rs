//! Builds, scores and describes `.pmpkg` packages from the command line, for scripts and batch
//! builds; a thin command line over `pm_pkg::spec`, whose specs the Package Builder edits too.
//!
//! ```text
//! pm-pack spec SPEC.json SONG.mid...      a spec for these songs, with suggested parts
//! pm-pack build SPEC.json OUT.pmpkg       a package from a spec
//! pm-pack score SPEC.json                 each song's suitability and lyrics suitability, with
//!                                          their breakdowns and warnings
//! pm-pack describe PACKAGE.pmpkg          a package's manifest
//! ```
//!
//! A spec is a manifest whose songs name a `midi` path, relative to the spec, instead of a `file`;
//! `file`, `duration_ms`, `content_hash` and `suitability` are filled in from the MIDI. Edit the
//! parts `spec` writes (rename, merge, split by `keys`, `track` or `time_ms`), give a curator's
//! rating as `"suitability": {"rating": 8}`, and build.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use pm_pkg::Package;
use pm_pkg::spec::Spec;

const USAGE: &str = "usage: pm-pack spec SPEC.json SONG.mid...\n       \
                     pm-pack build SPEC.json OUT.pmpkg\n       \
                     pm-pack score SPEC.json\n       \
                     pm-pack describe PACKAGE.pmpkg";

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
        ["score", spec] => score(Path::new(spec)),
        ["describe", package] => describe(Path::new(package)),
        _ => bail!("{USAGE}"),
    }
}

/// Writes a spec for `songs`, titled by file name, with the parts the Builder would suggest.
fn write_spec(spec_path: &Path, songs: &[&str]) -> Result<()> {
    let files: Vec<PathBuf> = songs.iter().map(PathBuf::from).collect();
    let spec = Spec::for_files(spec_path, &files)?;
    spec.save(spec_path)?;
    println!(
        "wrote {} with {} songs",
        spec_path.display(),
        spec.songs.len()
    );
    Ok(())
}

fn build(spec_path: &Path, out: &Path) -> Result<()> {
    let manifest = Spec::load(spec_path)?.build(spec_path, out)?;
    println!(
        "wrote {} with {} songs",
        out.display(),
        manifest.songs.len()
    );
    Ok(())
}

/// Prints each song's suitability and lyrics suitability: the values, the breakdowns and the
/// warnings.
fn score(spec_path: &Path) -> Result<()> {
    let spec = Spec::load(spec_path)?;
    let scores = spec.score(spec_path)?;
    for (song, s) in spec.songs.iter().zip(scores) {
        let midi = song.read_midi(spec_path)?;
        let sung = pm_pkg::spec::score_lyrics(&song.entry, &midi)?;
        let b = &s.breakdown;
        let curator = b.curator.map_or("-".to_owned(), |c| c.to_string());
        println!(
            "{}. {}: {}/10 (arrangement {}, channels {}, selectors {}, range {}, curator {curator})",
            song.entry.number,
            song.entry.title,
            s.value,
            b.arrangement,
            b.channels,
            b.selectors,
            b.range
        );
        for w in &s.warnings {
            println!("   - {}", w.message);
        }
        println!(
            "   lyrics: {}/10 (lyrics {}, sync {})",
            sung.value, sung.breakdown.lyrics, sung.breakdown.sync
        );
        for w in &sung.warnings {
            println!("   - {}", w.message);
        }
    }
    Ok(())
}

fn describe(path: &Path) -> Result<()> {
    let package = Package::open(path).with_context(|| path.display().to_string())?;
    println!("{}", serde_json::to_string_pretty(&package.manifest)?);
    Ok(())
}
