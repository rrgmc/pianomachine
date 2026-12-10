//! `--register` and `--unregister`: a folder's `.pmbuild` opens with the Builder, per user, as
//! KaraokeMachine's `km-package-builder` does for `.kmbuild`. What is written where is
//! `sm-register`'s; this is what the Builder claims.

use anyhow::Result;
use sm_register::{FileType, Icon, Program};

/// The Builder, as the platform's file associations name it.
const PROGRAM: Program = Program {
    id: "pm-package-builder",
    bundle: crate::APP_NAME,
    desktop_entry: include_str!("../linux/pm-package-builder.desktop"),
    mime_info: Some((
        "pm-package-builder.xml",
        include_str!("../linux/pm-package-builder.xml"),
    )),
    icons: &[Icon {
        name: "pm-package-builder",
        pngs: &[(256, include_bytes!("../icon/pm-package-builder-256.png"))],
    }],
};

/// The one type the Builder claims: the database of a folder it curates.
const CURATED: FileType = FileType {
    extensions: &[pm_curation::workspace::EXTENSION],
    prog_id: "PianoMachine.PackageBuilder",
    description: "PianoMachine curated folder",
};

/// Associates `.pmbuild` with this executable.
pub fn register() -> Result<()> {
    let exe = sm_register::register(&PROGRAM, &[CURATED])?;
    println!("registered: .pmbuild opens with {}", exe.display());
    Ok(())
}

/// Takes the association back off.
pub fn unregister() -> Result<()> {
    sm_register::unregister(&PROGRAM, &[CURATED])?;
    println!("unregistered: .pmbuild no longer opens with the Package Builder");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_entry_and_the_definition_agree() {
        let (_, xml) = PROGRAM.mime_info.unwrap();
        assert!(xml.contains(r#"type="application/x-pm-package-builder""#));
        assert!(xml.contains(r#"<glob pattern="*.pmbuild"/>"#));
        let entry = PROGRAM.desktop_entry;
        assert!(entry.contains("MimeType=application/x-pm-package-builder;\n"));
        assert!(entry.contains("Exec=pm-package-builder %f\n"));
        assert!(entry.contains("Icon=pm-package-builder\n"));
    }
}
