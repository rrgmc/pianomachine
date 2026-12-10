//! The sound bank chosen in the Settings panel: a file of the person's, the recommended bank
//! downloaded on request, or the default one. Reading a bank, and the changes under way, are
//! `pm_machine_core::bank`'s ([`Banks`](pm_machine_core::bank::Banks)); what the app does with a
//! bank once it is read is here.

use pm_display::BankChoices;

use crate::words::say_with;
use crate::{App, ON_SCREEN_KEYBOARD, fetch};

impl App {
    /// What the Settings panel offers to do with the bank: on a device, no file, as SDL has no
    /// file dialog there.
    pub(crate) fn bank_choices(&self) -> BankChoices {
        self.banks
            .choices(self.settings.soundfont.as_deref(), !ON_SCREEN_KEYBOARD)
    }

    /// Starts downloading the recommended bank, which plays once it is in.
    pub(crate) fn start_download(&mut self) {
        if let Err(why) = self
            .banks
            .start_download(self.settings.soundfont.as_deref())
        {
            self.notify(why);
        }
    }

    /// Asks the system for a bank file, which the main loop does with its dialog.
    pub(crate) fn want_bank_file(&mut self) {
        self.banks.want_file();
    }

    /// Shows the system's file dialog for a bank, when one was asked for.
    pub(crate) fn ask_bank_file(&mut self, window: &sdl3::video::Window) {
        self.banks
            .ask_file(window, self.settings.soundfont.as_deref());
    }

    /// Reads the file the dialog gave, once it has answered; a cancelled dialog does nothing.
    pub(crate) fn poll_bank_pick(&mut self) {
        if let Some(notice) = self.banks.poll_pick() {
            self.notify(notice);
        }
    }

    /// Forgets the file chosen and plays the default bank: Colombo when it is on this device,
    /// else the bundled one.
    pub(crate) fn default_bank(&mut self) {
        let notice = self.banks.default_bank();
        self.notify(notice);
    }

    /// Changes to the bank being read once it is read, and keeps the choice; one that does not
    /// read is said, and the bank playing stays.
    pub(crate) fn poll_bank_load(&mut self) {
        let read = match self.banks.poll_load() {
            None => return,
            Some(Err(e)) => return self.notify(say_with("bank-refused", &[("error", e.into())])),
            Some(Ok(read)) => read,
        };
        if let Some(audio) = &mut self.audio
            && let Err(e) = audio.set_soundfont(&read.soundfont)
        {
            return self.notify(say_with("bank-refused", &[("error", e.to_string().into())]));
        }
        self.soundfont = Some(read.soundfont);
        self.banks.playing(&read.name);
        let kept = read.remember.into_setting();
        self.remember(|s| s.soundfont = kept);
        self.notify(say_with("bank-now-playing", &[("bank", read.name.into())]));
    }

    /// Shows how Colombo's download is going, and changes to it once it has loaded.
    pub(crate) fn poll_fetch(&mut self) {
        let Some(soundfont) = self.banks.poll_fetch(self.settings.soundfont.as_deref()) else {
            return;
        };
        if let Some(audio) = &mut self.audio
            && let Err(e) = audio.set_soundfont(&soundfont)
        {
            return self.banks.colombo_refused(&e.to_string());
        }
        // An output opened later builds its synthesizer from this one.
        self.soundfont = Some(soundfont);
        self.banks.playing(fetch::COLOMBO_TITLE);
        self.notify(say_with(
            "bank-now-playing",
            &[("bank", fetch::COLOMBO_TITLE.into())],
        ));
    }
}
