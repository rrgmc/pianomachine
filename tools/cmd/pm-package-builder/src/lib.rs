//! Browse a folder of MIDI and KAR files and curate them into `.pmpkg` packages.
//!
//! PianoMachine's Package Builder, laid out as KaraokeMachine's `km-package-builder`: a local web
//! server pointed at a root folder, with its own database beside the files
//! (`pm-package-builder.pmbuild`, see [`pm_curation`]). It never writes to the source files: it
//! reads them, records what it found, remembers what a person decided, and writes packages.
//!
//! ```text
//! pm-package-builder [--soundfont BANK.sf2] [--browser] [--port N] [--pick] [--init] [FOLDER | FILE.pmbuild]
//! ```
//!
//! With a folder it opens that one (`--init` starts curating it when it holds no database); with
//! none it reopens the folder opened last, and `--pick` asks instead. The pages are shown in a
//! window of its own when built with the `desktop` feature on Windows or macOS, else (or with
//! `--browser`) in the default browser.

pub mod app;
mod browse;
// The window is `desktop.rs`, which only Windows and macOS compile with the `desktop` feature;
// `desktop/other.rs` is every other build's, where the browser shows the pages.
#[cfg(all(feature = "desktop", any(windows, target_os = "macos")))]
mod desktop;
#[cfg(not(all(feature = "desktop", any(windows, target_os = "macos"))))]
#[path = "desktop/other.rs"]
mod desktop;
mod handlers;
pub mod icon;
pub mod library;
pub mod play;
mod register;
pub mod server;
mod song_parts;
pub mod views;
mod words;

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result, bail};

pub use play::Player;
pub use server::{State, router};

/// What the tool calls itself.
pub const APP_NAME: &str = "PM Package Builder";

/// The port this serves on when nothing says otherwise; `--port 0` takes any free one.
///
/// One past the app's API (7370), in PianoMachine's block, as KaraokeMachine's builder sits one
/// past its machine; see the port decision in `docs/decisions/repository.md`.
pub const DEFAULT_PORT: u16 = 7371;

/// This build's version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

const USAGE: &str = "usage: pm-package-builder [--soundfont BANK.sf2] [--browser] [--port N] \
                     [--pick] [--init] [FOLDER | FILE.pmbuild]\n       \
                     pm-package-builder --register | --unregister   (.pmbuild files open with it)";

/// The command line.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Cli {
    /// The SoundFont test play uses.
    pub soundfont: Option<PathBuf>,
    /// A browser tab rather than a window.
    pub browser: bool,
    /// The port, [`DEFAULT_PORT`] unless given; 0 for any free one.
    pub port: u16,
    /// Ask which folder rather than reopening the last.
    pub pick: bool,
    /// Start curating the folder given when it holds no database.
    pub init: bool,
    /// The folder, or its `.pmbuild`.
    pub folder: Option<PathBuf>,
}

impl Cli {
    /// Reads the command line, `PM_SOUNDFONT` giving the SoundFont when `--soundfont` does not.
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Self> {
        let mut cli = Self {
            soundfont: std::env::var_os("PM_SOUNDFONT")
                .filter(|s| !s.is_empty())
                .map(PathBuf::from),
            port: DEFAULT_PORT,
            ..Self::default()
        };
        let mut it = args.into_iter();
        while let Some(arg) = it.next() {
            match arg.as_str() {
                "--soundfont" => {
                    cli.soundfont = Some(it.next().context("--soundfont needs a path")?.into());
                }
                "--browser" => cli.browser = true,
                "--pick" => cli.pick = true,
                "--init" => cli.init = true,
                "--port" => {
                    let port = it.next().context("--port needs a number")?;
                    cli.port = port.parse().with_context(|| format!("bad port {port}"))?;
                }
                // Done at once, like --help: no server starts and no window opens.
                "--register" => {
                    register::register()?;
                    std::process::exit(0);
                }
                "--unregister" => {
                    register::unregister()?;
                    std::process::exit(0);
                }
                "-V" | "--version" => {
                    println!("{APP_NAME} {VERSION}");
                    std::process::exit(0);
                }
                "-h" | "--help" => {
                    println!("{USAGE}");
                    std::process::exit(0);
                }
                flag if flag.starts_with("--") => bail!("unknown option {flag}\n{USAGE}"),
                _ if cli.folder.is_some() => bail!("one folder at a time\n{USAGE}"),
                _ => cli.folder = Some(arg.into()),
            }
        }
        Ok(cli)
    }
}

/// What both executables do: the log, then [`run`] on the process's command line.
pub fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    run(Cli::parse(std::env::args().skip(1))?)
}

/// Runs the tool until it is quit.
pub fn run(cli: Cli) -> Result<()> {
    let state = State::new(Player::start(cli.soundfont.clone()));
    let folder = cli
        .folder
        .clone()
        .or_else(|| (!cli.pick).then(pm_curation::recent::last).flatten());
    if let Some(folder) = &folder {
        match state.open_folder(folder, cli.init) {
            Ok(root) => println!("Curating {}", root.display()),
            // A folder named on the command line must open; the one reopened may have gone.
            Err(why) if cli.folder.is_some() => bail!("cannot open {}: {why}", folder.display()),
            Err(why) => println!("Not reopening {}: {why}", folder.display()),
        }
    }

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("cannot start the server's runtime")?;
    let listener = runtime
        .block_on(tokio::net::TcpListener::bind(("127.0.0.1", cli.port)))
        .with_context(|| {
            format!(
                "cannot listen on 127.0.0.1:{} (is another Package Builder running? \
                 --port 0 takes any free port)",
                cli.port
            )
        })?;
    let url = format!("http://{}/", listener.local_addr()?);
    let serving = runtime.spawn({
        let state = Arc::clone(&state);
        async move {
            let stop = {
                let state = Arc::clone(&state);
                async move {
                    tokio::select! {
                        _ = tokio::signal::ctrl_c() => {}
                        () = state.quit_requested() => {}
                    }
                }
            };
            if let Err(e) = axum::serve(listener, router(Arc::clone(&state)))
                .with_graceful_shutdown(stop)
                .await
            {
                tracing::error!("server: {e}");
            }
            state.finish();
        }
    });
    println!("{APP_NAME} at {url}");

    // The window, where there is one; it returns only when there is none, and the browser is then
    // the fallback.
    let desktop::NoWindow { serving, runtime } =
        desktop::show(cli.browser, &state, &url, serving, runtime);

    if let Err(e) = sm_osopen::open_url(&url) {
        println!("Could not open a browser ({e}): open {url} yourself.");
    }
    println!("Press Ctrl+C to stop.");
    runtime.block_on(serving).context("the server stopped")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cli(list: &[&str]) -> Result<Cli> {
        Cli::parse(list.iter().map(|s| (*s).to_owned()))
    }

    #[test]
    fn reads_the_command_line() {
        let c = cli(&[
            "--browser",
            "--port",
            "8300",
            "--init",
            "--soundfont",
            "b.sf2",
            "corpus",
        ])
        .unwrap();
        assert!(c.browser && c.init && !c.pick);
        assert_eq!(c.port, 8300);
        assert_eq!(c.soundfont, Some(PathBuf::from("b.sf2")));
        assert_eq!(c.folder, Some(PathBuf::from("corpus")));
        assert!(cli(&["--port", "x"]).is_err());
        assert_eq!(cli(&[]).unwrap().port, DEFAULT_PORT);
        assert!(cli(&["a", "b"]).is_err());
        assert!(cli(&["--what"]).is_err());
    }
}
