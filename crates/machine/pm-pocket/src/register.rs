//! `--register` and `--unregister`: Pocket in the desktop's menus, per user. What is written where
//! is `sm-register`'s; this is what Pocket claims, which is no file type at all.
//!
//! **No type.** `.pmpkg` packages open with the full app, and MIDI and KAR files are left to the
//! programs that already own them (`File associations` in docs/decisions/distribution.md), so the
//! one thing to write is Linux's menu entry and icon, for the tarball and the portable copy (the
//! `.deb` installs the same files system-wide). On Windows the setup program makes the Start menu
//! entry, and on macOS the bundle in /Applications is the entry: there `--register` only asks
//! LaunchServices to read the bundle again.

use anyhow::Result;
use sm_register::{Icon, Program};

/// Pocket, as the platform's menus name it.
const PROGRAM: Program = Program {
    id: "pianomachine-pocket",
    bundle: "PianoMachine Pocket",
    desktop_entry: include_str!("../linux/pianomachine-pocket.desktop"),
    mime_info: None,
    icons: &[Icon {
        name: "pianomachine-pocket",
        pngs: &[(
            256,
            include_bytes!("../../../../icon/pianomachine-pocket-256.png"),
        )],
    }],
};

/// Puts Pocket's entry, pointing at this executable, in the menus.
pub fn register() -> Result<()> {
    let exe = sm_register::register(&PROGRAM, &[])?;
    println!(
        "registered: PianoMachine Pocket's menu entry runs {}",
        exe.display()
    );
    Ok(())
}

/// Takes the entry back off.
pub fn unregister() -> Result<()> {
    sm_register::unregister(&PROGRAM, &[])?;
    println!("unregistered: PianoMachine Pocket's menu entry is gone");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The entry names the program and its icon, and claims no type.
    #[test]
    fn the_entry_names_pocket_and_claims_nothing() {
        let entry = PROGRAM.desktop_entry;
        assert!(entry.contains("Exec=pianomachine-pocket %f\n"));
        assert!(entry.contains("Icon=pianomachine-pocket\n"));
        assert!(entry.contains("StartupWMClass=pianomachine-pocket\n"));
        assert!(!entry.lines().any(|l| l.starts_with("MimeType=")));
        assert!(PROGRAM.mime_info.is_none());
    }
}
