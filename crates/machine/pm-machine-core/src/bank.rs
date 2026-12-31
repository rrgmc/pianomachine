//! The sound bank: reading one, choosing the one to start with, and the recommended bank's place.
//!
//! A bank is read on a thread of its own ([`Loading`]), as Colombo's 262 MB take seconds to load,
//! and the app changes to it once it is read; a bank that does not read leaves the one playing
//! alone. What the Settings panel offers, and the work of changing the bank, is [`Banks`]; what
//! the app does with a bank once it is read (its audio, its notices) is its own.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};

use anyhow::Result;
use rustysynth::SoundFont;

use crate::fetch;
use crate::folders::soundfonts_dir;
use crate::words::{say, say_hint, say_with};
use pm_display::{BankChoices, ChoiceList};

/// What the settings keep once a bank read plays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Remember {
    /// This file, chosen by the person.
    File(String),
    /// No file: the default bank.
    Default,
}

impl Remember {
    /// The value for `settings.json`'s `soundfont`: the file, or none for the default bank.
    #[must_use]
    pub fn into_setting(self) -> Option<String> {
        match self {
            Self::File(path) => Some(path),
            Self::Default => None,
        }
    }
}

/// A bank being read on a thread of its own: its name for the screen, what to remember once it
/// plays, and the answer to come.
pub struct Loading {
    /// The bank's name, for the screen.
    pub name: String,
    /// What the settings keep once it plays.
    pub remember: Remember,
    answer: Receiver<Result<Arc<SoundFont>, String>>,
}

impl Loading {
    /// Starts reading the bank at `path`, or the bundled one for `None`; `remember` says what the
    /// settings keep once it plays. With no file of the person's, a path is Colombo.
    #[must_use]
    pub fn start(path: Option<PathBuf>, remember: Remember) -> Self {
        let name = match (&path, &remember) {
            (Some(_), Remember::Default) => fetch::COLOMBO_TITLE.to_owned(),
            (Some(path), Remember::File(_)) => path
                .file_stem()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            (None, _) => pm_bank::NAME.to_owned(),
        };
        Self {
            name,
            remember,
            answer: read_on_thread(path),
        }
    }

    /// The bank, or why it did not read, once the thread has answered; `None` while it reads.
    pub fn poll(&self) -> Option<Result<Arc<SoundFont>, String>> {
        match self.answer.try_recv() {
            Ok(read) => Some(read),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(say("bank-none"))),
        }
    }
}

/// The bank playing and the changes to it under way: its name for the Settings panel, what the
/// song list says of it, Colombo's download, the file dialog asked for and the bank being read.
/// The app keeps the bank itself, and its audio output: what a change reads is handed back to it
/// ([`Banks::poll_load`], [`Banks::poll_fetch`]).
#[derive(Default)]
pub struct Banks {
    /// The bank playing, by name.
    pub name: String,
    /// What the song list says of the bank while it is not the one wanted: the bundled one for
    /// now, Colombo's download.
    pub notice: Vec<String>,
    /// Colombo downloading.
    pub fetch: Option<fetch::Downloader>,
    /// Whether the file dialog is wanted: shown by the main loop, which has the window.
    wanted: bool,
    /// The file dialog's answer to come, while it is open.
    pick: Option<Receiver<Option<PathBuf>>>,
    /// The bank being read, to play once it is.
    load: Option<Loading>,
}

/// A bank read on request, to play: what [`Banks::poll_load`] hands back.
pub struct Read {
    /// The bank.
    pub soundfont: Arc<SoundFont>,
    /// Its name.
    pub name: String,
    /// What the settings keep once it plays.
    pub remember: Remember,
}

impl Banks {
    /// The bank `chosen` playing at the start, if it `read`; `None`, or one that did not read,
    /// is the bundled one.
    #[must_use]
    pub fn starting(chosen: Option<&Path>, read: bool) -> Self {
        let name = match chosen {
            Some(path) if read && colombo_path().as_deref() == Some(path) => {
                fetch::COLOMBO_TITLE.to_owned()
            }
            Some(path) if read => path
                .file_stem()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            _ => pm_bank::NAME.to_owned(),
        };
        Self {
            name,
            ..Self::default()
        }
    }

    /// Whether the recommended bank can be downloaded now: it is not on this device, not
    /// downloading, no file is chosen (`setting`), and there is somewhere to put it.
    #[must_use]
    pub fn can_download(&self, setting: Option<&str>) -> bool {
        self.fetch.is_none()
            && setting.is_none()
            && colombo_path().is_some_and(|path| !path.is_file())
            && !self.name.starts_with(fetch::COLOMBO_TITLE)
    }

    /// What the Settings panel offers to do with the bank: a file can be chosen where `choose`.
    #[must_use]
    pub fn choices(&self, setting: Option<&str>, choose: bool) -> BankChoices {
        BankChoices {
            download: self.can_download(setting).then(|| {
                say_with(
                    "bank-offer-line",
                    &[
                        ("bank", fetch::COLOMBO_TITLE.into()),
                        ("size", colombo_mb().into()),
                    ],
                )
            }),
            choose,
            chosen: setting.is_some(),
        }
    }

    /// How Colombo's download is going, while it downloads.
    #[must_use]
    pub fn status(&self) -> Option<String> {
        self.fetch
            .as_ref()
            .and_then(|d| d.status().line(fetch::COLOMBO_TITLE))
    }

    /// Starts downloading the recommended bank, when it can be (no file `setting`); says why
    /// it did not start.
    pub fn start_download(&mut self, setting: Option<&str>) -> Result<(), String> {
        if !self.can_download(setting) {
            return Ok(());
        }
        let Some(dir) = colombo_path()
            .as_deref()
            .and_then(Path::parent)
            .map(Path::to_owned)
        else {
            return Ok(());
        };
        self.download_into(dir).map_err(|e| {
            tracing::warn!("could not start downloading Colombo: {e}");
            say_with(
                "bank-download-refused",
                &[
                    ("bank", fetch::COLOMBO_TITLE.into()),
                    ("error", e.to_string().into()),
                ],
            )
        })
    }

    /// Starts downloading Colombo into `dir`, as at the start when no bank is set.
    pub fn download_into(&mut self, dir: PathBuf) -> std::io::Result<()> {
        let downloader = fetch::Downloader::default();
        downloader.start(sm_bank::colombo(), dir)?;
        self.fetch = Some(downloader);
        Ok(())
    }

    /// Asks the system for a bank file, which the main loop shows with [`Banks::ask_file`].
    pub fn want_file(&mut self) {
        if self.pick.is_none() {
            self.wanted = true;
        }
    }

    /// Shows the system's file dialog for a bank, over `window`, when one was asked for, opening
    /// where the file chosen now (`setting`) is.
    pub fn ask_file(&mut self, window: &sdl3::video::Window, setting: Option<&str>) {
        if !std::mem::take(&mut self.wanted) {
            return;
        }
        let (answer, answered) = std::sync::mpsc::channel();
        let start = setting
            .map(Path::new)
            .and_then(Path::parent)
            .filter(|dir| dir.is_dir())
            .map(Path::to_owned);
        let filters = [sdl3::dialog::DialogFileFilter {
            name: "SoundFont",
            pattern: "sf2",
        }];
        let shown = sdl3::dialog::show_open_file_dialog(
            &filters,
            start,
            false,
            window,
            Box::new(move |picked, _| {
                let _ = answer.send(picked.ok().and_then(|files| files.into_iter().next()));
            }),
        );
        match shown {
            Ok(()) => self.pick = Some(answered),
            Err(e) => tracing::warn!("no file dialog: {e:?}"),
        }
    }

    /// Starts reading the file the dialog gave, once it has answered; returns the notice that it
    /// is being read. A cancelled dialog does nothing.
    pub fn poll_pick(&mut self) -> Option<String> {
        let answered = self.pick.as_ref()?;
        let picked = match answered.try_recv() {
            Ok(picked) => picked,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => None,
        };
        self.pick = None;
        let path = picked?;
        let remember = Remember::File(path.to_string_lossy().into());
        Some(self.read(Some(path), remember))
    }

    /// Forgets the file chosen and reads the default bank: Colombo when it is on this device,
    /// else the bundled one. Returns the notice that it is being read.
    pub fn default_bank(&mut self) -> String {
        let colombo = colombo_path().filter(|path| path.is_file());
        self.read(colombo, Remember::Default)
    }

    /// Starts reading a bank, `None` for the bundled one; it plays, and `remember` is kept, once
    /// read. Returns the notice that it is being read.
    fn read(&mut self, path: Option<PathBuf>, remember: Remember) -> String {
        let loading = Loading::start(path, remember);
        let notice = say_with("bank-loading", &[("bank", loading.name.clone().into())]);
        self.load = Some(loading);
        notice
    }

    /// The bank being read, once it is read, or why it did not read; `None` while it reads or
    /// with none being read. The app plays it, then calls [`Banks::playing`].
    pub fn poll_load(&mut self) -> Option<Result<Read, String>> {
        let read = self.load.as_ref()?.poll()?;
        let Loading { name, remember, .. } = self.load.take()?;
        Some(match read {
            Ok(soundfont) => Ok(Read {
                soundfont,
                name,
                remember,
            }),
            Err(e) => {
                tracing::warn!(bank = name, "the bank did not read: {e}");
                Err(e)
            }
        })
    }

    /// Notes that the bank `name` plays now.
    pub fn playing(&mut self, name: &str) {
        name.clone_into(&mut self.name);
        self.notice.clear();
    }

    /// Colombo once downloaded, to play: not when a bank file was chosen while it downloaded
    /// (`setting`), which stays, Default then playing the one downloaded. While it downloads,
    /// the song list's notice says how it is going; a download that failed is let go.
    pub fn poll_fetch(&mut self, setting: Option<&str>) -> Option<Arc<SoundFont>> {
        let downloader = self.fetch.as_ref()?;
        if let Some(soundfont) = downloader.take() {
            self.fetch = None;
            return setting.is_none().then_some(soundfont);
        }
        let status = downloader.status();
        let mut notice = vec![say_with(
            "bank-bundled-for-now",
            &[("bank", pm_bank::NAME.into())],
        )];
        notice.extend(status.line(fetch::COLOMBO_TITLE));
        if matches!(status, fetch::Fetching::Failed(_)) {
            notice.push(say_with(
                "bank-next-start",
                &[("bank", fetch::COLOMBO_TITLE.into())],
            ));
            self.fetch = None;
        }
        self.notice = notice;
        None
    }

    /// Notes that Colombo, downloaded, was refused by the output: the song list says so.
    pub fn colombo_refused(&mut self, error: &str) {
        tracing::error!("Colombo refused: {error}");
        self.notice = vec![say_with(
            "bank-download-refused",
            &[
                ("bank", fetch::COLOMBO_TITLE.into()),
                ("error", error.into()),
            ],
        )];
    }
}

/// The question whether to download the recommended bank, over the song list while it is open: two
/// answers, Download and Not now. The settings keep the answer (`Settings::bank_download`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Question {
    /// The line the arrows are on.
    selected: usize,
}

impl Question {
    /// Its lines: Download, Not now.
    const LINES: usize = 2;

    /// Moves the selection by `delta` lines, stopping at the ends.
    pub fn move_by(&mut self, delta: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(Self::LINES - 1);
    }

    /// The line the arrows are on.
    #[must_use]
    pub fn selected(self) -> usize {
        self.selected
    }

    /// Whether line `line` asks for the download; any other line is Not now.
    #[must_use]
    pub fn downloads(line: usize) -> bool {
        line == 0
    }

    /// The question as the screen draws it. The size is in the title, which wraps on a phone, as a
    /// line does not.
    #[must_use]
    pub fn view(self) -> ChoiceList {
        ChoiceList {
            title: say_with(
                "bank-question",
                &[
                    ("bank", fetch::COLOMBO_TITLE.into()),
                    ("size", colombo_mb().into()),
                ],
            ),
            items: vec![say("bank-question-download"), say("bank-question-not-now")],
            selected: self.selected,
            hint: say_hint("list-hint", "list-hint-touch"),
            ..ChoiceList::default()
        }
    }
}

/// What the start does about the recommended bank, with no bank set and it not on this device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wanted {
    /// Downloads it: the person asked for it, or it was downloading when the app last ended.
    Download,
    /// Asks the person ([`Question`]).
    Ask,
    /// Leaves it: the person answered Not now.
    Leave,
}

impl Wanted {
    /// From the person's `answer`, if any, and whether a download was cut short (`unfinished`): an
    /// app from before the question downloaded with no answer kept, and that download goes on.
    fn new(answer: Option<bool>, unfinished: bool) -> Self {
        match answer {
            Some(false) => Self::Leave,
            Some(true) => Self::Download,
            None if unfinished => Self::Download,
            None => Self::Ask,
        }
    }
}

/// Whether a download into `dir` was cut short: its hidden `.part` file is still there.
fn unfinished_in(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|entries| {
        entries.flatten().any(|entry| {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            name.starts_with('.') && name.ends_with(".part")
        })
    })
}

/// The bank a program starts with, as [`start`] chose it.
pub struct Start {
    /// The bank to play: the one set, else the bundled one; `None` when none read at all.
    pub soundfont: Option<Arc<SoundFont>>,
    /// The bank playing, its notice for the song list, and Colombo's download when it started.
    pub banks: Banks,
    /// What every screen shows: a bank set that did not read, or none read at all.
    pub problems: Vec<String>,
    /// Whether to ask the person about downloading Colombo ([`Question`]).
    pub ask: bool,
}

/// Chooses the bank to start with, the same in both programs: `given` for the run
/// (`--soundfont`, `PM_SOUNDFONT`), else the file chosen in Settings (`setting`), else Colombo
/// once it is in the data folder, else the bundled one.
///
/// A bank set that did not load is a problem, shown on every screen; with none set, the notice
/// stays on the song list, where it is read before a song opens. With no bank set and no Colombo
/// yet, the bundled bank plays and the person is asked whether to download Colombo, on every
/// device alike; `answer` is what they answered before (`Settings::bank_download`). Asked for, it
/// downloads, and the program changes to it once it is in ([`Banks::poll_fetch`]). Nothing is asked
/// or downloaded without `download` (`--no-download`), nor for a `screenshot`, which exits at once.
#[must_use]
pub fn start(
    given: Option<PathBuf>,
    setting: Option<&str>,
    answer: Option<bool>,
    download: bool,
    screenshot: bool,
) -> Start {
    let chosen = chosen_path(given, setting);
    let (soundfont, notice, problem) = choose_soundfont(chosen.as_deref());
    let mut banks = Banks::starting(chosen.as_deref(), notice.is_empty());
    let problems = if problem {
        notice
    } else {
        banks.notice = notice;
        Vec::new()
    };
    let mut ask = false;
    if chosen.is_none()
        && download
        && !screenshot
        && let Some(dir) = colombo_path().as_deref().and_then(Path::parent)
    {
        match Wanted::new(answer, unfinished_in(dir)) {
            Wanted::Download => {
                if let Err(e) = banks.download_into(dir.to_owned()) {
                    tracing::warn!("could not start downloading Colombo: {e}");
                }
            }
            // The question says what the notice does, and an answer is not told again.
            Wanted::Ask => {
                ask = soundfont.is_some();
                banks.notice.clear();
            }
            Wanted::Leave => banks.notice.clear(),
        }
    }
    Start {
        soundfont,
        banks,
        problems,
        ask,
    }
}

/// Where the downloaded Colombo bank is, or would be.
#[must_use]
pub fn colombo_path() -> Option<PathBuf> {
    soundfonts_dir().map(|dir| dir.join(sm_bank::colombo().name))
}

/// The recommended bank's download size, in megabytes.
#[must_use]
pub fn colombo_mb() -> u64 {
    let bank = sm_bank::colombo();
    bank.archive_bytes.unwrap_or(bank.bytes) / 1_000_000
}

/// Reads the bank at `path`, or the bundled one for `None`, on a thread of its own.
fn read_on_thread(path: Option<PathBuf>) -> Receiver<Result<Arc<SoundFont>, String>> {
    let (answer, answered) = std::sync::mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("bank".into())
        .spawn(move || {
            let read = match &path {
                Some(path) => load_soundfont(path).map_err(|e| format!("{e:#}")),
                None => pm_bank::load().map_err(|e| e.to_string()),
            };
            let _ = answer.send(read);
        });
    if let Err(e) = spawned {
        tracing::error!("cannot start reading the bank: {e}");
    }
    answered
}

/// The bank to read: `given` for the run (`--soundfont`, `PM_SOUNDFONT`), else the file chosen in
/// Settings (`setting`), else Colombo once it is in the data folder; `None` plays the bundled one.
#[must_use]
pub fn chosen_path(given: Option<PathBuf>, setting: Option<&str>) -> Option<PathBuf> {
    given
        .or_else(|| setting.map(PathBuf::from))
        .or_else(|| colombo_path().filter(|path| path.is_file()))
}

/// Reads the SoundFont at `path`.
pub fn load_soundfont(path: &Path) -> Result<Arc<SoundFont>> {
    let mut file = std::fs::File::open(path)?;
    let soundfont = SoundFont::new(&mut file).map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(Arc::new(soundfont))
}

/// The bank to play with: the one set, else the bundled one, with a notice saying why when it is
/// the bundled one (or why there is none at all), a line each for the reason and the advice. The
/// notice is a problem (`true`) when a bank was set and did not load, or none loaded at all.
pub fn choose_soundfont(path: Option<&Path>) -> (Option<Arc<SoundFont>>, Vec<String>, bool) {
    let reason = match path {
        None => say("bank-none"),
        Some(path) => match load_soundfont(path) {
            Ok(soundfont) => {
                tracing::info!(path = %path.display(), "SoundFont loaded");
                return (Some(soundfont), Vec::new(), false);
            }
            Err(e) => {
                tracing::error!(path = %path.display(), "SoundFont: {e}");
                say_with(
                    "bank-cannot-load",
                    &[
                        ("path", path.display().to_string().into()),
                        ("error", e.to_string().into()),
                    ],
                )
            }
        },
    };
    match pm_bank::load() {
        Ok(soundfont) => {
            let advice = say_with("bank-bundled-advice", &[("bank", pm_bank::NAME.into())]);
            tracing::warn!("{reason}. {advice}");
            (Some(soundfont), vec![reason, advice], path.is_some())
        }
        Err(e) => {
            tracing::error!("bundled SoundFont: {e}");
            let problem = say_with(
                "bank-bundled-failed",
                &[
                    ("bank", pm_bank::NAME.into()),
                    ("error", e.to_string().into()),
                ],
            );
            (None, vec![reason, problem], true)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_bank_the_bundled_one_plays_and_says_why() {
        let (soundfont, notice, problem) = choose_soundfont(None);
        assert!(soundfont.is_some());
        assert!(!problem);
        assert_eq!(notice.len(), 2);
        assert_eq!(notice[0], "No sound bank chosen");
        assert!(notice[1].starts_with("Playing the bundled GeneralUser GS"));
        assert!(notice[1].contains("Colombo") && !notice[1].contains("PM_SOUNDFONT"));
    }

    #[test]
    fn a_bank_that_does_not_load_falls_back_to_the_bundled_one() {
        let (soundfont, notice, problem) = choose_soundfont(Some(Path::new("no-such-bank.sf2")));
        assert!(soundfont.is_some());
        assert!(problem);
        assert_eq!(notice.len(), 2);
        assert!(notice[0].starts_with("Cannot load the sound bank no-such-bank.sf2: "));
        assert!(notice[1].starts_with("Playing the bundled"));
    }

    #[test]
    fn a_bank_set_that_does_not_load_is_a_problem_and_downloads_nothing() {
        let start = start(
            Some(PathBuf::from("no-such-bank.sf2")),
            None,
            None,
            true,
            false,
        );
        assert!(start.soundfont.is_some());
        assert_eq!(start.problems.len(), 2);
        assert!(start.problems[0].starts_with("Cannot load the sound bank no-such-bank.sf2: "));
        assert!(start.banks.notice.is_empty());
        assert_eq!(start.banks.name, pm_bank::NAME);
        assert!(
            start.banks.fetch.is_none(),
            "a bank was set: Colombo is not downloaded"
        );
        assert!(!start.ask, "nor asked about");
    }

    #[test]
    fn colombo_is_asked_about_until_answered_and_a_download_cut_short_goes_on() {
        assert_eq!(Wanted::new(None, false), Wanted::Ask);
        assert_eq!(Wanted::new(None, true), Wanted::Download);
        for unfinished in [false, true] {
            assert_eq!(Wanted::new(Some(true), unfinished), Wanted::Download);
            assert_eq!(Wanted::new(Some(false), unfinished), Wanted::Leave);
        }
    }

    #[test]
    fn a_part_file_is_a_download_cut_short() {
        let dir = std::env::temp_dir().join(format!("pm-bank-part-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!unfinished_in(&dir), "no folder yet");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("mine.sf2"), b"a bank").unwrap();
        assert!(!unfinished_in(&dir));
        std::fs::write(dir.join(".ColomboGMGS2_Vanilla.sf2.part"), b"half").unwrap();
        assert!(unfinished_in(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn androids_backup_leaves_the_downloaded_bank_out_by_its_names() {
        const NEW: &str = include_str!(
            "../../../../ports/machine/android/app/src/main/res/xml/data_extraction_rules.xml"
        );
        const OLD: &str =
            include_str!("../../../../ports/machine/android/app/src/main/res/xml/backup_rules.xml");
        let excluded = |rules: &str, name: &str| {
            rules.contains(&format!("domain=\"file\" path=\"soundfonts/{name}\""))
        };
        let colombo = sm_bank::colombo();
        let (cloud, transfer) = NEW.split_once("</cloud-backup>").expect("two parts");
        for rules in [cloud, OLD] {
            assert!(excluded(rules, colombo.name), "over the backup's limit");
        }
        assert!(!excluded(transfer, colombo.name), "a new device gets it");
        for name in [Some(colombo.name), colombo.archive].into_iter().flatten() {
            for rules in [cloud, transfer, OLD] {
                assert!(excluded(rules, &format!(".{name}.part")), "{name}");
            }
        }
    }

    #[test]
    fn the_question_says_the_size_and_its_first_line_downloads() {
        let mut question = Question::default();
        let view = question.view();
        assert_eq!(view.items.len(), Question::LINES);
        assert!(view.title.contains("MB"), "{}", view.title);
        assert!(Question::downloads(question.selected()));
        question.move_by(5);
        assert!(!Question::downloads(question.selected()));
    }
}
