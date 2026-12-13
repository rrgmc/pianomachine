//! `--register` and `--unregister`: `.pmpkg` packages open with this app, per user. What is
//! written where is `sm-register`'s; this is what the app claims.
//!
//! **Only `.pmpkg`.** MIDI and KAR files are left to the programs that already own them: the app
//! still plays one given on its command line or dropped on its window. See `File associations` in
//! docs/decisions/distribution.md.

use anyhow::Result;
use sm_register::{FileType, Icon, Program};

/// The app, as the platform's file associations name it.
const PROGRAM: Program = Program {
    id: "pianomachine",
    bundle: "Piano Machine",
    desktop_entry: include_str!("../linux/pianomachine.desktop"),
    mime_info: Some((
        "pianomachine-package.xml",
        include_str!("../linux/pianomachine-package.xml"),
    )),
    icons: &[Icon {
        name: "pianomachine",
        pngs: &[(256, include_bytes!("../../../../icon/pianomachine-256.png"))],
    }],
};

/// The one type the app claims.
const PACKAGE: FileType = FileType {
    extensions: &[pm_pkg::EXTENSION],
    prog_id: "PianoMachine.Package",
    description: "PianoMachine song package",
};

/// Associates `.pmpkg` with this executable.
pub fn register() -> Result<()> {
    let exe = sm_register::register(&PROGRAM, &[PACKAGE])?;
    println!("registered: .pmpkg opens with {}", exe.display());
    Ok(())
}

/// Takes the association back off.
pub fn unregister() -> Result<()> {
    sm_register::unregister(&PROGRAM, &[PACKAGE])?;
    println!("unregistered: .pmpkg no longer opens with PianoMachine");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The desktop entry and the definition name one type, and the entry the program and its icon.
    #[test]
    fn the_entry_and_the_definition_agree() {
        let (_, xml) = PROGRAM.mime_info.unwrap();
        assert!(xml.contains(r#"type="application/x-pianomachine-package""#));
        assert!(xml.contains(r#"<glob pattern="*.pmpkg"/>"#));
        let entry = PROGRAM.desktop_entry;
        assert!(entry.contains("MimeType=application/x-pianomachine-package;\n"));
        assert!(entry.contains("Exec=pianomachine %f\n"));
        assert!(entry.contains("Icon=pianomachine\n"));
        // MIDI and KAR files are left to the programs that already own them.
        let claimed: Vec<&str> = entry
            .lines()
            .filter(|l| l.starts_with("MimeType="))
            .collect();
        assert_eq!(claimed, ["MimeType=application/x-pianomachine-package;"]);
    }
}
