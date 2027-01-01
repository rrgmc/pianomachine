//! The song list: the catalog of songs, the search and filters over it, the
//! lists opened from it (the songs' languages, the folders of loose files, the favorites folders,
//! the packages or folders to show when they are one chip each, a file picked and scored), the system's dialogs it asks for, and what a click or a key does there.
//!
//! **[`SongList`] is the whole of the song list but its screen's place in an app**: it draws with
//! `pm-display`'s [`draw_browser`], takes the clicks, keys and dialogs' answers, and remembers what
//! the person changes in the [`Settings`] it is handed. What it cannot do itself (open a song,
//! go back to the one open, say a notice where the app says them, show a problem) it tells the app
//! as [`Told`], which the app takes with [`SongList::take_told`] after each call and acts on.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};

use pm_display::battery::Battery;
use pm_display::ui::Scale;
use pm_display::{
    BrowserFrame, BrowserHit, BrowserLayout, BrowserView, ChoiceHit, ChoiceList, QrMatrix,
    SongFilter, Text, draw_browser,
};
use pm_pkg::Catalog;
use sdl3::keyboard::{Keycode, Mod};
use sdl3::render::WindowCanvas;

use crate::browser::{Browser, Grid};
use crate::folders::{open_song_folder, package_dirs};
use crate::settings::{FavoriteFolder, Settings};
use crate::song_folder::short_path;
use crate::song_lists::{Edit, SongLists};
use crate::words::{self, say, say_with};
use crate::{
    backup, bank, favorites_menu, ioscfg, opened, pick, share, song_filter, song_folder,
    song_language, updates,
};

/// Whether text input brings up an on-screen keyboard, as it does on a tablet or a phone, so an app
/// turns it on only while something waits for typing. It is the device's, not the window's: a
/// desktop window drawn with the touch sizes still has a keyboard.
pub const ON_SCREEN_KEYBOARD: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// Whether the song list offers to open a MIDI or KAR file with the system's file dialog: on iOS
/// and Android a file is opened from the Files app or shared to the app instead.
pub const SONG_FILE_DIALOG: bool = !cfg!(any(target_os = "android", target_os = "ios"));

/// Whether the song list offers Install: SDL's file dialog on a computer, and on iOS and Android the
/// document picker the shell handed down, since SDL has none there that answers with paths.
pub fn install_offered() -> bool {
    SONG_FILE_DIALOG || ioscfg::has_package_picker()
}

/// What the song list tells the app it is in, to do what only the app can.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Told {
    /// A short notice, where the app shows them.
    Notice(String),
    /// Why something asked for did not happen: the song list's problem line, until a song opens.
    Problem(String),
    /// Whatever the problem line said no longer holds.
    Fine,
    /// Problems reading the packages, kept and shown with the app's others.
    Problems(Vec<String>),
    /// Show the song list, over the song open if there is one.
    Browse,
    /// Back to the song open.
    Back,
    /// Open the song selected ([`Browser::selected_song`]).
    Open,
    /// Open this loose MIDI or KAR file, picked and looked at.
    Load(PathBuf),
    /// Show the card with the page's address, its QR code and the code: a television's title row
    /// asked.
    Page,
    /// Ask where another app is, to control it as its remote: the title row's Remote asked
    /// ([`SongList::remote_offered`]).
    Remote,
    /// Open the camera to read a folder's QR code into the favorites folder of this name (as it
    /// is kept, [`FavoriteFolder::name`]): a folder's list asked, where the app offers it
    /// ([`SongList::scan_offered`]).
    Scan(String),
}

/// What the app adds to the song list's picture this frame.
#[derive(Debug, Clone)]
pub struct Shown<'a> {
    /// The product's name, at the top left.
    pub product: &'a str,
    /// Points to pixels, and whether the screen is touched.
    pub scale: Scale,
    /// Whether a song is open, so the title row offers the way back to it.
    pub back: bool,
    /// Whether typing goes to the search now: its caret is drawn.
    pub typing: bool,
    /// The app's problems and notices, before the song list's own.
    pub messages: Vec<String>,
    /// A short notice the app shows now, drawn last.
    pub notice: Option<&'a str>,
    /// A list to pick from, over the songs, if one is open: the app's own over the song list's.
    pub choices: Option<ChoiceList>,
    /// Where the mouse is, to light what is under it.
    pub pointer: Option<(f32, f32)>,
    /// The device's battery, at the footer's right end; `None` on a computer.
    pub battery: Option<Battery>,
}

/// A link of the app's that the song list gives back for the app to take ([`SongList::take_link`]):
/// what a favorites folder's link is not, received by the list itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opened {
    /// A song's views, for the app that keeps views.
    Views(share::ViewsCode),
    /// An app to control, for the app to become its remote.
    Remote(share::RemoteLink),
}

/// The song list's state and what it does: see the [module](self).
#[derive(Debug)]
pub struct SongList {
    /// Every song the app can open, read from the package folders and the folder of loose files.
    pub catalog: Catalog,
    /// What the thread checking the catalog's songs finds, song by song, until it is done.
    checks: Option<Receiver<(usize, pm_pkg::Checked)>>,
    /// Where the data folder's packages go, for the hint when there are none, and where a package
    /// opened from outside is copied to.
    pub packages_dir: Option<PathBuf>,
    /// Every folder the catalog is read from, to read again when a package is added.
    pub package_dirs: Vec<PathBuf>,
    /// The data folder's `library` folder, where a song library's copy is kept.
    library_root: Option<PathBuf>,
    /// The song library's copy of its packages, read after `package_dirs`, while one is used.
    library_copy: Option<PathBuf>,
    /// The song library followed: its copy kept up to date on a thread, while one is used and the
    /// app follows it (never in a screenshot).
    library: Option<crate::library::Link>,
    /// What the last package opened from outside came to, shown under the songs.
    pub added: Option<String>,
    /// The search, the filters and the songs they match.
    pub browser: Browser,
    /// The list of the songs' languages, opened from the language chip, if it is.
    pub language_list: Option<song_language::SongLanguageList>,
    /// The packages' or the favorites folders' list, opened from the one chip they take when a
    /// chip each would crowd the songs.
    pub filter_list: Option<song_filter::FilterList>,
    /// The folders list, while it is open: where a folder of loose MIDI and KAR files is chosen,
    /// and the folders read before are offered again.
    pub folder_list: Option<song_folder::SongFolderList>,
    /// Whether the system's folder dialog has been asked for and not yet shown.
    folder_wanted: bool,
    /// The folder dialog's answer, while it is open.
    folder_pick: Option<Receiver<Option<PathBuf>>>,
    /// The folder of loose MIDI and KAR files read into the catalog, when one is open: what the
    /// command line named, or the folder remembered, until another is opened or it is closed.
    pub song_folder: Option<PathBuf>,
    /// Recent and the favorites folders as the shared file keeps them; [`Self::browser`] has a
    /// copy, taken again after each change and each reload.
    pub lists: SongLists,
    /// A favorites list, while it is open: a song's, opened by its star; a folder's, opened from
    /// its chip; or the one asking where a folder received goes.
    pub favorites_menu: Option<favorites_menu::Menu>,
    /// Whether a folder's list offers to scan a QR code into it: the app opens the camera when
    /// told [`Told::Scan`]. The app on a computer does.
    pub scan_offered: bool,
    /// Whether the title row offers to control another app as its remote: the app says
    /// [`Told::Remote`]. Everywhere but on a television, which is the app controlled.
    pub remote_offered: bool,
    /// The package of sample songs this copy of the app carries ([`crate::samples::package`]), to
    /// offer while there are no songs: the app's to set, and `None` where there is none to offer.
    pub samples: Option<PathBuf>,
    /// A favorites file to ask for, which [`SongList::ask`] does with the system's dialog.
    favorites_file_wanted: Option<FileJob>,
    /// The favorites file dialog open, and what the file is for.
    favorites_file_pick: Option<(FileJob, Receiver<Option<PathBuf>>)>,
    /// Whether a MIDI or KAR file was asked for, which [`SongList::ask`] asks the system for.
    song_file_wanted: bool,
    /// The song file dialog open.
    song_file_pick: Option<Receiver<Option<PathBuf>>>,
    /// Whether packages to install were asked for, which [`SongList::ask`] asks the system for.
    package_file_wanted: bool,
    /// Whether the package file dialog is open; its callback clears it, on whatever thread SDL
    /// answers on.
    package_file_open: Arc<AtomicBool>,
    /// A file picked, with its scores, until it is opened or put away.
    pub preview: Option<pick::Preview>,
    /// On a touch screen, whether the search box was tapped, which shows the on-screen keyboard
    /// ([`ON_SCREEN_KEYBOARD`]).
    pub search_typing: bool,
    /// While the scroll bar is dragged, how far below the thumb's top it was taken, in pixels.
    pub scroll_grab: Option<f32>,
    /// A newer release offered, until the person answers: shown over the song list once nothing
    /// else is open there.
    pub update_offer: Option<updates::Offer>,
    /// The question whether to download the recommended bank, while it is open: over an offer.
    bank_question: Option<bank::Question>,
    /// Its answer, until the app takes it ([`SongList::take_bank_answer`]).
    bank_answer: Option<bool>,
    /// Which build this is, such as `v1.20.0`, at the right end of the footer: the app's to set,
    /// and `None` (nothing drawn) until it does, as in a screenshot.
    pub version: Option<&'static str>,
    /// What to tell the app, until it takes it.
    told: Vec<Told>,
}

/// What a favorites file asked for is for. A folder is named as it is kept
/// ([`FavoriteFolder::name`]), as the dialog may stay open while the folders change.
#[derive(Debug, Clone, PartialEq, Eq)]
enum FileJob {
    /// Write this folder alone into it.
    Export(String),
    /// Put every song of it into this folder.
    Import(String),
    /// Write every folder into it.
    ExportAll,
    /// Add its folders, as they are in it.
    ImportAll,
}

/// A favorites folder read off a QR code, with `songs` (its songs as this catalog keys them), as
/// a favorites file's document, for [`backup::merge`] to add, as it adds a file's.
fn received_document(name: String, first: bool, songs: Vec<String>) -> backup::Document {
    backup::Document {
        format: backup::FORMAT,
        kind: backup::KIND.to_owned(),
        folders: vec![backup::FolderDoc {
            name,
            first,
            songs: songs
                .into_iter()
                .map(|key| backup::SongDoc {
                    key,
                    ..backup::SongDoc::default()
                })
                .collect(),
        }],
        ..backup::Document::default()
    }
}

/// The folder of `folders` that `target` names for a received folder's songs, as the document
/// [`backup::merge`] takes names it: its shown name, and whether it is the first folder. A new
/// folder takes `name`, the received folder's. `None` for a folder no longer there.
fn received_into(
    folders: &[FavoriteFolder],
    name: &str,
    target: favorites_menu::Target,
) -> Option<(String, bool)> {
    match target {
        favorites_menu::Target::Folder(i) => folders
            .get(i)
            .map(|folder| (folder.shown_name(), folder.is_first())),
        favorites_menu::Target::New => Some((name.to_owned(), false)),
    }
}

/// Remembers a switch the person changed: `change` sets it in `settings`, which are written.
fn remember(settings: &mut Settings, change: impl FnOnce(&mut Settings)) {
    change(settings);
    settings.save();
}

impl SongList {
    /// The song list at the start: the package folders (`packages`, then `PM_PACKAGES` and the
    /// data folder's), the folder of loose files (`song_folder` for this run, else the one
    /// remembered) and the language as `settings` keep them, and Recent and the favorites folders
    /// as `lists` does ([`SongLists::open`], or [`SongLists::read_only`] for a screenshot).
    /// Returns the problems finding the folders too.
    pub fn open(
        settings: &mut Settings,
        lists: SongLists,
        packages: &[PathBuf],
        song_folder: Option<PathBuf>,
    ) -> (Self, Vec<String>) {
        let (dirs, packages_dir, problems) = package_dirs(packages);
        let folder = song_folder
            .filter(|dir| dir.is_dir())
            .or_else(|| open_song_folder(settings));
        let library_root = crate::library::root();
        let library_copy = (library_root.as_deref())
            .zip(settings.library.as_ref())
            .map(|(root, choice)| crate::library::copy_dir(root, &choice.id));
        let catalog = Catalog::scan_beside(&dirs, library_copy.as_deref(), folder.as_deref());
        tracing::info!(
            packages = catalog.packages.len(),
            songs = catalog.songs.len(),
            "catalog read"
        );
        let mut browser = Browser::new(&catalog, lists.recent().to_vec(), lists.folders().to_vec());
        browser.set_language(&catalog, settings.song_language.clone());
        let list = Self {
            catalog,
            checks: None,
            packages_dir,
            package_dirs: dirs,
            library_root,
            library_copy,
            library: None,
            added: None,
            browser,
            language_list: None,
            filter_list: None,
            folder_list: None,
            folder_wanted: false,
            folder_pick: None,
            song_folder: folder,
            lists,
            favorites_menu: None,
            scan_offered: false,
            remote_offered: false,
            samples: None,
            favorites_file_wanted: None,
            favorites_file_pick: None,
            song_file_wanted: false,
            song_file_pick: None,
            package_file_wanted: false,
            package_file_open: Arc::default(),
            preview: None,
            search_typing: false,
            scroll_grab: None,
            update_offer: None,
            bank_question: None,
            bank_answer: None,
            version: None,
            told: Vec::new(),
        };
        (list, problems)
    }

    /// What the song list has to tell the app since it last asked, in order.
    pub fn take_told(&mut self) -> Vec<Told> {
        std::mem::take(&mut self.told)
    }

    fn tell(&mut self, told: Told) {
        self.told.push(told);
    }

    fn notify(&mut self, text: String) {
        self.tell(Told::Notice(text));
    }

    /// Says `why` something did not happen, on the problem line.
    fn fail(&mut self, why: String) {
        self.added = None;
        self.tell(Told::Problem(why));
    }

    // -- Drawing -------------------------------------------------------------------------------

    /// The song list's layout in a frame `size` (pixels) at `scale`; `table` lays the songs out a
    /// line each, `back` offers the way back to the song open, and `page` offers the admin page's
    /// QR card.
    pub fn layout(
        &self,
        text: &Text,
        size: (f32, f32),
        scale: Scale,
        table: bool,
        back: bool,
        page: bool,
    ) -> BrowserLayout {
        let packages = self.package_names();
        let folder = self
            .catalog
            .folder()
            .map(|i| self.catalog.packages[i].manifest.package.name.clone());
        let folders = self.folder_names();
        // The chip only once a song has a language to choose by.
        let language = self
            .catalog
            .songs
            .iter()
            .any(|s| s.language.is_some())
            .then(|| song_language::chip_label(self.browser.language.as_deref()));
        let footer = self.footer(scale.is_touch(), back);
        let empty = self.samples_offered().then(|| self.empty());
        BrowserLayout::new(
            text,
            &BrowserFrame {
                size,
                scale,
                folders: &folders,
                packages: &packages,
                filter: self.browser.filter,
                language: language.as_deref(),
                locale: words::locale(),
                table,
                open_file: SONG_FILE_DIALOG,
                open_folder: SONG_FILE_DIALOG,
                install: install_offered(),
                page,
                remote: self.remote_offered,
                leave: false,
                folder: folder.as_deref(),
                scrolled: self.browser.part,
                footer: &footer,
                version: self.version,
                samples_under: empty.as_deref(),
            },
            back,
        )
    }

    /// The packages' names, a filter each: the folder of loose files is always the last package and
    /// gets a chip of its own, so it is left out.
    fn package_names(&self) -> Vec<String> {
        self.catalog
            .packages
            .iter()
            .filter(|p| !p.folder)
            .map(|p| p.manifest.package.name.clone())
            .collect()
    }

    /// The favorites folders' names, as their chips say them.
    fn folder_names(&self) -> Vec<String> {
        self.browser
            .folders
            .iter()
            .map(FavoriteFolder::shown_name)
            .collect()
    }

    /// The line at the bottom of the song list: how many songs match, then the keys, unless the
    /// screen is touched; `back` adds the way back to the song open. The keys are hints set apart
    /// by two spaces, which a narrow window wraps between.
    fn footer(&self, touch: bool, back: bool) -> String {
        let unplayable = match self.catalog.unplayable() {
            0 => String::new(),
            n => format!(" {}", say_with("songs-unplayable", &[("count", n.into())])),
        };
        let count = say_with(
            "songs-count",
            &[
                ("shown", self.browser.results.len().into()),
                ("total", self.catalog.songs.len().into()),
            ],
        );
        let keys = if touch {
            String::new()
        } else {
            let back = if back {
                format!("  {}", say("songs-back"))
            } else {
                String::new()
            };
            format!("    {}{back}", say("songs-keys"))
        };
        format!("{count}{unplayable}{keys}")
    }

    /// Whether the song list offers the sample songs: this copy carries them, there are no songs,
    /// and none are on their way from a song library.
    fn samples_offered(&self) -> bool {
        self.samples.is_some() && self.catalog.songs.is_empty() && self.library_copy.is_none()
    }

    /// What the song list says when it shows no song.
    pub fn empty(&self) -> String {
        if self.catalog.songs.is_empty() {
            // A television's songs come from a phone's or a computer's browser, by the page.
            if crate::tv::is_tv() {
                return say("songs-none-tv");
            }
            // Android hides the app's packages folder from file managers, so the way in is Install
            // or opening a package from Downloads; iOS shows it in the Files app.
            return if cfg!(target_os = "android") {
                say("songs-none-install")
            } else if ON_SCREEN_KEYBOARD {
                say("songs-none-files")
            } else {
                // A computer installs a package chosen with Install or dropped on the window, so
                // the packages folder's path is never shown: F10 opens it for whoever wants it.
                match &self.packages_dir {
                    Some(_) => say("songs-none-computer"),
                    None => say("songs-none"),
                }
            };
        }
        match self.browser.filter {
            _ if !self.browser.query.is_empty() => say("songs-no-match"),
            SongFilter::Recent => say("songs-no-recent"),
            SongFilter::Favorites(_) => say("songs-no-favorites"),
            SongFilter::Folder if self.catalog.folder().is_none() => say("songs-no-folder"),
            SongFilter::All | SongFilter::Package(_) | SongFilter::Folder => say("songs-no-match"),
        }
    }

    /// Draws the song list laid out as `layout`, with what the app adds in `shown`.
    pub fn draw(
        &self,
        canvas: &mut WindowCanvas,
        text: &Text,
        layout: &BrowserLayout,
        shown: Shown,
    ) -> Result<(), sdl3::Error> {
        let grid = Grid {
            cols: layout.cols,
            rows: layout.rows,
        };
        let (rows, selected) = self.browser.rows(&self.catalog, grid);
        let mut messages = shown.messages;
        messages.extend(self.added.iter().cloned());
        messages.extend(self.catalog.problems.iter().cloned());
        // A notice given here, such as what a favorites import added, for as long as the song's
        // screen shows one.
        messages.extend(shown.notice.map(str::to_owned));
        // The folder of loose files is a package to the catalog, but not to the person reading
        // how many packages their songs come from: it is named apart.
        let packages = self.catalog.curated_packages();
        let songs = self.catalog.songs.len();
        let subtitle = match (self.catalog.folder().is_some(), packages) {
            (false, _) => say_with(
                "songs-subtitle",
                &[("songs", songs.into()), ("packages", packages.into())],
            ),
            (true, 0) => say_with("songs-subtitle-folder", &[("songs", songs.into())]),
            (true, _) => say_with(
                "songs-subtitle-both",
                &[("songs", songs.into()), ("packages", packages.into())],
            ),
        };
        let empty = self.empty();
        draw_browser(
            canvas,
            text,
            (layout, words::locale()),
            &BrowserView {
                product: shown.product,
                query: &self.browser.query,
                typing: shown.typing,
                filter: self.browser.filter,
                language: self.browser.language.is_some(),
                rows: &rows,
                total: self.browser.results.len(),
                first: self.browser.first,
                scrolling: self.scroll_grab.is_some(),
                selected,
                subtitle: &subtitle,
                empty: &empty,
                messages: &messages,
                back: shown.back,
                choices: shown.choices.as_ref(),
                pointer: shown.pointer,
                battery: shown.battery,
            },
        )
    }

    // -- The lists over it ---------------------------------------------------------------------

    /// Whether one of the song list's own lists is open over it: the favorites folders, the songs'
    /// languages, the packages or folders to show, the folders of loose files, or a file picked.
    pub fn list_open(&self) -> bool {
        self.favorites_menu.is_some() || self.picking()
    }

    /// Whether a list to pick from is open over the song list, one that takes every key: all of
    /// its own but the favorites menu, which may be naming a folder. Typing then goes to the list,
    /// not to the search.
    pub fn picking(&self) -> bool {
        self.language_list.is_some()
            || self.filter_list.is_some()
            || self.folder_list.is_some()
            || self.preview.is_some()
            || self.bank_question.is_some()
            || self.update_offer.is_some()
    }

    /// The list of the song list's own open to pick from, as the screen draws it.
    pub fn choices(&self) -> Option<ChoiceList> {
        if let Some(menu) = &self.favorites_menu {
            return Some(menu.view(&self.browser.folders));
        }
        if let Some(list) = &self.language_list {
            return Some(list.view());
        }
        if let Some(list) = &self.filter_list {
            return Some(list.view());
        }
        if let Some(list) = &self.folder_list {
            return Some(list.view());
        }
        if let Some(preview) = &self.preview {
            return Some(preview.view());
        }
        if let Some(question) = &self.bank_question {
            return Some(question.view());
        }
        if let Some(offer) = &self.update_offer {
            return Some(offer.view());
        }
        None
    }

    /// The mouse wheel turned `steps` (up is positive) while one of the song list's own lists is
    /// open: it moves its selection, a line a step. Returns whether one was open to take it; a
    /// folder being named takes it and stays put.
    pub fn choices_wheel(&mut self, steps: isize) -> bool {
        let by = -steps;
        if let Some(menu) = &mut self.favorites_menu {
            if menu.naming.is_none() {
                menu.move_by(by, self.browser.folders.len());
            }
            return true;
        }
        if let Some(list) = &mut self.language_list {
            list.move_by(by);
            return true;
        }
        if let Some(list) = &mut self.filter_list {
            list.move_by(by);
            return true;
        }
        if let Some(list) = &mut self.folder_list {
            list.move_by(by);
            return true;
        }
        if let Some(preview) = &mut self.preview {
            preview.move_by(by);
            return true;
        }
        if let Some(question) = &mut self.bank_question {
            question.move_by(by);
            return true;
        }
        if let Some(offer) = &mut self.update_offer {
            offer.move_by(by);
            return true;
        }
        false
    }

    // -- Clicks and keys -----------------------------------------------------------------------

    /// A click on the song list at `(x, y)`, laid out as `layout`, its text drawn with `text`.
    pub fn click(
        &mut self,
        text: &Text,
        layout: &BrowserLayout,
        (x, y): (f32, f32),
        settings: &mut Settings,
    ) {
        let scale = layout.scale();
        if let Some(preview) = &self.preview {
            let view = preview.view();
            let hit = pm_display::browser_choice_hit(text, (layout.size(), scale), &view, x, y);
            match hit {
                ChoiceHit::Item(line) => self.pick_preview(line),
                ChoiceHit::Outside => self.preview = None,
                ChoiceHit::Inside => {}
            }
            return;
        }
        if let Some(list) = &self.language_list {
            let view = list.view();
            let hit = pm_display::browser_choice_hit(text, (layout.size(), scale), &view, x, y);
            match hit {
                ChoiceHit::Item(line) => self.pick_language(line, settings),
                ChoiceHit::Outside => self.language_list = None,
                ChoiceHit::Inside => {}
            }
            return;
        }
        if let Some(list) = &self.filter_list {
            let view = list.view();
            let hit = pm_display::browser_choice_hit(text, (layout.size(), scale), &view, x, y);
            match hit {
                ChoiceHit::Item(line) => self.pick_filter(line),
                ChoiceHit::Outside => self.filter_list = None,
                ChoiceHit::Inside => {}
            }
            return;
        }
        if let Some(list) = &self.folder_list {
            let view = list.view();
            let hit = pm_display::browser_choice_hit(text, (layout.size(), scale), &view, x, y);
            match hit {
                ChoiceHit::Item(line) => self.pick_folder(line, settings),
                ChoiceHit::Outside => self.folder_list = None,
                ChoiceHit::Inside => {}
            }
            return;
        }
        if let Some(question) = &self.bank_question {
            let view = question.view();
            let hit = pm_display::browser_choice_hit(text, (layout.size(), scale), &view, x, y);
            match hit {
                ChoiceHit::Item(line) => self.answer_bank(bank::Question::downloads(line)),
                ChoiceHit::Outside => self.answer_bank(false),
                ChoiceHit::Inside => {}
            }
            return;
        }
        if let Some(offer) = &self.update_offer {
            let view = offer.view();
            let hit = pm_display::browser_choice_hit(text, (layout.size(), scale), &view, x, y);
            match hit {
                ChoiceHit::Item(line) => self.pick_update(line, settings),
                ChoiceHit::Outside => self.update_offer = None,
                ChoiceHit::Inside => {}
            }
            return;
        }
        let in_view = self
            .browser
            .results
            .len()
            .saturating_sub(self.browser.first)
            .min(layout.shown());
        let hit = layout.hit(in_view, x, y);
        self.search_typing = matches!(hit, Some(BrowserHit::Search | BrowserHit::ClearSearch));
        match hit {
            Some(BrowserHit::Search) | None => {}
            Some(BrowserHit::ClearSearch) => {
                if !self.browser.query.is_empty() {
                    self.browser.set_query(&self.catalog, String::new());
                }
            }
            Some(BrowserHit::Filter(filter)) => self.browser.set_filter(&self.catalog, filter),
            Some(BrowserHit::Song(cell)) => {
                if self.browser.select_in_view(cell) {
                    self.tell(Told::Open);
                }
            }
            Some(BrowserHit::Star(cell)) => {
                if let Some(&index) = self.browser.results.get(self.browser.first + cell) {
                    self.toggle_favorite(index);
                }
            }
            Some(BrowserHit::Scrollbar) => self.press_scrollbar(layout, y),
            Some(BrowserHit::Back) => self.tell(Told::Back),
            Some(BrowserHit::OpenFile) => self.want_song_file(),
            Some(BrowserHit::Folders) => self.open_folder_list(settings),
            Some(BrowserHit::Install) => self.want_package_file(),
            Some(BrowserHit::Samples) => {
                if let Some(package) = self.samples.clone() {
                    let _said = self.add_package(&package, settings);
                }
            }
            Some(BrowserHit::Page) => self.tell(Told::Page),
            Some(BrowserHit::Remote) => self.tell(Told::Remote),
            // Only the remote's own song list offers it.
            Some(BrowserHit::Leave) => {}
            Some(BrowserHit::Table(table)) => remember(settings, |s| s.display.song_table = table),
            Some(BrowserHit::Language) => self.open_language_list(),
            Some(BrowserHit::Packages) => self.open_filter_list(song_filter::Group::Packages),
            Some(BrowserHit::FavoriteFolders) => {
                self.open_filter_list(song_filter::Group::Favorites);
            }
            Some(BrowserHit::FolderMenu(folder)) => self.open_folder_menu(folder),
        }
    }

    /// A right-click on the song list at `(x, y)`, laid out as `layout`, or a long press there on
    /// a touch screen: on a favorites folder's chip it opens the folder's list. Returns whether it
    /// did, so a long press clicks nothing when the finger lifts.
    pub fn right_click(&mut self, layout: &BrowserLayout, (x, y): (f32, f32)) -> bool {
        if self.list_open() {
            return false;
        }
        let folder = match layout.hit(0, x, y) {
            Some(
                BrowserHit::Filter(SongFilter::Favorites(folder)) | BrowserHit::FolderMenu(folder),
            ) => folder,
            Some(BrowserHit::FavoriteFolders) => match self.browser.folder_shown() {
                Some(folder) => folder,
                None => return false,
            },
            _ => return false,
        };
        self.open_folder_menu(folder);
        self.favorites_menu.is_some()
    }

    /// A press on the scroll bar at height `y`: takes the thumb where it was pressed, or, pressed
    /// off it, by its middle, moving it there at once.
    pub fn press_scrollbar(&mut self, layout: &BrowserLayout, y: f32) {
        let Some(thumb) = layout.thumb(self.browser.results.len(), self.browser.first) else {
            return;
        };
        let grab = if (thumb.y..thumb.y + thumb.h).contains(&y) {
            y - thumb.y
        } else {
            thumb.h / 2.0
        };
        self.scroll_grab = Some(grab);
        self.drag_scrollbar(layout, y);
    }

    /// The scroll bar, taken, dragged to height `y`.
    pub fn drag_scrollbar(&mut self, layout: &BrowserLayout, y: f32) {
        let Some(grab) = self.scroll_grab else {
            return;
        };
        let grid = Grid {
            cols: layout.cols,
            rows: layout.rows,
        };
        let line = layout.scroll_line_at(self.browser.results.len(), y, grab);
        self.browser.scroll_to(line, grid);
    }

    /// A key pressed in the song list, with `keymod` held, `grid` the songs in view; `back` when
    /// a song is open to go back to. Returns `false` to quit.
    pub fn key(
        &mut self,
        key: Keycode,
        keymod: Mod,
        grid: Grid,
        back: bool,
        settings: &mut Settings,
    ) -> bool {
        let ctrl = keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD | Mod::LGUIMOD | Mod::RGUIMOD);
        let shift = keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD);
        let line = grid.cols.max(1) as isize;
        let page = line * grid.rows.max(1) as isize;
        let key = crate::phone::back_as_escape(key);
        if self.language_list.is_some() {
            self.language_key(key, settings);
            return true;
        }
        if self.filter_list.is_some() {
            self.filter_key(key);
            return true;
        }
        if self.folder_list.is_some() {
            self.folder_key(key, settings);
            return true;
        }
        if self.preview.is_some() {
            self.preview_key(key);
            return true;
        }
        if self.bank_question.is_some() {
            self.bank_key(key);
            return true;
        }
        if self.update_offer.is_some() {
            self.update_key(key, settings);
            return true;
        }
        match key {
            Keycode::Escape if !self.browser.query.is_empty() => {
                self.browser.set_query(&self.catalog, String::new());
            }
            // A desktop quits; an iOS or Android app never ends itself, nor does a television's
            // (or a desktop run as one, `--tv`). With nothing left to close, Android's BACK (which
            // arrives as Esc, a television's remote's too) moves the app behind the others, as
            // home does; on iOS a hardware keyboard's Esc does nothing, as on a `--tv` desktop.
            Keycode::Escape if crate::tv::esc_quits(ON_SCREEN_KEYBOARD, crate::tv::is_tv()) => {
                return false;
            }
            Keycode::Escape => crate::phone::to_back(),
            Keycode::Backspace => {
                let all = crate::typing::erases_all(keymod);
                self.browser.backspace(&self.catalog, all);
            }
            Keycode::Left if ctrl => self.browser.step_filter(&self.catalog, true),
            Keycode::Right if ctrl => self.browser.step_filter(&self.catalog, false),
            Keycode::Up if ctrl => {
                self.browser.step_language(&self.catalog, true);
                self.remember_language(settings);
            }
            Keycode::Down if ctrl => {
                self.browser.step_language(&self.catalog, false);
                self.remember_language(settings);
            }
            Keycode::O if ctrl && shift && SONG_FILE_DIALOG => self.open_folder_list(settings),
            Keycode::O if ctrl && SONG_FILE_DIALOG => self.want_song_file(),
            Keycode::I if ctrl && install_offered() => self.want_package_file(),
            Keycode::D if ctrl => {
                if let Some(index) = self.browser.selected_song() {
                    self.toggle_favorite(index);
                }
            }
            Keycode::Application => self.open_shown_folder_menu(),
            Keycode::F10 if shift => self.open_shown_folder_menu(),
            Keycode::Left => self.browser.move_by(-1, grid),
            Keycode::Right => self.browser.move_by(1, grid),
            Keycode::Up => self.browser.move_by(-line, grid),
            Keycode::Down => self.browser.move_by(line, grid),
            Keycode::PageUp => self.browser.move_by(-page, grid),
            Keycode::PageDown => self.browser.move_by(page, grid),
            Keycode::Home => self.browser.move_by(isize::MIN / 2, grid),
            Keycode::End => self.browser.move_by(isize::MAX / 2, grid),
            Keycode::Return | Keycode::KpEnter => self.tell(Told::Open),
            Keycode::Tab if back => self.tell(Told::Back),
            _ => {}
        }
        true
    }

    /// Text typed while the song list takes it: into the search.
    pub fn type_text(&mut self, text: &str) {
        self.browser.type_text(&self.catalog, text);
    }

    /// Records that song `index` of the catalog was opened from the list: it goes first in Recent,
    /// in the shared file too, even when this copy's lists have it first already, as another copy
    /// of the app may have opened another since.
    pub fn opened(&mut self, index: usize) {
        let Some(key) = self.catalog.songs.get(index).map(|s| s.key.clone()) else {
            return;
        };
        self.browser.opened(&self.catalog, index);
        self.edit_lists(&Edit::Opened { song: key });
    }

    /// Makes `edit` in the shared file, on a fresh read of it, and takes the lists as it leaves
    /// them.
    fn edit_lists(&mut self, edit: &Edit) {
        self.lists.apply(edit);
        self.adopt_lists();
    }

    /// Takes Recent and the favorites folders as [`Self::lists`] has them.
    fn adopt_lists(&mut self) {
        self.browser
            .set_lists(&self.catalog, self.lists.recent(), self.lists.folders());
    }

    /// Reads Recent and the favorites again if another copy of the app changed them: what the app
    /// calls when the song list is shown and when the window gains focus. Returns whether they
    /// changed.
    pub fn reload_lists(&mut self) -> bool {
        let changed = self.lists.reload();
        if changed {
            self.adopt_lists();
        }
        changed
    }

    // -- The songs' languages ------------------------------------------------------------------

    /// Chooses line `line` of the songs' languages, remembers it and closes the list.
    fn pick_language(&mut self, line: usize, settings: &mut Settings) {
        let Some(list) = self.language_list.take() else {
            return;
        };
        let Some(language) = list.choice(line) else {
            return;
        };
        self.set_language(language, settings);
    }

    /// Shows only the songs in `language`, or every song, and remembers it.
    pub fn set_language(&mut self, language: Option<String>, settings: &mut Settings) {
        self.browser.set_language(&self.catalog, language);
        self.remember_language(settings);
    }

    /// Remembers the song list's language, as it is now.
    fn remember_language(&mut self, settings: &mut Settings) {
        let language = self.browser.language.clone();
        remember(settings, |s| s.song_language = language);
    }

    /// Opens the list of the songs' languages, on the one chosen.
    pub fn open_language_list(&mut self) {
        self.language_list = Some(song_language::SongLanguageList::new(
            self.catalog.languages(),
            self.browser.language.as_deref(),
        ));
    }

    /// A key pressed while the songs' languages' list is open: it takes every key.
    fn language_key(&mut self, key: Keycode, settings: &mut Settings) {
        let Some(list) = &mut self.language_list else {
            return;
        };
        match key {
            Keycode::Up => list.move_by(-1),
            Keycode::Down => list.move_by(1),
            Keycode::PageUp | Keycode::Home => list.move_by(isize::MIN / 2),
            Keycode::PageDown | Keycode::End => list.move_by(isize::MAX / 2),
            Keycode::Return | Keycode::KpEnter => {
                let line = list.selected();
                self.pick_language(line, settings);
            }
            Keycode::Escape => self.language_list = None,
            _ => {}
        }
    }

    // -- The recommended bank -------------------------------------------------------------------

    /// Asks whether to download the recommended bank, over the song list.
    pub fn ask_bank(&mut self) {
        self.bank_question = Some(bank::Question::default());
    }

    /// Closes the question unanswered: the bank was asked for or chosen elsewhere.
    pub fn drop_bank_question(&mut self) {
        self.bank_question = None;
    }

    /// The answer to the question, once: whether to download the bank.
    pub fn take_bank_answer(&mut self) -> Option<bool> {
        self.bank_answer.take()
    }

    fn answer_bank(&mut self, download: bool) {
        self.bank_question = None;
        self.bank_answer = Some(download);
    }

    /// A key while the question is open: the arrows choose, Enter answers, Esc is Not now.
    fn bank_key(&mut self, key: Keycode) {
        let Some(question) = &mut self.bank_question else {
            return;
        };
        match key {
            Keycode::Up | Keycode::PageUp | Keycode::Home => question.move_by(-1),
            Keycode::Down | Keycode::PageDown | Keycode::End => question.move_by(1),
            Keycode::Return | Keycode::KpEnter => {
                let line = question.selected();
                self.answer_bank(bank::Question::downloads(line));
            }
            Keycode::Escape => self.answer_bank(false),
            _ => {}
        }
    }

    // -- A newer release ----------------------------------------------------------------------

    /// Offers `update`, newer than this build's `current` version, over the song list: in place
    /// of an offer already open, which a later look found older.
    pub fn offer_update(&mut self, update: update_check::Update, current: &str) {
        self.update_offer = Some(updates::Offer::new(update, current));
    }

    /// A key while the offer is open: the arrows choose, Enter answers, Esc is Later.
    fn update_key(&mut self, key: Keycode, settings: &mut Settings) {
        let Some(offer) = &mut self.update_offer else {
            return;
        };
        match key {
            Keycode::Up => offer.move_by(-1),
            Keycode::Down => offer.move_by(1),
            Keycode::PageUp | Keycode::Home => offer.move_by(isize::MIN / 2),
            Keycode::PageDown | Keycode::End => offer.move_by(isize::MAX / 2),
            Keycode::Return | Keycode::KpEnter => {
                let line = offer.selected();
                self.pick_update(line, settings);
            }
            Keycode::Escape => self.update_offer = None,
            _ => {}
        }
    }

    /// Answers the offer with line `line`, and closes it: the download or the release page opens
    /// in the system's browser, or the version is skipped.
    fn pick_update(&mut self, line: usize, settings: &mut Settings) {
        let Some(answer) = self
            .update_offer
            .take()
            .and_then(|offer| offer.choice(line))
        else {
            return;
        };
        match answer {
            updates::Answer::Open(address) => {
                if let Err(e) = sdl3::url::open_url(&address) {
                    tracing::warn!(address, "cannot open the new release: {e}");
                    self.fail(say_with(
                        "update-open-failed",
                        &[("address", address.into())],
                    ));
                }
            }
            updates::Answer::Skip(version) => {
                remember(settings, |s| s.updates.skipped_version = Some(version));
            }
            updates::Answer::Later => {}
        }
    }

    // -- The packages and the favorites folders, when they are one chip each ----------------------

    /// Opens the list of the packages or of the favorites folders, on the one shown.
    pub fn open_filter_list(&mut self, group: song_filter::Group) {
        let names = match group {
            song_filter::Group::Packages => self.package_names(),
            song_filter::Group::Favorites => self.folder_names(),
        };
        self.filter_list = Some(song_filter::FilterList::new(
            group,
            names,
            self.browser.filter,
        ));
    }

    /// Shows the songs line `line` of the packages' or folders' list names, and closes it.
    fn pick_filter(&mut self, line: usize) {
        let Some(list) = self.filter_list.take() else {
            return;
        };
        if let Some(filter) = list.choice(line) {
            self.browser.set_filter(&self.catalog, filter);
        }
    }

    /// A key pressed while the packages' or folders' list is open: it takes every key.
    fn filter_key(&mut self, key: Keycode) {
        let Some(list) = &mut self.filter_list else {
            return;
        };
        match key {
            Keycode::Up => list.move_by(-1),
            Keycode::Down => list.move_by(1),
            Keycode::PageUp | Keycode::Home => list.move_by(isize::MIN / 2),
            Keycode::PageDown | Keycode::End => list.move_by(isize::MAX / 2),
            Keycode::Return | Keycode::KpEnter => {
                let line = list.selected();
                self.pick_filter(line);
            }
            Keycode::Escape => self.filter_list = None,
            _ => {}
        }
    }

    // -- The folders of loose files ------------------------------------------------------------

    /// Opens the folders list, where a folder of loose MIDI and KAR files is chosen and the
    /// folders read before are offered again.
    pub fn open_folder_list(&mut self, settings: &Settings) {
        self.preview = None;
        self.folder_list = Some(song_folder::SongFolderList::new(
            &song_folder::listed(&settings.song_folders, self.song_folder.as_deref()),
            self.song_folder.is_some(),
        ));
    }

    /// Does what line `line` of the folders list says, and closes it.
    fn pick_folder(&mut self, line: usize, settings: &mut Settings) {
        let Some(list) = &self.folder_list else {
            return;
        };
        let Some(choice) = list.choice(line) else {
            return;
        };
        self.folder_list = None;
        match choice {
            song_folder::Choice::Choose => self.want_folder(),
            song_folder::Choice::Open(folder) => self.open_folder(&folder, settings),
            song_folder::Choice::Close => self.close_folder(settings),
        }
    }

    /// A key pressed while the folders list is open: it takes every key.
    fn folder_key(&mut self, key: Keycode, settings: &mut Settings) {
        let Some(list) = &mut self.folder_list else {
            return;
        };
        match key {
            Keycode::Up => list.move_by(-1),
            Keycode::Down => list.move_by(1),
            Keycode::PageUp | Keycode::Home => list.move_by(isize::MIN / 2),
            Keycode::PageDown | Keycode::End => list.move_by(isize::MAX / 2),
            Keycode::Return | Keycode::KpEnter => {
                let line = list.selected();
                self.pick_folder(line, settings);
            }
            Keycode::Escape => self.folder_list = None,
            _ => {}
        }
    }

    /// Asks for the system's folder dialog, which the next frame shows.
    fn want_folder(&mut self) {
        self.preview = None;
        if self.folder_pick.is_none() {
            self.folder_wanted = true;
        }
    }

    /// Shows the system's folder dialog, when one was asked for, in the folder read last, else the
    /// documents folder.
    fn ask_folder(&mut self, window: &sdl3::video::Window, settings: &Settings) {
        if !std::mem::take(&mut self.folder_wanted) {
            return;
        }
        let (answer, answered) = std::sync::mpsc::channel();
        let callback: sdl3::dialog::DialogCallback = Box::new(move |picked, _| {
            let _ = answer.send(picked.ok().and_then(|folders| folders.into_iter().next()));
        });
        let start = settings
            .song_folders
            .first()
            .map(PathBuf::from)
            .filter(|dir| dir.is_dir())
            .or_else(documents);
        sdl3::dialog::show_open_folder_dialog(start, false, window, callback);
        self.folder_pick = Some(answered);
    }

    /// Reads the folder the dialog gave, once it has answered; a cancelled dialog does nothing.
    fn poll_folder(&mut self, settings: &mut Settings) {
        let Some(answered) = &self.folder_pick else {
            return;
        };
        let picked = match answered.try_recv() {
            Ok(picked) => picked,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => None,
        };
        self.folder_pick = None;
        if let Some(folder) = picked {
            self.open_folder(&folder, settings);
        }
    }

    /// Reads `folder`'s loose MIDI and KAR files into the catalog, shows them under the folder's
    /// filter, and remembers it as the folder open, so the next run opens it again.
    pub fn open_folder(&mut self, folder: &Path, settings: &mut Settings) {
        self.tell(Told::Browse);
        self.preview = None;
        let folders = song_folder::remembered(&settings.song_folders, folder);
        remember(settings, |s| s.song_folders = folders);
        self.song_folder = Some(folder.to_path_buf());
        self.rescan();
        match self.catalog.folder() {
            Some(package) => {
                let count = self.catalog.packages[package].manifest.songs.len();
                if count == 0 {
                    self.notify(song_folder::no_songs(folder));
                } else {
                    self.notify(say_with(
                        "song-folder-opened",
                        &[
                            ("folder", short_path(folder).into()),
                            ("count", count.into()),
                        ],
                    ));
                }
                self.browser.set_filter(&self.catalog, SongFilter::Folder);
            }
            // The folder could not be read; `rescan` has already said why.
            None => self.browser.set_filter(&self.catalog, SongFilter::All),
        }
    }

    /// Takes the folder of loose files out of the catalog and forgets that it was open, keeping it
    /// in the folders list to open again.
    fn close_folder(&mut self, settings: &mut Settings) {
        let Some(closed) = self.song_folder.take() else {
            return;
        };
        // It stays in the folders list to open again, no longer at the front of it, so the next
        // run does not open it on its own.
        let closed = closed.to_string_lossy().into_owned();
        let mut folders = settings.song_folders.clone();
        folders.retain(|f| *f != closed);
        folders.push(closed);
        remember(settings, |s| s.song_folders = folders);
        self.rescan();
        if self.browser.filter == SongFilter::Folder {
            self.browser.set_filter(&self.catalog, SongFilter::All);
        } else {
            self.browser.set_filter(&self.catalog, self.browser.filter);
        }
    }

    // -- The catalog ---------------------------------------------------------------------------

    /// Reads the packages and the folder of loose files again, tells the problems found, and
    /// starts checking the songs afresh.
    fn rescan(&mut self) {
        self.catalog = self.scan();
        let problems = self.catalog.problems.clone();
        self.tell(Told::Problems(problems));
        self.checks = None;
        self.check_songs();
    }

    /// Checks whether each song of the catalog plays, on a thread, so the list can mark those
    /// that do not before they are opened; [`SongList::collect_checks`] records what it finds.
    pub fn check_songs(&mut self) {
        if self.catalog.songs.is_empty() {
            return;
        }
        let checker = self.catalog.checker();
        let (found, checks) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("song-check".into())
            .spawn(move || {
                checker.run(|index, playable| {
                    // The app may be gone; nothing is left to tell.
                    let _ = found.send((index, playable));
                });
            });
        match spawned {
            Ok(_) => self.checks = Some(checks),
            Err(e) => tracing::warn!("songs not checked: {e}"),
        }
    }

    /// Checks every song at once, on this thread: for a screenshot, which shows those that do not
    /// play.
    pub fn check_songs_now(&mut self) {
        let mut found = Vec::new();
        self.catalog
            .checker()
            .run(|index, checked| found.push((index, checked)));
        for (index, checked) in found {
            self.catalog.set_checked(index, checked);
        }
    }

    /// Records what the check of the songs has found since the last frame.
    pub fn collect_checks(&mut self) {
        let Some(checks) = &self.checks else {
            return;
        };
        loop {
            match checks.try_recv() {
                Ok((index, checked)) => self.catalog.set_checked(index, checked),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    tracing::info!(unplayable = self.catalog.unplayable(), "songs checked");
                    self.checks = None;
                    break;
                }
            }
        }
    }

    /// Adds the package at `path` (copying it into the packages folder unless the catalog reads it
    /// already), reads the catalog again and shows the list. Returns what it said: how many songs
    /// came, or why none did.
    pub fn add_package(&mut self, path: &Path, settings: &Settings) -> Result<String, String> {
        self.tell(Told::Browse);
        match opened::place_package(path, &self.package_dirs, self.packages_dir.as_deref()) {
            Ok((package, placed)) => {
                tracing::info!(package = %path.display(), ?placed, "package opened");
                self.reread(settings);
                let songs = package.manifest.songs.len();
                let said = say_with(
                    "songs-added",
                    &[
                        ("package", package.manifest.package.name.as_str().into()),
                        ("count", songs.into()),
                    ],
                );
                self.added = Some(said.clone());
                self.tell(Told::Fine);
                Ok(said)
            }
            Err(why) => {
                tracing::warn!(package = %path.display(), "{why}");
                self.fail(why.clone());
                Err(why)
            }
        }
    }

    /// Whether the sample songs this copy carries are installed.
    #[must_use]
    pub fn samples_installed(&self) -> bool {
        self.samples.is_some()
            && self.packages_dir.is_some()
            && (self.catalog.packages.iter())
                .any(|held| held.manifest.package.id == crate::samples::ID)
    }

    /// Takes the sample songs out of the packages folder and reads the catalog again. Returns what
    /// it said.
    pub fn remove_samples(&mut self, settings: &Settings) -> Result<String, String> {
        let Some(dir) = self.packages_dir.clone() else {
            return Err(String::new());
        };
        let removed = opened::remove_package(&dir, crate::samples::ID);
        self.reread(settings);
        match removed {
            Ok(()) => {
                let said = say("songs-samples-removed");
                self.tell(Told::Notice(said.clone()));
                Ok(said)
            }
            Err(error) => {
                let why = say_with(
                    "songs-samples-not-removed",
                    &[("error", error.to_string().into())],
                );
                self.fail(why.clone());
                Err(why)
            }
        }
    }

    /// The catalog as the folders hold it now: the device's own packages, the song library's
    /// copy after them, and the folder of loose files last.
    fn scan(&self) -> Catalog {
        Catalog::scan_beside(
            &self.package_dirs,
            self.library_copy.as_deref(),
            self.song_folder.as_deref(),
        )
    }

    /// Reads the catalog again and lists it, keeping the search's language, Recent and the
    /// folders, and checks the songs afresh.
    fn reread(&mut self, settings: &Settings) {
        self.catalog = self.scan();
        let language = self.browser.language.take();
        self.browser = Browser::new(
            &self.catalog,
            std::mem::take(&mut self.browser.recent),
            std::mem::take(&mut self.browser.folders),
        );
        self.browser.set_language(
            &self.catalog,
            language.or_else(|| settings.song_language.clone()),
        );
        self.checks = None;
        self.check_songs();
    }

    // -- The song library ----------------------------------------------------------------------

    /// Follows the song library the settings name, if one: its copy brought up to date now and
    /// every few minutes, on a thread. Called once the app runs, never for a screenshot.
    pub fn follow_library(&mut self, settings: &Settings) {
        if let (Some(root), Some(choice)) = (&self.library_root, &settings.library) {
            self.library = Some(crate::library::Link::start(root, choice.clone()));
        }
    }

    /// Uses `choice` from now on, in place of any library used before, whose copy is deleted;
    /// the settings keep it, and the song list reads its copy as it arrives.
    pub fn use_library(&mut self, choice: crate::library::LibraryChoice, settings: &mut Settings) {
        let Some(root) = self.library_root.clone() else {
            return;
        };
        if let Some(before) = settings.library.as_ref().filter(|b| b.id != choice.id) {
            crate::library::forget(&root, &before.id);
        }
        self.library = None;
        self.library_copy = Some(crate::library::copy_dir(&root, &choice.id));
        self.library = Some(crate::library::Link::start(&root, choice.clone()));
        remember(settings, |s| s.library = Some(choice));
        self.reread(settings);
    }

    /// Stops using the song library: its copy is deleted, its songs leave the list.
    pub fn leave_library(&mut self, settings: &mut Settings) {
        self.library = None;
        self.library_copy = None;
        if let (Some(root), Some(choice)) = (&self.library_root, &settings.library) {
            crate::library::forget(root, &choice.id);
        }
        remember(settings, |s| s.library = None);
        self.reread(settings);
    }

    /// Takes what the song library's thread found since the last frame: the list read again when
    /// a package arrived or went, the address kept when the library moved. Once a frame.
    pub fn collect_library(&mut self, settings: &mut Settings) {
        let Some(link) = &mut self.library else {
            return;
        };
        let news = link.take_news();
        if let Some(address) = news.moved_to {
            remember(settings, |s| {
                if let Some(choice) = &mut s.library {
                    choice.address = address;
                }
            });
        }
        if news.changed {
            self.reread(settings);
        }
    }

    /// Whether package `at` of the catalog is the song library's copy, not the device's own.
    #[must_use]
    pub fn is_library_package(&self, at: usize) -> bool {
        let (Some(copy), Some(package)) = (&self.library_copy, self.catalog.packages.get(at))
        else {
            return false;
        };
        package.path.starts_with(copy)
    }

    /// The song library used, and how its copy stands, as the API says it.
    #[must_use]
    pub fn library_state(&self, settings: &Settings) -> pm_api::library::SongLibraryDto {
        let Some(choice) = &settings.library else {
            return pm_api::library::SongLibraryDto {
                state: "none".to_owned(),
                ..pm_api::library::SongLibraryDto::default()
            };
        };
        let packages: Vec<usize> = (0..self.catalog.packages.len())
            .filter(|&at| self.is_library_package(at))
            .collect();
        let songs = (self.catalog.songs.iter())
            .filter(|s| packages.contains(&s.package))
            .count();
        let state = self
            .library
            .as_ref()
            .map_or("ready", |link| link.following().name());
        pm_api::library::SongLibraryDto {
            library: Some(pm_api::library::FoundLibraryDto {
                id: choice.id.clone(),
                name: choice.name.clone(),
                address: choice.address.clone(),
            }),
            state: state.to_owned(),
            packages: packages.len(),
            songs,
        }
    }

    // -- The system's dialogs ------------------------------------------------------------------

    /// Shows the system's dialogs asked for since the last frame, over `window`, and does what
    /// those that answered gave: once a frame, from the app's loop.
    pub fn ask(&mut self, window: &sdl3::video::Window, settings: &mut Settings) {
        self.ask_favorites_file(window);
        self.poll_favorites_file();
        self.ask_song_file(window, settings);
        self.poll_song_file(settings);
        self.ask_package_file(window);
        self.poll_opened_packages(settings);
        self.ask_folder(window, settings);
        self.poll_folder(settings);
    }

    /// Asks for a MIDI or KAR file to open, which [`SongList::ask`] shows the system's dialog for.
    pub fn want_song_file(&mut self) {
        self.preview = None;
        if self.song_file_pick.is_none() {
            self.song_file_wanted = true;
        }
    }

    /// Shows the system's file dialog for a MIDI or KAR file, when one was asked for, in the
    /// folder of the file picked last, else the documents folder.
    fn ask_song_file(&mut self, window: &sdl3::video::Window, settings: &Settings) {
        if !std::mem::take(&mut self.song_file_wanted) {
            return;
        }
        let (answer, answered) = std::sync::mpsc::channel();
        let filters = [sdl3::dialog::DialogFileFilter {
            name: "MIDI, KAR",
            pattern: pick::PATTERN,
        }];
        let callback: sdl3::dialog::DialogCallback = Box::new(move |picked, _| {
            let _ = answer.send(picked.ok().and_then(|files| files.into_iter().next()));
        });
        let start = settings
            .song_folder
            .as_ref()
            .map(PathBuf::from)
            .filter(|dir| dir.is_dir())
            .or_else(documents);
        match sdl3::dialog::show_open_file_dialog(&filters, start, false, window, callback) {
            Ok(()) => self.song_file_pick = Some(answered),
            Err(e) => tracing::warn!("no file dialog: {e:?}"),
        }
    }

    /// Reads and scores the file the dialog gave, once it has answered, and shows it with its
    /// scores over the list; a cancelled dialog does nothing.
    fn poll_song_file(&mut self, settings: &mut Settings) {
        let Some(answered) = &self.song_file_pick else {
            return;
        };
        let picked = match answered.try_recv() {
            Ok(picked) => picked,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => None,
        };
        self.song_file_pick = None;
        let Some(path) = picked else {
            return;
        };
        if let Some(folder) = path.parent().map(|f| f.to_string_lossy().into_owned())
            && settings.song_folder.as_ref() != Some(&folder)
        {
            remember(settings, |s| s.song_folder = Some(folder));
        }
        self.tell(Told::Browse);
        match pick::Preview::read(&path) {
            Ok(preview) => {
                tracing::info!(file = %path.display(), "file picked");
                self.tell(Told::Fine);
                self.preview = Some(preview);
            }
            Err(why) => {
                tracing::warn!(file = %path.display(), "{why}");
                self.fail(why);
            }
        }
    }

    /// Does what line `line` of the picked file's preview says: opens it, or asks for another.
    fn pick_preview(&mut self, line: usize) {
        match pick::Preview::choice(line) {
            Some(pick::Choice::Open) => {
                if let Some(preview) = self.preview.take() {
                    self.tell(Told::Load(preview.path));
                }
            }
            Some(pick::Choice::Another) => self.want_song_file(),
            None => {}
        }
    }

    /// A key pressed while a picked file's preview is open: it takes every key.
    fn preview_key(&mut self, key: Keycode) {
        let Some(preview) = &mut self.preview else {
            return;
        };
        match key {
            Keycode::Up => preview.move_by(-1),
            Keycode::Down => preview.move_by(1),
            Keycode::Home | Keycode::PageUp => preview.move_by(isize::MIN / 2),
            Keycode::End | Keycode::PageDown => preview.move_by(isize::MAX / 2),
            Keycode::Return | Keycode::KpEnter => {
                let line = preview.selected();
                self.pick_preview(line);
            }
            Keycode::Escape => self.preview = None,
            _ => {}
        }
    }

    /// Asks for packages to install: on iOS and Android the shell's document picker shows at once,
    /// which reaches iCloud Drive, Downloads and every other file provider; elsewhere
    /// [`SongList::ask`] shows the system's file dialog.
    pub fn want_package_file(&mut self) {
        self.preview = None;
        if ioscfg::has_package_picker() {
            ioscfg::show_package_picker();
        } else if !self.package_file_open.load(Ordering::Acquire) {
            self.package_file_wanted = true;
        }
    }

    /// Shows the system's file dialog on packages, when they were asked for, as KaraokeMachine's
    /// `choose_package`. Each file chosen is queued in [`opened::open_package`], which
    /// [`SongList::ask`] drains into the same [`SongList::add_package`] a dropped file reaches.
    fn ask_package_file(&mut self, window: &sdl3::video::Window) {
        if !std::mem::take(&mut self.package_file_wanted)
            || self.package_file_open.swap(true, Ordering::AcqRel)
        {
            return;
        }
        let open = Arc::clone(&self.package_file_open);
        let filters = [sdl3::dialog::DialogFileFilter {
            name: "PianoMachine package",
            pattern: pm_pkg::EXTENSION,
        }];
        let start = directories::UserDirs::new()
            .and_then(|dirs| dirs.download_dir().map(Path::to_path_buf))
            .filter(|dir| dir.is_dir());
        let callback: sdl3::dialog::DialogCallback = Box::new(move |chosen, _| {
            open.store(false, Ordering::Release);
            match chosen {
                Ok(paths) => paths.into_iter().for_each(opened::open_package),
                Err(sdl3::dialog::DialogError::Canceled) => {}
                Err(e) => tracing::warn!("the package file dialog failed: {e:?}"),
            }
        });
        if let Err(e) = sdl3::dialog::show_open_file_dialog(&filters, start, true, window, callback)
        {
            self.package_file_open.store(false, Ordering::Release);
            tracing::warn!("no file dialog: {e:?}");
        }
    }

    /// Adds every package chosen with Install since the last frame.
    fn poll_opened_packages(&mut self, settings: &Settings) {
        for path in opened::take_opened() {
            let _said = self.add_package(&path, settings);
        }
    }

    // -- Favorites -----------------------------------------------------------------------------

    /// A song's star, or Ctrl+D, for song `index` of the catalog: opens the song's list of the
    /// folders, to put it in one or take it out, or make one for it. Always the list, even with
    /// the song list filtered to a folder, so every folder is one star away.
    pub fn toggle_favorite(&mut self, index: usize) {
        self.open_favorites(index);
    }

    /// Puts song `index` of the catalog in favorites folder `folder`, or takes it out; remembers
    /// it and says so. Returns what it said.
    fn file_favorite(&mut self, index: usize, folder: usize) -> Option<String> {
        let now_in = self.browser.toggle_favorite(&self.catalog, index, folder)?;
        let (name, shown) = {
            let folder = &self.browser.folders[folder];
            (folder.name.clone(), folder.shown_name())
        };
        self.edit_lists(&Edit::File {
            folder: name,
            song: self.catalog.songs[index].key.clone(),
            put: now_in,
        });
        let key = if now_in {
            "favorites-added"
        } else {
            "favorites-removed"
        };
        let said = say_with(key, &[("name", shown.into())]);
        self.notify(said.clone());
        Some(said)
    }

    // -- Favorites, from the API ----------------------------------------------------------------
    //
    // What a folder's or a song's list does, asked by a page through the app's API rather than
    // picked on the screen: the same edits of the shared file, and the same notices on the
    // screen, each answered with what it said. The caller checks that the folder and the song
    // are there.

    /// Puts song `index` of the catalog in favorites folder `folder` when `put`, else takes it
    /// out, as its star's list does; says where it is now.
    pub fn file_song(&mut self, index: usize, folder: usize, put: bool) -> String {
        let key = self.catalog.songs[index].key.clone();
        let is_in = self.browser.folders[folder].songs.contains(&key);
        if is_in != put
            && let Some(said) = self.file_favorite(index, folder)
        {
            return said;
        }
        let shown = self.browser.folders[folder].shown_name();
        let key = if put {
            "favorites-added"
        } else {
            "favorites-removed"
        };
        say_with(key, &[("name", shown.into())])
    }

    /// Makes a favorites folder called `name` (" 2" after it when another has it), last, as a
    /// song's list's New Folder does; says so.
    pub fn make_folder(&mut self, name: &str) -> String {
        let folder = self.browser.add_folder(name);
        let (kept, shown) = {
            let folder = &self.browser.folders[folder];
            (folder.name.clone(), folder.shown_name())
        };
        self.edit_lists(&Edit::Make { folder: kept });
        let said = say_with("favorites-made", &[("name", shown.into())]);
        self.notify(said.clone());
        said
    }

    /// Renames favorites folder `folder` to `name` (" 2" after it when another has it), as its
    /// list's Rename does; says so.
    pub fn rename_folder_to(&mut self, folder: usize, name: &str) -> String {
        let from = self.browser.folders[folder].name.clone();
        if self.browser.rename_folder(folder, name) {
            let to = self.browser.folders[folder].name.clone();
            self.edit_lists(&Edit::Rename { from, to });
        }
        let shown = self.browser.folders[folder].shown_name();
        let said = say_with("favorites-renamed", &[("name", shown.into())]);
        self.notify(said.clone());
        said
    }

    /// Deletes favorites folder `folder`, its songs leaving it, as its list's Delete does when
    /// asked twice; says so, or why not: the last folder stays.
    pub fn remove_folder(&mut self, folder: usize) -> Result<String, String> {
        if self.browser.folders.len() < 2 {
            return Err(say("favorites-last-folder"));
        }
        // A list open on the screen names its folder by its place, which this moves.
        self.favorites_menu = None;
        let gone = self
            .browser
            .delete_folder(&self.catalog, folder)
            .ok_or_else(|| say("favorites-no-folder"))?;
        self.edit_lists(&Edit::Delete {
            folder: gone.name.clone(),
        });
        let said = say_with("favorites-deleted", &[("name", gone.shown_name().into())]);
        self.notify(said.clone());
        Ok(said)
    }

    /// Opens the favorites folders' list for song `index` of the catalog: on the folder the song
    /// list is filtered to, so Enter there takes the song out of it, else on the first folder the
    /// song is in.
    fn open_favorites(&mut self, index: usize) {
        let Some(key) = self.catalog.songs.get(index).map(|s| s.key.clone()) else {
            return;
        };
        let line = first_favorites_line(self.browser.folder_shown(), &self.browser.folders, &key);
        let mut menu = favorites_menu::Menu::song(key);
        menu.selected = line;
        self.favorites_menu = Some(menu);
    }

    /// Opens favorites folder `folder`'s own list: what is done to the folder (its code, a file,
    /// its name, deleting it) and to every folder at once.
    pub fn open_folder_menu(&mut self, folder: usize) {
        if folder < self.browser.folders.len() {
            self.favorites_menu = Some(favorites_menu::Menu::folder(folder, self.scan_offered));
        }
    }

    /// Opens the list of the favorites folder the song list shows, if it shows one: the menu key,
    /// or Shift+F10.
    fn open_shown_folder_menu(&mut self) {
        if let Some(folder) = self.browser.folder_shown() {
            self.open_folder_menu(folder);
        }
    }

    /// Whether a folder's name is being typed in a favorites list.
    pub fn naming_folder(&self) -> bool {
        self.favorites_menu
            .as_ref()
            .is_some_and(|menu| menu.naming.is_some())
    }

    /// Text typed while a folder's name is.
    pub fn type_folder_name(&mut self, text: &str) {
        if let Some(menu) = &mut self.favorites_menu {
            menu.type_text(text);
        }
    }

    /// A key pressed on any screen while a favorites list may be open. Returns whether the key
    /// was taken: the open list takes every key. `keymod` is what is held with it.
    pub fn favorites_key(&mut self, key: Keycode, keymod: Mod) -> bool {
        let folders = self.browser.folders.len();
        let Some(menu) = &mut self.favorites_menu else {
            return false;
        };
        if menu.naming.is_some() {
            match key {
                Keycode::Return | Keycode::KpEnter => self.finish_folder_name(true),
                Keycode::Escape => self.finish_folder_name(false),
                Keycode::Backspace => menu.backspace(crate::typing::erases_all(keymod)),
                _ => {}
            }
            return true;
        }
        let folder = menu.folder_index().filter(|_| menu.share.is_none());
        match key {
            Keycode::Up => menu.move_by(-1, folders),
            Keycode::Down => menu.move_by(1, folders),
            Keycode::PageUp | Keycode::Home => menu.move_by(isize::MIN / 2, folders),
            Keycode::PageDown | Keycode::End => menu.move_by(isize::MAX / 2, folders),
            Keycode::Return | Keycode::KpEnter => {
                let line = menu.selected;
                self.favorites_pick(line);
            }
            Keycode::Escape if menu.share.is_some() => menu.end_share(),
            Keycode::Escape => self.favorites_menu = None,
            Keycode::F2 if folder.is_some() => self.start_rename(),
            Keycode::Delete if folder.is_some() => self.delete_folder(),
            _ => {}
        }
        true
    }

    /// A left click while a favorites list is open, which hit `hit` of it (the app works that
    /// out, as the list is drawn over whichever screen shows): a line picks, outside closes it.
    pub fn favorites_click(&mut self, hit: ChoiceHit) {
        match hit {
            ChoiceHit::Item(line) => {
                if self.naming_folder() {
                    self.finish_folder_name(true);
                }
                if self.favorites_menu.is_some() {
                    self.favorites_pick(line);
                }
            }
            ChoiceHit::Outside => {
                self.finish_folder_name(true);
                self.favorites_menu = None;
            }
            ChoiceHit::Inside => {}
        }
    }

    /// Line `line` of the favorites list open chosen, by Enter or a click.
    fn favorites_pick(&mut self, line: usize) {
        let folders = self.browser.folders.len();
        let Some(menu) = &mut self.favorites_menu else {
            return;
        };
        // The folder a folder's list is for, as it is kept.
        let kept = menu
            .folder_index()
            .and_then(|f| self.browser.folders.get(f))
            .map(|f| f.name.clone());
        match menu.line(line, folders) {
            Some(favorites_menu::Line::Folder(folder)) => {
                let key = menu.song_key().map(str::to_owned);
                self.favorites_menu = None;
                if let Some(index) = key.and_then(|key| self.catalog_index(&key)) {
                    self.file_favorite(index, folder);
                }
            }
            Some(favorites_menu::Line::New) => menu.start_naming(None, folders),
            Some(favorites_menu::Line::Share) => {
                if let Some(folder) = menu.folder_index() {
                    self.share_folder(folder);
                }
            }
            Some(favorites_menu::Line::Scan) => {
                self.favorites_menu = None;
                if let Some(name) = kept {
                    self.tell(Told::Scan(name));
                }
            }
            Some(favorites_menu::Line::Export) => {
                if let Some(name) = kept {
                    self.want_favorites_file(FileJob::Export(name));
                }
            }
            Some(favorites_menu::Line::Import) => {
                if let Some(name) = kept {
                    self.want_favorites_file(FileJob::Import(name));
                }
            }
            Some(favorites_menu::Line::Rename) => self.start_rename(),
            Some(favorites_menu::Line::Delete) => self.delete_folder(),
            Some(favorites_menu::Line::ExportAll) => self.want_favorites_file(FileJob::ExportAll),
            Some(favorites_menu::Line::ImportAll) => self.want_favorites_file(FileJob::ImportAll),
            Some(favorites_menu::Line::Done) => self.favorites_menu = None,
            Some(favorites_menu::Line::ReceiveInto(target)) => {
                let menu = self.favorites_menu.take();
                if let Some(favorites_menu::Of::Receive(receive)) = menu.map(|m| m.of) {
                    self.file_received(receive, target);
                }
            }
            None => {}
        }
    }

    /// The catalog's index of the song keyed `key`, if it is here.
    fn catalog_index(&self, key: &str) -> Option<usize> {
        self.catalog.songs.iter().position(|s| s.key == key)
    }

    /// Starts typing a new name for the folder whose list is open, from its name now.
    fn start_rename(&mut self) {
        let folders = self.browser.folders.len();
        let Some(menu) = &mut self.favorites_menu else {
            return;
        };
        let name = menu
            .folder_index()
            .and_then(|f| self.browser.folders.get(f))
            .map(FavoriteFolder::shown_name);
        if let Some(name) = name {
            menu.start_naming(Some(name), folders);
        }
    }

    /// Shows favorites folder `folder` as a QR code in place of its list, or says why it cannot.
    fn share_folder(&mut self, folder: usize) {
        let Some(shown) = self.browser.folders.get(folder) else {
            return;
        };
        let name = shown.shown_name();
        let made = share::folder_link(&name, shown.is_first(), &shown.songs);
        let (link, left_out) = match made {
            Ok(made) => made,
            Err(share::ShareError::TooLarge) => {
                return self.notify(say_with(
                    "favorites-share-too-large",
                    &[("name", name.into())],
                ));
            }
            Err(_) => {
                return self.notify(say_with("favorites-share-empty", &[("name", name.into())]));
            }
        };
        let Some(qr) = QrMatrix::encode_with_level(&link, pm_display::EcLevel::L) else {
            return self.notify(say_with(
                "favorites-share-too-large",
                &[("name", name.into())],
            ));
        };
        let songs = shown.songs.len() - left_out;
        if let Some(menu) = &mut self.favorites_menu {
            menu.show_code(favorites_menu::Showing {
                name,
                songs,
                left_out,
                qr: Arc::new(qr),
            });
        }
    }

    /// Takes `dropped`, a dropped file's name, when it is a link of the app's ([`share`]): the
    /// link a QR code holds, which the system opened the app with. A favorites folder is received
    /// here, asking which folder its songs go into; a song's views and an app to control are given
    /// back, for the app to take ([`Opened`]). `None` when `dropped` is no such link, but a file
    /// to open.
    pub fn take_link(&mut self, dropped: &str) -> Option<Option<Opened>> {
        self.take_link_into(dropped, None)
    }

    /// [`SongList::take_link`], but a favorites folder's songs go straight into the folder kept
    /// as `into` ([`FavoriteFolder::name`]) when there is one: what a folder's Scan read.
    pub fn take_link_into(&mut self, dropped: &str, into: Option<&str>) -> Option<Option<Opened>> {
        Some(match share::read_link(dropped)? {
            Ok(share::Shared::Folder(folder)) => {
                self.receive_folder(&folder, into);
                None
            }
            Ok(share::Shared::Views(views)) => Some(Opened::Views(views)),
            Ok(share::Shared::Remote(remote)) => Some(Opened::Remote(remote)),
            Err(_) => {
                self.notify(say("share-damaged"));
                None
            }
        })
    }

    /// A favorites folder read off a QR code: its songs go into the folder kept as `into` while
    /// it is there, else the favorites list asks which folder they go into, in place of any list
    /// open (see [`favorites_menu::Menu::receiving`]).
    fn receive_folder(&mut self, folder: &share::FolderCode, into: Option<&str>) {
        let (songs, missing) = share::find_songs(folder, &self.catalog);
        if songs.is_empty() {
            return self.notify(say("favorites-received-none-here"));
        }
        // Listed as another copy of the app may have left them.
        self.reload_lists();
        let here = into.and_then(|name| self.browser.folders.iter().position(|f| f.name == name));
        if let Some(here) = here {
            let receive = favorites_menu::Receive {
                name: folder.name.clone(),
                songs,
                missing,
                new: false,
            };
            return self.file_received(receive, favorites_menu::Target::Folder(here));
        }
        let menu = favorites_menu::Menu::receiving(
            folder.name.clone(),
            folder.first,
            songs,
            missing,
            &self.browser.folders,
        );
        self.favorites_menu = Some(menu);
    }

    /// Adds the songs of a folder received to `target`, the folder chosen for them, taking
    /// nothing away, and says what it added.
    fn file_received(&mut self, receive: favorites_menu::Receive, target: favorites_menu::Target) {
        let Some((name, first)) = received_into(&self.browser.folders, &receive.name, target)
        else {
            return;
        };
        let document = received_document(name.clone(), first, receive.songs);
        let missing = receive.missing;
        let mut said = self.add_to_folder(document, &name, "favorites-received-nothing");
        if missing > 0 {
            said.push_str(&say_with(
                "favorites-received-missing",
                &[("count", missing.into())],
            ));
        }
        self.notify(said);
    }

    /// Adds `document`, one folder's songs (see [`received_document`]), to the folders here,
    /// taking nothing away. Says what it added to the folder `name`, or with the catalog key
    /// `nothing` that it added nothing.
    fn add_to_folder(&mut self, document: backup::Document, name: &str, nothing: &str) -> String {
        // Counted against the folders as another copy of the app may have left them.
        self.reload_lists();
        let merged = backup::merge(&mut self.browser.folders, &document);
        if merged.songs == 0 {
            return say_with(nothing, &[("name", name.into())]);
        }
        self.edit_lists(&Edit::Import(document));
        // A folder showing may have gained songs.
        let filter = self.browser.filter;
        self.browser.set_filter(&self.catalog, filter);
        say_with(
            "favorites-received",
            &[("songs", merged.songs.into()), ("name", name.into())],
        )
    }

    /// Ends the typing of a folder's name: with `keep`, a new folder is made and the song put in
    /// it, or the folder renamed (" 2" after the name when another has it). An empty name changes
    /// nothing.
    fn finish_folder_name(&mut self, keep: bool) {
        let Some(menu) = &mut self.favorites_menu else {
            return;
        };
        let Some(naming) = menu.naming.take() else {
            return;
        };
        let (favorites_menu::Naming::New(typed) | favorites_menu::Naming::Rename(typed)) = &naming;
        let typed = typed.trim().to_owned();
        if !keep || typed.is_empty() {
            return;
        }
        match naming {
            favorites_menu::Naming::New(_) => {
                let key = menu.song_key().map(str::to_owned);
                let folder = self.browser.add_folder(&typed);
                self.favorites_menu = None;
                match key.and_then(|key| self.catalog_index(&key)) {
                    // Putting the song in a folder the file lacks makes it.
                    Some(index) => {
                        self.file_favorite(index, folder);
                    }
                    None => {
                        let folder = self.browser.folders[folder].name.clone();
                        self.edit_lists(&Edit::Make { folder });
                    }
                }
            }
            favorites_menu::Naming::Rename(_) => {
                let Some(folder) = menu.folder_index() else {
                    return;
                };
                let from = self.browser.folders.get(folder).map(|f| f.name.clone());
                if let Some(from) = from
                    && self.browser.rename_folder(folder, &typed)
                {
                    let to = self.browser.folders[folder].name.clone();
                    self.edit_lists(&Edit::Rename { from, to });
                }
            }
        }
    }

    /// Asks the system for a favorites file for `job`, closing the list.
    fn want_favorites_file(&mut self, job: FileJob) {
        self.favorites_menu = None;
        if self.favorites_file_pick.is_none() {
            self.favorites_file_wanted = Some(job);
        }
    }

    /// Shows the system's file dialog for a favorites file, when one was asked for: a save dialog
    /// to export, named for today (and the folder, for one), or an open one to import.
    fn ask_favorites_file(&mut self, window: &sdl3::video::Window) {
        let Some(job) = self.favorites_file_wanted.take() else {
            return;
        };
        let (answer, answered) = std::sync::mpsc::channel();
        let filters = [sdl3::dialog::DialogFileFilter {
            name: "JSON",
            pattern: "json",
        }];
        let callback: sdl3::dialog::DialogCallback = Box::new(move |picked, _| {
            let _ = answer.send(picked.ok().and_then(|files| files.into_iter().next()));
        });
        let shown = match &job {
            FileJob::Export(_) | FileJob::ExportAll => {
                let folder = match &job {
                    FileJob::Export(kept) => self.kept_folder(kept).map(|(_, f)| f.shown_name()),
                    _ => None,
                };
                let name = backup::Document::of(&[], &self.catalog).filename(folder.as_deref());
                let start = documents().map_or_else(|| PathBuf::from(&name), |dir| dir.join(&name));
                sdl3::dialog::show_save_file_dialog(&filters, Some(start), window, callback)
            }
            FileJob::Import(_) | FileJob::ImportAll => {
                sdl3::dialog::show_open_file_dialog(&filters, documents(), false, window, callback)
            }
        };
        match shown {
            Ok(()) => self.favorites_file_pick = Some((job, answered)),
            Err(e) => tracing::warn!("no file dialog: {e:?}"),
        }
    }

    /// The favorites folder kept as `kept` ([`FavoriteFolder::name`]), with its index, while it
    /// is there.
    fn kept_folder(&self, kept: &str) -> Option<(usize, &FavoriteFolder)> {
        self.browser
            .folders
            .iter()
            .enumerate()
            .find(|(_, f)| f.name == kept)
    }

    /// Exports or imports the favorites with the file the dialog gave, once it has answered; a
    /// cancelled dialog does nothing.
    fn poll_favorites_file(&mut self) {
        let Some((_, answered)) = &self.favorites_file_pick else {
            return;
        };
        let picked = match answered.try_recv() {
            Ok(picked) => picked,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => None,
        };
        let Some((job, _)) = self.favorites_file_pick.take() else {
            return;
        };
        let Some(path) = picked else {
            return;
        };
        match job {
            FileJob::Export(kept) => self.export_favorites(&path, Some(&kept)),
            FileJob::ExportAll => self.export_favorites(&path, None),
            FileJob::Import(kept) => self.import_favorites(&path, Some(&kept)),
            FileJob::ImportAll => self.import_favorites(&path, None),
        }
    }

    /// Every favorites folder as the file Export writes, with the name it is saved under: what the
    /// API gives out.
    pub fn favorites_file(&mut self) -> (String, String) {
        // With whatever another copy of the app changed.
        self.reload_lists();
        let document = backup::Document::of(&self.browser.folders, &self.catalog);
        (document.filename(None), document.to_json())
    }

    /// The favorites folders as they are kept, with whatever another copy of the app changed: what
    /// the API lists for a received file to go into.
    pub fn favorite_folders(&mut self) -> &[FavoriteFolder] {
        self.reload_lists();
        &self.browser.folders
    }

    /// Writes the favorites folder kept as `folder`, or with `None` every folder, into the file
    /// at `path` (`.json` added when it has no extension), and says so.
    fn export_favorites(&mut self, path: &Path, folder: Option<&str>) {
        // With whatever another copy of the app changed.
        self.reload_lists();
        let path = if path.extension().is_none() {
            path.with_extension("json")
        } else {
            path.to_path_buf()
        };
        let folders = match folder {
            Some(kept) => match self.kept_folder(kept) {
                Some((_, folder)) => std::slice::from_ref(folder),
                None => return,
            },
            None => &self.browser.folders,
        };
        let document = backup::Document::of(folders, &self.catalog);
        match std::fs::write(&path, document.to_json()) {
            Ok(()) => self.notify(say_with(
                "favorites-exported",
                &[
                    ("folders", document.folders.len().into()),
                    ("songs", document.songs().into()),
                    ("file", short_path(&path).into()),
                ],
            )),
            Err(e) => {
                tracing::warn!(file = %path.display(), "cannot export the favorites: {e}");
                self.notify(say_with(
                    "favorites-cannot-export",
                    &[("error", e.to_string().into())],
                ));
            }
        }
    }

    /// Adds the favorites of the file at `path` to this device's, taking nothing away, and says
    /// what it added: every song of it into the folder kept as `into`, or with `None` its folders
    /// as they are in it.
    fn import_favorites(&mut self, path: &Path, into: Option<&str>) {
        let file = short_path(path);
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) => {
                tracing::warn!(file = %path.display(), "cannot read the favorites: {e}");
                return self.notify(say_with(
                    "favorites-cannot-read",
                    &[("file", file.into()), ("error", e.to_string().into())],
                ));
            }
        };
        // Listed as another copy of the app may have left them.
        self.reload_lists();
        let into = match into {
            Some(kept) => match self.kept_folder(kept) {
                Some((at, _)) => Some(at),
                // The folder went while the dialog was open.
                None => return,
            },
            None => None,
        };
        let (Ok(said) | Err(said)) = self.import_favorites_text(&text, &file, into);
        self.notify(said);
    }

    /// Adds the favorites of `text`, a favorites file called `file`, to this device's, taking
    /// nothing away: every song of it into folder `into` (by its place in the list), or with
    /// `None` its folders as they are in it. Returns what it said, or why nothing was added.
    pub fn import_favorites_text(
        &mut self,
        text: &str,
        file: &str,
        into: Option<usize>,
    ) -> Result<String, String> {
        let document = match backup::read(text) {
            Ok(document) => document,
            Err(backup::ReadError::NotOurs) => {
                return Err(say_with("favorites-not-ours", &[("file", file.into())]));
            }
            Err(backup::ReadError::Damaged) => {
                return Err(say_with("favorites-damaged", &[("file", file.into())]));
            }
        };
        // Counted against the folders as another copy of the app may have left them.
        self.reload_lists();
        if let Some(at) = into {
            let Some(folder) = self.browser.folders.get(at) else {
                return Err(say("favorites-no-folder"));
            };
            let (name, first) = (folder.shown_name(), folder.is_first());
            let document = document.into_folder(name.clone(), first);
            return Ok(self.add_to_folder(document, &name, "favorites-imported-nothing-into"));
        }
        let merged = backup::merge(&mut self.browser.folders, &document);
        if merged == backup::Merged::default() {
            return Ok(say("favorites-nothing-imported"));
        }
        self.edit_lists(&Edit::Import(document));
        // A folder showing may have gained songs.
        let filter = self.browser.filter;
        self.browser.set_filter(&self.catalog, filter);
        Ok(say_with(
            "favorites-imported",
            &[
                ("folders", merged.folders.into()),
                ("songs", merged.songs.into()),
            ],
        ))
    }

    /// Deletes the favorites folder whose list is open on the second ask within the list's
    /// confirming time; the first only asks for it. The last folder is never deleted.
    fn delete_folder(&mut self) {
        let Some(menu) = &mut self.favorites_menu else {
            return;
        };
        let Some(folder) = menu.folder_index() else {
            return;
        };
        if self.browser.folders.len() < 2 {
            return self.notify(say("favorites-last-folder"));
        }
        if !menu.delete_armed() {
            menu.ask_delete();
            return;
        }
        self.favorites_menu = None;
        let Some(gone) = self.browser.delete_folder(&self.catalog, folder) else {
            return;
        };
        self.edit_lists(&Edit::Delete {
            folder: gone.name.clone(),
        });
        self.notify(say_with(
            "favorites-deleted",
            &[("name", gone.shown_name().into())],
        ));
    }
}

/// The documents folder, when there is one.
fn documents() -> Option<PathBuf> {
    directories::UserDirs::new()
        .and_then(|dirs| dirs.document_dir().map(Path::to_path_buf))
        .filter(|dir| dir.is_dir())
}

/// The line the folders' list opens on for the song keyed `key`: the folder `shown` by the song
/// list's filter, else the first of `folders` the song is in, else the first.
fn first_favorites_line(shown: Option<usize>, folders: &[FavoriteFolder], key: &str) -> usize {
    shown.unwrap_or_else(|| {
        folders
            .iter()
            .position(|f| f.songs.iter().any(|k| k == key))
            .unwrap_or(0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_star_opens_the_list_on_the_folder_shown_else_on_one_the_song_is_in() {
        let folders = [folder("", &[]), folder("Bach", &[1]), folder("Mix", &[1])];
        assert_eq!(first_favorites_line(Some(2), &folders, &key(1)), 2);
        assert_eq!(first_favorites_line(Some(0), &folders, &key(1)), 0);
        assert_eq!(first_favorites_line(None, &folders, &key(1)), 1);
        assert_eq!(first_favorites_line(None, &folders, &key(2)), 0);
    }

    /// A packaged song's catalog key: `sha256:` and 64 hex digits, `n` repeated.
    fn key(n: u8) -> String {
        format!("sha256:{}", format!("{n:02x}").repeat(32))
    }

    fn folder(name: &str, songs: &[u8]) -> FavoriteFolder {
        FavoriteFolder {
            name: name.to_owned(),
            songs: songs.iter().map(|&n| key(n)).collect(),
        }
    }

    fn catalog(songs: &[u8]) -> Catalog {
        let mut catalog = Catalog::default();
        for (i, &n) in songs.iter().enumerate() {
            let mut song = pm_pkg::CatalogSong::new(0, i as u32 + 1, &format!("Song {n}"), None);
            song.key = key(n);
            catalog.songs.push(song);
        }
        catalog
    }

    /// What a code of a folder on the other device gives this one, read back off its link.
    fn scanned(name: &str, first: bool, songs: &[u8]) -> share::FolderCode {
        let keys: Vec<String> = songs.iter().map(|&n| key(n)).collect();
        let (link, _) = share::folder_link(name, first, &keys).unwrap();
        match share::read_link(&link) {
            Some(Ok(share::Shared::Folder(folder))) => folder,
            other => panic!("{other:?}"),
        }
    }

    /// Receives `code` into `folders` as the app does: the songs `here` has, merged into the
    /// folder on line `line` of the list asking which, or the one it comes on. Gives the songs
    /// added, those missing here, and the folder they went to.
    fn receive_on(
        folders: &mut Vec<FavoriteFolder>,
        code: &share::FolderCode,
        here: &Catalog,
        line: Option<usize>,
    ) -> (usize, usize, String) {
        let (songs, missing) = share::find_songs(code, here);
        let menu =
            favorites_menu::Menu::receiving(code.name.clone(), code.first, songs, missing, folders);
        let line = line.unwrap_or(menu.selected);
        let Some(favorites_menu::Line::ReceiveInto(target)) = menu.line(line, folders.len()) else {
            panic!("line {line} receives nowhere");
        };
        let favorites_menu::Of::Receive(receive) = menu.of else {
            panic!("no folder received");
        };
        let (name, first) = received_into(folders, &receive.name, target).unwrap();
        let document = received_document(name.clone(), first, receive.songs);
        let merged = backup::merge(folders, &document);
        (merged.songs, missing, name)
    }

    /// [`receive_on`] the line the list comes on.
    fn receive(
        folders: &mut Vec<FavoriteFolder>,
        code: &share::FolderCode,
        here: &Catalog,
    ) -> (usize, usize, String) {
        receive_on(folders, code, here, None)
    }

    #[test]
    fn a_received_folder_goes_into_the_folder_chosen() {
        let here = catalog(&[1, 2, 3]);
        let mut folders = vec![folder("", &[1]), folder("Bach", &[]), folder("Mix", &[])];
        let code = scanned("Chopin", false, &[2, 3]);
        let menu = favorites_menu::Menu::receiving(
            code.name.clone(),
            code.first,
            vec![key(2), key(3)],
            0,
            &folders,
        );
        assert_eq!(menu.selected, 0, "on the new folder of its name");
        let list = menu.view(&folders);
        assert_eq!(list.items.len(), 4);
        assert!(list.items[0].contains("Chopin"));
        assert_eq!(list.items[3], "Mix");
        // Line 3 is "Mix": the new folder's line comes first.
        let (added, _, into) = receive_on(&mut folders, &code, &here, Some(3));
        assert_eq!((added, into.as_str()), (2, "Mix"));
        assert_eq!(folders.len(), 3, "no Chopin made");
        assert_eq!(folders[2], folder("Mix", &[2, 3]));
    }

    #[test]
    fn a_folder_of_its_name_comes_chosen_and_no_new_one_is_offered() {
        let folders = vec![folder("", &[1]), folder("Bach", &[])];
        let menu = favorites_menu::Menu::receiving("bach".into(), false, vec![key(1)], 0, &folders);
        assert_eq!(menu.selected, 1);
        assert_eq!(menu.view(&folders).items, ["Favorites", "Bach"]);
        let first = favorites_menu::Menu::receiving("Favoritos".into(), true, vec![], 0, &folders);
        assert_eq!(
            first.selected, 0,
            "the first folder, whatever its name there"
        );
    }

    #[test]
    fn a_received_folder_adds_to_the_folder_of_its_name_and_takes_nothing_away() {
        let here = catalog(&[1, 2, 3, 4]);
        let mut folders = vec![folder("", &[1]), folder("Bach", &[2, 9])];
        // The other device's "bach" has 2 (here already), 3 (not yet) and 5 (no such song here).
        let code = scanned("bach", false, &[2, 3, 5]);
        let (added, missing, into) = receive(&mut folders, &code, &here);
        assert_eq!((added, missing, into.as_str()), (1, 1, "Bach"));
        assert_eq!(
            folders[1],
            folder("Bach", &[2, 9, 3]),
            "9 stays, though the code lacks it"
        );
        assert_eq!(folders[0], folder("", &[1]));
    }

    #[test]
    fn the_first_folder_goes_into_the_first_folder_and_a_new_name_makes_a_folder() {
        let here = catalog(&[1, 2, 3]);
        let mut folders = vec![folder("", &[1])];
        let code = scanned("Favoritos", true, &[2]);
        assert_eq!(receive(&mut folders, &code, &here).0, 1);
        assert_eq!(folders, [folder("", &[1, 2])]);
        let code = scanned("Chopin", false, &[3]);
        let (added, _, into) = receive(&mut folders, &code, &here);
        assert_eq!((added, into.as_str()), (1, "Chopin"));
        assert_eq!(folders[1], folder("Chopin", &[3]));
    }

    #[test]
    fn a_folder_received_twice_adds_nothing_the_second_time() {
        let here = catalog(&[1, 2]);
        let mut folders = vec![folder("", &[])];
        let code = scanned("Mix", false, &[1, 2]);
        assert_eq!(receive(&mut folders, &code, &here).0, 2);
        assert_eq!(receive(&mut folders, &code, &here).0, 0);
        assert_eq!(folders[1], folder("Mix", &[1, 2]));
    }
}
