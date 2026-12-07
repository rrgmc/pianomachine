//! Linux: the desktop entry, MIME definition and icon under `$XDG_DATA_HOME`, as the crate docs
//! describe.

use super::*;

pub fn register(program: &Program, _types: &[FileType], exe: &Path) -> Result<()> {
    write(&data_home()?, program, exe)
}

pub fn unregister(program: &Program, _types: &[FileType]) -> Result<()> {
    remove(&data_home()?, program);
    Ok(())
}

/// `$XDG_DATA_HOME`, else `~/.local/share`: the per-user half of the XDG data directories.
fn data_home() -> Result<PathBuf> {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .context("neither XDG_DATA_HOME nor HOME is set, so there is nowhere to register")
}

/// The desktop entry, the MIME definition and the icon, under `share`; then the caches.
pub(super) fn write(share: &Path, program: &Program, exe: &Path) -> Result<()> {
    if let Some((name, xml)) = program.mime_info {
        let dir = share.join("mime/packages");
        std::fs::create_dir_all(&dir).with_context(|| format!("making {}", dir.display()))?;
        std::fs::write(dir.join(name), xml).context("writing the MIME definition")?;
    }
    let apps = share.join("applications");
    std::fs::create_dir_all(&apps).with_context(|| format!("making {}", apps.display()))?;
    std::fs::write(
        apps.join(format!("{}.desktop", program.id)),
        desktop_entry_for(program, exe),
    )
    .context("writing the desktop entry")?;
    let icons = share.join("icons/hicolor");
    let dir = icons.join("256x256/apps");
    std::fs::create_dir_all(&dir).with_context(|| format!("making {}", dir.display()))?;
    std::fs::write(dir.join(format!("{}.png", program.id)), program.icon_png)
        .context("writing the icon")?;
    refresh_caches(share);
    Ok(())
}

/// Removes what [`write`] wrote, leaving the shared directories alone.
pub(super) fn remove(share: &Path, program: &Program) {
    if let Some((name, _)) = program.mime_info {
        let _ = std::fs::remove_file(share.join("mime/packages").join(name));
    }
    let _ = std::fs::remove_file(share.join(format!("applications/{}.desktop", program.id)));
    let _ =
        std::fs::remove_file(share.join(format!("icons/hicolor/256x256/apps/{}.png", program.id)));
    refresh_caches(share);
}

/// Asks the three caches to notice. Advisory: without them the entry works after the next
/// login, and a minimal system may have none of the commands.
fn refresh_caches(share: &Path) {
    let commands: [(&str, &[&str], PathBuf); 3] = [
        ("update-mime-database", &[], share.join("mime")),
        ("update-desktop-database", &[], share.join("applications")),
        (
            "gtk-update-icon-cache",
            &["-qtf"],
            share.join("icons/hicolor"),
        ),
    ];
    for (command, flags, argument) in commands {
        if !argument.is_dir() {
            continue;
        }
        // Quiet: update-mime-database lectures about XDG_DATA_DIRS on a terminal that only
        // asked to register.
        match std::process::Command::new(command)
            .args(flags)
            .arg(&argument)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
        {
            Ok(status) if status.success() => {}
            Ok(status) => tracing::debug!("{command} exited with {status}"),
            Err(error) => tracing::debug!("{command} is not installed: {error}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_removes_the_entry_the_definition_and_the_icon() {
        let share = std::env::temp_dir().join(format!("pm-register-share-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&share);
        let program = Program {
            id: "pm-test",
            bundle: "PM Test",
            desktop_entry: "[Desktop Entry]\nExec=pm-test %f\n",
            mime_info: Some(("pm-test.xml", "<mime-info/>")),
            icon_png: b"png",
        };
        write(&share, &program, Path::new("/opt/pm/pm-test")).unwrap();
        let entry = std::fs::read_to_string(share.join("applications/pm-test.desktop")).unwrap();
        assert!(entry.contains("Exec=/opt/pm/pm-test %f"), "{entry}");
        assert!(share.join("mime/packages/pm-test.xml").is_file());
        assert!(
            share
                .join("icons/hicolor/256x256/apps/pm-test.png")
                .is_file()
        );
        remove(&share, &program);
        assert!(!share.join("applications/pm-test.desktop").exists());
        assert!(!share.join("mime/packages/pm-test.xml").exists());
        assert!(
            !share
                .join("icons/hicolor/256x256/apps/pm-test.png")
                .exists()
        );
        let _ = std::fs::remove_dir_all(&share);
    }
}
