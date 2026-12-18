//! The command line, and the run: the console and the log, the code printed, the library served
//! until the process is stopped, or, with the `desktop` feature on Windows and macOS, until *Quit*
//! on its icon in the bar.

use std::path::PathBuf;
use std::sync::Mutex;

use anyhow::Context as _;
use pm_api::Reach;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::util::SubscriberInitExt as _;

use crate::autostart::{self, Launch, Registration};
use crate::{Dirs, Library, Settings};

/// What `--help` says.
const HELP: &str = "\
pm-library: the song library. One computer holds the home's packages, and every PianoMachine on
the home network that uses it lists them beside its own.

Usage: pm-library [options]

  --data-dir DIR   keep its settings, its packages and its log in DIR
  --port PORT      listen on PORT (7372 unless told)
  --log FILTER     what to log, as a tracing filter; RUST_LOG is read without it
  --autostart on|off
                   start this library when you sign in, or stop doing so (Windows, macOS), with
                   the --data-dir and --port given here; then exit
  --reset-password forget the password chosen on its page: make and print a new six-digit code
                   for the library in --data-dir, then exit; start the library again to use it
  --background     start to the icon in the bar with no window, as a start at sign-in does
  --help           say this
  --version        say the version

Its page is at http://<this computer>:7372/admin/. Changing it from another device needs the
six-digit code it prints when it starts, or the password you chose on its page. On Windows and
macOS it has an icon in the bar: closing its window leaves it serving, and Quit on the icon stops
it.";

/// What the command line asks for.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Cli {
    /// `--data-dir`.
    pub data_dir: Option<PathBuf>,
    /// `--port`.
    pub port: Option<u16>,
    /// `--log`.
    pub log: Option<String>,
    /// `--autostart on` or `off`.
    pub autostart: Option<bool>,
    /// `--background`: the icon and no window.
    pub background: bool,
    /// `--reset-password`.
    pub reset_password: bool,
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
                "--autostart" => {
                    cli.autostart = Some(match value("on or off")?.as_str() {
                        "on" => true,
                        "off" => false,
                        other => anyhow::bail!("--autostart takes on or off, not {other}"),
                    });
                }
                autostart::BACKGROUND_FLAG => cli.background = true,
                "--reset-password" => cli.reset_password = true,
                "--help" | "-h" => cli.help = true,
                "--version" | "-V" => cli.version = true,
                other => {
                    anyhow::bail!("pm-library does not know {other}; --help lists what it does")
                }
            }
        }
        if cli.autostart.is_some() && cli.background {
            anyhow::bail!("--autostart registers and exits; it does not go with --background");
        }
        if cli.reset_password && (cli.autostart.is_some() || cli.background) {
            anyhow::bail!("--reset-password makes a code and exits; give it with --data-dir alone");
        }
        Ok(cli)
    }
}

/// Which of the two executables is running.
///
/// **Two because `#![windows_subsystem]` is a property of a binary crate root**, as in
/// KaraokeMachine: with the `desktop` feature `pm-library` is a GUI-subsystem program on Windows,
/// so a start at sign-in flashes no console, and `pm-library-console` is the one to type at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    /// `pm-library`: the icon in the bar and the window, where they are built.
    Windowed,
    /// `pm-library-console`: no icon and no window, its console kept.
    Console,
}

/// Whether this run puts an icon in the bar: the windowed executable of a build with one.
#[must_use]
pub fn wants_the_desktop(shell: Shell, desktop_built: bool) -> bool {
    matches!(shell, Shell::Windowed) && desktop_built
}

/// Whether the window opens at the start: not for a start at sign-in (`--background` on Windows,
/// a login item's launch on macOS), unless there is no icon to come back to it from.
#[must_use]
pub fn shows_the_window_at_start(background: bool, at_sign_in: bool, has_an_icon: bool) -> bool {
    !has_an_icon || !(background || at_sign_in)
}

/// Whether this build has the icon and the window.
const DESKTOP_BUILT: bool = cfg!(all(feature = "desktop", any(windows, target_os = "macos")));

/// The program: reads the command line, and serves until stopped.
///
/// # Errors
///
/// A command line that does not read, a folder that cannot be made, a port in use, a sign-in
/// registration refused.
pub fn run(shell: Shell) -> anyhow::Result<()> {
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
    if let Some(on) = cli.autostart {
        return switch_autostart(on, &cli);
    }
    let dirs = match &cli.data_dir {
        Some(dir) => Dirs::at(dir),
        None => Dirs::discover().context("this system names no home folder: give --data-dir")?,
    };
    if cli.reset_password {
        let code = reset_password(&dirs)?;
        println!("The library's new code is {code}. If it is running, start it again to use it.");
        return Ok(());
    }
    std::fs::create_dir_all(&dirs.root)
        .with_context(|| format!("cannot make {}", dirs.root.display()))?;
    logging(&dirs, cli.log.as_deref());
    match Launch::current(cli.data_dir.as_deref(), cli.port) {
        Ok(launch) => autostart::remember(launch),
        Err(error) => {
            tracing::warn!(%error, "the page's switch cannot find this program to register")
        }
    }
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
    // room, as the app's code on its own screen is. A password its owner chose is never printed.
    if settings.chosen {
        tracing::info!("it asks for the password chosen on its page");
    } else {
        tracing::info!("its code is {}", settings.code);
    }
    #[cfg(all(feature = "desktop", any(windows, target_os = "macos")))]
    if wants_the_desktop(shell, DESKTOP_BUILT) {
        return crate::desktop::run(server, &library, &page, cli.background);
    }
    let _ = (shell, DESKTOP_BUILT);
    // The server runs on its own threads; this one waits to be asked to stop, then stops as *Quit*
    // does: the announcement first, then the server, which lets the requests in flight finish.
    crate::stop::wait().context("cannot wait for a request to stop")?;
    library.host().withdraw();
    drop(server);
    tracing::info!("the song library has stopped");
    Ok(())
}

/// `--reset-password`: a new code for the library in `dirs`, in place of the one it made or the
/// password its owner chose. A running library goes on asking for the old one until it starts again.
///
/// **Only a library that is there**: a wrong `--data-dir` is said, rather than a new library made
/// in it and its code printed as if it were the old one's.
fn reset_password(dirs: &Dirs) -> anyhow::Result<String> {
    if !dirs.settings_file().is_file() {
        anyhow::bail!(
            "there is no song library in {}: give its folder with --data-dir",
            dirs.root.display()
        );
    }
    let mut settings = Settings::load_or_create(dirs)
        .with_context(|| format!("cannot read the settings in {}", dirs.root.display()))?;
    settings.new_code();
    settings
        .save(dirs)
        .with_context(|| format!("cannot write the settings in {}", dirs.root.display()))?;
    Ok(settings.code)
}

/// `--autostart on|off`: makes or removes the registration, and says what the system now says.
fn switch_autostart(on: bool, cli: &Cli) -> anyhow::Result<()> {
    let launch = Launch::current(cli.data_dir.as_deref(), cli.port)
        .context("could not find this program to register")?;
    let now = autostart::set(on, &launch)?;
    println!(
        "{}",
        match now {
            Registration::On => "pm-library will start when you sign in.".to_owned(),
            Registration::Off => "pm-library will not start when you sign in.".to_owned(),
            Registration::NeedsApproval => "pm-library will start when you sign in once you \
                                            allow it in System Settings, under General, Login \
                                            Items."
                .to_owned(),
            Registration::Unavailable(instead) => instead,
        }
    );
    Ok(())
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

    #[test]
    fn autostart_takes_on_or_off_and_goes_with_a_folder_and_a_port() {
        assert_eq!(
            cli(&["--autostart", "on"]).expect("on").autostart,
            Some(true)
        );
        assert_eq!(
            cli(&["--autostart=off"]).expect("off").autostart,
            Some(false)
        );
        assert!(cli(&["--autostart", "yes"]).is_err());
        assert!(cli(&["--autostart"]).is_err(), "it needs a word");
        assert_eq!(cli(&[]).expect("nothing").autostart, None);
        let parsed = cli(&[
            "--autostart",
            "on",
            "--data-dir",
            "D:/library",
            "--port",
            "7572",
        ])
        .expect("reads");
        assert_eq!(parsed.data_dir, Some(PathBuf::from("D:/library")));
        assert_eq!(parsed.port, Some(7572));
        assert!(cli(&["--autostart", "on", "--background"]).is_err());
    }

    #[test]
    fn reset_password_makes_a_new_code_for_the_library_that_is_there() {
        assert!(cli(&["--reset-password"]).expect("reads").reset_password);
        assert!(cli(&["--reset-password", "--background"]).is_err());
        assert!(cli(&["--reset-password", "--autostart", "on"]).is_err());

        let dir = std::env::temp_dir().join(format!("pm-library-reset-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let dirs = Dirs::at(&dir);
        assert!(reset_password(&dirs).is_err(), "no library there");
        assert!(!dir.exists(), "and none made");

        let mut before = Settings::load_or_create(&dirs).expect("made");
        before.choose_password("Fur;Elise");
        before.save(&dirs).expect("saved");
        let code = reset_password(&dirs).expect("reset");
        let after = Settings::load_or_create(&dirs).expect("read");
        assert!(pm_api::auth::is_code(&code));
        assert_eq!((after.code, after.chosen), (code, false));
        assert_eq!(after.id, before.id, "its devices still know it");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_background_flag_is_the_one_the_run_value_passes() {
        assert!(
            cli(&[autostart::BACKGROUND_FLAG])
                .expect("reads")
                .background
        );
    }

    #[test]
    fn only_the_windowed_program_of_a_desktop_build_has_an_icon() {
        assert!(wants_the_desktop(Shell::Windowed, true));
        assert!(!wants_the_desktop(Shell::Windowed, false), "Linux");
        assert!(!wants_the_desktop(Shell::Console, true));
    }

    #[test]
    fn a_start_at_sign_in_shows_the_icon_and_no_window() {
        assert!(shows_the_window_at_start(false, false, true), "by hand");
        assert!(
            !shows_the_window_at_start(true, false, true),
            "Windows' Run value"
        );
        assert!(
            !shows_the_window_at_start(false, true, true),
            "a macOS login item"
        );
        assert!(
            shows_the_window_at_start(true, true, false),
            "with no icon to come back from, the window is the only sign it is running"
        );
    }
}
