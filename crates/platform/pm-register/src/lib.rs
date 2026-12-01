//! Telling the operating system which program opens which files, per user: the `--register` and
//! `--unregister` of the app and the Package Builder, as KaraokeMachine's programs have them.
//!
//! **The current executable is what gets recorded**, wherever it is, so a portable folder unzipped
//! anywhere works as well as an installed copy; the Windows setup program runs the same command at
//! install time. A console twin (`*-console`) records the windowed program beside it instead, since
//! that is the one a double-click should reach.
//!
//! **Per user, never machine-wide**, so nothing asks for elevation:
//!
//! - **Windows**: `HKEY_CURRENT_USER\Software\Classes`. A class (the program's ProgID) says what the
//!   files are called, their icon (out of the executable's own resources) and how to open them, and
//!   each extension points at it. An extension that pointed at another program before keeps that
//!   program's name, and gets it back on `--unregister`.
//! - **Linux**: `$XDG_DATA_HOME` (`~/.local/share`): the program's desktop entry (its `MimeType=` line
//!   says what it opens), a shared-mime-info definition of any type the program invents, and its
//!   icon. The `.deb` installs the same files system-wide; this is for the tarball and portable copy.
//! - **macOS**: nothing to write. A bundle's `Info.plist` declares its document types and
//!   LaunchServices reads them when the `.app` is installed, so `--register` only asks it to read the
//!   bundle again, and `--unregister` says to move the bundle to the Trash.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

/// A program that opens files.
#[derive(Debug, Clone, Copy)]
pub struct Program {
    /// The executable's name without extension, which is also its desktop entry's file name and its
    /// icon's name in the icon theme on Linux.
    pub id: &'static str,
    /// What its `.app` is called on macOS, for the messages there.
    pub bundle: &'static str,
    /// Its desktop entry, as the `.deb` installs it: `Exec=` lines naming `id`, which a per-user
    /// registration points at the executable's own path.
    pub desktop_entry: &'static str,
    /// The shared-mime-info definition of the file type it invents, if any, with its file name.
    pub mime_info: Option<(&'static str, &'static str)>,
    /// Its icon, as a 256-pixel PNG.
    pub icon_png: &'static [u8],
}

/// Files of one kind, as Windows' registry names them.
#[derive(Debug, Clone, Copy)]
pub struct FileType {
    /// The extensions, without the dot.
    pub extensions: &'static [&'static str],
    /// The class the extensions point at: `Vendor.Program.Kind`.
    pub prog_id: &'static str,
    /// What a file of the kind is called, in Explorer's Type column.
    pub description: &'static str,
}

/// What the console twin is called beside the windowed executable.
const CONSOLE_SUFFIX: &str = "-console";

/// The windowed executable beside `exe`, when `exe` is a console twin and it is there.
fn windowed_twin_of(exe: &Path) -> Option<PathBuf> {
    let windowed = exe.file_stem()?.to_str()?.strip_suffix(CONSOLE_SUFFIX)?;
    let mut sibling = exe.with_file_name(windowed);
    if let Some(extension) = exe.extension() {
        sibling.set_extension(extension);
    }
    sibling.is_file().then_some(sibling)
}

/// `path` made absolute and free of links, without Windows' `\\?\` prefix, which Explorer does not
/// understand in a command.
fn tidy(path: &Path) -> PathBuf {
    let Ok(canonical) = path.canonicalize() else {
        return path.to_path_buf();
    };
    match canonical.to_string_lossy().strip_prefix(r"\\?\") {
        Some(stripped) => PathBuf::from(stripped),
        None => canonical,
    }
}

/// The executable a registration names: this one, or the windowed program when this is its
/// console twin.
pub fn executable() -> Result<PathBuf> {
    let exe = std::env::current_exe().context("finding this executable")?;
    let exe = windowed_twin_of(&exe).unwrap_or(exe);
    Ok(tidy(&exe))
}

/// Associates `types` with this executable for the current user, and returns the executable named.
pub fn register(program: &Program, types: &[FileType]) -> Result<PathBuf> {
    let exe = executable()?;
    platform::register(program, types, &exe)?;
    Ok(exe)
}

/// Takes the association of `types` back off. Unregistering twice is harmless.
pub fn unregister(program: &Program, types: &[FileType]) -> Result<()> {
    platform::unregister(program, types)
}

/// The desktop entry of `program`, pointing at `exe`: every `Exec=` line naming the program by its
/// id names the executable instead, and a `TryExec=` before the first hides the entry once the
/// executable has gone.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))] // Tested everywhere, used on Linux.
fn desktop_entry_for(program: &Program, exe: &Path) -> String {
    let exe = exe.to_string_lossy();
    let named = format!("Exec={}", program.id);
    let mut out = String::with_capacity(program.desktop_entry.len() + 2 * exe.len());
    let mut tried = false;
    for line in program.desktop_entry.lines() {
        match line
            .strip_prefix(&named)
            .filter(|rest| rest.is_empty() || rest.starts_with(' '))
        {
            Some(arguments) => {
                if !tried {
                    out.push_str(&format!("TryExec={exe}\n"));
                    tried = true;
                }
                out.push_str(&format!("Exec={}{arguments}\n", quoted(&exe)));
            }
            None => {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    out
}

/// `exe` as the desktop entry specification wants it in `Exec=`: quoted, with its four escapes,
/// when it holds a reserved character.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn quoted(exe: &str) -> String {
    const RESERVED: &[char] = &[
        ' ', '\t', '\n', '"', '\'', '\\', '>', '<', '~', '|', '&', ';', '$', '*', '?', '#', '(',
        ')', '`',
    ];
    if !exe.contains(RESERVED) {
        return exe.to_owned();
    }
    let escaped = exe
        .replace('\\', r"\\")
        .replace('"', r#"\""#)
        .replace('`', r"\`")
        .replace('$', r"\$");
    format!("\"{escaped}\"")
}

#[cfg(windows)]
mod platform {
    use super::*;

    use windows_registry::{CURRENT_USER, Key};

    pub fn register(_program: &Program, types: &[FileType], exe: &Path) -> Result<()> {
        let classes = CURRENT_USER
            .create("Software\\Classes")
            .context("opening HKCU\\Software\\Classes")?;
        for file_type in types {
            write(&classes, file_type, exe)?;
        }
        Ok(())
    }

    pub fn unregister(_program: &Program, types: &[FileType]) -> Result<()> {
        let classes = CURRENT_USER
            .create("Software\\Classes")
            .context("opening HKCU\\Software\\Classes")?;
        for file_type in types {
            remove(&classes, file_type);
        }
        Ok(())
    }

    /// The value, on an extension's key, that keeps the class it pointed at before.
    fn previous(file_type: &FileType) -> String {
        format!("{}.Previous", file_type.prog_id)
    }

    /// Writes the class of `file_type` under `classes`, and points its extensions at it.
    pub(super) fn write(classes: &Key, file_type: &FileType, exe: &Path) -> Result<()> {
        let id = file_type.prog_id;
        let class = classes
            .create(id)
            .with_context(|| format!("creating {id}"))?;
        class
            .set_string("", file_type.description)
            .context("naming the class")?;
        // The executable's own icon, which build.rs attaches, so nothing else has to be shipped.
        class
            .create("DefaultIcon")
            .and_then(|icon| icon.set_string("", format!("\"{}\",0", exe.display())))
            .context("setting the document icon")?;
        // Quoted, because a path with a space in it is the ordinary case.
        class
            .create("shell\\open\\command")
            .and_then(|command| command.set_string("", format!("\"{}\" \"%1\"", exe.display())))
            .context("setting the open command")?;

        for extension in file_type.extensions {
            let key = classes
                .create(format!(".{extension}"))
                .with_context(|| format!("creating .{extension}"))?;
            // What it pointed at before, given back by `remove`. Recorded once: a second
            // registration must not record this program as the one before it.
            if let Ok(before) = key.get_string("")
                && !before.is_empty()
                && before != id
            {
                key.set_string(previous(file_type), &before)
                    .context("keeping the previous class")?;
            }
            key.set_string("", id)
                .with_context(|| format!("pointing .{extension} at {id}"))?;
            // Listed among the programs that can open it, so Open With offers it even after
            // somebody chooses another.
            key.create("OpenWithProgids")
                .and_then(|list| list.set_string(id, ""))
                .context("adding to OpenWithProgids")?;
        }
        Ok(())
    }

    /// Takes back what [`write`] wrote, giving each extension back the class it had before, and
    /// removing any key left empty. Missing keys are not an error.
    pub(super) fn remove(classes: &Key, file_type: &FileType) {
        let id = file_type.prog_id;
        for extension in file_type.extensions {
            let name = format!(".{extension}");
            let Ok(key) = writable(classes, &name) else {
                continue;
            };
            if let Ok(list) = writable(classes, &format!("{name}\\OpenWithProgids")) {
                let _ = list.remove_value(id);
                drop(list);
                if is_empty(classes, &format!("{name}\\OpenWithProgids")) {
                    let _ = classes.remove_tree(format!("{name}\\OpenWithProgids"));
                }
            }
            if key.get_string("").is_ok_and(|current| current == id) {
                match key.get_string(previous(file_type)) {
                    Ok(before) => {
                        let _ = key.set_string("", &before);
                    }
                    Err(_) => {
                        let _ = key.remove_value("");
                    }
                }
            }
            let _ = key.remove_value(previous(file_type));
            drop(key);
            if is_empty(classes, &name) {
                let _ = classes.remove_tree(&name);
            }
        }
        let _ = classes.remove_tree(id);
    }

    /// The key `path` under `classes`, opened to change, when it is there: `open` alone reads.
    fn writable(classes: &Key, path: &str) -> windows_registry::Result<Key> {
        classes.options().read().write().open(path)
    }

    /// Whether the key `path` under `classes` holds no value and no key.
    fn is_empty(classes: &Key, path: &str) -> bool {
        let Ok(key) = classes.open(path) else {
            return false;
        };
        let no_values = key.values().is_ok_and(|mut v| v.next().is_none());
        let no_keys = key.keys().is_ok_and(|mut k| k.next().is_none());
        no_values && no_keys
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// A scratch key under HKCU standing in for `Software\Classes`, removed when dropped.
        struct Scratch(String);

        impl Scratch {
            fn new(name: &str) -> (Self, Key) {
                let path = format!("Software\\PianoMachineTest-{name}-{}", std::process::id());
                let _ = CURRENT_USER.remove_tree(&path);
                let key = CURRENT_USER.create(&path).unwrap();
                (Self(path), key)
            }
        }

        impl Drop for Scratch {
            fn drop(&mut self) {
                let _ = CURRENT_USER.remove_tree(&self.0);
            }
        }

        const TYPE: FileType = FileType {
            extensions: &["pmtesta", "pmtestb"],
            prog_id: "PianoMachine.Test.Package",
            description: "Test package",
        };

        #[test]
        fn writes_the_class_and_points_the_extensions_at_it() {
            let (_scratch, classes) = Scratch::new("write");
            let exe = Path::new(r"C:\Programs\PianoMachine\pianomachine.exe");
            write(&classes, &TYPE, exe).unwrap();
            let class = classes.open(TYPE.prog_id).unwrap();
            assert_eq!(class.get_string("").unwrap(), "Test package");
            let command = classes
                .open(format!("{}\\shell\\open\\command", TYPE.prog_id))
                .unwrap();
            assert_eq!(
                command.get_string("").unwrap(),
                r#""C:\Programs\PianoMachine\pianomachine.exe" "%1""#
            );
            for extension in TYPE.extensions {
                let key = classes.open(format!(".{extension}")).unwrap();
                assert_eq!(key.get_string("").unwrap(), TYPE.prog_id);
            }
            remove(&classes, &TYPE);
            assert!(classes.open(TYPE.prog_id).is_err());
            assert!(
                classes.open(".pmtesta").is_err(),
                "an empty extension key is left"
            );
        }

        #[test]
        fn gives_an_extension_back_what_it_had_before() {
            let (_scratch, classes) = Scratch::new("previous");
            let first = classes.create(".pmtesta").unwrap();
            first.set_string("", "Another.Viewer").unwrap();
            first
                .create("OpenWithProgids")
                .unwrap()
                .set_string("Other.Player", "")
                .unwrap();
            drop(first);

            let exe = Path::new(r"C:\pm\pianomachine.exe");
            write(&classes, &TYPE, exe).unwrap();
            // Twice, as a reinstall does: the class before must stay the other program's.
            write(&classes, &TYPE, exe).unwrap();
            assert_eq!(
                classes.open(".pmtesta").unwrap().get_string("").unwrap(),
                TYPE.prog_id
            );

            remove(&classes, &TYPE);
            let first = classes.open(".pmtesta").unwrap();
            assert_eq!(first.get_string("").unwrap(), "Another.Viewer");
            assert!(
                first
                    .get_string("PianoMachine.Test.Package.Previous")
                    .is_err()
            );
            let list = classes.open(".pmtesta\\OpenWithProgids").unwrap();
            assert!(list.get_string("Other.Player").is_ok());
            assert!(list.get_string(TYPE.prog_id).is_err());
            // The second extension had nothing before, so nothing is left of it.
            assert!(classes.open(".pmtestb").is_err());
        }

        #[test]
        fn leaves_an_extension_alone_that_another_program_took_since() {
            let (_scratch, classes) = Scratch::new("taken");
            write(&classes, &TYPE, Path::new(r"C:\pm\pianomachine.exe")).unwrap();
            classes
                .create(".pmtesta")
                .unwrap()
                .set_string("", "Another.Program")
                .unwrap();
            remove(&classes, &TYPE);
            assert_eq!(
                classes.open(".pmtesta").unwrap().get_string("").unwrap(),
                "Another.Program"
            );
        }
    }
}

#[cfg(target_os = "linux")]
mod platform {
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
            .or_else(|| {
                std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
            })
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
        let _ = std::fs::remove_file(
            share.join(format!("icons/hicolor/256x256/apps/{}.png", program.id)),
        );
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
            let share =
                std::env::temp_dir().join(format!("pm-register-share-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&share);
            let program = Program {
                id: "pm-test",
                bundle: "PM Test",
                desktop_entry: "[Desktop Entry]\nExec=pm-test %f\n",
                mime_info: Some(("pm-test.xml", "<mime-info/>")),
                icon_png: b"png",
            };
            write(&share, &program, Path::new("/opt/pm/pm-test")).unwrap();
            let entry =
                std::fs::read_to_string(share.join("applications/pm-test.desktop")).unwrap();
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
}

#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    use anyhow::bail;

    pub fn register(program: &Program, _types: &[FileType], exe: &Path) -> Result<()> {
        let Some(bundle) = bundle_of(exe) else {
            bail!(
                "this is not inside a .app bundle, and on macOS the file types are declared by the \
                 bundle rather than by a command. Use {}.app, the one the installer put in \
                 /Applications.",
                program.bundle
            );
        };
        let lsregister = "/System/Library/Frameworks/CoreServices.framework/Frameworks\
                          /LaunchServices.framework/Support/lsregister";
        let status = std::process::Command::new(lsregister)
            .arg("-f")
            .arg(&bundle)
            .status()
            .context("running lsregister")?;
        if !status.success() {
            bail!("lsregister exited with {status}");
        }
        Ok(())
    }

    pub fn unregister(program: &Program, _types: &[FileType]) -> Result<()> {
        bail!(
            "on macOS the file types belong to the bundle. Move {}.app to the Trash to remove them.",
            program.bundle
        )
    }

    /// The `.app` an executable at `Foo.app/Contents/MacOS/foo` sits in.
    fn bundle_of(exe: &Path) -> Option<PathBuf> {
        let macos = exe.parent()?;
        let contents = macos.parent()?;
        let bundle = contents.parent()?;
        (macos.file_name()? == "MacOS"
            && contents.file_name()? == "Contents"
            && bundle.extension().is_some_and(|ext| ext == "app"))
        .then(|| bundle.to_path_buf())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn finds_the_bundle_an_executable_is_in() {
            assert_eq!(bundle_of(Path::new("/usr/local/bin/pianomachine")), None);
            assert_eq!(
                bundle_of(Path::new(
                    "/Applications/PianoMachine.app/Contents/MacOS/pianomachine"
                )),
                Some(PathBuf::from("/Applications/PianoMachine.app"))
            );
        }
    }
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
mod platform {
    use super::*;
    use anyhow::bail;

    pub fn register(_program: &Program, _types: &[FileType], _exe: &Path) -> Result<()> {
        bail!("this platform has no file association to register")
    }

    pub fn unregister(_program: &Program, _types: &[FileType]) -> Result<()> {
        bail!("this platform has no file association to remove")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROGRAM: Program = Program {
        id: "pianomachine",
        bundle: "PianoMachine",
        desktop_entry: "[Desktop Entry]\nName=PianoMachine\nExec=pianomachine %f\n\
                        Icon=pianomachine\n[Desktop Action browser]\nExec=pianomachine\n\
                        Exec=pianomachine-other\n",
        mime_info: None,
        icon_png: &[],
    };

    #[test]
    fn the_entry_points_at_the_executable() {
        let entry = desktop_entry_for(&PROGRAM, Path::new("/home/me/pm/pianomachine"));
        assert_eq!(
            entry,
            "[Desktop Entry]\nName=PianoMachine\nTryExec=/home/me/pm/pianomachine\n\
             Exec=/home/me/pm/pianomachine %f\nIcon=pianomachine\n[Desktop Action browser]\n\
             Exec=/home/me/pm/pianomachine\nExec=pianomachine-other\n"
        );
    }

    #[test]
    fn a_path_with_a_space_is_quoted() {
        let entry = desktop_entry_for(&PROGRAM, Path::new("/home/me/My Apps/pianomachine"));
        assert!(
            entry.contains("Exec=\"/home/me/My Apps/pianomachine\" %f"),
            "{entry}"
        );
    }

    #[test]
    fn the_console_twin_hands_the_registration_to_the_windowed_program() {
        let folder = std::env::temp_dir().join(format!("pm-register-twin-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let extension = if cfg!(windows) { ".exe" } else { "" };
        let windowed = folder.join(format!("pianomachine{extension}"));
        let console = folder.join(format!("pianomachine-console{extension}"));
        std::fs::write(&console, b"stand-in").unwrap();
        assert_eq!(windowed_twin_of(&console), None);
        std::fs::write(&windowed, b"stand-in").unwrap();
        assert_eq!(windowed_twin_of(&console), Some(windowed.clone()));
        assert_eq!(windowed_twin_of(&windowed), None);
        let _ = std::fs::remove_dir_all(&folder);
    }
}
