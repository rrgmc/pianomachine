//! The PM Spec Editor.
//!
//! ```text
//! pm-spec-editor [--soundfont BANK.sf2] [--browser] [--port N] [SPEC.json]
//! ```
//!
//! Serves its page on `127.0.0.1` (port `N`, or any free one) and shows it in a window of its own
//! when built with the `desktop` feature on Windows or macOS, else (or with `--browser`) in the
//! default browser, running until Ctrl+C. The SoundFont for test play comes from `--soundfont`,
//! else from `PM_SOUNDFONT`; without one, everything but sound works. With `SPEC.json` it opens
//! that spec; without, it starts on a page to open one or make a new one.
//!
//! It is here rather than in `main.rs` because there are two executables, as KaraokeMachine's
//! tools have: `pm-spec-editor` and, with the `desktop` feature, `pm-spec-editor-console`. See
//! `src/main.rs`.

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result, bail};

#[cfg(all(feature = "desktop", any(windows, target_os = "macos")))]
use crate::desktop;
use crate::{Player, State, browser, router};

const USAGE: &str =
    "usage: pm-spec-editor [--soundfont BANK.sf2] [--browser] [--port N] [SPEC.json]";

/// The command line.
#[derive(Debug, Default)]
struct Args {
    soundfont: Option<PathBuf>,
    browser: bool,
    port: u16,
    spec: Option<PathBuf>,
}

fn parse(args: impl IntoIterator<Item = String>) -> Result<Args> {
    let mut parsed = Args {
        soundfont: std::env::var_os("PM_SOUNDFONT")
            .filter(|s| !s.is_empty())
            .map(PathBuf::from),
        ..Args::default()
    };
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--soundfont" => {
                parsed.soundfont = Some(it.next().context("--soundfont needs a path")?.into());
            }
            "--browser" => parsed.browser = true,
            "--port" => {
                let port = it.next().context("--port needs a number")?;
                parsed.port = port.parse().with_context(|| format!("bad port {port}"))?;
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            flag if flag.starts_with("--") => bail!("unknown option {flag}\n{USAGE}"),
            _ if parsed.spec.is_some() => bail!("one spec at a time\n{USAGE}"),
            _ => parsed.spec = Some(arg.into()),
        }
    }
    Ok(parsed)
}

/// Runs the Spec Editor on the process's command line: what both executables do.
pub fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    let args = parse(std::env::args().skip(1))?;

    let state = State::new(Player::start(args.soundfont.clone()));
    if let Some(spec) = &args.spec {
        state
            .open(spec)
            .map_err(anyhow::Error::msg)
            .with_context(|| format!("cannot open {}", spec.display()))?;
    }

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("cannot start the server's runtime")?;
    let listener = runtime
        .block_on(tokio::net::TcpListener::bind(("127.0.0.1", args.port)))
        .with_context(|| format!("cannot listen on 127.0.0.1:{}", args.port))?;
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
            if let Err(e) = axum::serve(listener, router(state))
                .with_graceful_shutdown(stop)
                .await
            {
                tracing::error!("server: {e}");
            }
        }
    });
    println!("PM Spec Editor at {url}");

    #[cfg(all(feature = "desktop", any(windows, target_os = "macos")))]
    let (serving, runtime) = if args.browser {
        (serving, runtime)
    } else {
        // Returns only when no window could be made; the browser is then the fallback.
        let desktop::NoWindow { serving, runtime } = desktop::run(state, &url, serving, runtime);
        (serving, runtime)
    };

    in_browser(&url, serving, &runtime)
}

/// Shows the page in the default browser and serves it until Ctrl+C.
fn in_browser(
    url: &str,
    serving: tokio::task::JoinHandle<()>,
    runtime: &tokio::runtime::Runtime,
) -> Result<()> {
    if let Err(e) = browser::open(url) {
        println!("Could not open a browser ({e}): open {url} yourself.");
    }
    println!("Press Ctrl+C to stop.");
    runtime.block_on(serving).context("the server stopped")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Result<Args> {
        parse(list.iter().map(|s| (*s).to_owned()))
    }

    #[test]
    fn reads_the_command_line() {
        let a = args(&[
            "--browser",
            "--port",
            "8300",
            "--soundfont",
            "b.sf2",
            "s.json",
        ])
        .unwrap();
        assert!(a.browser);
        assert_eq!(a.port, 8300);
        assert_eq!(a.soundfont, Some(PathBuf::from("b.sf2")));
        assert_eq!(a.spec, Some(PathBuf::from("s.json")));
        assert!(args(&["--port", "x"]).is_err());
        assert!(args(&["a.json", "b.json"]).is_err());
        assert!(args(&["--what"]).is_err());
    }
}
