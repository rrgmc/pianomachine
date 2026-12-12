//! PianoMachine Pocket: a second, simpler app for picking a song and playing along, on phones and
//! on the desktops.
//!
//! ```text
//! pianomachine-pocket [--packages DIR]... [--song-folder DIR] [--soundfont BANK.sf2 | --no-download]
//!                     [--locale TAG] [--window WxH] [--touch on|off] [--phone portrait|landscape]
//!                     [--safe-area L,T,R,B] [--play] [SONG]
//! pianomachine-pocket --screenshot OUT.png|OUT.bmp [--search TEXT] [--song-language TAG]
//!                     [--song-language-list] [--song-folder-list] [--language-list] [--table] ...
//! pianomachine-pocket --screenshot OUT.png|OUT.bmp [--at SECONDS] [--menu] [--lookahead SECONDS]
//!                     [--screen all|stage] [--lane L:N,N] [--mute N,N] [--lyrics on|off]
//!                     [--panel lanes|view|speed|transpose|metronome|sound] [--held KEYS]
//!                     [--held-drums KEYS] SONG ...
//! ```
//!
//! **It opens on the song list, the full app's own** ([`pm_machine_core::song_list`]): the search,
//! the filters, the language chip, Open file and Folder, Recent and Favorites, laid out for the
//! window's width, one column of songs on a phone in portrait. A song chosen opens in All
//! parts ([`all`]): the whole song in one lane, heard, with the bar and a strip of lyrics under it and
//! the folding menu ([`menu`]) at the left.
//!
//! **Its screens are a [`Screen`] each**, the song list first: the loop hands each event to the
//! screen showing, and draws it. The Stage ([`lanes`]) is the third: up to three lettered lanes,
//! A to C, the full app's, standing in a shape, remembered for each song on the device
//! ([`remembered`]). Over All parts and the Stage, one at a time, lie the Lanes dialog (the full
//! app's Lanes panel as a sheet, `pm_display::LanesLayout::sheet`) and the menu's panels
//! (`pm_display::Sheet`): the full app's Practice and Settings rows, sized for a phone.
//!
//! **The keys are the full app's where it has them**: Space, Home, Left and Right, `-` and `=`
//! (the speed), Up and Down (the transpose), A, B and Backspace (the loop), M and Shift+M (the
//! metronome and the count-in), `[` and `]` (the click), L (the lyrics' strip), a part's number
//! (on its lane or off it) and with Shift its Mute, Ctrl its Solo, Alt the next lane, Alt+Shift a
//! new lane, and with MIDI O, I, T and Shift+O, Shift+I. Pocket's own: Tab the menu, E between
//! All parts and the Stage, P (or C) the Lanes dialog, Esc back.
//!
//! **The bank is chosen as the full app chooses it** ([`pm_machine_core::bank::start`]): from
//! `--soundfont`, else from `PM_SOUNDFONT`, else the file chosen in Settings. With neither, Pocket
//! plays the recommended Colombo GM GS2 from the data folder's `soundfonts` folder; until it is
//! there, the bundled GeneralUser GS plays while Colombo downloads, and Pocket changes to it when
//! it has, mid-song too (`--no-download` turns that off). When a bank set does not load, the
//! bundled one plays, with a notice saying why.
//!
//! **The safe area is kept clear** on All parts: the window's own, or the one `--safe-area` or `--phone`
//! fakes ([`pm_machine_core::form`]).
//!
//! **Its settings are its own** (`pocket-settings.json`, beside the full app's `settings.json`):
//! the window, the language, and the player's switches as the full app keeps them (the metronome,
//! the count-in and its click, the lyrics, the MIDI level, the notes' timing, the bank). Recent
//! and the favorites folders are the full app's too, shared through `song-lists.json` beside both
//! ([`pm_machine_core::song_lists`]), and so is the data folder, with the packages and the banks.
//!
//! `--window WxH`, `--touch on|off` and `--phone portrait|landscape` open the window at a size and
//! with the touch sizes for the run ([`pm_machine_core::form`]), a screenshot's too: `--phone
//! portrait` is an iPhone 15's screen.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use pm_display::icon::Program;
use pm_display::ui::{Align, Layer, Scale, Size, theme};
use pm_display::{
    BrowserHit, BrowserLayout, ChoiceHit, ChoiceList, ControlHit, Controls, LyricChords,
    LyricsPosition, PanelSection, PanelState, RollChords, Sheet, SideHit, SidePanelLayout, Text,
};
use pm_machine_core::audiofocus;
use pm_machine_core::bank::Banks;
use pm_machine_core::browser::Grid;
use pm_machine_core::form::Form;
use pm_machine_core::language::LanguageList;
use pm_machine_core::practice::Practice;
use pm_machine_core::settings::{self, Settings, WindowRect};
use pm_machine_core::song_list::{self, ON_SCREEN_KEYBOARD, SongList, Told};
use pm_machine_core::song_lists::SongLists;
use pm_machine_core::window::{WINDOW_IS_FIXED, plain_window_rect};
use pm_machine_core::words::{self, say, say_with};
use pm_machine_core::{install_logging, opened, pacing, song_language, touch};

pub mod all;
pub mod lanes;
pub use pm_display::menu;
pub mod player;
mod register;
// The phones' entry point is `phone.rs`, which only Android and iOS compile.
#[cfg(any(target_os = "android", target_os = "ios"))]
mod phone;
#[cfg(any(target_os = "android", target_os = "ios"))]
pub use phone::run_on_phone;
pub use pm_machine_core::pocket_lanes as remembered;

use all::{All, Look, LyricsStrip};
use lanes::{MAX_LANES, Stage};
use menu::{Item, MenuHit, MenuView};
use player::{Heard, Player};
use pm_display::{
    ChordsFrom, FrameHit, LaneLine, LaneShows, LanesHit, LanesLayout, LanesList, LanesSheet,
    LanesView, Lead, Letter, ListItem, ListPopup, NewLaneOf, PutOn, Transport,
};
use pm_machine_core::lanes::{Lane, Lanes, NewLaneRefused};
use pm_machine_core::prepared::Prepared;
use sdl3::event::{Event, WindowEvent};
use sdl3::keyboard::{Keycode, Mod, Scancode};
use sdl3::mouse::MouseButton;
use sdl3::render::{FRect, WindowCanvas};

/// Pocket's settings file, beside the full app's `settings.json`.
pub const SETTINGS_FILE: &str = "pocket-settings.json";

/// The product's name, at the top left of the song list: not translated.
const PRODUCT: &str = "PianoMachine Pocket";

/// What the title bar says: the name and the version it was built from.
const WINDOW_TITLE: &str = concat!("PianoMachine Pocket ", env!("CARGO_PKG_VERSION"));

/// The text size, in points; multiplied by the display's scale.
const TEXT_PT: f32 = 20.0;

/// How long a notice stays on the screen.
const NOTICE_FOR: Duration = Duration::from_millis(2_500);

/// How far a seek dragged along the bar moves before the song follows it, in microseconds.
const DRAG_SEEK_US: u64 = 50_000;

/// How far the arrow keys move the song, in microseconds.
const SEEK_STEP_US: u64 = 5_000_000;

/// How far a panel moves for a line of a finger's drag or a step of the wheel, in points.
const PANEL_LINE_PT: f32 = 24.0;

const USAGE: &str = "usage: pianomachine-pocket [--packages DIR]... [--song-folder DIR] \
                     [--soundfont BANK.sf2 | --no-download] [--locale TAG] [--play] [SONG]\n       \
                     pianomachine-pocket --screenshot OUT.png|OUT.bmp [--packages DIR]... [--search TEXT] \
                     [--song-language TAG] [--song-language-list] [--song-folder-list] [--language-list] [--table]\n       \
                     pianomachine-pocket --screenshot OUT.png|OUT.bmp [--at SECONDS] [--menu] [--lookahead SECONDS] \
                     [--screen all|stage] [--lane L:N,N] [--mute N,N] [--lyrics on|off] \
                     [--panel lanes|view|speed|transpose|metronome|sound|language|updates] [--held KEYS] [--held-drums KEYS] SONG
       \
                     practice aids, for a run or a screenshot: [--speed PERCENT] [--transpose N] [--loop A,B] \
                     [--metronome] [--no-count-in] [--click-volume PERCENT]\n       \
                     MIDI, built with it: [--midi-out NAME] [--midi-in NAME] [--midi-thru]\n       \
                     pianomachine-pocket --register | --unregister   (its menu entry, on Linux)\n       \
                     window, for a run or a screenshot: ";

/// A panel open over All parts or the Stage: the Lanes dialog, or one of the menu's panels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Panel {
    /// The Lanes dialog: the parts in their lanes, each lane's settings, and their shape.
    Lanes,
    /// A panel of the menu's.
    Sheet(Sheet),
}

impl Panel {
    /// The panel `--panel` names.
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "lanes" => Self::Lanes,
            "view" => Self::Sheet(Sheet::View),
            "speed" => Self::Sheet(Sheet::SpeedLoop),
            "transpose" => Self::Sheet(Sheet::Transpose),
            "metronome" => Self::Sheet(Sheet::Metronome),
            "sound" => Self::Sheet(Sheet::Sound),
            "language" => Self::Sheet(Sheet::Language),
            "updates" => Self::Sheet(Sheet::Updates),
            _ => return None,
        })
    }

    /// Its item in the menu.
    fn item(self) -> Item {
        match self {
            Self::Lanes => Item::Lanes,
            Self::Sheet(sheet) => Item::Sheet(sheet),
        }
    }
}

/// The command line.
#[derive(Debug, Default)]
struct Args {
    /// Package folders from `--packages`, before `PM_PACKAGES` and the data folder's.
    packages: Vec<PathBuf>,
    /// The folder of loose MIDI and KAR files from `--song-folder`, for this run.
    song_folder: Option<PathBuf>,
    /// The language spoken for this run (`--locale`).
    locale: Option<String>,
    /// The bank for this run (`--soundfont`, else `PM_SOUNDFONT`).
    soundfont: Option<PathBuf>,
    /// Whether, with no bank set, Colombo may be downloaded (not with `--no-download`).
    download: bool,
    /// A song to open in All at the start, a package's first or a loose file.
    song: Option<PathBuf>,
    /// Where in the song a screenshot draws it, in seconds (`--at`).
    at: f64,
    /// Whether a screenshot shows the menu unfolded.
    menu: bool,
    /// Whether the song given plays at once (`--play`).
    play: bool,
    /// How far ahead a screenshot's lane shows, in seconds, in place of what its height asks
    /// (`--lookahead`): to compare.
    lookahead: Option<f64>,
    /// The screen the song given opens on (`--screen`): All parts unless the Stage.
    stage: bool,
    /// Parts put on a lane (`--lane L:N,N`, the lane a letter from A to C), as (part from 0,
    /// lane).
    lane: Vec<(usize, Letter)>,
    /// Parts muted (`--mute N,N`), from 0: each part's own Mute.
    mute: Vec<usize>,
    /// Whether the lanes show the lyrics' strip, for this run (`--lyrics on|off`).
    lyrics: Option<bool>,
    /// The panel a screenshot shows open (`--panel`).
    panel: Option<Panel>,
    /// The practice aids given (`--speed`, `--transpose`, `--loop`, `--metronome`,
    /// `--no-count-in`, `--click-volume`), over the settings'.
    practice: Practice,
    /// Which practice aids were given, so the settings keep the rest.
    practice_given: bool,
    /// Keys a screenshot draws as held, one bit per key: `--held`, and on the drum channel
    /// `--held-drums`.
    held: (u128, u128),
    /// MIDI out and in chosen at the start (`--midi-out`, `--midi-in`, `--midi-thru`).
    #[cfg(feature = "midi")]
    midi: pm_machine_core::midi::Choices,
    /// The window's size and touch sizes, when chosen for this run.
    form: Form,
    /// Where `--screenshot` writes the frame it draws.
    screenshot: Option<PathBuf>,
    /// The search a screenshot shows.
    search: String,
    /// The songs' language a screenshot shows (`--song-language`).
    song_language: Option<String>,
    /// Whether a screenshot shows the list of the songs' languages open.
    song_language_list: bool,
    /// Whether a screenshot shows the folders list open.
    song_folder_list: bool,
    /// Whether a screenshot shows the list of the languages spoken open.
    language_list: bool,
    /// Whether a screenshot shows the songs as a table.
    table: bool,
}

/// Reads the command line `arguments`, the practice aids starting from `settings`' switches.
fn parse_args(
    settings: &Settings,
    arguments: impl IntoIterator<Item = std::ffi::OsString>,
) -> Result<Args> {
    let mut args = Args {
        practice: Practice {
            metronome: settings.practice.metronome,
            count_in: settings.practice.count_in,
            click_volume: settings.practice.click_volume,
            ..Practice::default()
        },
        download: true,
        ..Args::default()
    };
    #[cfg(feature = "midi")]
    {
        args.midi.level = pm_midi::Level::new(settings.midi.level);
    }
    let mut it = arguments.into_iter();
    while let Some(arg) = it.next() {
        let Some(option) = arg.to_str() else {
            bail!("an argument is not text: {}", arg.to_string_lossy());
        };
        if args.form.option(option, || it.next())? {
            continue;
        }
        if args.practice.option(option, || it.next())? {
            args.practice_given = true;
            continue;
        }
        let mut value = |what: &str| -> Result<String> {
            it.next()
                .and_then(|v| v.into_string().ok())
                .with_context(|| format!("{option} needs {what}"))
        };
        match option {
            "--packages" => args.packages.push(value("a folder")?.into()),
            "--song-folder" => args.song_folder = Some(value("a folder")?.into()),
            "--locale" => args.locale = Some(value("a language, such as pt-BR")?),
            "--soundfont" => args.soundfont = Some(value("a SoundFont file")?.into()),
            "--no-download" => args.download = false,
            "--at" => {
                args.at = value("a time in seconds")?
                    .parse()
                    .ok()
                    .filter(|at: &f64| at.is_finite() && *at >= 0.0)
                    .context("--at needs a time in seconds")?;
            }
            "--menu" => args.menu = true,
            "--play" => args.play = true,
            "--lookahead" => {
                args.lookahead = Some(
                    value("a time in seconds")?
                        .parse()
                        .ok()
                        .filter(|s: &f64| (0.1..=10.0).contains(s))
                        .context("--lookahead needs seconds, from 0.1 to 10")?,
                );
            }
            "--screen" => {
                args.stage = match value("all or stage")?.as_str() {
                    "all" => false,
                    "stage" => true,
                    _ => bail!("--screen needs all or stage"),
                };
            }
            "--lane" => {
                let given = it.next();
                args.lane
                    .extend(pm_machine_core::args::lane_parts(given, MAX_LANES)?);
            }
            "--mute" => {
                let given = it.next();
                args.mute = pm_machine_core::args::part_numbers("--mute", given)?;
            }
            "--lyrics" => {
                args.lyrics = Some(match value("on or off")?.as_str() {
                    "on" => true,
                    "off" => false,
                    _ => bail!("--lyrics needs on or off"),
                });
            }
            "--panel" => {
                let name = value("lanes, view, speed, transpose, metronome, sound or language")?;
                args.panel = Some(Panel::named(&name).with_context(|| {
                    format!(
                        "--panel: {name} is not lanes, view, speed, transpose, metronome, sound or language"
                    )
                })?);
            }
            "--held" => {
                let given = it.next();
                args.held.0 = pm_machine_core::args::held_keys("--held", given)?;
            }
            "--held-drums" => {
                let given = it.next();
                args.held.1 = pm_machine_core::args::held_keys("--held-drums", given)?;
            }
            #[cfg(feature = "midi")]
            "--midi-out" => args.midi.output = Some(value("a port name, or part of one")?),
            #[cfg(feature = "midi")]
            "--midi-in" => args.midi.input = Some(value("a port name, or part of one")?),
            #[cfg(feature = "midi")]
            "--midi-thru" => args.midi.thru = true,
            "--screenshot" => args.screenshot = Some(value("a file")?.into()),
            "--search" => args.search = value("the text to search")?,
            "--song-language" => args.song_language = Some(value("a language, such as pt")?),
            "--song-language-list" => args.song_language_list = true,
            "--song-folder-list" => args.song_folder_list = true,
            "--language-list" => args.language_list = true,
            "--table" => args.table = true,
            // Done at once, like --help: nothing else on the line matters, and no window opens.
            "--register" => {
                register::register()?;
                std::process::exit(0);
            }
            "--unregister" => {
                register::unregister()?;
                std::process::exit(0);
            }
            "-h" | "--help" => {
                println!("{USAGE}{}", pm_machine_core::form::USAGE);
                std::process::exit(0);
            }
            _ if option.starts_with('-') => bail!("unknown option {option}"),
            _ => args.song = Some(option.into()),
        }
    }
    if args.soundfont.is_none() {
        args.soundfont = std::env::var_os("PM_SOUNDFONT")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from);
    }
    Ok(args)
}

/// The screen showing. Each has its own events and its own picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Screen {
    /// The song list, where Pocket opens.
    Songs,
    /// The song chosen, every pitched part in one lane.
    All,
    /// The Stage: the song chosen, in up to three lanes of the parts the player put there.
    Stage,
}

impl Screen {
    /// Its item in the menu.
    fn item(self) -> Item {
        match self {
            Self::Songs => Item::Songs,
            Self::All => Item::All,
            Self::Stage => Item::Stage,
        }
    }

    /// Whether it shows the song.
    fn of_song(self) -> bool {
        self != Self::Songs
    }
}

/// Pocket's state.
struct Pocket {
    /// The screen showing.
    screen: Screen,
    /// The song chosen last, which All shows.
    all: Option<All>,
    /// Its lanes, on the Stage.
    stage: Option<Stage>,
    /// Where each song's lanes are kept; `None` when this run keeps none.
    lanes_folder: Option<PathBuf>,
    /// The list open over the Lanes dialog, if one is.
    lanes_list: Option<LanesList>,
    /// Whether the list of shapes hangs from the Lanes dialog's *Shape* button.
    shapes_open: bool,
    /// How far the list open over the Lanes dialog is scrolled, in pixels.
    list_scroll: f32,
    /// The lanes folded in the Lanes dialog, their parts hidden; the rest show their parts.
    lanes_folded: Vec<Letter>,
    /// The song's sound.
    player: Player,
    /// The bank playing, and the changes to it under way.
    banks: Banks,
    /// Whether the menu is unfolded.
    menu_open: bool,
    /// The panel open over the song, if one is.
    panel: Option<Panel>,
    /// How far the open panel's rows are scrolled down, in pixels.
    panel_scroll: f32,
    /// The list of MIDI ports open over the panel, if it is.
    #[cfg(feature = "midi")]
    port_list: Option<pm_machine_core::midi::PortList>,
    /// The keys a screenshot draws as held.
    screenshot_held: (u128, u128),
    /// Where the seek bar being dragged last moved the song to, while it is dragged.
    dragging: Option<u64>,
    /// The safe area faked for this run, in points; `None` reads the window's.
    faked_safe_area: Option<pm_machine_core::form::Insets>,
    /// How far ahead a lane shows in place of what its height asks, for a screenshot's comparison.
    lookahead_us: Option<u64>,
    /// The window's safe area as last read, in pixels.
    safe_area: pm_machine_core::form::Insets,
    /// The song list.
    songs: SongList,
    /// What the person chose, written when they change it.
    settings: Settings,
    /// Whether the lanes show the lyrics' strip: the setting, or this run's `--lyrics`.
    lyrics_strip: bool,
    /// The font.
    text: Text,
    /// Points to pixels, and whether the screen is touched.
    scale: Scale,
    /// Problems to show on the song list: the folders, the font.
    problems: Vec<String>,
    /// Why the last song did not open, until one does.
    song_problem: Option<String>,
    /// A short notice and when it was given, shown for [`NOTICE_FOR`].
    notice: Option<(String, Instant)>,
    /// The list of languages spoken open (Ctrl+L), if it is.
    language_list: Option<LanguageList>,
    /// Where the mouse is, in pixels; nowhere once it leaves the window, or once a finger lifts
    /// (see [`touch::Hover`]).
    pointer: touch::Hover,
    /// A finger down over the song list or a panel, until it is lifted: see [`touch`].
    touch: Option<touch::Press>,
    /// What a finger flung keeps scrolling, until it stops.
    fling: Option<touch::Fling>,
    /// The window's size in pixels as last seen.
    size: (f32, f32),
    /// Looks for a newer release, which the song list then offers.
    updates: pm_machine_core::updates::Checker,
}

impl Pocket {
    /// Does what the song list told since it was last asked.
    fn heed(&mut self) {
        for told in self.songs.take_told() {
            match told {
                Told::Notice(text) => self.notify(text),
                Told::Problem(why) => self.song_problem = Some(why),
                Told::Fine => self.song_problem = None,
                Told::Problems(problems) => self.problems.extend(problems),
                Told::Browse => {
                    self.screen = Screen::Songs;
                    self.songs.reload_lists();
                }
                Told::Back if self.all.is_some() => self.go(Screen::All),
                Told::Back => {}
                Told::Open => self.open_selected(),
                Told::Load(path) => self.load(&path),
                // Pocket opens no camera: its folders' lists offer none.
                Told::Scan(_) => {}
            }
        }
    }

    /// Shows `text` briefly.
    fn notify(&mut self, text: String) {
        self.notice = Some((text, Instant::now()));
    }

    /// Writes the settings, once `change` is made to them.
    fn remember(&mut self, change: impl FnOnce(&mut Settings)) {
        change(&mut self.settings);
        self.settings.save();
    }

    /// Opens the song selected in the list in All, and puts it first in Recent.
    fn open_selected(&mut self) {
        let Some(index) = self.songs.browser.selected_song() else {
            return;
        };
        let song = &self.songs.catalog.songs[index];
        let (title, artist) = (song.title.clone(), song.artist.clone());
        match Prepared::read_listed(&self.songs.catalog, index) {
            Ok(prepared) => {
                self.songs.opened(index);
                self.show(All::new(prepared, title, artist));
            }
            Err(why) => self.song_problem = Some(why),
        }
    }

    /// Opens a loose MIDI or KAR file in All.
    fn load(&mut self, path: &Path) {
        match Prepared::read_file(path) {
            Ok((prepared, title)) => self.show(All::new(prepared, title, None)),
            Err(why) => self.song_problem = Some(why),
        }
    }

    /// Shows `all`, with its lanes as they were kept, and hands its song to the player, paused at
    /// the start.
    fn show(&mut self, all: All) {
        tracing::info!(
            title = all.title,
            notes = all.song.notes.len(),
            parts = all.parts.parts.len(),
            seconds = all.song.duration_us / 1_000_000,
            "song loaded"
        );
        let kept = match (&self.lanes_folder, &all.hash) {
            (Some(folder), Some(hash)) => remembered::load(folder, hash, &all.parts, MAX_LANES),
            _ => None,
        };
        let lanes = match kept {
            Some(kept) => {
                tracing::info!(
                    lanes = kept.lanes.count(),
                    "the song's lanes as they were kept"
                );
                (kept.lanes, kept.muted, kept.solo)
            }
            None => Stage::fresh(all.parts.parts.len()),
        };
        self.stage = Some(Stage::new(
            Arc::clone(&all.song),
            Arc::clone(&all.parts),
            lanes,
        ));
        self.lanes_list = None;
        self.shapes_open = false;
        self.lanes_folded.clear();
        self.player
            .load(Arc::clone(&all.song), Arc::clone(&all.parts));
        self.all = Some(all);
        self.sync_layout();
        self.song_problem = None;
        self.songs.added = None;
        self.menu_open = false;
        self.panel = None;
        self.dragging = None;
        self.go(Screen::All);
    }

    /// Opens the song given on the command line in All: a package's first song, or a loose file.
    fn open_given(&mut self, path: &Path) -> Result<()> {
        if opened::is_package(path) {
            let (prepared, title, artist) =
                Prepared::first_of_package(path, pm_pkg::Grouping::Curated)
                    .with_context(|| format!("reading {}", path.display()))?;
            self.show(All::new(prepared, title, artist));
        } else {
            let (prepared, title) = Prepared::read_file(path).map_err(anyhow::Error::msg)?;
            self.show(All::new(prepared, title, None));
        }
        Ok(())
    }

    /// Shows `screen`, and hears what it hears: the whole song on All, the lanes' mutes and the
    /// count-in on the lanes.
    fn go(&mut self, screen: Screen) {
        self.screen = screen;
        match screen {
            Screen::Stage => {
                if let Some(stage) = &self.stage {
                    self.player.hear(stage.heard());
                }
            }
            Screen::All => self.player.hear(Heard::Whole),
            Screen::Songs => {}
        }
    }

    /// Back to the song list, the song paused where it was.
    fn back_to_songs(&mut self) {
        self.player.pause();
        self.menu_open = false;
        self.panel = None;
        self.dragging = None;
        self.screen = Screen::Songs;
        self.songs.reload_lists();
    }

    /// Opens a file handed to Pocket from outside: a package is added to the list, anything else
    /// opened as a loose song.
    fn open(&mut self, path: &Path) {
        if let Some(why) = opened::refusal(path) {
            self.song_problem = Some(why);
        } else if opened::is_package(path) {
            self.songs.add_package(path, &self.settings);
            self.heed();
        } else {
            self.load(path);
        }
    }

    /// Whether typing is wanted now: always on a computer; on a device only while the search was
    /// tapped or a folder is named, as the on-screen keyboard covers half the screen.
    fn wants_text(&self) -> bool {
        !ON_SCREEN_KEYBOARD
            || self.songs.naming_folder()
            || (self.screen == Screen::Songs
                && self.songs.search_typing
                && self.language_list.is_none()
                && !self.songs.list_open())
    }

    /// Whether a list is open over the screen.
    fn list_open(&self) -> bool {
        self.language_list.is_some() || self.songs.list_open()
    }

    /// The list open to pick from, as the screen draws it: the languages spoken over the song
    /// list's own.
    fn choices(&self) -> Option<ChoiceList> {
        match &self.language_list {
            Some(list) => Some(list.view()),
            None => self.songs.choices(),
        }
    }

    /// The song list's layout in its room ([`Pocket::songs_rect`]), from the room's top left.
    fn layout(&self) -> BrowserLayout {
        let room = self.songs_rect();
        self.songs.layout(
            &self.text,
            (room.w, room.h),
            self.scale,
            self.settings.display.song_table,
            self.all.is_some(),
        )
    }

    /// The window less its safe area, in pixels.
    fn safe_rect(&self) -> FRect {
        self.safe_area.inside(self.size)
    }

    /// The song list's room: the safe area, in whole pixels, as SDL's viewport takes it. On a
    /// phone that keeps the list clear of the Dynamic Island or the notch and of the home
    /// indicator, as All is; on a computer it is the whole window.
    fn songs_rect(&self) -> FRect {
        self.safe_area.room(self.size)
    }

    /// A right-click, or a long press, at `at` in the window's pixels: on the song list, a
    /// favorites folder's chip opens the folder's list; on the Lanes dialog, a part's lane chip
    /// puts the part alone on a new lane, as the full app's does. Whether it acted.
    fn right_press(&mut self, at: (f32, f32)) -> bool {
        if self.screen.of_song() {
            return self.lanes_right_press(at);
        }
        if self.list_open() {
            return false;
        }
        let layout = self.layout();
        let acted = self.songs.right_click(&layout, self.in_songs(at));
        self.heed();
        acted
    }

    /// A point in the window, in pixels, as the song list's layout reads it: from its room's top
    /// left.
    fn in_songs(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let room = self.songs_rect();
        (x - room.x, y - room.y)
    }

    /// The search field in window points, for a window `points_w` points wide: what the on-screen
    /// keyboard leaves in view.
    fn search_area(&self, points_w: u32) -> sdl3::rect::Rect {
        let px = self.size.0 / points_w.max(1) as f32;
        let room = self.songs_rect();
        let search = self.layout().search();
        sdl3::rect::Rect::new(
            ((room.x + search.x) / px) as i32,
            ((room.y + search.y) / px) as i32,
            (search.w / px).max(1.0) as u32,
            (search.h / px).max(1.0) as u32,
        )
    }

    /// Where a panel lies: the safe area above the bar, which stays clear to play and to reach
    /// the menu.
    fn panel_area(&self) -> FRect {
        let safe = self.safe_rect();
        match self.song_layout(Transport::default()) {
            Some(layout) => FRect::new(
                safe.x,
                safe.y,
                safe.w,
                (layout.bar_back.y - safe.y).max(1.0),
            ),
            None => safe,
        }
    }

    /// The song's screen laid out in the window as it is now, at `transport`; `None` with no
    /// song.
    fn song_layout(&self, transport: Transport) -> Option<all::Layout> {
        let all = self.all.as_ref()?;
        let insets = self.safe_area;
        let form = (self.size, self.scale);
        let d = &self.settings.display;
        let lyrics = (self.lyrics_strip && all.has_lyrics()).then(|| LyricsStrip {
            chords: d.chords,
            two_lines: d.lyrics_two_lines,
            position: d.lyrics_position(),
        });
        let seek_timeline = d.seek_timeline.then(|| {
            let bins = pm_display::SongFrame::seek_timeline_bins(self.size.0, self.scale);
            match self.screen {
                Screen::Stage => self
                    .stage
                    .as_ref()
                    .map_or_else(|| all.timeline(bins), |stage| stage.timeline(bins)),
                _ => all.timeline(bins),
            }
        });
        Some(all::lay_out(
            &self.text,
            form,
            insets,
            transport,
            lyrics,
            seek_timeline.as_deref(),
        ))
    }

    /// Where the song is, as the bar shows it.
    fn transport(&mut self) -> Transport {
        let (now_us, playing) = self.player.position(Instant::now());
        Transport {
            playing,
            now_us,
            duration_us: self.all.as_ref().map_or(0, |a| a.song.duration_us),
            loop_a: self.player.practice.loop_a,
            loop_b: self.player.practice.loop_b,
            speed: self.player.practice.speed,
        }
    }

    /// How a song's lane looks now: the transpose, the keys held, the loop.
    fn look(&self) -> Look {
        let held = self.player.held();
        Look {
            transpose: self.player.practice.transpose,
            held: (
                held.0 | self.screenshot_held.0,
                held.1 | self.screenshot_held.1,
            ),
            loop_marks: [self.player.practice.loop_a, self.player.practice.loop_b],
        }
    }

    /// The menu laid out over `layout`.
    fn menu_layer(&self, layout: &all::Layout) -> Option<Layer<MenuHit>> {
        let all = self.all.as_ref()?;
        let insets = self.safe_area;
        let view = MenuView {
            open: self.menu_open,
            current: [Some(self.screen.item()), self.panel.map(Panel::item)],
            title: &all.title,
            artist: all.artist.as_deref(),
            button: layout.menu_button,
            window: self.size,
            safe: (insets.left, insets.top, insets.bottom),
            scale: self.scale,
            locale: words::locale(),
        };
        Some(menu::lay_out(&self.text, &view))
    }

    /// A menu item chosen.
    fn menu_item(&mut self, item: Item) {
        self.menu_open = false;
        match item {
            Item::Songs => self.back_to_songs(),
            Item::All => self.go(Screen::All),
            Item::Stage => self.go(Screen::Stage),
            // The Lanes dialog sets the lanes, so it opens where the lanes are seen.
            Item::Lanes => {
                self.go(Screen::Stage);
                self.open_panel(Panel::Lanes);
            }
            Item::Sheet(sheet) => self.open_panel(Panel::Sheet(sheet)),
        }
    }

    /// Opens `panel`, or closes it when it is open.
    fn open_panel(&mut self, panel: Panel) {
        self.panel = (self.panel != Some(panel)).then_some(panel);
        self.panel_scroll = 0.0;
        self.close_lists();
        #[cfg(feature = "midi")]
        {
            self.port_list = None;
        }
    }

    // -- The panels ------------------------------------------------------------------------------

    /// What the panels show.
    fn panel_state(&self) -> PanelState {
        let practice = &self.player.practice;
        #[cfg(feature = "midi")]
        let midi = Some(
            self.player
                .midi
                .as_ref()
                .map(pm_machine_core::midi::MidiState::panel_settings)
                .unwrap_or_default(),
        );
        #[cfg(not(feature = "midi"))]
        let midi = None;
        let d = &self.settings.display;
        PanelState {
            controls: Controls {
                speed: practice.speed,
                transpose: practice.transpose,
                loop_a: practice.loop_a,
                loop_b: practice.loop_b,
                metronome: practice.metronome,
                count_in: practice.count_in,
                lyrics: self.lyrics_strip,
                // Pocket draws the chart's chords over its lyrics, or none.
                chords: if d.chords {
                    LyricChords::Chart
                } else {
                    LyricChords::Off
                },
                names: d.note_names,
                repeats: d.repeated_names,
                auto_fit: d.auto_fit,
                scheme: d.scheme(),
                soft_colors: d.soft_colors,
                note_strength: d.note_strength,
                dim_sounding: d.dim_sounding,
                chord_note_colors: d.chord_note_colors,
                staff_note_colors: d.staff_note_colors,
                neck_names: d.neck_names,
                staff_names: d.staff_names,
                chord_bass: d.chord_bass,
                chord_name_colors: d.chord_name_colors,
                drums_always: d.drums_always,
                roll_chords: d.roll_chords(),
                beat_lines: d.beat_lines,
                ..Controls::default()
            },
            click_volume: practice.click_volume,
            lyrics_two_lines: d.lyrics_two_lines,
            lyrics_position: Some(d.lyrics_position()),
            last_chord: d.last_chord,
            hit_line: d.hit_line,
            every_grid: d.every_grid,
            grid_speed: d.grid_speed,
            seek_timeline: d.seek_timeline,
            bank: self.banks.name.clone(),
            note_timing_ms: self.player.note_timing_ms,
            bank_status: self.banks.status(),
            bank_choices: self
                .banks
                .choices(self.settings.soundfont.as_deref(), !ON_SCREEN_KEYBOARD),
            midi,
            language: words::locale().endonym().to_owned(),
            translate_instruments: d.translate_instruments,
            updates: Some(pm_display::UpdateRows {
                auto: self.settings.updates.auto,
                status: pm_machine_core::updates::status(&self.updates),
            }),
            folded: d.folded_sections(),
            ..PanelState::default()
        }
    }

    /// The panel of the menu's open, laid out; `None` with none open, or the Lanes dialog.
    fn sheet_layout(&self) -> Option<SidePanelLayout> {
        let Some(Panel::Sheet(sheet)) = self.panel else {
            return None;
        };
        let title = Item::Sheet(sheet).words(words::locale());
        Some(SidePanelLayout::sheet(
            &self.text,
            (self.scale, words::locale()),
            self.panel_area(),
            (sheet, &title),
            &self.panel_state(),
            self.panel_scroll,
        ))
    }

    // -- The lanes and their dialog ----------------------------------------------------------------

    /// Where the lanes stand now: the song's stage laid out in the window; `None` with no song.
    fn stage_rect(&self) -> Option<FRect> {
        self.song_layout(Transport::default())
            .map(|layout| layout.stage)
    }

    /// The Lanes dialog, laid out; `None` unless it is open.
    fn lanes_layout(&self) -> Option<LanesLayout> {
        if self.panel != Some(Panel::Lanes) {
            return None;
        }
        let (all, stage) = (self.all.as_ref()?, self.stage.as_ref()?);
        let lanes = lane_lines(&stage.lanes);
        let lines = stage.lines(all.lines());
        let opened: Vec<Letter> = stage
            .lanes
            .iter()
            .map(|(letter, _)| letter)
            .filter(|letter| !self.lanes_folded.contains(letter))
            .collect();
        let view = LanesView {
            lanes: &lanes,
            parts: &lines,
            cursor: None,
            opened: &opened,
            slim: false,
            list: self.lanes_list,
            list_scroll: self.list_scroll,
            free: stage.lanes.free(),
            has_chart: has_chart(all),
            has_lyrics: all.has_lyrics(),
            lyrics_taken: stage.lanes.lyrics_lane(),
            arranging: false,
        };
        // The shape as the stage shows it: turned while it is taller than wide.
        let shape = (stage.lanes.count() >= 2)
            .then(|| self.stage_rect())
            .flatten()
            .map(|rect| stage.layout_for(rect).picture());
        let sheet = LanesSheet {
            shape,
            shapes_open: self.shapes_open,
        };
        Some(LanesLayout::sheet(
            &self.text,
            (self.scale, words::locale()),
            self.panel_area(),
            &view,
            &sheet,
            self.panel_scroll,
        ))
    }

    /// The shapes the lanes there are can stand in ([`pm_display::Layout::shapes`]), in landscape
    /// terms, the lanes in the order the shape now has them.
    fn shapes(&self) -> Vec<pm_display::Layout> {
        let Some(stage) = &self.stage else {
            return Vec::new();
        };
        let mut letters: Vec<Letter> = stage.lanes.layout().letters();
        letters.retain(|&letter| stage.lanes.lane(letter).is_some());
        for (letter, _) in stage.lanes.iter() {
            if !letters.contains(&letter) {
                letters.push(letter);
            }
        }
        pm_display::Layout::shapes(&letters)
    }

    /// The list of shapes hung from `dialog`'s *Shape* button, each drawn and named as the stage
    /// would show it, the one the lanes stand in checked; `None` unless it is open. Its items are the shapes'
    /// places in [`Pocket::shapes`]; off it is `None`, which closes it.
    fn shapes_list(&self, dialog: &LanesLayout) -> Option<ListPopup<Option<usize>>> {
        if !self.shapes_open {
            return None;
        }
        let (anchor, stage, rect) = (
            dialog.shape_button?,
            self.stage.as_ref()?,
            self.stage_rect()?,
        );
        let tall = rect.h > rect.w;
        let current = stage.lanes.layout();
        let items: Vec<ListItem<Option<usize>>> = self
            .shapes()
            .iter()
            .enumerate()
            .map(|(index, shape)| {
                let shown = if tall { shape.turned() } else { shape.clone() };
                ListItem::item(shown.name(words::locale()), Some(index))
                    .lead(Lead::Shape(shown.picture()))
                    .checked(shape.same_shape(current))
            })
            .collect();
        let area = self.panel_area();
        let within = FRect::new(dialog.panel.rect.x, area.y, dialog.panel.rect.w, area.h);
        Some(ListPopup::new(
            &self.text,
            self.scale,
            anchor,
            within,
            &items,
            None,
            self.list_scroll,
        ))
    }

    /// The shape at `index` in the list of shapes picked: the lanes stand in it.
    fn pick_shape(&mut self, index: usize) {
        self.close_lists();
        if let Some(shape) = self.shapes().into_iter().nth(index) {
            self.edit_lanes(|lanes| lanes.set_layout(shape));
        }
    }

    /// Scrolls the open panel down by `pixels`, held to its rows: the list open over the Lanes
    /// dialog, while one is, else the panel's rows.
    fn scroll_panel(&mut self, pixels: f32) {
        if let Some(dialog) = self.lanes_layout() {
            let list = self
                .shapes_list(&dialog)
                .map(|list| list.max_scroll())
                .or_else(|| dialog.list.as_ref().map(ListPopup::max_scroll));
            if let Some(most) = list {
                self.list_scroll = (self.list_scroll + pixels).clamp(0.0, most);
                return;
            }
        }
        let most = if let Some(sheet) = self.sheet_layout() {
            sheet.max_scroll()
        } else if let Some(dialog) = self.lanes_layout() {
            dialog.max_scroll()
        } else {
            return;
        };
        self.panel_scroll = (self.panel_scroll + pixels).clamp(0.0, most);
    }

    /// Whether `(x, y)` is on the open panel, or a list open over it.
    fn on_panel(&self, (x, y): (f32, f32)) -> bool {
        self.sheet_layout().is_some_and(|l| l.covers(x, y))
            || self.lanes_layout().is_some_and(|dialog| {
                dialog.covers(x, y)
                    || self
                        .shapes_list(&dialog)
                        .is_some_and(|list| list.covers(x, y))
            })
    }

    /// Closes the list open over the Lanes dialog, its own or the shapes'.
    fn close_lists(&mut self) {
        self.lanes_list = None;
        self.shapes_open = false;
        self.list_scroll = 0.0;
    }

    /// Opens `list` over the Lanes dialog, unless it was the one open (`was`), which closes it.
    fn open_lanes_list(&mut self, list: LanesList, was: Option<LanesList>) {
        self.list_scroll = 0.0;
        self.lanes_list = (was != Some(list)).then_some(list);
    }

    /// Unfolds lane `letter` in the Lanes dialog.
    fn unfold_lane(&mut self, letter: Letter) {
        self.lanes_folded.retain(|&l| l != letter);
    }

    /// Unfolds the lane `part` is on, if it is on one.
    fn unfold_part_lane(&mut self, part: usize) {
        if let Some(letter) = self.stage.as_ref().and_then(|s| s.lanes.part_lane(part)) {
            self.unfold_lane(letter);
        }
    }

    /// A press on the Lanes dialog's `hit`, as the full app's Lanes panel takes it.
    fn lanes_hit(&mut self, hit: LanesHit) {
        // A list asks one question and takes one answer, so every press closes it, its own items
        // included; the button that opened it opens it again only when it was closed.
        let list_was = self.lanes_list.take();
        let shapes_were = std::mem::take(&mut self.shapes_open);
        match hit {
            LanesHit::Close => self.panel = None,
            // The full app's header buttons and its cursor's: not on Pocket's sheet.
            LanesHit::Pin
            | LanesHit::Slim
            | LanesHit::OpenEvery
            | LanesHit::Views
            | LanesHit::Rename(_)
            | LanesHit::ListClose
            | LanesHit::PartNumber(_)
            | LanesHit::PartSelect(_) => {}
            LanesHit::Arrange => {
                self.list_scroll = 0.0;
                self.shapes_open = !shapes_were;
            }
            LanesHit::ToggleOpen(letter) => {
                if self.lanes_folded.contains(&letter) {
                    self.unfold_lane(letter);
                } else {
                    self.lanes_folded.push(letter);
                }
            }
            LanesHit::IPlay(letter) => {
                self.edit_lanes(|lanes| lanes.edit(letter, |lane| lane.i_play = !lane.i_play));
            }
            LanesHit::Solo(letter) => {
                self.edit_lanes(|lanes| lanes.edit(letter, |lane| lane.solo = !lane.solo));
            }
            LanesHit::Hide(letter) => {
                self.edit_lanes(|lanes| lanes.edit(letter, |lane| lane.hidden = !lane.hidden));
            }
            LanesHit::Settings(letter) => {
                self.open_lanes_list(LanesList::Settings(letter), list_was);
            }
            LanesHit::Setting(letter, setting) => {
                self.open_lanes_list(LanesList::Setting(letter, setting), list_was);
            }
            LanesHit::Shows(letter, shows) => {
                let from = self.chords_from();
                self.edit_lanes(|lanes| {
                    if lanes.set_shows(letter, shows) && shows == LaneShows::Chords {
                        // A lane of chords takes them from the chart only in a song with one.
                        lanes.edit(letter, |lane| {
                            if lane.from == ChordsFrom::Chart {
                                lane.from = from;
                            }
                        });
                    }
                });
            }
            LanesHit::From(letter, from) => {
                self.edit_lanes(|lanes| lanes.edit(letter, |lane| lane.from = from));
            }
            LanesHit::Drawn(letter, drawn) => {
                self.edit_lanes(|lanes| lanes.edit(letter, |lane| lane.drawn = drawn));
            }
            LanesHit::Bass(letter, bass) => {
                self.edit_lanes(|lanes| lanes.edit(letter, |lane| lane.bass = bass));
            }
            LanesHit::Clef(letter, clef) => {
                self.edit_lanes(|lanes| lanes.edit(letter, |lane| lane.clef = clef));
            }
            LanesHit::Remove(letter) => {
                self.edit_lanes(|lanes| lanes.remove(letter));
                self.unfold_lane(letter);
            }
            LanesHit::AddPart(letter) => {
                self.open_lanes_list(LanesList::AddPart(letter), list_was);
            }
            LanesHit::NewLane => self.open_lanes_list(LanesList::NewLane, list_was),
            LanesHit::NewLaneWith(NewLaneOf::Part(part)) => {
                self.put_on_new_lane(part);
                self.unfold_part_lane(part);
            }
            LanesHit::NewLaneWith(NewLaneOf::Chords) => self.add_lane(LaneShows::Chords),
            LanesHit::NewLaneWith(NewLaneOf::Lyrics) => self.add_lane(LaneShows::Lyrics),
            LanesHit::PartLane(part) => {
                self.open_lanes_list(LanesList::PartLane(part), list_was);
            }
            LanesHit::PutPart { part, on } => {
                self.put_part(part, on);
                self.unfold_part_lane(part);
            }
        }
    }

    /// A right-click or a long press at `(x, y)` over a song: on a part's lane chip in the Lanes
    /// dialog, puts the part alone on a new lane. Whether it acted.
    fn lanes_right_press(&mut self, (x, y): (f32, f32)) -> bool {
        let Some(dialog) = self.lanes_layout() else {
            return false;
        };
        if dialog.list.is_some() || self.shapes_open {
            return false;
        }
        match dialog.hit(x, y) {
            Some(LanesHit::PartLane(part)) => {
                self.close_lists();
                self.put_on_new_lane(part);
                self.unfold_part_lane(part);
                true
            }
            _ => false,
        }
    }

    /// Where a new lane of chords takes them from: the chart in a song with one, else detected.
    fn chords_from(&self) -> ChordsFrom {
        if self.all.as_ref().is_some_and(has_chart) {
            ChordsFrom::Chart
        } else {
            ChordsFrom::Detected
        }
    }

    /// Gives every lane a box, a new one halving the largest box of the stage as it is now, and
    /// takes out the boxes of lanes there are not ([`Stage::sync_layout`]).
    fn sync_layout(&mut self) {
        let Some(rect) = self.stage_rect() else {
            return;
        };
        if let Some(stage) = &mut self.stage {
            stage.sync_layout((rect.w, rect.h));
        }
    }

    /// After any change to the lanes or to a part's own switches: boxes for the lanes, what the
    /// screen and the sound read made again, heard on the Stage, and kept for the song.
    fn lanes_changed(&mut self) {
        self.sync_layout();
        let Some(stage) = &mut self.stage else {
            return;
        };
        stage.changed();
        if self.screen == Screen::Stage {
            self.player.hear(stage.heard());
        }
        if let (Some(folder), Some(all), Some(stage)) = (&self.lanes_folder, &self.all, &self.stage)
            && let Some(hash) = &all.hash
        {
            remembered::save(
                folder,
                hash,
                &all.parts,
                &stage.lanes,
                &stage.muted,
                &stage.solo,
            );
        }
    }

    /// Changes the lanes with `change`, then [`Pocket::lanes_changed`]; `None` with no song.
    fn edit_lanes<T>(&mut self, change: impl FnOnce(&mut Lanes) -> T) -> Option<T> {
        let out = change(&mut self.stage.as_mut()?.lanes);
        self.lanes_changed();
        Some(out)
    }

    /// Puts `part` alone on a new lane ([`Lanes::put_on_new`]), saying why when refused.
    fn put_on_new_lane(&mut self, part: usize) {
        if let Some(Err(why)) = self.edit_lanes(|lanes| lanes.put_on_new(part)) {
            self.notify(refusal(why, part));
        }
    }

    /// Puts `part` where a lane chip's list says: on a lane, on none, or alone on a new one.
    fn put_part(&mut self, part: usize, on: PutOn) {
        match on {
            PutOn::Lane(letter) => {
                self.edit_lanes(|lanes| lanes.put(part, Some(letter)));
            }
            PutOn::None => {
                self.edit_lanes(|lanes| lanes.put(part, None));
            }
            PutOn::New => self.put_on_new_lane(part),
        }
    }

    /// Makes a lane showing `shows` (chords from the chart when the song has one, else detected),
    /// unfolded, saying so when three lanes leave no room.
    fn add_lane(&mut self, shows: LaneShows) {
        let from = self.chords_from();
        let made = self.edit_lanes(|lanes| {
            let letter = lanes.add(shows)?;
            if shows == LaneShows::Chords {
                lanes.edit(letter, |lane| lane.from = from);
            }
            Some(letter)
        });
        match made {
            Some(Some(letter)) => self.unfold_lane(letter),
            Some(None) => self.notify(at_most()),
            None => {}
        }
    }

    /// What a part's number key does to `part`, with `(shift, ctrl, alt)` held, as the full app's
    /// does: alone on its lane or off it (none), its own Mute (Shift) or Solo (Ctrl), the next
    /// lane (Alt), a new lane (Alt+Shift).
    fn part_action(&mut self, part: usize, (shift, ctrl, alt): (bool, bool, bool)) {
        let Some(stage) = &self.stage else {
            return;
        };
        if part >= stage.muted.len() {
            return self.notify(say_with("lanes-no-part", &[("part", (part + 1).into())]));
        }
        match (shift, ctrl, alt) {
            (true, _, true) => self.put_on_new_lane(part),
            (false, _, true) => {
                self.edit_lanes(|lanes| lanes.step(part, false));
            }
            (_, true, false) => self.toggle_own(part, true),
            (true, false, false) => self.toggle_own(part, false),
            (false, false, false) => {
                let was_on = stage.lanes.part_lane(part).is_some();
                if self.edit_lanes(|lanes| lanes.toggle(part)) == Some(false) && !was_on {
                    self.notify(at_most());
                }
            }
        }
    }

    /// Turns `part`'s own Solo, or its own Mute, on or off.
    fn toggle_own(&mut self, part: usize, solo: bool) {
        let Some(stage) = &mut self.stage else {
            return;
        };
        let switches = if solo {
            &mut stage.solo
        } else {
            &mut stage.muted
        };
        if let Some(on) = switches.get_mut(part) {
            *on = !*on;
            self.lanes_changed();
        }
    }

    /// Cycles the part family shown on All and notifies the player.
    fn cycle_family(&mut self) {
        let Some(all) = &mut self.all else {
            return;
        };
        let Some(family) = all.next_family() else {
            return;
        };
        let catalog = pm_display::words::messages(words::locale());
        let name = match family {
            Some(kind) => catalog.msg(kind.label_key()).into_owned(),
            None => catalog.msg("screen-every-lane").into_owned(),
        };
        self.notify(name);
    }

    /// The lyrics' strip under the lanes on or off, remembered.
    fn toggle_lyrics(&mut self) {
        self.lyrics_strip = !self.lyrics_strip;
        let on = self.lyrics_strip;
        self.remember(|s| s.display.lyrics = on);
        let has = self.all.as_ref().is_some_and(All::has_lyrics);
        self.notify(say(match (on, has) {
            (true, false) => "notice-no-lyrics",
            (true, true) => "notice-lyrics-on",
            (false, _) => "notice-lyrics-off",
        }));
    }

    /// A press on a panel of the menu's.
    fn sheet_hit(&mut self, hit: SideHit) {
        match hit {
            SideHit::Close => self.panel = None,
            SideHit::Control(control) => self.control(control),
            SideHit::ClickVolume(up) => self.step_click_volume(up),
            SideHit::Fold(section) => {
                let mut folded = self.settings.display.folded_sections();
                if let Some(at) = folded.iter().position(|&s| s == section) {
                    folded.remove(at);
                } else {
                    folded.push(section);
                }
                self.remember(|s| s.display.set_folded_sections(&folded));
            }
            SideHit::FoldAll(fold) => {
                let mut folded = self.settings.display.folded_sections();
                let sections: &[PanelSection] = match self.panel {
                    Some(Panel::Sheet(Sheet::View)) => &[
                        PanelSection::Lyrics,
                        PanelSection::Notes,
                        PanelSection::Chords,
                        PanelSection::Keyboard,
                        PanelSection::Lanes,
                    ],
                    Some(Panel::Sheet(Sheet::Language)) => &[PanelSection::Language],
                    Some(Panel::Sheet(Sheet::Updates)) => &[PanelSection::Updates],
                    _ => &[
                        PanelSection::Sound,
                        PanelSection::MidiOut,
                        PanelSection::MidiIn,
                    ],
                };
                for &section in sections {
                    folded.retain(|&s| s != section);
                    if fold {
                        folded.push(section);
                    }
                }
                self.remember(|s| s.display.set_folded_sections(&folded));
            }
            SideHit::LyricsTwoLines => {
                let on = !self.settings.display.lyrics_two_lines;
                self.remember(|s| s.display.lyrics_two_lines = on);
                self.notify(say(if on {
                    "notice-lyrics-two-lines-on"
                } else {
                    "notice-lyrics-two-lines-off"
                }));
            }
            SideHit::LyricsPosition(position) => {
                self.remember(|s| s.display.set_lyrics_position(position));
                self.notify(say(match position {
                    LyricsPosition::Top => "pocket-notice-lyrics-top",
                    LyricsPosition::Bottom => "pocket-notice-lyrics-bottom",
                }));
            }
            SideHit::LastChord => {
                let on = !self.settings.display.last_chord;
                self.remember(|s| s.display.last_chord = on);
                self.notify(say(if on {
                    "notice-last-chord-on"
                } else {
                    "notice-last-chord-off"
                }));
            }
            SideHit::HitLine => {
                let on = !self.settings.display.hit_line;
                self.remember(|s| s.display.hit_line = on);
                self.notify(say(if on {
                    "notice-hit-line-on"
                } else {
                    "notice-hit-line-off"
                }));
            }
            SideHit::EveryGrid => {
                let on = !self.settings.display.every_grid;
                self.remember(|s| s.display.every_grid = on);
                self.notify(say(if on {
                    "notice-every-grid-on"
                } else {
                    "notice-every-grid-off"
                }));
            }
            SideHit::GridSpeed => {
                let on = !self.settings.display.grid_speed;
                self.remember(|s| s.display.grid_speed = on);
                self.notify(say(if on {
                    "notice-grid-speed-on"
                } else {
                    "notice-grid-speed-off"
                }));
            }
            SideHit::SeekTimeline => {
                let on = !self.settings.display.seek_timeline;
                self.remember(|s| s.display.seek_timeline = on);
                self.notify(say(if on {
                    "notice-seek-timeline-on"
                } else {
                    "notice-seek-timeline-off"
                }));
            }
            SideHit::LyricChords(chords) => self.set_chart_chords(chords != LyricChords::Off),
            SideHit::RollChords(choice) => {
                self.remember(|s| choice.name().clone_into(&mut s.display.roll_chords));
                let value = say(match choice {
                    RollChords::Off => "settings-off",
                    RollChords::Chart => "settings-roll-chords-chart",
                    RollChords::Part => "settings-roll-chords-part",
                    RollChords::Detected => "settings-roll-chords-detected",
                    RollChords::Struck => "settings-roll-chords-struck",
                });
                self.notify(say_with("notice-roll-chords", &[("value", value.into())]));
            }
            SideHit::NoteTiming(later) => self.step_note_timing(later),
            SideHit::DownloadBank => {
                if let Err(why) = self
                    .banks
                    .start_download(self.settings.soundfont.as_deref())
                {
                    self.notify(why);
                }
            }
            SideHit::ChooseBank => self.banks.want_file(),
            SideHit::DefaultBank => {
                let notice = self.banks.default_bank();
                self.notify(notice);
            }
            #[cfg(feature = "midi")]
            SideHit::MidiOut => self.open_port_list(pm_midi::Direction::Out),
            #[cfg(feature = "midi")]
            SideHit::MidiIn => self.open_port_list(pm_midi::Direction::In),
            #[cfg(feature = "midi")]
            SideHit::Thru => self.midi_notice(pm_machine_core::midi::MidiState::toggle_thru),
            #[cfg(feature = "midi")]
            SideHit::Thin => self.midi_notice(pm_machine_core::midi::MidiState::toggle_thin),
            #[cfg(feature = "midi")]
            SideHit::MidiLevel(up) => {
                self.midi_notice(|midi| midi.step_level(up));
                if let Some(level) = self.player.midi.as_ref().map(|m| m.level()) {
                    self.remember(|s| s.midi.level = level);
                }
            }
            SideHit::Bluetooth => pm_machine_core::ioscfg::show_bluetooth_pairing(),
            SideHit::Language => {
                self.language_list = Some(LanguageList::new(self.settings.locale.as_deref()));
            }
            SideHit::InstrumentNames(translated) => self.set_translate_instruments(translated),
            SideHit::UpdatesAuto => self.remember(|s| s.updates.auto = !s.updates.auto),
            SideHit::CheckUpdates => self.updates.check_now(&self.settings),
            // The rest are the full app's panels' only.
            _ => {}
        }
    }

    /// The song's chart drawn over the lyrics, or no chords (the View panel), remembered: Pocket
    /// has no chord part to choose, so it offers the chart alone.
    fn set_chart_chords(&mut self, on: bool) {
        self.remember(|s| s.display.chords = on);
        let has = self
            .all
            .as_ref()
            .is_some_and(|a| !a.song.chord_marks.is_empty());
        self.notify(say(match (on, has) {
            (true, false) => "notice-no-chords",
            (true, true) => "notice-chords-on",
            (false, _) => "notice-chords-off",
        }));
    }

    /// Does `change` to MIDI and shows the notice it gives.
    #[cfg(feature = "midi")]
    fn midi_notice(
        &mut self,
        change: impl FnOnce(&mut pm_machine_core::midi::MidiState) -> String,
    ) {
        if let Some(notice) = self.player.midi.as_mut().map(change) {
            self.notify(notice);
        }
    }

    /// Opens the list of the MIDI ports of `direction`.
    #[cfg(feature = "midi")]
    fn open_port_list(&mut self, direction: pm_midi::Direction) {
        self.port_list = self
            .player
            .midi
            .as_ref()
            .map(|midi| midi.port_list(direction));
        if self.port_list.is_none() {
            self.notify(say("midi-starts-with-audio"));
        }
    }

    /// Chooses line `line` of the open port list and closes it.
    #[cfg(feature = "midi")]
    fn pick_port(&mut self, line: usize) {
        let Some(list) = self.port_list.take() else {
            return;
        };
        if let Some(notice) = self
            .player
            .midi
            .as_mut()
            .and_then(|midi| midi.pick(&list, line))
        {
            self.notify(notice);
        }
    }

    /// A practice aid, as its key or its panel's control does it.
    fn control(&mut self, hit: ControlHit) {
        match hit {
            ControlHit::PlayPause => self.player.play_pause(),
            ControlHit::Slower | ControlHit::Faster => {
                let up = hit == ControlHit::Faster;
                if self
                    .player
                    .step_speed(up, pm_machine_core::practice::SPEED_STEP)
                {
                    let percent = self.player.practice.speed;
                    self.notify(say_with(
                        "pocket-notice-speed",
                        &[("percent", percent.into())],
                    ));
                }
            }
            ControlHit::TransposeDown | ControlHit::TransposeUp => {
                if self.player.step_transpose(hit == ControlHit::TransposeUp) {
                    let transpose = self.player.practice.transpose;
                    if let Some(all) = &mut self.all {
                        all.refit(transpose);
                    }
                    if let Some(stage) = &mut self.stage {
                        stage.refit(transpose);
                    }
                    self.notify(say_with(
                        "pocket-notice-transpose",
                        &[("semitones", format!("{transpose:+}").into())],
                    ));
                }
            }
            ControlHit::LoopA => {
                self.player.set_a();
                let at = self.player.practice.loop_a.unwrap_or(0);
                self.notify(pm_machine_core::words::say_hint_with(
                    "notice-loop-a",
                    "notice-loop-a-touch",
                    &[("at", pm_machine_core::practice::clock_time(at).into())],
                ));
            }
            ControlHit::LoopB => {
                if let Err(why) = self.player.set_b() {
                    self.notify(say(why));
                }
            }
            ControlHit::ClearLoop => self.player.clear_loop(),
            ControlHit::Metronome => {
                self.player.toggle_metronome();
                let on = self.player.practice.metronome;
                self.remember(|s| s.practice.metronome = on);
                self.notify(say(if on {
                    "notice-metronome-on"
                } else {
                    "notice-metronome-off"
                }));
            }
            ControlHit::CountIn => {
                self.player.toggle_count_in();
                let on = self.player.practice.count_in;
                self.remember(|s| s.practice.count_in = on);
                self.notify(say(if on {
                    "notice-count-in-on"
                } else {
                    "notice-count-in-off"
                }));
            }
            ControlHit::Lyrics => self.toggle_lyrics(),
            ControlHit::Chords => self.set_chart_chords(!self.settings.display.chords),
            ControlHit::ChordNameColors => {
                let on = !self.settings.display.chord_name_colors;
                self.remember(|s| s.display.chord_name_colors = on);
                self.notify(say(if on {
                    "notice-chord-name-colors-on"
                } else {
                    "notice-chord-name-colors-off"
                }));
            }
            ControlHit::Names => {
                let on = !self.settings.display.note_names;
                self.remember(|s| s.display.note_names = on);
                self.notify(say(if on {
                    "notice-note-names-on"
                } else {
                    "notice-note-names-off"
                }));
            }
            ControlHit::Repeats => {
                let on = !self.settings.display.repeated_names;
                self.remember(|s| s.display.repeated_names = on);
                self.notify(say(if on {
                    "notice-repeated-named"
                } else {
                    "notice-first-named"
                }));
            }
            ControlHit::AutoFit => {
                let on = !self.settings.display.auto_fit;
                self.remember(|s| s.display.auto_fit = on);
                self.notify(say(if on {
                    "notice-fit-section"
                } else {
                    "notice-fit-song"
                }));
            }
            ControlHit::Scheme(scheme) => {
                self.remember(|s| s.display.set_scheme(scheme));
                let name = scheme.name(pm_display::words::messages(words::locale()));
                self.notify(say_with("notice-colors", &[("scheme", name.into())]));
            }
            ControlHit::SoftColors => {
                let on = !self.settings.display.soft_colors;
                self.remember(|s| s.display.soft_colors = on);
                self.notify(say(if on {
                    "notice-soft-colors-on"
                } else {
                    "notice-soft-colors-off"
                }));
            }
            ControlHit::NoteStrength => {
                let on = !self.settings.display.note_strength;
                self.remember(|s| s.display.note_strength = on);
                self.notify(say(if on {
                    "notice-note-strength-on"
                } else {
                    "notice-note-strength-off"
                }));
            }
            ControlHit::DimSounding => {
                let on = !self.settings.display.dim_sounding;
                self.remember(|s| s.display.dim_sounding = on);
                self.notify(say(if on {
                    "notice-dim-sounding-on"
                } else {
                    "notice-dim-sounding-off"
                }));
            }
            ControlHit::ChordNoteColors => {
                let on = !self.settings.display.chord_note_colors;
                self.remember(|s| s.display.chord_note_colors = on);
                self.notify(say(if on {
                    "notice-chord-note-colors-on"
                } else {
                    "notice-chord-note-colors-off"
                }));
            }
            ControlHit::StaffNoteColors => {
                let on = !self.settings.display.staff_note_colors;
                self.remember(|s| s.display.staff_note_colors = on);
                self.notify(say(if on {
                    "notice-staff-note-colors-on"
                } else {
                    "notice-staff-note-colors-off"
                }));
            }
            ControlHit::NeckNames => {
                let on = !self.settings.display.neck_names;
                self.remember(|s| s.display.neck_names = on);
                self.notify(say(if on {
                    "notice-neck-names-on"
                } else {
                    "notice-neck-names-off"
                }));
            }
            ControlHit::StaffNames => {
                let on = !self.settings.display.staff_names;
                self.remember(|s| s.display.staff_names = on);
                self.notify(say(if on {
                    "notice-staff-names-on"
                } else {
                    "notice-staff-names-off"
                }));
            }
            ControlHit::ChordBass => {
                let on = !self.settings.display.chord_bass;
                self.remember(|s| s.display.chord_bass = on);
                self.notify(say(if on {
                    "notice-chord-bass-on"
                } else {
                    "notice-chord-bass-off"
                }));
            }
            ControlHit::DrumTracks => {
                let on = !self.settings.display.drums_always;
                self.remember(|s| s.display.drums_always = on);
                self.notify(say(if on {
                    "notice-drums-always"
                } else {
                    "notice-drums-with-part"
                }));
            }
            ControlHit::BeatLines => {
                let on = !self.settings.display.beat_lines;
                self.remember(|s| s.display.beat_lines = on);
                self.notify(say(if on {
                    "notice-beat-lines-on"
                } else {
                    "notice-beat-lines-off"
                }));
            }
            _ => {}
        }
    }

    /// The click a step louder (`up`) or quieter, remembered.
    fn step_click_volume(&mut self, up: bool) {
        if self.player.step_click_volume(up) {
            let percent = self.player.practice.click_volume;
            self.remember(|s| s.practice.click_volume = percent);
            self.notify(say_with(
                "notice-click-volume",
                &[("percent", percent.into())],
            ));
        }
    }

    /// The falling notes a step later against the sound, or earlier, remembered.
    fn step_note_timing(&mut self, later: bool) {
        let (first, last) = settings::NOTE_TIMING_RANGE.into_inner();
        let step = if later {
            settings::NOTE_TIMING_STEP
        } else {
            -settings::NOTE_TIMING_STEP
        };
        let ms = self
            .player
            .note_timing_ms
            .saturating_add(step)
            .clamp(first, last);
        self.player.note_timing_ms = ms;
        self.remember(|s| s.display.note_timing_ms = ms);
        self.notify(say_with(
            "notice-note-timing",
            &[("ms", pm_display::signed_ms(ms).into())],
        ));
    }

    // -- The song's screens ----------------------------------------------------------------------

    /// A left click or a tap on All or the lanes, at `(x, y)` in pixels.
    fn song_press(&mut self, (x, y): (f32, f32)) {
        if let Some(list) = &self.language_list {
            let view = list.view();
            let form = (self.size, self.scale);
            match pm_display::browser_choice_hit(&self.text, form, &view, x, y) {
                ChoiceHit::Item(line) => self.pick_language(line),
                ChoiceHit::Outside => self.language_list = None,
                ChoiceHit::Inside => {}
            }
            return;
        }
        #[cfg(feature = "midi")]
        if let Some(list) = &self.port_list {
            let view = list.view();
            let form = (self.size, self.scale);
            match pm_display::browser_choice_hit(&self.text, form, &view, x, y) {
                ChoiceHit::Item(line) => self.pick_port(line),
                ChoiceHit::Outside => self.port_list = None,
                ChoiceHit::Inside => {}
            }
            return;
        }
        let transport = self.transport();
        let Some(layout) = self.song_layout(transport) else {
            return;
        };
        if let Some(hit) = self.menu_layer(&layout).and_then(|m| menu::hit(&m, x, y)) {
            match hit {
                MenuHit::Toggle => self.menu_open = !self.menu_open,
                MenuHit::Item(item) => self.menu_item(item),
                MenuHit::Beside => self.menu_open = false,
                MenuHit::Inside => {}
            }
            return;
        }
        if let Some(sheet) = self.sheet_layout() {
            if let Some(hit) = sheet.hit(x, y) {
                self.sheet_hit(hit);
                return;
            }
            if sheet.covers(x, y) {
                return;
            }
        }
        if let Some(dialog) = self.lanes_layout() {
            if let Some(shapes) = self.shapes_list(&dialog) {
                match shapes.hit(x, y) {
                    Some(Some(index)) => self.pick_shape(index),
                    Some(None) => self.close_lists(),
                    None => {}
                }
                return;
            }
            if let Some(hit) = dialog.hit(x, y) {
                self.lanes_hit(hit);
                return;
            }
            // The rest of the dialog takes a press, so it does not fall to the notes under it.
            if dialog.covers(x, y) {
                return;
            }
        }
        match layout.bar.hit(x, y) {
            Some(FrameHit::PlayPause) => self.player.play_pause(),
            Some(FrameHit::Restart) => self.player.home(),
            Some(FrameHit::Seek) => {
                let at = layout.seek.seek_at(x);
                self.player.seek(at);
                self.dragging = Some(at);
            }
            // A tap on the notes closes the panel over them.
            None if self.panel.is_some() && y < layout.bar_back.y => self.panel = None,
            // On All, a tap on the stage toggles between part families.
            None if self.screen == Screen::All && pm_display::ui::inside(layout.stage, x, y) => {
                self.cycle_family();
            }
            _ => {}
        }
    }

    /// The seek bar dragged to `x`, in pixels.
    fn drag_seek(&mut self, x: f32) {
        let Some(last) = self.dragging else {
            return;
        };
        let transport = self.transport();
        let Some(layout) = self.song_layout(transport) else {
            return;
        };
        let at = layout.seek.seek_at(x);
        if at.abs_diff(last) >= DRAG_SEEK_US {
            self.player.seek(at);
            self.dragging = Some(at);
        }
    }

    /// A key on All or the lanes, with `keymod` held, and `scancode` where it is on the keyboard.
    fn song_key(&mut self, key: Keycode, keymod: Mod, scancode: Option<Scancode>) {
        let shift = keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD);
        #[cfg(feature = "midi")]
        if let Some(list) = &mut self.port_list {
            match key {
                Keycode::Up => list.move_by(-1),
                Keycode::Down => list.move_by(1),
                Keycode::Return | Keycode::KpEnter => {
                    let line = list.selected();
                    self.pick_port(line);
                }
                Keycode::Escape | Keycode::Backspace | Keycode::AcBack => self.port_list = None,
                _ => {}
            }
            return;
        }
        let looped = self.player.practice.loop_a.is_some();
        // The brackets by where they are, as the full app matches them on any layout.
        let bracket = match scancode {
            Some(Scancode::LeftBracket) => Some(false),
            Some(Scancode::RightBracket) => Some(true),
            _ => None,
        };
        if let Some(up) = bracket {
            self.step_click_volume(up);
            return;
        }
        match key {
            Keycode::Escape | Keycode::Backspace | Keycode::AcBack if self.menu_open => {
                self.menu_open = false;
            }
            Keycode::Escape | Keycode::Backspace | Keycode::AcBack
                if self.lanes_list.is_some() || self.shapes_open =>
            {
                self.close_lists();
            }
            Keycode::Escape | Keycode::AcBack if self.panel.is_some() => self.panel = None,
            Keycode::Backspace if looped => self.control(ControlHit::ClearLoop),
            Keycode::Backspace if self.panel.is_some() => self.panel = None,
            Keycode::Escape | Keycode::Backspace | Keycode::AcBack => self.back_to_songs(),
            Keycode::Tab | Keycode::Menu => self.menu_open = !self.menu_open,
            Keycode::Space | Keycode::Return | Keycode::KpEnter => self.player.play_pause(),
            Keycode::Home => self.player.home(),
            Keycode::Left | Keycode::Right => {
                let (now, _) = self.player.position(Instant::now());
                let at = if key == Keycode::Left {
                    now.saturating_sub(SEEK_STEP_US)
                } else {
                    let end = self.all.as_ref().map_or(0, |a| a.song.duration_us);
                    (now + SEEK_STEP_US).min(end)
                };
                self.player.seek(at);
            }
            Keycode::Minus | Keycode::KpMinus => self.control(ControlHit::Slower),
            Keycode::Equals | Keycode::Plus | Keycode::KpPlus => self.control(ControlHit::Faster),
            Keycode::Up => self.control(ControlHit::TransposeUp),
            Keycode::Down => self.control(ControlHit::TransposeDown),
            Keycode::A => self.control(ControlHit::LoopA),
            Keycode::B => self.control(ControlHit::LoopB),
            Keycode::M if shift => self.control(ControlHit::CountIn),
            Keycode::M => self.control(ControlHit::Metronome),
            Keycode::L => self.toggle_lyrics(),
            Keycode::E => {
                let to = if self.screen == Screen::Stage {
                    Screen::All
                } else {
                    Screen::Stage
                };
                self.go(to);
            }
            Keycode::P | Keycode::C => self.menu_item(Item::Lanes),
            Keycode::V => self.open_panel(Panel::Sheet(Sheet::View)),
            Keycode::F if self.screen == Screen::All => self.cycle_family(),
            #[cfg(feature = "midi")]
            Keycode::O if shift => self.open_port_list(pm_midi::Direction::Out),
            #[cfg(feature = "midi")]
            Keycode::I if shift => self.open_port_list(pm_midi::Direction::In),
            #[cfg(feature = "midi")]
            Keycode::O => {
                if let Some(notice) = self.player.midi.as_mut().and_then(|m| m.next_output()) {
                    self.notify(notice);
                }
            }
            #[cfg(feature = "midi")]
            Keycode::I => {
                if let Some(notice) = self.player.midi.as_mut().and_then(|m| m.next_input()) {
                    self.notify(notice);
                }
            }
            #[cfg(feature = "midi")]
            Keycode::T => self.midi_notice(pm_machine_core::midi::MidiState::toggle_thru),
            key => {
                if let Some(part) = part_key(key) {
                    let ctrl = keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD);
                    let alt = keymod.intersects(Mod::LALTMOD | Mod::RALTMOD);
                    self.part_action(part, (shift, ctrl, alt));
                    if self.screen == Screen::All {
                        self.go(Screen::Stage);
                    }
                }
            }
        }
    }

    /// The songs in view.
    fn grid(&self) -> Grid {
        let layout = self.layout();
        Grid {
            cols: layout.cols,
            rows: layout.rows,
        }
    }

    /// Every problem to show on the song list.
    fn messages(&self) -> Vec<String> {
        let mut messages = self.problems.clone();
        messages.extend(self.banks.notice.iter().cloned());
        messages.extend(self.player.device.problem());
        messages.extend(self.song_problem.clone());
        messages
    }

    // -- The bank ---------------------------------------------------------------------------------

    /// Takes what a look for a newer release found: the song list offers it, and Check now's
    /// answer is a notice.
    fn tend_updates(&mut self) {
        let Some(found) = self.updates.poll(Instant::now(), &mut self.settings) else {
            return;
        };
        let browsing = self.screen == Screen::Songs;
        if let Some(text) = pm_machine_core::updates::take(found, &mut self.songs, browsing) {
            self.notify(text);
        }
    }

    /// Follows the bank's changes: the file dialog's answer, a bank read, Colombo downloaded.
    fn tend_bank(&mut self, window: &sdl3::video::Window) {
        let setting = self.settings.soundfont.clone();
        self.banks.ask_file(window, setting.as_deref());
        if let Some(notice) = self.banks.poll_pick() {
            self.notify(notice);
        }
        match self.banks.poll_load() {
            None => {}
            Some(Err(e)) => self.notify(say_with("bank-refused", &[("error", e.into())])),
            Some(Ok(read)) => match self.player.set_soundfont(read.soundfont) {
                Err(e) => self.notify(say_with("bank-refused", &[("error", e.into())])),
                Ok(()) => {
                    self.banks.playing(&read.name);
                    let kept = read.remember.into_setting();
                    self.remember(|s| s.soundfont = kept);
                    self.notify(say_with("bank-now-playing", &[("bank", read.name.into())]));
                }
            },
        }
        if let Some(soundfont) = self.banks.poll_fetch(setting.as_deref()) {
            let colombo = pm_machine_core::fetch::COLOMBO_TITLE;
            match self.player.set_soundfont(soundfont) {
                Err(e) => self.banks.colombo_refused(&e),
                Ok(()) => {
                    tracing::info!(bank = colombo, "the downloaded bank plays");
                    self.banks.playing(colombo);
                    self.notify(say_with("bank-now-playing", &[("bank", colombo.into())]));
                }
            }
        }
    }

    // -- Input -----------------------------------------------------------------------------------

    /// A key pressed, with `keymod` held. Returns `false` to quit.
    fn key(&mut self, key: Keycode, keymod: Mod, scancode: Option<Scancode>) -> bool {
        // Android's BACK closes what Esc closes, wherever it is pressed.
        let key = pm_machine_core::phone::back_as_escape(key);
        if self.language_key(key, keymod) {
            return true;
        }
        if self.screen.of_song() {
            self.song_key(key, keymod, scancode);
            return true;
        }
        let taken = self.songs.favorites_key(key, keymod);
        self.heed();
        if taken {
            return true;
        }
        let grid = self.grid();
        let back = self.all.is_some();
        let going = self.songs.key(key, keymod, grid, back, &mut self.settings);
        self.heed();
        going
    }

    /// A key while the language list may be open, or Ctrl+L to open it (or Ctrl+Shift+L to toggle
    /// instrument name translation). Returns whether the key was taken: the open list takes every
    /// key.
    fn language_key(&mut self, key: Keycode, keymod: Mod) -> bool {
        let ctrl = keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD);
        let shift = keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD);
        let Some(list) = &mut self.language_list else {
            if key == Keycode::L && ctrl && shift {
                let next = !self.settings.display.translate_instruments;
                self.set_translate_instruments(next);
                return true;
            }
            if key == Keycode::L && ctrl {
                self.language_list = Some(LanguageList::new(self.settings.locale.as_deref()));
                return true;
            }
            return false;
        };
        match key {
            Keycode::Up => list.move_by(-1),
            Keycode::Down => list.move_by(1),
            Keycode::PageUp | Keycode::Home => list.move_by(isize::MIN / 2),
            Keycode::PageDown | Keycode::End => list.move_by(isize::MAX / 2),
            Keycode::Return | Keycode::KpEnter => {
                let line = list.selected();
                self.pick_language(line);
            }
            Keycode::Escape => self.language_list = None,
            Keycode::L if ctrl => self.language_list = None,
            _ => {}
        }
        true
    }

    /// Chooses line `line` of the language list, remembers it and closes the list.
    fn pick_language(&mut self, line: usize) {
        self.language_list = None;
        let Some(choice) = LanguageList::choice(line) else {
            return;
        };
        let tag = choice.map(|locale| locale.tag().to_owned());
        words::set_locale(words::chosen_or_system(tag.as_deref()));
        if let Some(all) = &mut self.all {
            all.refresh_names();
        }
        self.settings.locale = tag;
        self.settings.save();
        self.notify(say("language-chosen"));
    }

    /// Translates General MIDI instrument names (`translated`) or keeps them in English,
    /// remembered.
    fn set_translate_instruments(&mut self, translated: bool) {
        words::set_translate_instruments(translated);
        self.remember(|s| s.display.translate_instruments = translated);
        if let Some(all) = &mut self.all {
            all.refresh_names();
        }
        self.notify(say(if translated {
            "notice-instruments-translated"
        } else {
            "notice-instruments-original"
        }));
    }

    /// A left click, or a tap, at `(x, y)` in pixels.
    fn left_press(&mut self, (x, y): (f32, f32)) {
        if self.screen.of_song() {
            return self.song_press((x, y));
        }
        let (x, y) = self.in_songs((x, y));
        let room = self.songs_rect();
        let room = (room.w, room.h);
        if let Some(list) = &self.language_list {
            let view = list.view();
            let hit = pm_display::browser_choice_hit(&self.text, (room, self.scale), &view, x, y);
            match hit {
                ChoiceHit::Item(line) => self.pick_language(line),
                ChoiceHit::Outside => self.language_list = None,
                ChoiceHit::Inside => {}
            }
        } else if let Some(menu) = &self.songs.favorites_menu {
            let view = menu.view(&self.songs.browser.folders);
            let hit = pm_display::browser_choice_hit(&self.text, (room, self.scale), &view, x, y);
            self.songs.favorites_click(hit);
        } else {
            let layout = self.layout();
            self.songs
                .click(&self.text, &layout, (x, y), &mut self.settings);
        }
        self.heed();
    }

    /// The mouse wheel turned `steps`, up positive.
    fn wheel(&mut self, steps: isize) {
        #[cfg(feature = "midi")]
        if let Some(list) = &mut self.port_list {
            list.move_by(-steps);
            return;
        }
        if let Some(list) = &mut self.language_list {
            list.move_by(-steps);
        } else if self.screen.of_song() {
            if self.panel.is_some() {
                self.scroll_panel(-(steps as f32) * self.scale.pt(PANEL_LINE_PT));
            }
        } else if self.songs.choices_wheel(steps) {
            // An open list took it.
        } else {
            let grid = self.grid();
            self.songs.browser.scroll_by(-steps, grid);
        }
    }

    /// Whether a finger's drag scrolls the open panel: one is open over the notes, and no list
    /// over it takes the drag.
    fn drag_moves_panel(&self) -> bool {
        #[cfg(feature = "midi")]
        if self.port_list.is_some() {
            return false;
        }
        self.screen.of_song() && self.panel.is_some() && self.language_list.is_none()
    }

    /// The pixels a dragging finger moves for one line of what it scrolls. A panel's line is a
    /// pixel, so it follows the finger rather than jumping a wheel's step at a time.
    fn drag_line(&self) -> f32 {
        if self.drag_moves_panel() {
            1.0
        } else if self.screen.of_song() {
            self.scale.pt(PANEL_LINE_PT)
        } else if !self.list_open() {
            self.layout().row_height()
        } else {
            self.text.line_height() + 8.0
        }
    }

    /// A finger dragged `lines` lines, down when positive: moves the open list's line with the
    /// finger, or scrolls the panel (a pixel a line, as [`Pocket::drag_line`] says) or the songs.
    /// A wheel turned up is a drag down, so a list's line, which a wheel moves the other way from
    /// the finger, takes it turned the other way.
    fn drag_scroll(&mut self, lines: isize) {
        if self.drag_moves_panel() {
            self.scroll_panel(-(lines as f32));
        } else if self.drag_moves_list() {
            self.wheel(-lines);
        } else {
            self.wheel(lines);
        }
    }

    /// Whether a finger's drag moves an open list's line: the one [`Pocket::wheel`] gives it to.
    fn drag_moves_list(&self) -> bool {
        #[cfg(feature = "midi")]
        if self.port_list.is_some() {
            return true;
        }
        self.language_list.is_some() || (!self.screen.of_song() && self.songs.list_open())
    }

    // -- Drawing ---------------------------------------------------------------------------------

    /// Draws the screen showing.
    fn draw(&mut self, canvas: &mut WindowCanvas) -> Result<(), sdl3::Error> {
        if self.screen.of_song() {
            return self.draw_song(canvas);
        }
        let layout = self.layout();
        let notice = self.notice_now();
        let typing = self.wants_text() && self.language_list.is_none() && !self.songs.picking();
        let shown = song_list::Shown {
            product: PRODUCT,
            scale: self.scale,
            back: self.all.is_some(),
            typing,
            messages: self.messages(),
            notice: notice.as_deref(),
            choices: self.choices(),
            pointer: self.pointer.at().map(|at| self.in_songs(at)),
            battery: None,
        };
        // Drawn in its room; the clear still fills the whole window, so the safe area's edges are
        // the list's background.
        pm_machine_core::window::draw_in(canvas, self.songs_rect(), |canvas| {
            self.songs.draw(canvas, &self.text, &layout, shown)
        })
    }

    /// The notice showing now, if one is.
    fn notice_now(&self) -> Option<String> {
        self.notice
            .as_ref()
            .filter(|(_, at)| at.elapsed() < NOTICE_FOR)
            .map(|(notice, _)| notice.clone())
    }

    /// All or the lanes: the notes, the lyrics, the bar, and over them the panel open, the
    /// notice and the menu.
    fn draw_song(&mut self, canvas: &mut WindowCanvas) -> Result<(), sdl3::Error> {
        let transport = self.transport();
        let Some(layout) = self.song_layout(transport) else {
            return Ok(());
        };
        let menu = self.menu_layer(&layout);
        let look = self.look();
        let form = (&layout, self.scale, look);
        match self.screen {
            Screen::Stage => {
                let (Some(all), Some(stage)) = (&self.all, &mut self.stage) else {
                    return Ok(());
                };
                stage.fit_lookahead(layout.stage, self.scale.px, self.lookahead_us);
                stage.draw(
                    canvas,
                    &self.text,
                    form,
                    (&self.settings.display, all.lines()),
                    transport.now_us,
                    self.pointer.at(),
                )?;
            }
            _ => {
                let Some(all) = &mut self.all else {
                    return Ok(());
                };
                all.fit_lookahead(layout.stage.h, self.scale.px, self.lookahead_us);
                all.draw(
                    canvas,
                    &self.text,
                    form,
                    &self.settings.display,
                    transport.now_us,
                    self.pointer.at(),
                )?;
            }
        }
        let counting = self.player.counting_in();
        let notice = if counting > 0 {
            Some(say_with("status-count-in", &[("beat", counting.into())]))
        } else {
            self.notice_now()
        };
        if let Some(notice) = notice {
            self.draw_notice(canvas, &notice, layout.stage)?;
        }
        if let Some(sheet) = self.sheet_layout() {
            sheet.draw(canvas, &self.text, self.pointer.at())?;
        }
        if let Some(dialog) = self.lanes_layout() {
            // Under the list of shapes, nothing on the dialog lights: a press there closes it.
            let shapes = self.shapes_list(&dialog);
            let under = if shapes.is_some() {
                None
            } else {
                self.pointer.at()
            };
            dialog.draw(canvas, &self.text, under)?;
            if let Some(shapes) = shapes {
                shapes.draw(canvas, &self.text, self.pointer.at())?;
            }
        }
        if let Some(menu) = menu {
            menu::draw(
                canvas,
                &self.text,
                (&menu, self.menu_open, self.size),
                self.pointer.at(),
            )?;
        }
        #[cfg(feature = "midi")]
        if let Some(list) = &self.port_list {
            let view = list.view();
            pm_display::draw_choice_list(canvas, &self.text, (self.size, self.scale), &view)?;
        }
        if let Some(list) = &self.language_list {
            let view = list.view();
            pm_display::draw_choice_list(canvas, &self.text, (self.size, self.scale), &view)?;
        }
        Ok(())
    }

    /// Draws `notice` on a card at the top of `stage`, centered.
    fn draw_notice(
        &self,
        canvas: &mut WindowCanvas,
        notice: &str,
        stage: FRect,
    ) -> Result<(), sdl3::Error> {
        let s = self.scale;
        let small = self.text.small();
        let pad = s.pt(14.0);
        let text_w = small
            .width(notice)
            .min(stage.w - 2.0 * s.pt(16.0) - 2.0 * pad);
        let h = small.line_height() + 2.0 * s.pt(10.0);
        let w = text_w + 2.0 * pad;
        let card = FRect::new(stage.x + (stage.w - w) / 2.0, stage.y + s.pt(12.0), w, h);
        let mut layer: Layer<()> = Layer::new(s, pm_display::ui::THEME);
        layer.fill(card, theme::NOTICE, s.pt(10.0));
        layer.push(
            card,
            pm_display::ui::Kind::Outline {
                color: theme::NOTICE_LINE,
                radius: s.pt(10.0),
            },
            None,
        );
        layer.label(
            FRect::new(card.x + pad, card.y, text_w, h),
            notice,
            Size::Small,
            theme::INK,
            Align::Left,
        );
        layer.draw(canvas, &self.text, None)
    }
}

impl Pocket {
    /// Puts the song given on the command line's parts where `--lane` and `--mute` say, kept as
    /// any change is, and shows the Stage when they or `--screen stage` ask. A lane `--lane`
    /// names is made, a lane of notes; a part the song has not is passed over.
    fn set_up_given(&mut self, args: &Args) {
        if (!args.lane.is_empty() || !args.mute.is_empty())
            && let Some(stage) = &mut self.stage
        {
            let count = stage.muted.len();
            let mut lanes: Vec<(Letter, Lane)> = stage
                .lanes
                .iter()
                .map(|(letter, lane)| (letter, lane.clone()))
                .collect();
            let mut on: Vec<Option<Letter>> =
                (0..count).map(|part| stage.lanes.part_lane(part)).collect();
            for &(part, letter) in &args.lane {
                if part >= count {
                    tracing::warn!(part = part + 1, "--lane: the song has no such part");
                    continue;
                }
                if !lanes.iter().any(|(l, _)| *l == letter) {
                    lanes.push((letter, Lane::new(LaneShows::Notes)));
                }
                on[part] = Some(letter);
            }
            let layout = stage.lanes.layout().clone();
            stage.lanes.restore(lanes, &on);
            stage.lanes.set_layout(layout);
            for &part in &args.mute {
                if let Some(muted) = stage.muted.get_mut(part) {
                    *muted = true;
                }
            }
            self.lanes_changed();
        }
        if args.stage || !args.lane.is_empty() || args.panel == Some(Panel::Lanes) {
            self.go(Screen::Stage);
        }
        // The song's own aids, which a song opened clears, as given.
        let practice = &args.practice;
        if practice.transpose != 0 {
            if let Some(all) = &mut self.all {
                all.refit(practice.transpose);
            }
            if let Some(stage) = &mut self.stage {
                stage.refit(practice.transpose);
            }
        }
        self.player.practice.transpose = practice.transpose;
        self.player.practice.loop_a = practice.loop_a;
        self.player.practice.loop_b = practice.loop_b;
        self.player
            .send(pm_audio::Command::Transpose(practice.transpose));
        if let (Some(a), Some(b)) = (practice.loop_a, practice.loop_b) {
            self.player.send(pm_audio::Command::Loop(Some((a, b))));
        }
    }
}

/// The lanes there are as the Lanes dialog shows them.
fn lane_lines(lanes: &Lanes) -> Vec<LaneLine> {
    lanes
        .iter()
        .map(|(letter, lane)| LaneLine {
            letter,
            name: lane.name.clone(),
            naming: false,
            shows: lane.shows,
            from: lane.from,
            drawn: lane.drawn,
            bass: lane.bass,
            clef: lane.clef,
            i_play: lane.i_play,
            solo: lane.solo,
            hidden: lane.hidden,
            parts: lanes.parts_on(letter),
        })
        .collect()
}

/// Whether `all`'s song has a chord chart, for a lane of chords to take its chords from.
fn has_chart(all: &All) -> bool {
    pm_song::read_chart(&all.song.chord_marks).is_some()
}

/// What a notice says when a part cannot go alone on a new lane: why.
fn refusal(why: NewLaneRefused, part: usize) -> String {
    match why {
        NewLaneRefused::Full => at_most(),
        NewLaneRefused::Alone => say_with("lanes-alone", &[("part", (part + 1).into())]),
        NewLaneRefused::NoPart => say_with("lanes-no-part", &[("part", (part + 1).into())]),
    }
}

/// What a notice says when three lanes leave no room for another.
fn at_most() -> String {
    say_with("lanes-at-most", &[("count", MAX_LANES.into())])
}

/// The part a number key stands for, from 0: 1 to 9.
fn part_key(key: Keycode) -> Option<usize> {
    let digit = match key {
        Keycode::_1 | Keycode::Kp1 => 0,
        Keycode::_2 | Keycode::Kp2 => 1,
        Keycode::_3 | Keycode::Kp3 => 2,
        Keycode::_4 | Keycode::Kp4 => 3,
        Keycode::_5 | Keycode::Kp5 => 4,
        Keycode::_6 | Keycode::Kp6 => 5,
        Keycode::_7 | Keycode::Kp7 => 6,
        Keycode::_8 | Keycode::Kp8 => 7,
        Keycode::_9 | Keycode::Kp9 => 8,
        _ => return None,
    };
    Some(digit)
}

/// Runs Pocket on the process's command line: what both executables do.
pub fn main() -> Result<()> {
    install_logging();
    settings::use_file_name(SETTINGS_FILE);
    let arguments: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    // A screenshot draws what a new install would, whatever this person has chosen.
    let screenshot = arguments.iter().any(|a| a == "--screenshot");
    let fresh = screenshot || !settings::file().is_some_and(|p| p.exists());
    let mut settings = if screenshot {
        Settings::default()
    } else {
        Settings::load()
    };
    if fresh {
        settings.display.every_grid = false;
    }
    let args = parse_args(&settings, arguments)?;
    run(settings, args)
}

/// Where Pocket's window opens: where it was left, or, the first time, at an iPhone 15's size in
/// portrait, the phone it is made for.
fn first_rect(settings: &Settings) -> WindowRect {
    let saved = settings.display.window_rect();
    if saved == Settings::default().display.window_rect() {
        let (width, height) = pm_machine_core::form::IPHONE_15;
        return WindowRect {
            position: None,
            width,
            height,
        };
    }
    saved
}

/// The orientations Pocket turns to: all but upside down.
const ORIENTATIONS: &str = "Portrait LandscapeLeft LandscapeRight";

/// Runs Pocket with `settings` and the switches in `args`, until it is closed.
fn run(mut settings: Settings, args: Args) -> Result<()> {
    words::set_locale(words::chosen_or_system(
        args.locale.as_deref().or(settings.locale.as_deref()),
    ));
    words::set_translate_instruments(settings.display.translate_instruments);
    let started = pm_machine_core::window::start(
        WINDOW_TITLE,
        Program::Pocket,
        first_rect(&settings),
        &args.form,
        // A phone turns: the layout is taken from the window's shape.
        ORIENTATIONS,
    )?;
    let video = started.video;
    let mut canvas = started.canvas;
    let mut events = started.events;
    let mut windowed = started.windowed;
    let (text, font_problem) = pm_display::text::system(TEXT_PT * started.scale);
    // Recent and the favorites, shared with the other app; a screenshot reads them and writes
    // nothing.
    let lists = if args.screenshot.is_some() {
        SongLists::read_only()
    } else {
        SongLists::open(&mut settings)
    };
    let (songs, mut problems) = SongList::open(
        &mut settings,
        lists,
        &args.packages,
        args.song_folder.clone(),
    );
    problems.extend(font_problem.map(|problem| {
        pm_display::text::said(&problem, pm_display::words::messages(words::locale()))
    }));
    let size = canvas
        .output_size()
        .map_or((393.0, 852.0), |(w, h)| (w as f32, h as f32));
    // The bank, chosen as the full app chooses it: the one given, the one chosen in Settings,
    // Colombo once downloaded, else the bundled one while Colombo downloads. Chosen before a
    // screenshot too, so the song list's shows the notice as Pocket would.
    let start = pm_machine_core::bank::start(
        args.soundfont.clone(),
        settings.soundfont.as_deref(),
        args.download,
        args.screenshot.is_some(),
    );
    let (soundfont, banks) = (start.soundfont, start.banks);
    problems.extend(start.problems);
    let faked_safe_area = args.form.safe_area;
    #[cfg_attr(not(feature = "midi"), allow(unused_mut))]
    let mut player = Player::new(soundfont, args.practice.clone());
    player.note_timing_ms = settings.display.note_timing_ms;
    #[cfg(feature = "midi")]
    {
        player.midi_choices = args.midi.clone();
    }
    let lyrics_strip = args.lyrics.unwrap_or(settings.display.lyrics);
    let mut pocket = Pocket {
        screen: Screen::Songs,
        all: None,
        stage: None,
        lanes_folder: if args.screenshot.is_some() {
            None
        } else {
            remembered::folder()
        },
        lanes_list: None,
        shapes_open: false,
        list_scroll: 0.0,
        lanes_folded: Vec::new(),
        player,
        banks,
        menu_open: false,
        panel: None,
        panel_scroll: 0.0,
        #[cfg(feature = "midi")]
        port_list: None,
        screenshot_held: (0, 0),
        dragging: None,
        faked_safe_area,
        safe_area: pm_machine_core::window::safe_area_pixels(&canvas, faked_safe_area),
        lookahead_us: None,
        songs,
        settings,
        lyrics_strip,
        text,
        scale: if args.form.touch() {
            Scale::touch(started.scale)
        } else {
            Scale::mouse(started.scale)
        },
        problems,
        song_problem: None,
        notice: None,
        language_list: None,
        pointer: touch::Hover::default(),
        touch: None,
        fling: None,
        size,
        updates: pm_machine_core::updates::Checker::new("pianomachine-pocket", Instant::now()),
    };

    if let Some(out) = &args.screenshot {
        return screenshot(&mut canvas, &mut pocket, &args, out);
    }
    pocket.songs.check_songs();
    if let Err(e) = pocket.player.open() {
        tracing::error!("no audio: {e}");
        pocket.player.device = pm_machine_core::audio::Device::never_opened(e);
    }
    if let Some(song) = &args.song {
        pocket.open_given(song)?;
        pocket.set_up_given(&args);
        pocket.panel = args.panel;
        if args.play {
            pocket.player.play_pause();
        }
    }

    let text_input = video.text_input();
    // Where the on-screen keyboard leaves room, last told to SDL, in window points.
    let mut text_area: Option<sdl3::rect::Rect> = None;
    // SDL keeps the screen on from the start; Pocket keeps it on as its settings say, by default
    // only while a song plays (`idleTimerDisabled` on iOS).
    let mut screen_kept_on = !video.is_screen_saver_enabled();
    // Android's audio focus, held while a song plays; nothing elsewhere.
    let mut audio_focus = audiofocus::Focus::default();
    let mut pacing = pacing::Pacing::default();
    // Whether the app last started text input, to tell the system closing the keyboard from the
    // app closing it.
    let mut text_on = false;
    'running: loop {
        // The system closed the keyboard (Android's BACK, iOS's hide key), which stops SDL's text
        // input: the person left the search, so it is not opened again on the next frame.
        if text_on && !text_input.is_active(canvas.window()) {
            pocket.songs.search_typing = false;
            text_on = false;
        }
        let wants_text = pocket.wants_text();
        // The search field, told to SDL before the keyboard rises: on iOS SDL moves the screen up
        // when the keyboard would cover it, as it would on a phone in landscape.
        if wants_text && pocket.screen == Screen::Songs && !pocket.songs.naming_folder() {
            let area = pocket.search_area(canvas.window().size().0);
            if text_area != Some(area) {
                text_input.set_rect(canvas.window(), area, 0);
                text_area = Some(area);
            }
        }
        if wants_text != text_input.is_active(canvas.window()) {
            if wants_text {
                text_input.start(canvas.window());
            } else {
                text_input.stop(canvas.window());
            }
            text_on = wants_text;
        }
        let mut had_events = false;
        for event in events.poll_iter() {
            had_events = true;
            if let Ok((w, h)) = canvas.output_size() {
                pocket.size = (w as f32, h as f32);
            }
            // Mouse positions are in window points; the screens lay out in pixels.
            let (points_w, _) = canvas.window().size();
            let px = pocket.size.0 / points_w.max(1) as f32;
            match event {
                Event::Quit { .. } => break 'running,
                // A device's app leaving the screen (another app, the home screen, the lock)
                // pauses the song, which would otherwise play on unseen.
                Event::AppWillEnterBackground { .. } => {
                    pocket.player.pause();
                    audio_focus.leave();
                }
                Event::KeyDown {
                    keycode: Some(key),
                    keymod,
                    scancode,
                    ..
                } => {
                    if !WINDOW_IS_FIXED
                        && key == Keycode::R
                        && keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD)
                    {
                        rotate_window(&mut canvas, &mut pocket, &mut windowed);
                    } else if !pocket.key(key, keymod, scancode) {
                        break 'running;
                    }
                }
                Event::TextInput { text, .. } if pocket.songs.naming_folder() => {
                    pocket.songs.type_folder_name(&text);
                }
                Event::TextInput { text, .. }
                    if pocket.screen == Screen::Songs && !pocket.list_open() =>
                {
                    pocket.songs.type_text(&text);
                }
                Event::MouseWheel { y, .. } => pocket.wheel(y.round() as isize),
                Event::MouseButtonDown {
                    mouse_btn: MouseButton::Left,
                    which,
                    x,
                    y,
                    ..
                } => {
                    let at = (x * px, y * px);
                    pocket.fling = None;
                    // A finger on the scroll bar drags it, as the mouse does.
                    let on_bar = pocket.screen == Screen::Songs && !pocket.list_open() && {
                        let (x, y) = pocket.in_songs(at);
                        pocket.layout().hit(0, x, y) == Some(BrowserHit::Scrollbar)
                    };
                    // A finger waits to be a tap or a drag on the song list, and on a panel
                    // over the notes, which it scrolls.
                    let scrolls = match pocket.screen {
                        Screen::Songs => !on_bar,
                        _ => pocket.on_panel(at),
                    };
                    if which == touch::TOUCH_MOUSE && scrolls {
                        pocket.touch = Some(touch::Press::new(at, Instant::now()));
                    } else {
                        pocket.left_press(at);
                    }
                }
                Event::MouseMotion { which, x, y, .. } => {
                    pocket.pointer.moved((x * px, y * px));
                    if pocket.screen.of_song() {
                        pocket.drag_seek(x * px);
                    }
                    let line = pocket.drag_line();
                    let slop = touch::SLOP_POINTS * px;
                    let lines = pocket
                        .touch
                        .as_mut()
                        .map_or(0, |p| p.moved(which, y * px, Instant::now(), line, slop));
                    if lines != 0 {
                        pocket.drag_scroll(lines);
                    }
                    if pocket.songs.scroll_grab.is_some() && pocket.screen == Screen::Songs {
                        let layout = pocket.layout();
                        let (_, y) = pocket.in_songs((x * px, y * px));
                        pocket.songs.drag_scrollbar(&layout, y);
                    }
                }
                Event::MouseButtonUp {
                    mouse_btn: MouseButton::Left,
                    which,
                    ..
                } => {
                    // A finger lifted leaves no button lit, as if a mouse rested there.
                    pocket.pointer.lifted(which);
                    // A touch that did not become a drag is the tap it waited to be.
                    if let Some(press) = pocket.touch.take() {
                        if press.held {
                            // A long press already acted.
                        } else if press.dragged {
                            let line = pocket.drag_line();
                            pocket.fling = press.fling(Instant::now(), line, pocket.scale.pt(1.0));
                        } else {
                            pocket.left_press(press.start);
                        }
                    }
                    pocket.songs.scroll_grab = None;
                    pocket.dragging = None;
                }
                Event::MouseButtonDown {
                    mouse_btn: MouseButton::Right,
                    x,
                    y,
                    ..
                } => {
                    pocket.right_press((x * px, y * px));
                }
                Event::Window {
                    win_event: WindowEvent::MouseLeave,
                    ..
                } => pocket.pointer.left(),
                // The full app, open beside it, may have changed Recent or the favorites.
                Event::Window {
                    win_event: WindowEvent::FocusGained,
                    ..
                } => {
                    pocket.songs.reload_lists();
                }
                Event::Window {
                    win_event: WindowEvent::Moved(..) | WindowEvent::Resized(..),
                    ..
                } => {
                    if let Some(rect) = plain_window_rect(&canvas) {
                        windowed = rect;
                    }
                }
                // A link a QR code holds (see `share`) arrives as a dropped file too.
                Event::DropFile { filename, .. } => match pocket.songs.take_link(&filename) {
                    None => pocket.open(&opened::dropped_path(&filename)),
                    Some(Some(_views)) => pocket.notify(say("share-no-views")),
                    Some(None) => {}
                },
                _ => {}
            }
        }
        // A file the shell handed over, as a dropped one: on Android a document opened in the app
        // or chosen with Install, staged by the shell. Nothing elsewhere.
        for path in opened::take_handed() {
            pocket.open(&path);
        }
        pocket.safe_area =
            pm_machine_core::window::safe_area_pixels(&canvas, pocket.faked_safe_area);
        for notice in pocket.player.tend() {
            pocket.notify(notice);
        }
        pocket.tend_bank(canvas.window());
        pocket.tend_updates();
        pocket.songs.ask(canvas.window(), &mut pocket.settings);
        pocket.heed();
        pocket.songs.collect_checks();
        // A finger held still long enough on the song list is a long press: its right-click.
        if let Some(start) = pocket
            .touch
            .filter(|press| press.long(Instant::now()))
            .map(|press| press.start)
            && pocket.right_press(start)
            && let Some(press) = &mut pocket.touch
        {
            press.held = true;
        }
        if let Some(fling) = &mut pocket.fling {
            match fling.step(Instant::now()) {
                Some(0) => {}
                Some(lines) => pocket.drag_scroll(lines),
                None => pocket.fling = None,
            }
        }
        let busy = had_events || pocket.fling.is_some() || pocket.touch.is_some();
        let (position_us, playing) = pocket.player.position(Instant::now());
        match audio_focus.settle(playing) {
            Some(audiofocus::Command::Pause) => pocket.player.pause(),
            Some(audiofocus::Command::Play) => pocket.player.play_pause(),
            None => {}
        }
        let keep_on = pocket.settings.display.screen_on().keeps_on(playing);
        if keep_on != screen_kept_on {
            let kept = if keep_on {
                video.disable_screen_saver()
            } else {
                video.enable_screen_saver()
            };
            if let Err(e) = kept {
                tracing::warn!(keep_on, "cannot change whether the screen stays on: {e}");
            }
            screen_kept_on = keep_on;
        }
        let shown = pacing::Shown {
            position_us,
            playing: playing && pocket.screen.of_song(),
            held: pocket.player.held(),
        };
        if !pacing.draw(Instant::now(), busy, shown) {
            std::thread::sleep(pacing::REST);
            continue;
        }
        if let Ok((w, h)) = canvas.output_size() {
            pocket.size = (w as f32, h as f32);
        }
        pocket.draw(&mut canvas).context("drawing")?;
        if !canvas.present() {
            // Without vsync, keep the loop from spinning.
            std::thread::sleep(Duration::from_millis(8));
        }
    }
    if pocket.all.is_some() {
        let (now_us, playing) = pocket.player.position(Instant::now());
        tracing::info!(
            seconds = now_us / 1_000_000,
            playing,
            "closing with a song open"
        );
    }
    // Where the window was, written down so it opens there next time; not a size given for the
    // run, nor a device's, which fills the screen.
    if !WINDOW_IS_FIXED && args.form.size.is_none() {
        if let Some(rect) = plain_window_rect(&canvas) {
            windowed = rect;
        }
        if pocket.settings.display.window_rect() != windowed {
            pocket.settings.display.set_window_rect(windowed);
            pocket.settings.save();
        }
    }
    Ok(())
}

/// Swaps the window's width and height on desktop (portrait <-> landscape), keeping faked phone
/// safe-area insets in step when `--phone` was used.
fn rotate_window(canvas: &mut WindowCanvas, pocket: &mut Pocket, windowed: &mut WindowRect) {
    let window = canvas.window();
    let fullscreen = window.fullscreen_state() != sdl3::video::FullscreenType::Off;
    if fullscreen || window.is_maximized() || window.is_minimized() {
        return;
    }
    let (w, h) = window.size();
    if w == h {
        return;
    }
    if let Err(e) = canvas.window_mut().set_size(h, w) {
        tracing::warn!("cannot rotate window: {e}");
        return;
    }
    if let Some(insets) = pocket.faked_safe_area {
        if insets == pm_machine_core::form::IPHONE_15_PORTRAIT_INSETS && h > w {
            pocket.faked_safe_area = Some(pm_machine_core::form::IPHONE_15_LANDSCAPE_INSETS);
        } else if insets == pm_machine_core::form::IPHONE_15_LANDSCAPE_INSETS && w > h {
            pocket.faked_safe_area = Some(pm_machine_core::form::IPHONE_15_PORTRAIT_INSETS);
        }
    }
    if let Ok((pw, ph)) = canvas.output_size() {
        pocket.size = (pw as f32, ph as f32);
    }
    if let Some(rect) = plain_window_rect(canvas) {
        *windowed = rect;
    }
    pocket.notify(say(if h > w {
        "pocket-notice-landscape"
    } else {
        "pocket-notice-portrait"
    }));
}

/// Draws one frame into `out` and returns: with a song, All or the lanes at `--at`, its parts in
/// the lanes `--lane` and `--mute` say, with the menu unfolded or a panel open if asked; or else
/// the song list, with the lists asked for open.
fn screenshot(
    canvas: &mut WindowCanvas,
    pocket: &mut Pocket,
    args: &Args,
    out: &Path,
) -> Result<()> {
    if let Some(song) = &args.song {
        pocket.open_given(song)?;
        pocket.set_up_given(args);
        let at = (args.at * 1_000_000.0) as u64;
        let end = pocket.all.as_ref().map_or(0, |a| a.song.duration_us);
        pocket.player.seek(at.min(end));
        pocket.menu_open = args.menu;
        pocket.panel = args.panel;
        pocket.screenshot_held = args.held;
        pocket.lookahead_us = args.lookahead.map(|s| (s * 1_000_000.0) as u64);
        pocket.draw(canvas).context("drawing")?;
        let lookahead_us = match pocket.screen {
            Screen::Stage => pocket.stage.as_ref().map(Stage::lookahead_us),
            _ => pocket.all.as_ref().map(All::lookahead_us),
        };
        tracing::info!(?lookahead_us, screen = ?pocket.screen, "song drawn");
        return pm_machine_core::window::save_frame(canvas, out);
    }
    // Every song checked first, so the screenshot shows those that do not play.
    pocket.songs.check_songs_now();
    let catalog = &pocket.songs.catalog;
    pocket.songs.browser.set_query(catalog, args.search.clone());
    pocket
        .songs
        .browser
        .set_language(&pocket.songs.catalog, args.song_language.clone());
    if args.song_folder_list {
        pocket.songs.open_folder_list(&pocket.settings);
    }
    if args.song_language_list {
        pocket.songs.language_list = Some(song_language::SongLanguageList::new(
            pocket.songs.catalog.languages(),
            pocket.songs.browser.language.as_deref(),
        ));
    }
    if args.language_list {
        pocket.language_list = Some(LanguageList::new(args.locale.as_deref()));
    }
    pocket.settings.display.song_table = args.table;
    pocket.draw(canvas).context("drawing")?;
    pm_machine_core::window::save_frame(canvas, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(line: &[&str]) -> Result<Args> {
        parse_args(
            &Settings::default(),
            line.iter().map(std::ffi::OsString::from),
        )
    }

    #[test]
    fn the_command_line_reads_the_song_list_and_the_window() {
        let a = args(&[
            "--phone",
            "landscape",
            "--search",
            "bach",
            "--packages",
            "p",
        ])
        .unwrap();
        assert_eq!(a.form.size, Some((852, 393)));
        assert!(a.form.touch());
        assert_eq!(a.search, "bach");
        assert_eq!(a.packages, vec![PathBuf::from("p")]);
        assert!(args(&["--nothing"]).is_err());
        assert!(args(&["--search"]).is_err());
        assert_eq!(
            a.form.safe_area,
            Some(pm_machine_core::form::IPHONE_15_LANDSCAPE_INSETS)
        );
    }

    #[test]
    fn the_command_line_reads_a_song_and_where_a_screenshot_draws_it() {
        let a = args(&["--at", "42.5", "--menu", "--lookahead", "2", "song.kar"]).unwrap();
        assert_eq!(a.song, Some(PathBuf::from("song.kar")));
        assert!((a.at - 42.5).abs() < 1e-9);
        assert!(a.menu);
        assert_eq!(a.lookahead, Some(2.0));
        assert!(args(&["--at", "-1"]).is_err());
        assert!(args(&["--lookahead", "0"]).is_err());
    }

    #[test]
    fn colombo_downloads_unless_the_command_line_says_not_to() {
        assert!(args(&[]).unwrap().download);
        assert!(!args(&["--no-download"]).unwrap().download);
    }

    #[test]
    fn the_command_line_reads_the_lanes_the_panels_and_the_practice_aids() {
        let a = args(&[
            "--screen",
            "stage",
            "--lane",
            "A:2",
            "--lane",
            "b:3,4",
            "--mute",
            "2",
            "--panel",
            "metronome",
            "--speed",
            "75",
            "--held",
            "60,64",
            "--lyrics",
            "off",
        ])
        .unwrap();
        assert!(a.stage);
        let (lane_a, lane_b) = (Letter::parse("A").unwrap(), Letter::parse("B").unwrap());
        assert_eq!(a.lane, [(1, lane_a), (2, lane_b), (3, lane_b)]);
        assert_eq!(a.mute, [1]);
        assert_eq!(a.panel, Some(Panel::Sheet(Sheet::Metronome)));
        assert_eq!(a.practice.speed, 75);
        assert!(a.practice.count_in, "the settings' count-in kept");
        assert_eq!(a.held.0, (1 << 60) | (1 << 64));
        assert_eq!(a.lyrics, Some(false));
        assert!(args(&["--lane", "D:1"]).is_err(), "three lanes at most");
        let number = args(&["--lane", "1:1"]).unwrap_err().to_string();
        assert!(number.contains("lettered A to C"), "{number}");
        assert_eq!(
            args(&["--panel", "view"]).unwrap().panel,
            Some(Panel::Sheet(Sheet::View))
        );
        assert_eq!(
            args(&["--panel", "lanes"]).unwrap().panel,
            Some(Panel::Lanes)
        );
        assert!(args(&["--panel", "parts"]).is_err(), "one Lanes dialog");
        assert!(args(&["--panel", "unknown"]).is_err());
        assert!(args(&["--screen", "grid"]).is_err());
    }

    #[test]
    fn the_settings_give_the_player_s_switches_and_the_command_line_changes_them() {
        let mut settings = Settings::default();
        settings.practice.metronome = true;
        settings.practice.click_volume = 70;
        let a = parse_args(&settings, ["--no-count-in".into()]).unwrap();
        assert!(a.practice.metronome);
        assert!(!a.practice.count_in);
        assert_eq!(a.practice.click_volume, 70);
    }

    #[test]
    fn pocket_opens_phone_sized_the_first_time_and_where_it_was_left_after() {
        let mut settings = Settings::default();
        assert_eq!(first_rect(&settings).width, 393);
        settings.display.set_window_rect(WindowRect {
            position: Some((10, 20)),
            width: 500,
            height: 900,
        });
        assert_eq!(first_rect(&settings).width, 500);
    }

    #[test]
    fn the_number_keys_stand_for_the_first_nine_parts() {
        assert_eq!(part_key(Keycode::_1), Some(0));
        assert_eq!(part_key(Keycode::Kp9), Some(8));
        assert_eq!(part_key(Keycode::_0), None);
    }
}
