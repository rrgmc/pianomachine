//! Opening a URL in the default browser, as KaraokeMachine's `km-osopen` does (copied, trimmed).

use std::process::Command;

/// Windows' flag for a child process that opens no console window.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Hands `url` to the system's opener: `start` on Windows, `open` on macOS, `xdg-open` elsewhere.
pub fn open(url: &str) -> std::io::Result<()> {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("cmd");
        command.args(["/c", "start", ""]);
        // `start` reads its own command line: the URL is quoted whole so `&` is not a separator.
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.raw_arg(format!("\"{url}\""));
            command.creation_flags(CREATE_NO_WINDOW);
        }
        command
    } else if cfg!(target_os = "macos") {
        let mut command = Command::new("open");
        command.arg(url);
        command
    } else {
        let mut command = Command::new("xdg-open");
        command.arg(url);
        command
    };
    let program = command.get_program().to_string_lossy().into_owned();
    let status = command
        .status()
        .map_err(|e| std::io::Error::new(e.kind(), format!("{program}: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(format!(
            "{program} exited with {status}"
        )))
    }
}
