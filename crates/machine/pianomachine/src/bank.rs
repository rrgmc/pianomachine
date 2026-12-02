//! The sound bank chosen in the Settings panel: a file of the person's, the recommended bank
//! downloaded on request, or the default one.
//!
//! A bank is read on a thread of its own, as Colombo's 262 MB take seconds to load, and the app
//! changes to it once it is read; a bank that does not read leaves the one playing alone.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};

use pm_display::BankChoices;
use rustysynth::SoundFont;

use crate::words::{say, say_with};
use crate::{App, ON_SCREEN_KEYBOARD, fetch, load_soundfont, soundfonts_dir};

/// A bank being read: its name for the screen, what to remember once it plays, and the answer.
pub(crate) struct Loading {
    name: String,
    remember: Remember,
    answer: Receiver<Result<Arc<SoundFont>, String>>,
}

/// What the settings keep once a bank read plays.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Remember {
    /// This file, chosen by the person.
    File(String),
    /// No file: the default bank.
    Default,
}

/// Where the downloaded Colombo bank is, or would be.
fn colombo_path() -> Option<PathBuf> {
    soundfonts_dir().map(|dir| dir.join(fetch::COLOMBO.name))
}

/// The recommended bank's download size, in megabytes.
fn colombo_mb() -> u64 {
    fetch::COLOMBO.archive_bytes / 1_000_000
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

impl App {
    /// Whether the recommended bank can be downloaded now: it is not on this device, not
    /// downloading, and there is somewhere to put it.
    fn can_download(&self) -> bool {
        self.fetch.is_none()
            && self.settings.soundfont.is_none()
            && colombo_path().is_some_and(|path| !path.is_file())
            && !self.bank_name.starts_with(fetch::COLOMBO.title)
    }

    /// The notice that offers the download, while it is offered: on a device, which asks before
    /// downloading 274 MB, until it starts or the person says not now.
    pub(crate) fn download_offer(&self) -> Option<String> {
        (self.download_offered && self.can_download()).then(|| {
            say_with(
                "bank-offer",
                &[
                    ("bank", pm_bank::NAME.into()),
                    ("better", fetch::COLOMBO.title.into()),
                    ("size", colombo_mb().into()),
                ],
            )
        })
    }

    /// What the Settings panel offers to do with the bank.
    pub(crate) fn bank_choices(&self) -> BankChoices {
        BankChoices {
            download: self.can_download().then(|| {
                say_with(
                    "bank-offer-line",
                    &[
                        ("bank", fetch::COLOMBO.title.into()),
                        ("size", colombo_mb().into()),
                    ],
                )
            }),
            // SDL has no file dialog on a device.
            choose: !ON_SCREEN_KEYBOARD,
            chosen: self.settings.soundfont.is_some(),
        }
    }

    /// Starts downloading the recommended bank, which plays once it is in.
    pub(crate) fn start_download(&mut self) {
        self.download_offered = false;
        if !self.can_download() {
            return;
        }
        let Some(dir) = colombo_path()
            .as_deref()
            .and_then(Path::parent)
            .map(Path::to_owned)
        else {
            return;
        };
        let downloader = fetch::Downloader::default();
        match downloader.start(fetch::COLOMBO, dir) {
            Ok(()) => self.fetch = Some(downloader),
            Err(e) => {
                tracing::warn!("could not start downloading Colombo: {e}");
                self.notify(say_with(
                    "bank-download-refused",
                    &[
                        ("bank", fetch::COLOMBO.title.into()),
                        ("error", e.to_string().into()),
                    ],
                ));
            }
        }
    }

    /// The person does not want the download offered again in this run.
    pub(crate) fn decline_download(&mut self) {
        self.download_offered = false;
    }

    /// Asks the system for a bank file, which the main loop does with its dialog.
    pub(crate) fn want_bank_file(&mut self) {
        if self.bank_pick.is_none() {
            self.bank_wanted = true;
        }
    }

    /// Shows the system's file dialog for a bank, when one was asked for.
    pub(crate) fn ask_bank_file(&mut self, window: &sdl3::video::Window) {
        if !std::mem::take(&mut self.bank_wanted) {
            return;
        }
        let (answer, answered) = std::sync::mpsc::channel();
        let start = self
            .settings
            .soundfont
            .as_deref()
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
            Ok(()) => self.bank_pick = Some(answered),
            Err(e) => tracing::warn!("no file dialog: {e:?}"),
        }
    }

    /// Reads the file the dialog gave, once it has answered; a cancelled dialog does nothing.
    pub(crate) fn poll_bank_pick(&mut self) {
        let Some(answered) = &self.bank_pick else {
            return;
        };
        let picked = match answered.try_recv() {
            Ok(picked) => picked,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => None,
        };
        self.bank_pick = None;
        if let Some(path) = picked {
            self.read_bank(
                Some(path.clone()),
                Remember::File(path.to_string_lossy().into()),
            );
        }
    }

    /// Forgets the file chosen and plays the default bank: Colombo when it is on this device,
    /// else the bundled one.
    pub(crate) fn default_bank(&mut self) {
        let colombo = colombo_path().filter(|path| path.is_file());
        self.read_bank(colombo, Remember::Default);
    }

    /// Starts reading a bank, `None` for the bundled one; it plays, and `remember` is kept, once
    /// read.
    fn read_bank(&mut self, path: Option<PathBuf>, remember: Remember) {
        let name = match (&path, &remember) {
            (Some(_), Remember::Default) => fetch::COLOMBO.title.to_owned(),
            (Some(path), Remember::File(_)) => path
                .file_stem()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            (None, _) => pm_bank::NAME.to_owned(),
        };
        self.notify(say_with("bank-loading", &[("bank", name.clone().into())]));
        self.bank_load = Some(Loading {
            name,
            remember,
            answer: read_on_thread(path),
        });
    }

    /// Changes to the bank being read once it is read, and keeps the choice; one that does not
    /// read is said, and the bank playing stays.
    pub(crate) fn poll_bank_load(&mut self) {
        let Some(loading) = &self.bank_load else {
            return;
        };
        let read = match loading.answer.try_recv() {
            Ok(read) => read,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err(say("bank-none")),
        };
        let Some(Loading { name, remember, .. }) = self.bank_load.take() else {
            return;
        };
        let soundfont = match read {
            Ok(soundfont) => soundfont,
            Err(e) => {
                tracing::warn!(bank = name, "the bank did not read: {e}");
                return self.notify(say_with("bank-refused", &[("error", e.into())]));
            }
        };
        if let Some(audio) = &mut self.audio
            && let Err(e) = audio.set_soundfont(&soundfont)
        {
            return self.notify(say_with("bank-refused", &[("error", e.to_string().into())]));
        }
        self.soundfont = Some(soundfont);
        self.bank_name = name.clone();
        self.bank_notice.clear();
        let kept = match remember {
            Remember::File(path) => Some(path),
            Remember::Default => None,
        };
        self.remember(|s| s.soundfont = kept);
        self.notify(say_with("bank-now-playing", &[("bank", name.into())]));
    }
}
