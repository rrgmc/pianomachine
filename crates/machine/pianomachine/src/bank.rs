//! The sound bank chosen in the Settings panel: a file of the person's, the recommended bank
//! downloaded on request, or the default one. Reading a bank is `pm_machine_core::bank`'s; what
//! the panel offers and what the app does with the answer is here.

use std::path::{Path, PathBuf};
use std::sync::mpsc::TryRecvError;

use pm_display::BankChoices;
use pm_machine_core::bank::{Loading, Remember, colombo_mb, colombo_path};

use crate::words::say_with;
use crate::{App, ON_SCREEN_KEYBOARD, fetch};

impl App {
    /// Whether the recommended bank can be downloaded now: it is not on this device, not
    /// downloading, and there is somewhere to put it.
    fn can_download(&self) -> bool {
        self.fetch.is_none()
            && self.settings.soundfont.is_none()
            && colombo_path().is_some_and(|path| !path.is_file())
            && !self.bank_name.starts_with(fetch::COLOMBO.title)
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
        let loading = Loading::start(path, remember);
        self.notify(say_with(
            "bank-loading",
            &[("bank", loading.name.clone().into())],
        ));
        self.bank_load = Some(loading);
    }

    /// Changes to the bank being read once it is read, and keeps the choice; one that does not
    /// read is said, and the bank playing stays.
    pub(crate) fn poll_bank_load(&mut self) {
        let Some(loading) = &self.bank_load else {
            return;
        };
        let Some(read) = loading.poll() else {
            return;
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
        let kept = remember.into_setting();
        self.remember(|s| s.soundfont = kept);
        self.notify(say_with("bank-now-playing", &[("bank", name.into())]));
    }
}
