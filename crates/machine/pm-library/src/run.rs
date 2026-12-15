//! The command line, and the run: the console and the log, the code printed, the library served
//! until the process is stopped.

use std::path::PathBuf;
use std::sync::Mutex;

use anyhow::Context as _;
use pm_api::Reach;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::util::SubscriberInitExt as _;

use crate::{Dirs, Library};

/// What `--help` says.
const HELP: &str = "\
pm-library: the song library. One computer holds the home's packages, and every PianoMachine on
the home network that uses it lists them beside its own.

Usage: pm-library [options]

  --data-dir DIR   keep its settings, its packages and its log in DIR
  --port PORT      listen on PORT (7372 unless told)
  --log FILTER     what to log, as a tracing filter; RUST_LOG is read without it
  --help           say this
  --version        say the version

Its page is at http://<this computer>:7372/admin/. Changing it from another device needs the
six-digit code it prints when it starts.";

/// What the command line asks for.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Cli {
    /// `--data-dir`.
    pub data_dir: Option<PathBuf>,
    /// `--port`.
    pub port: Option<u16>,
    /// `--log`.
    pub log: Option<String>,
    /// `--help`.
    pub help: bool,
    /// `--version`.
    pub version: bool,
}

impl Cli {
    /// Reads `args`, the program's name left out.
    ///
    /// # Errors
    ///
    /// An option it does not know, or one missing its value.
    pub fn parse(args: impl IntoIterator<Item = String>) -> anyhow::Result<Self> {
        let mut cli = Self::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            let (name, inline) = match arg.split_once('=') {
                Some((name, value)) if name.starts_with("--") => {
                    (name.to_owned(), Some(value.to_owned()))
                }
                _ => (arg.clone(), None),
            };
            let mut value = |what: &str| {
                inline
                    .clone()
                    .or_else(|| args.next())
                    .with_context(|| format!("{name} needs {what}"))
            };
            match name.as_str() {
                "--data-dir" => cli.data_dir = Some(PathBuf::from(value("a folder")?)),
                "--port" => {
                    let port = value("a port")?;
                    cli.port = Some(
                        port.parse()
                            .with_context(|| format!("{port} is not a port"))?,
                    );
                }
                "--log" => cli.log = Some(value("a filter")?),
                "--help" | "-h" => cli.help = true,
                "--version" | "-V" => cli.version = true,
                other => {
                    anyhow::bail!("pm-library does not know {other}; --help lists what it does")
                }
            }
        }
        Ok(cli)
    }
}

/// The program: reads the command line, and serves until stopped.
///
/// # Errors
///
/// A command line that does not read, a folder that cannot be made, a port in use.
pub fn main() -> anyhow::Result<()> {
    let cli = Cli::parse(std::env::args().skip(1))?;
    let version = env!("CARGO_PKG_VERSION");
    if cli.help {
        println!("{HELP}");
        return Ok(());
    }
    if cli.version {
        println!("pm-library {version}");
        return Ok(());
    }
    let dirs = match &cli.data_dir {
        Some(dir) => Dirs::at(dir),
        None => Dirs::discover().context("this system names no home folder: give --data-dir")?,
    };
    std::fs::create_dir_all(&dirs.root)
        .with_context(|| format!("cannot make {}", dirs.root.display()))?;
    logging(&dirs, cli.log.as_deref());
    let library = Library::open(dirs.clone(), version)
        .with_context(|| format!("cannot open the library in {}", dirs.root.display()))?;
    let port = cli.port.unwrap_or(pm_api::library::DEFAULT_PORT);
    let server = library
        .serve(port, Reach::HomeNetwork)
        .with_context(|| format!("cannot listen on port {port}: is another library running?"))?;
    let settings = library.host().settings();
    let page = pm_api::connect::page_url(Reach::HomeNetwork, server.port());
    tracing::info!(
        name = %settings.name,
        folder = %dirs.root.display(),
        "the song library is at {page}/admin/"
    );
    // Printed at every start, to the console and the log: seeing this computer is being in the
    // room, as the app's code on its own screen is.
    tracing::info!("its code is {}", settings.code);
    // The server runs on its own threads; this one waits for the process to be stopped.
    loop {
        std::thread::park();
    }
}

/// Logs to the console and to the library's log file, at `filter` (or `RUST_LOG`, or `info`).
fn logging(dirs: &Dirs, filter: Option<&str>) {
    let filter = filter
        .map(EnvFilter::new)
        .or_else(|| EnvFilter::try_from_default_env().ok())
        .unwrap_or_else(|| EnvFilter::new("info"));
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dirs.log_file())
        .ok();
    let console = tracing_subscriber::fmt::layer().with_target(false);
    let logged = file.map(|file| {
        tracing_subscriber::fmt::layer()
            .with_target(false)
            .with_ansi(false)
            .with_writer(Mutex::new(file))
    });
    let _ = tracing_subscriber::registry()
        .with(filter)
        .with(console)
        .with(logged)
        .try_init();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cli(args: &[&str]) -> anyhow::Result<Cli> {
        Cli::parse(args.iter().map(|a| (*a).to_owned()))
    }

    #[test]
    fn the_command_line_reads_both_spellings_and_refuses_the_unknown() {
        let parsed = cli(&["--data-dir", "/srv/pm-library", "--port=7672"]).expect("reads");
        assert_eq!(parsed.data_dir, Some(PathBuf::from("/srv/pm-library")));
        assert_eq!(parsed.port, Some(7672));
        assert!(cli(&["--port", "nope"]).is_err());
        assert!(cli(&["--port"]).is_err());
        assert!(cli(&["--colour"]).is_err());
        assert!(cli(&["--help"]).expect("reads").help);
    }
}
